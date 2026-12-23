"""Release fingerprints: what one release binary is built from.

A component (the Linux server or the Windows client) is published again only
when its fingerprint differs from the one stored on its last release
(.github/workflows/auto-release.yml). The fingerprint lists:

- `file`: every git-tracked file of every local package (workspace members
  and path dependencies such as vendor/macroquad) in the dependency closure
  of the component's binaries (the server bundle also ships
  rs09-ge-dashboard: `extra_packages`) for its target platform, as `cargo metadata --filter-platform`
  resolves it with normal and build edges (dev-dependencies are not part of
  a binary). A package's tests/, benches/ and examples/ directories, its
  Markdown, and `src/**/*_tests.rs` files that are only declared under
  `#[cfg(test)]` are left out. Files outside the package that its sources
  `include_str!`/`include_bytes!` are added.
- `dep`: every package of `cargo tree -p PACKAGE --target TARGET -e
  normal,build` with its version and the features that build enables, so a
  Cargo.lock change counts only when it changes this binary's tree.
- `manifest`: the root Cargo.toml without its dev, test and bench profiles
  and its member list.
- `recipe`: the release workflow, .cargo/config.toml and the component's
  packaging files; `toolchain` and `target`.

Files are identified by their git blob id, so the line-ending conversion of
a checkout does not change the fingerprint.

    release_fingerprint.py compute COMPONENT --toolchain V [--commit SHA] > fingerprint.txt
    release_fingerprint.py decide COMPONENT --toolchain V --repo OWNER/NAME --out DIR [--force] [--existing TAG]
    release_fingerprint.py latest-tag COMPONENT --repo OWNER/NAME

`decide` (run by the release workflow, with `gh` signed in) finds the
component's last release, downloads its fingerprint.txt, and writes
DIR/fingerprint.txt and DIR/notes.md and, to $GITHUB_OUTPUT, release=true or
false, tag and reason. It skips when the fingerprint is unchanged, and when
the checked-out commit is older than the last release's. With --existing
(a release published by hand) it always builds and attaches to that tag.
"""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
FORMAT = "rs09-release-fingerprint 1"
WORKFLOW = ".github/workflows/release.yml"
# Release tags: the component's prefix; the server also owns the hand-made
# vX.Y.Z releases from before the split (deploy/rs09-update agrees).
TAGS = {"server": re.compile(r"^(server-|v\d)"), "client": re.compile(r"^client-")}
COMPONENTS = {
    "server": {
        "package": "rs09-server",
        # Other binaries shipped in the same bundle (docs/ge-dashboard.md).
        "extra_packages": ["rs09-ge-dashboard"],
        "target": "x86_64-unknown-linux-gnu",
        "recipe": [
            WORKFLOW,
            ".cargo/config.toml",
            "deploy/add-player.py",
            "deploy/starter.json",
            "deploy/rs09-update",
            "deploy/rs09-world.service",
            "deploy/rs09-update.service",
            "deploy/rs09-update.timer",
            "deploy/rs09-ge-dashboard.service",
            "deploy/setup-accounts.sh",
            "fixtures/sql/schema.sql",
        ],
    },
    "client": {
        "package": "rs09-client",
        "target": "x86_64-pc-windows-msvc",
        "recipe": [
            WORKFLOW,
            ".cargo/config.toml",
            "deploy/client/Play.cmd",
            "deploy/client/play.ps1",
            "deploy/client/README.txt",
            "deploy/client/release-notes.md",
            "LICENSE",
            "THIRD_PARTY_NOTICES.md",
        ],
    },
}
LEFT_OUT_DIRECTORIES = ("tests", "benches", "examples")
INCLUDE = re.compile(
    r'include_(?:str|bytes)!\(\s*(?:concat!\(\s*env!\(\s*"CARGO_MANIFEST_DIR"\s*\)\s*,\s*)?"([^"]+)"'
)


def git(*args, cwd=ROOT):
    return subprocess.run(
        ["git", *args], cwd=cwd, check=True, capture_output=True, text=True,
        encoding="utf-8",
    ).stdout


