"""Fetch each pinned artifact once, from a shared store, retrying rate limits.

The oracle generators download the jars their oracle/*/*.lock.json files pin
(url, size, sha256) with `urllib.request.urlopen`, each into its own runs/
folder, and check size and SHA-256 themselves. Many pin the same jar
(json-simple, gson, the Kotlin compiler), so a CI run fetched the same files
from Maven Central over and over and drew HTTP 429.

With RS09_ARTIFACT_CACHE naming a folder, sitecustomize.py (beside this file,
on PYTHONPATH for every oracle check: tools/run_oracles.py) installs
`install()`, which replaces `urllib.request.urlopen` in the generator's
process:

- a URL that a lock file pins is answered from <store>/<sha256>; a missing or
  mismatching stored file is downloaded (with retries, and from a mirror of
  Maven Central when the original refuses) and stored;
- every other request goes to the original urlopen, retried the same way.

A download that fails with HTTP 429, a 5xx status or a network error is
retried with exponential backoff (honouring Retry-After). The generators
still check every byte they receive against their pins, and a stored file is
used only when its size and SHA-256 match, so the store cannot change what
runs; it only removes repeat downloads. The generators' sources are hashed
into their fixtures' provenance, which is why the hook sits outside them.

    python tools/oracle_trace/locked_downloads.py --prefetch [--suffix .jar]

writes <store>/index.json (every pinned URL with its size and SHA-256; the hook
reads only that, never a tracked file, so tracing is unaffected) and fetches
the pinned artifacts whose URL ends with the suffix into the store. CI runs it
once per job before the oracles and keeps the store in the Actions cache.
"""
import argparse
import email.utils
import hashlib
import io
import json
import os
import pathlib
import random
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
ATTEMPTS = 7
TIMEOUT = 60
_original = urllib.request.urlopen
_index = None
_index_lock = threading.Lock()


def store():
    folder = pathlib.Path(os.environ["RS09_ARTIFACT_CACHE"])
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def matches(data, entry):
    return len(data) == entry["size"] and hashlib.sha256(data).hexdigest() == entry["sha256"]


def delay(error, attempt):
    """Seconds to wait after failed attempt `attempt` (1-based)."""
    headers = getattr(error, "headers", None) if isinstance(error, urllib.error.HTTPError) else None
    header = headers.get("Retry-After") if headers else None
    if header:
        try:
            return min(120.0, max(1.0, float(header)))
        except ValueError:
            try:
                when = email.utils.parsedate_to_datetime(header)
                return min(120.0, max(1.0, when.timestamp() - time.time()))
            except (TypeError, ValueError):
                pass
    return min(60.0, 2.0 ** attempt) + random.uniform(0.0, 1.0)


def transient(error):
    if isinstance(error, urllib.error.HTTPError):
        return error.code == 429 or error.code >= 500
    return isinstance(error, (urllib.error.URLError, TimeoutError, ConnectionError))


def retrying(label, call):
    for attempt in range(1, ATTEMPTS + 1):
        try:
            return call()
        except Exception as error:
            if attempt == ATTEMPTS or not transient(error):
                raise
            wait = delay(error, attempt)
            print(f"locked_downloads: {label}: {error}; retry {attempt}/{ATTEMPTS - 1} in {wait:.0f}s", file=sys.stderr, flush=True)
            time.sleep(wait)


# Maven Central rate-limits shared CI addresses hard enough that a runner can
# get nothing but 429 for minutes. Google's mirror of it serves the same paths;
# what either returns is accepted only if it matches the pinned SHA-256.
MIRRORS = {
    "https://repo.maven.apache.org/maven2/": [
        "https://maven-central.storage-download.googleapis.com/maven2/",
        "https://repo1.maven.org/maven2/",
    ],
}


def sources(url):
    for prefix, mirrors in MIRRORS.items():
        if url.startswith(prefix):
            return [url] + [mirror + url[len(prefix):] for mirror in mirrors]
    return [url]