def tracked_blobs(cwd=ROOT):
    """Every tracked path and its blob id (`git ls-files -s`)."""
    blobs = {}
    for line in git("ls-files", "-s", "-z", cwd=cwd).split("\0"):
        if line:
            meta, path = line.split("\t", 1)
            blobs[path] = meta.split()[1]
    return blobs


def metadata(target, cwd=ROOT):
    return json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked",
             "--filter-platform", target],
            cwd=cwd, check=True, capture_output=True, text=True, encoding="utf-8",
        ).stdout
    )


def packages(spec):
    """The binaries a component's bundle ships: its package and any
    `extra_packages`."""
    return [spec["package"], *spec.get("extra_packages", [])]


def component_tree(spec, cwd=ROOT):
    """The dependency lines of every binary in the component's bundle."""
    lines = set()
    for package in packages(spec):
        lines.update(tree(package, spec["target"], cwd))
    return sorted(lines)


def tree(package, target, cwd=ROOT):
    """`cargo tree` lines for one binary: "name vX.Y.Z|features", local
    packages without their (machine-specific) path, each package once."""
    out = subprocess.run(
        ["cargo", "tree", "-p", package, "--target", target, "-e", "normal,build",
         "--prefix", "none", "-f", "{p}|{f}", "--locked"],
        cwd=cwd, check=True, capture_output=True, text=True, encoding="utf-8",
    ).stdout
    return dependency_lines(out.splitlines())


def dependency_lines(rows):
    lines = set()
    for row in rows:
        row = row.strip()
        if not row:
            continue
        row = re.sub(r" \(\*\)$", "", row)
        row = re.sub(r" \((?!proc-macro\))[^)]*\)(?=\|)", "", row)
        lines.add(row)
    return sorted(lines)


def closure(meta, package):
    """(package, resolve node) pairs reachable from `package` over normal and
    build edges."""
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    (start,) = [
        i for i in meta["workspace_members"] if packages[i]["name"] == package
    ]
    seen, queue = {start}, [start]
    while queue:
        for dep in nodes[queue.pop()]["deps"]:
            if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]) and dep["pkg"] not in seen:
                seen.add(dep["pkg"])
                queue.append(dep["pkg"])
    return [(packages[i], nodes[i]) for i in sorted(seen)]


def test_only(path, sources):
    """Whether a `*_tests.rs` file is only declared under #[cfg(test)].

    `sources` maps each .rs path of the package to its text. A file whose
    declaration cannot be found counts as compiled (it stays an input)."""
    name, stem = path.name, path.stem
    declaration = re.compile(
        rf'#\[path\s*=\s*"{re.escape(name)}"\]|^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+{re.escape(stem)}\s*;'
    )
    found = False
    for text in sources.values():
        lines = text.splitlines()
        for index, line in enumerate(lines):
            if not declaration.search(line):
                continue
            found = True
            # The attribute lines directly above the declaration (a #[path]
            # attribute is itself one of them).
            back = index - 1
            attributes = [line.strip()] if line.lstrip().startswith("#[") else []
            while back >= 0 and lines[back].lstrip().startswith("#["):
                attributes.append(lines[back].strip())
                back -= 1
            if "#[cfg(test)]" not in attributes:
                return False
    return found


def local_files(package_dir, blobs, read):
    """The inputs of one local package: {path: blob}, included files added."""
    prefix = package_dir.as_posix() + "/"
    kept = {}
    for path, blob in blobs.items():
        if not path.startswith(prefix):
            continue
        path = pathlib.PurePosixPath(path)
        inner = path.relative_to(package_dir)
        if inner.parts[0] in LEFT_OUT_DIRECTORIES or path.suffix == ".md":
            continue
        kept[path] = blob
    sources = {p: read(p) for p in kept if p.suffix == ".rs"}
    for path in [p for p in kept if p.name.endswith("_tests.rs")]:
        if test_only(path, sources):
            del kept[path]
            del sources[path]
    for path, text in sources.items():
        # Comment lines (doc examples among them) include nothing.
        code = "\n".join(
            "" if line.lstrip().startswith("//") else line for line in text.splitlines()
        )
        for match in INCLUDE.finditer(code):
            literal = match.group(1)
            base = package_dir if "CARGO_MANIFEST_DIR" in match.group(0) else path.parent
            joined = (ROOT / base / literal.lstrip("/")).resolve()
            target = pathlib.PurePosixPath(joined.relative_to(ROOT.resolve()).as_posix())
            if target in kept:
                continue
            if target.as_posix() not in blobs:
                raise SystemExit(f"{path} includes {literal}, which git does not track")
            kept[target] = blobs[target.as_posix()]
    return kept