def download(entry):
    """Pinned bytes: each round tries the URL and its mirrors, then backs off."""
    def read(url):
        with _original(url, timeout=TIMEOUT) as response:
            return response.read(entry["size"] + 1)
    for attempt in range(1, ATTEMPTS + 1):
        failures = []
        for url in sources(entry["url"]):
            try:
                data = read(url)
            except Exception as error:
                # Any HTTP status is that source's answer (a mirror may lack
                # a file): try the next one. Only other errors are fatal.
                if not (transient(error) or isinstance(error, urllib.error.HTTPError)):
                    raise
                failures.append((url, error))
                continue
            if matches(data, entry):
                return data
            failures.append((url, RuntimeError(f"got {len(data)} bytes that differ from the pin")))
        if attempt == ATTEMPTS:
            detail = "; ".join(f"{url}: {error}" for url, error in failures)
            raise RuntimeError(f"{entry['url']} could not be fetched after {ATTEMPTS} rounds: {detail}")
        wait = max(delay(error, attempt) for _, error in failures)
        print(f"locked_downloads: {entry['url']}: {failures[-1][1]} (all {len(failures)} sources); round {attempt}/{ATTEMPTS - 1} again in {wait:.0f}s", file=sys.stderr, flush=True)
        time.sleep(wait)


def fetch(entry):
    """The bytes of a pinned artifact, from the store or downloaded into it."""
    path = store() / entry["sha256"]
    if path.is_file() and path.stat().st_size == entry["size"]:
        data = path.read_bytes()
        if matches(data, entry):
            return data
    data = download(entry)
    # Checks run in parallel: write a private file and rename it into place.
    handle, temporary = tempfile.mkstemp(dir=path.parent, prefix=path.name + ".")
    with os.fdopen(handle, "wb") as out:
        out.write(data)
    os.replace(temporary, path)
    return data


def index():
    global _index
    with _index_lock:
        if _index is None:
            try:
                _index = json.loads((store() / "index.json").read_text(encoding="utf-8"))
            except (OSError, ValueError):
                _index = {}
        return _index


def urlopen(url, *args, **kwargs):
    entry = index().get(url) if isinstance(url, str) else None
    if entry is not None:
        return io.BytesIO(fetch(entry))
    if isinstance(url, urllib.request.Request) and url.data is not None:
        return _original(url, *args, **kwargs)
    label = url.full_url if isinstance(url, urllib.request.Request) else str(url)
    return retrying(label, lambda: _original(url, *args, **kwargs))


def install():
    urllib.request.urlopen = urlopen


def pinned():
    """{url: entry} for every url/size/sha256 entry of oracle/*/*.lock.json."""
    found, conflicts = {}, set()
    def walk(value):
        if isinstance(value, dict):
            if {"url", "size", "sha256"} <= value.keys():
                entry = {"url": value["url"], "size": value["size"], "sha256": value["sha256"]}
                if found.setdefault(entry["url"], entry) != entry:
                    conflicts.add(entry["url"])
            else:
                for item in value.values():
                    walk(item)
        elif isinstance(value, list):
            for item in value:
                walk(item)
    for lock in sorted((ROOT / "oracle").glob("*/*.lock.json")):
        walk(json.loads(lock.read_text(encoding="utf-8")))
    for url in sorted(conflicts):
        # Two pins disagree: leave the URL to the generators' own checks.
        print(f"locked_downloads: {url} is pinned with different hashes; not stored", file=sys.stderr)
        del found[url]
    return dict(sorted(found.items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--prefetch", action="store_true", required=True, help="write the index and fetch pinned artifacts into $RS09_ARTIFACT_CACHE")
    parser.add_argument("--suffix", default="", help="fetch only URLs ending with this (e.g. .jar); the index lists every pin")
    args = parser.parse_args()
    if not os.environ.get("RS09_ARTIFACT_CACHE"):
        raise SystemExit("set RS09_ARTIFACT_CACHE to the store folder")
    pins = pinned()
    target = store() / "index.json"
    handle, temporary = tempfile.mkstemp(dir=target.parent, prefix="index.json.")
    with os.fdopen(handle, "w", encoding="utf-8") as out:
        json.dump(pins, out, indent=1, sort_keys=True)
    os.replace(temporary, target)
    wanted = [entry for url, entry in pins.items() if url.endswith(args.suffix)]
    for entry in wanted:
        fetch(entry)
    print(f"locked_downloads: {len(pins)} pins indexed, {len(wanted)} fetched or verified in {store()}")


if __name__ == "__main__":
    main()