def root_manifest(text):
    """The root Cargo.toml as a release build reads it: everything but the
    profiles other than [profile.release] (dev, test and bench builds) and
    the member list (a new crate reaches a binary only through its tree).
    [workspace.package], [workspace.lints], [workspace.dependencies],
    [patch] and the rest all count."""
    manifest = tomllib.loads(text)
    profiles = manifest.pop("profile", {})
    if "release" in profiles:
        manifest["profile"] = {"release": profiles["release"]}
    workspace = manifest.get("workspace", {})
    for key in ("members", "exclude", "default-members"):
        workspace.pop(key, None)
    return manifest


def lines_for(component, meta, deps, blobs, read, toolchain):
    """The body of a fingerprint. `deps` are dependency_lines, `read(path)`
    answers a tracked file's text."""
    spec = COMPONENTS[component]
    root = pathlib.Path(meta["workspace_root"]).resolve()
    files, local = {}, set()
    for name in packages(spec):
        for package, _ in closure(meta, name):
            if package["source"] is None:
                directory = pathlib.PurePosixPath(
                    pathlib.Path(package["manifest_path"]).parent.resolve().relative_to(root).as_posix()
                )
                local.add(f"local {package['name']} {directory}")
                files.update(local_files(directory, blobs, read))
    out = [
        f"component {component}",
        *[f"package {name}" for name in packages(spec)],
        f"target {spec['target']}",
        f"toolchain {toolchain}",
        "manifest " + json.dumps(
            root_manifest(read(pathlib.PurePosixPath("Cargo.toml"))),
            sort_keys=True, separators=(",", ":"),
        ),
    ]
    out += [f"recipe {path} {blobs.get(path, 'missing')}" for path in spec["recipe"]]
    out += sorted(local)
    out += [f"dep {line}" for line in deps]
    out += [f"file {path.as_posix()} {blob}" for path, blob in sorted(files.items())]
    return out


def render(lines, commit=None):
    digest = hashlib.sha256("\n".join(lines).encode()).hexdigest()
    head = [FORMAT, f"digest {digest}"] + ([f"commit {commit}"] if commit else [])
    return "\n".join(head + lines) + "\n"


def parse(text):
    """(digest, commit, body lines) of a fingerprint file, None if it is not one."""
    rows = text.splitlines()
    if not rows or rows[0] != FORMAT:
        return None
    digest = commit = None
    body = []
    for row in rows[1:]:
        key, _, value = row.partition(" ")
        if not body and key == "digest" and digest is None:
            digest = value
        elif not body and key == "commit" and commit is None:
            commit = value
        else:
            body.append(row)
    return digest, commit, body


def compute(component, toolchain, commit=None, cwd=ROOT):
    blobs = tracked_blobs(cwd)
    spec = COMPONENTS[component]
    meta = metadata(spec["target"], cwd)
    deps = component_tree(spec, cwd)

    def read(path):
        return (pathlib.Path(cwd) / path).read_text(encoding="utf-8", errors="replace")

    return render(lines_for(component, meta, deps, blobs, read, toolchain), commit)


def input_paths(body):
    return {
        row.split(" ")[1] for row in body if row.split(" ")[0] in ("file", "recipe")
    }


def latest_release(component, releases):
    """The newest published release of a component, or None."""
    candidates = [
        release
        for release in releases
        if not release.get("draft")
        and not release.get("prerelease")
        and TAGS[component].match(release.get("tag_name", ""))
    ]
    return max(
        candidates,
        key=lambda release: release.get("published_at") or release.get("created_at") or "",
        default=None,
    )


def decision(old, new, head_is_older, force):
    """(release?, reason) from the previous and new parsed fingerprints."""
    if force:
        return True, "forced"
    if old is None:
        return True, "no fingerprint on the last release"
    if head_is_older:
        return False, f"skipped: this commit is older than the last release's ({old[1][:7]})"
    if old[0] == new[0]:
        return False, "skipped: inputs unchanged"
    return True, "inputs changed"


def notes(base, old_body, new_text, repo):
    """Markdown listing the first-parent commits (merged pull requests) from
    `base` (the last release's commit, or None) that touched this
    component's inputs, old or new."""
    _, head, new_body = parse(new_text)
    if not base:
        return "First release of this component.\n"
    paths = input_paths(old_body) | input_paths(new_body)
    deps_changed = [r for r in old_body if r.startswith("dep ")] != [
        r for r in new_body if r.startswith("dep ")
    ]
    items = []
    log = git("log", "--first-parent", "--format=%H%x00%s%x00%b%x01", f"{base}..{head}")
    for entry in log.split("\x01"):
        entry = entry.strip()
        if not entry:
            continue
        sha, subject, body = (entry.split("\x00") + ["", ""])[:3]
        changed = set(git("diff", "--name-only", f"{sha}^1", sha).split())
        relevant = changed & paths or (
            deps_changed and any(p == "Cargo.lock" or p.endswith("Cargo.toml") for p in changed)
        )
        if not relevant:
            continue
        merged = re.match(r"Merge pull request #(\d+)", subject)
        squashed = re.search(r"\(#(\d+)\)$", subject)
        if merged:
            number = merged.group(1)
            title = body.strip().splitlines()[0] if body.strip() else subject
            items.append(f"- [#{number}](https://github.com/{repo}/pull/{number}) {title}")
        elif squashed:
            number = squashed.group(1)
            items.append(f"- [#{number}](https://github.com/{repo}/pull/{number}) {subject}")
        else:
            items.append(f"- [{sha[:7]}](https://github.com/{repo}/commit/{sha}) {subject}")
    since = f"[{base[:7]}](https://github.com/{repo}/commit/{base})"
    if not items:
        return f"No merged change since {since} touched this component's sources; its release recipe, dependencies or toolchain changed.\n"
    return f"Changes since {since} that touched this component:\n\n" + "\n".join(reversed(items)) + "\n"


def gh(*args):
    return subprocess.run(
        ["gh", *args], check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def release_lines(text):
    """Releases from `gh api --paginate ... --jq '.[]'`: one JSON object per
    line, every page."""
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def all_releases(repo):
    """Every release of the repository, all pages."""
    return release_lines(
        gh("api", "--paginate", f"repos/{repo}/releases?per_page=100", "--jq", ".[]")
    )


def component_tags(component):
    """Tags on the remote that carry this component's prefix."""
    prefix = f"refs/tags/{component}-"
    return sorted(
        {
            ref.removesuffix("^{}")[len("refs/tags/"):]
            for ref in git("ls-remote", "--tags", "origin").split()
            if ref.startswith(prefix)
        }
    )


def baseline_problem(component, tags, last, old):
    """Why the last release cannot serve as the baseline, or None.

    With no `{component}-*` tag yet, there is nothing to compare with (a
    first release, or only the hand-made vX.Y.Z releases from before): that
    is no problem. Once such tags exist, the newest release must be found
    and carry a readable fingerprint, or every run would publish again."""
    if not tags:
        return None
    if last is None:
        return f"tags {tags[-1]} and others exist but no published {component} release was found"
    if old is None:
        return f"the last {component} release {last['tag_name']} has no readable fingerprint.txt"
    return None


def is_strict_ancestor(older, newer):
    if older == newer:
        return False
    return subprocess.run(
        ["git", "merge-base", "--is-ancestor", older, newer], cwd=ROOT
    ).returncode == 0


def write_outputs(**values):
    import os

    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.writelines(f"{key}={value}\n" for key, value in values.items())


def decide(component, toolchain, repo, out, force, existing=None):
    import datetime
    import tempfile

    out.mkdir(parents=True, exist_ok=True)
    head = git("rev-parse", "HEAD").strip()
    new_text = compute(component, toolchain, head)
    (out / "fingerprint.txt").write_text(new_text, encoding="utf-8")
    if existing:
        # A release published by hand: build and attach to it, whatever the
        # fingerprint says. Its fingerprint.txt makes it the baseline.
        print(f"{component}: attaching to the hand-made release {existing}")
        write_outputs(release="true", tag=existing, sha=head, existing="true", reason="published by hand")
        return
    new = parse(new_text)
    last = latest_release(component, all_releases(repo))
    old = old_body = base = None
    if last:
        print(f"last {component} release: {last['tag_name']}")
        with tempfile.TemporaryDirectory() as work:
            listed = {asset["name"] for asset in last.get("assets", [])}
            if "fingerprint.txt" in listed:
                gh("release", "download", last["tag_name"], "--repo", repo,
                   "--pattern", "fingerprint.txt", "--dir", work)
                old = parse((pathlib.Path(work) / "fingerprint.txt").read_text(encoding="utf-8"))
        if old:
            old_body, base = old[2], old[1]
        else:
            # A release from before fingerprints: its tag's commit.
            subprocess.run(["git", "fetch", "-q", "origin", "tag", last["tag_name"]], cwd=ROOT)
            base = git("rev-list", "-n", "1", last["tag_name"]).strip()
    problem = baseline_problem(component, component_tags(component), last, old)
    if problem:
        if not force:
            raise SystemExit(f"::error::{component}: {problem}; nothing published (run with force to publish anyway)")
        print(f"::warning::{component}: {problem}; publishing because force is set")
    older = bool(old and old[1]) and is_strict_ancestor(head, old[1])
    release, reason = decision(old, new, older, force)
    print(f"{component}: {reason} ({new[0]})")
    tag = ""
    if release:
        day = datetime.datetime.now(datetime.timezone.utc).strftime("%Y.%m.%d")
        tag = f"{component}-{day}-{head[:7]}"
        taken = set(git("ls-remote", "--tags", "origin").split())
        suffix = 1
        while f"refs/tags/{tag}" in taken:
            suffix += 1
            tag = f"{component}-{day}-{head[:7]}.{suffix}"
        text = notes(base, old_body or [], new_text, repo)
        if last:
            text += f"\nPrevious {component} release: [{last['tag_name']}]({last['html_url']}).\n"
        text += (
            f"\nBuilt from {head} with Rust {toolchain}. "
            f"Fingerprint `{new[0]}` (the fingerprint.txt asset lists the inputs).\n"
        )
        (out / "notes.md").write_text(text, encoding="utf-8")
    write_outputs(release=str(release).lower(), tag=tag, sha=head, existing="false", reason=reason)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = parser.add_subparsers(dest="command", required=True)
    c = sub.add_parser("compute")
    c.add_argument("component", choices=COMPONENTS)
    c.add_argument("--toolchain", required=True)
    c.add_argument("--commit")
    d = sub.add_parser("decide")
    d.add_argument("component", choices=COMPONENTS)
    d.add_argument("--toolchain", required=True)
    d.add_argument("--repo", required=True)
    d.add_argument("--out", type=pathlib.Path, required=True)
    d.add_argument("--force", action="store_true")
    d.add_argument("--existing", metavar="TAG", help="attach to this hand-made release")
    t = sub.add_parser("latest-tag", help="print the tag of a component's newest release")
    t.add_argument("component", choices=COMPONENTS)
    t.add_argument("--repo", required=True)
    args = parser.parse_args()
    if args.command == "compute":
        sys.stdout.write(compute(args.component, args.toolchain, args.commit))
    elif args.command == "latest-tag":
        last = latest_release(args.component, all_releases(args.repo))
        print(last["tag_name"] if last else "")
    else:
        decide(args.component, args.toolchain, args.repo, args.out, args.force, args.existing)


if __name__ == "__main__":
    main()
