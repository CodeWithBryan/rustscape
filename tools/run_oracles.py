"""Run the oracle checks listed in oracle/ci.toml, several at a time.

An entry may start once every earlier entry that touches one of the same
runs/ folders has finished, so the outcome is the one of running them in
manifest order. The folders an entry touches are read from its generator:
the runs/ folders it and the modules beside it name, and those of the
generators it imports (an
imported generator usually re-runs its compile into its own folder). An
entry whose folders cannot be worked out (a command implemented in Rust
alone, a generator naming runs/ itself) waits for everything before it, and
everything after waits for it. The pinned Kotlin compiler folder is shared
read-only after the exclusive entry that downloads it.

Every selected entry runs; failures are listed at the end and make the exit
status 1.

    cargo xtask oracles --check [--jobs N] [--plan] [--manifest FILE]
                                [--subset all|portable|windows] [--shard I/N]
    python tools/run_oracles.py [same options]

--plan prints each entry's folders and the entries it waits for, then exits.

An entry marked `windows = true` records the original running on Windows (or
needs a Windows-only harness) and fails elsewhere. `--subset portable` runs
every other entry and `--subset windows` only those; CI runs the two subsets
on Linux and Windows for a pull request, so together they are every entry.
The default, `all`, runs every entry (on Windows).

`--shard I/N` runs part I of N of the selected entries, for N separate
checkouts (CI runners): entries that share a runs/ folder stay together and
the barrier entries go to part 1, so every part keeps the ordering above and
the N parts together run every selected entry once.

Skipping unchanged checks (`--markers DIR`)
-------------------------------------------
Every entry declares either `inputs`, the files its result depends on, or
`always`, why it must always run (it runs our Rust code: interop and checks
whose xtask command calls the workspace crates). A pure check compares the
original's JVM output with a committed fixture; its result is fixed by its
inputs. Its hash covers its manifest table, the files its `inputs` globs
match, its xtask driver (all of xtask/src/main.rs, its module,
login_oracle.rs), the GLOBAL files below (the
manifest, this runner, the workflow, the pinned reference, the shared
compiler harness) and the environment (OS, Python, both JDKs, rustfmt).

With `--markers DIR` a passing pure entry leaves DIR/<hash>, and a later run
skips a group of entries (those sharing runs/ folders, as for --shard) when
every member is pure and has its marker; `--no-skip` runs everything and
still records. The log lists every entry as run, skipped or always.
Whenever a pure entry does run, the Python it starts is traced
(tools/oracle_trace, with an empty bytecode cache so every imported module
is read from source) and a read of a tracked file its inputs do not cover
fails it, so a missing input shows up on the next full run, not as a wrong
skip. `--check-inputs` checks the declarations without running anything:
each entry has `inputs` or `always`, each glob matches a tracked file, and
each pure entry's generator directory and tools are covered.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
SHARED = {"kotlin-1.8.20"}
GROUPS = os.environ.get("GITHUB_ACTIONS") == "true"
TRACE = ROOT / "tools/oracle_trace"
# In every pure entry's hash: a change to any of these runs every check.
GLOBAL = [
    "oracle/ci.toml",
    "tools/run_oracles.py",
    "tools/oracle_trace/**",
    ".github/workflows/compatibility.yml",
    "upstream.lock.json",
    "oracle/login/**",
    "oracle/auth/json.lock.json",
]


def tracked_files():
    out = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, stdout=subprocess.PIPE, check=True).stdout
    return sorted(p for p in out.decode("utf-8").split("\0") if p)


def glob_regex(pattern):
    """`**` matches across directories, `*` within one."""
    out, i = [], 0
    while i < len(pattern):
        if pattern.startswith("**", i):
            out.append(".*")
            i += 2
        elif pattern[i] == "*":
            out.append("[^/]*")
            i += 1
        elif pattern[i] == "?":
            out.append("[^/]")
            i += 1
        else:
            out.append(re.escape(pattern[i]))
            i += 1
    return re.compile("".join(out) + r"\Z")


def matches(pattern, tracked):
    rx = glob_regex(pattern)
    return {p for p in tracked if rx.match(p)}


def driver(entry, main_rs):
    """The xtask code an entry's command runs: (files, text, generators), the
    generators being the oracle/<kind>/generate.py scripts it starts."""
    command = re.escape(entry["xtask"][0])
    arm = re.search(r'Some\("' + command + r'"\)\s*=>\s*\{?\s*([a-z_]+)(::[a-z_]+)?\(([^)]*)\)', main_rs)
    run = re.search(r"\n(?:pub(?:\(crate\))? )?fn run\(.*?\n}\n", main_rs, re.S)
    # All of main.rs: its argument handling and helpers run before the arm.
    # A change there reruns every check, as a new oracle command's manifest
    # entry does anyway.
    files, generators = {"xtask/src/main.rs", "xtask/src/login_oracle.rs"}, set()
    if arm and arm.group(2):
        module = f"xtask/src/{arm.group(1)}.rs"
        files.add(module)
        if arm.group(1) == "profile_oracle":
            generators.update(f"oracle/{k}/generate.py" for k in re.findall(r'"([a-z0-9-]+)"', arm.group(3)))
        elif (ROOT / module).is_file():
            text = (ROOT / module).read_text(encoding="utf-8")
            generators.update(f"oracle/{k}/generate.py" for k in re.findall(r"oracle/([a-z0-9-]+)/generate\.py", text))
    return files, (arm.group(0) if arm else "") + (run.group(0) if run else ""), generators


def environment():
    parts = [platform.system(), platform.machine(), sys.version]
    homes = [os.environ.get("JAVA_HOME"), os.environ.get("RS09_ORACLE_JAVA_HOME")]
    for home in homes:
        java = str(pathlib.Path(home) / "bin" / "java") if home else "java"
        try:
            parts.append(subprocess.run([java, "-version"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode(errors="replace"))
        except OSError as error:
            parts.append(f"{java}: {error}")
    try:
        parts.append(subprocess.run(["rustfmt", "--version"], stdout=subprocess.PIPE).stdout.decode(errors="replace"))
    except OSError as error:
        parts.append(f"rustfmt: {error}")
    return "\n".join(parts)


def file_digest(path, cache={}):
    if path not in cache:
        cache[path] = hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
    return cache[path]


def entry_hash(entry, covered, driver_text, env):
    h = hashlib.sha256()
    table = {k: v for k, v in entry.items() if k in ("name", "xtask", "tools", "inputs", "windows", "exclusive")}
    h.update(json.dumps(table, sort_keys=True).encode())
    h.update(driver_text.encode())
    h.update(env.encode())
    for path in sorted(covered):
        h.update(f"\n{path}\0{file_digest(path)}".encode())
    return h.hexdigest()


def check_inputs(entries, tracked, main_rs):
    """Problems with the entries' input declarations."""
    problems = []
    for entry in entries:
        name = entry["xtask"][0]
        has, why = "inputs" in entry, entry.get("always")
        if has == bool(why):
            problems.append(f"{name}: declare exactly one of `inputs` or `always = \"reason\"`")
            continue
        if why:
            continue
        covered = set()
        for pattern in entry["inputs"]:
            if pattern.startswith(("runs/", "reference/", "target/")):
                problems.append(f"{name}: input {pattern} is not tracked (reference/ is upstream.lock.json)")
            found = matches(pattern, tracked)
            if not found:
                problems.append(f"{name}: input {pattern} matches no tracked file")
            covered |= found
        _, _, generators = driver(entry, main_rs)
        if not generators:
            problems.append(f"{name}: no oracle/<kind>/generate.py found for this command; declare `always`")
        needed = list(entry.get("tools", [])) + sorted(generators)
        for tool in entry.get("tools", []):
            needed += re.findall(r"crates/[A-Za-z0-9_./-]+\.rs", (ROOT / tool).read_text(encoding="utf-8"))
        for path in needed:
            if path not in tracked:
                problems.append(f"{name}: {path} is not a tracked file")
            elif path not in covered:
                problems.append(f"{name}: inputs do not cover {path}")
    return problems


def generator_folders(folder, seen):
    """runs/ folders oracle/<folder>/generate.py touches, or None if unknown."""
    if folder in seen:
        return set()
    seen.add(folder)
    path = ROOT / "oracle" / folder / "generate.py"
    if not path.is_file():
        return None
    # The generator and the helper modules beside it (oracle/sql/database.py).
    text = "\n".join(p.read_text(encoding="utf-8") for p in sorted(path.parent.glob("*.py")))
    named = set(re.findall(r"runs/([A-Za-z0-9_.-]+)", text))
    if "." in named:
        return None
    folders = named - SHARED
    for other in set(re.findall(r"oracle/([a-z0-9-]+)/generate\.py", text)) - {"login", folder}:
        sub = generator_folders(other, seen)
        if sub is None:
            return None
        folders |= sub
    return folders


def fallback_topic(command):
    """The topic of xtask's fallback arm: `<topic>-oracle` runs oracle/<topic>/generate.py
    (content ports laid out by tools/content_scaffold.py), or None."""
    topic = command[: -len("-oracle")] if command.endswith("-oracle") else None
    return topic if topic and (ROOT / "oracle" / topic / "generate.py").is_file() else None


def command_folders(command, main_rs):
    """Folders an xtask command touches, or None if unknown."""
    arm = re.search(
        r'Some\("' + re.escape(command) + r'"\)\s*=>\s*\{?\s*([a-z_]+)::[a-z_]+\(([^)]*)\)',
        main_rs,
    )
    if not arm:
        topic = fallback_topic(command)
        return generator_folders(topic, set()) if topic else None
    module, args = arm.groups()
    if module == "profile_oracle":
        folder = re.search(r'"([a-z0-9-]+)"', args)
        return generator_folders(folder.group(1), set()) if folder else None
    source = ROOT / "xtask/src" / f"{module}.rs"
    if not source.is_file():
        return None
    wrapped = set(re.findall(r"oracle/([a-z0-9-]+)/generate\.py", source.read_text(encoding="utf-8")))
    return generator_folders(wrapped.pop(), set()) if len(wrapped) == 1 else None


def groups(entries):
    """Entry indices grouped by shared runs/ folders (directly or through a
    chain), keyed by a representative; barriers under the key "barrier"."""
    parent = list(range(len(entries)))

    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    owner = {}
    for i, entry in enumerate(entries):
        for folder in entry["folders"] or ():
            if folder in owner:
                parent[find(i)] = find(owner[folder])
            else:
                owner[folder] = i
    components = {}
    for i, entry in enumerate(entries):
        key = "barrier" if entry["folders"] is None else find(i)
        components.setdefault(key, []).append(i)
    return components


def shard(entries, index, count):
    """The entries of shard `index` (0-based) of `count`, each shard meant for
    its own checkout.

    Entries that share a runs/ folder (directly or through a chain) stay in
    one shard, in manifest order, so every ordering the runner keeps still
    holds; barriers (folders unknown) all go to shard 0, except entries marked
    `exclusive`, which prepare something later entries use (login-oracle
    downloads the Kotlin compiler) and so run first in every shard. Shards
    never share a folder because they run on separate machines. Components
    are dealt out largest first to the shard with the fewest entries."""
    components = groups(entries)
    sizes = [0] * count
    chosen = set()
    barriers = components.pop("barrier", [])
    chosen.update(i for i in barriers if entries[i].get("exclusive"))
    sizes[0] += len(barriers)
    if index == 0:
        chosen.update(barriers)
    for members in sorted(components.values(), key=lambda m: (-len(m), m[0])):
        target = sizes.index(min(sizes))
        sizes[target] += len(members)
        if target == index:
            chosen.update(members)
    return [entry for i, entry in enumerate(entries) if i in chosen]


# The keys a [[check]] table may have (the manifest's header documents them).
KEYS = {"name", "xtask", "tools", "inputs", "windows", "exclusive", "always"}
# A content port's fragment: its one check, `<topic>-oracle --check`.
FRAGMENT_KEYS = {"name", "xtask", "inputs", "always"}


def read_checks(path):
    """The [[check]] tables of one manifest file, each a dict with its source file under "file"; a malformed file
    or table names the file."""
    try:
        document = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise SystemExit(f"{path}: {error}")
    checks = document.get("check")
    if not isinstance(checks, list) or not checks:
        raise SystemExit(f"{path}: no [[check]] table")
    for index, entry in enumerate(checks, 1):
        where = f"{path}: [[check]] {index}"
        for key in ("name", "xtask"):
            if key not in entry:
                raise SystemExit(f"{where}: missing `{key}`")
        if not isinstance(entry["xtask"], list) or not entry["xtask"] or not all(isinstance(a, str) for a in entry["xtask"]):
            raise SystemExit(f"{where}: `xtask` must be a non-empty list of strings")
        unknown = set(entry) - KEYS
        if unknown:
            raise SystemExit(f"{where}: unknown key(s) {', '.join(sorted(unknown))}")
        entry["file"] = path
    return checks


def fragment_problems(path, checks):
    """What is wrong with a content port's fragment `oracle/ci.d/<topic>.toml`: one check, the fragment's keys only,
    `xtask = ["<topic>-oracle", "--check"]` and an existing fixtures/<topic> folder."""
    topic = path.stem
    problems = []
    if len(checks) != 1:
        problems.append(f"{path}: a fragment holds one [[check]], not {len(checks)}")
    for entry in checks:
        unknown = set(entry) - FRAGMENT_KEYS - {"file"}
        if unknown:
            problems.append(f"{path}: key(s) a content fragment does not take: {', '.join(sorted(unknown))}")
        if entry["xtask"] != [f"{topic}-oracle", "--check"]:
            problems.append(f'{path}: xtask must be ["{topic}-oracle", "--check"], not {entry["xtask"]}')
    if not (ROOT / "fixtures" / topic).is_dir():
        problems.append(f"{path}: fixtures/{topic} does not exist")
    if not (ROOT / "oracle" / topic / "generate.py").is_file():
        problems.append(f"{path}: oracle/{topic}/generate.py does not exist")
    return problems


def manifest_entries(manifest, problems=None):
    """The manifest's [[check]] tables, then those of every fragment in the
    `ci.d` folder beside it (one file per content port: `oracle/ci.d/<topic>.toml`,
    so parallel ports never edit the same manifest), in file name order. A
    fragment holds one [[check]] table like the manifest's. A duplicate name or
    command across all of them is refused; `problems` (a list) also receives
    what is wrong with each fragment's shape (`--check-inputs`)."""
    entries = read_checks(manifest)
    for fragment in sorted((manifest.parent / "ci.d").glob("*.toml")):
        checks = read_checks(fragment)
        if problems is not None:
            problems.extend(fragment_problems(fragment, checks))
        entries.extend(checks)
    seen = {}
    for entry in entries:
        for key in ("name", repr(entry["xtask"])):
            label = entry["name"] if key == "name" else "xtask " + " ".join(entry["xtask"])
            if label in seen:
                raise SystemExit(f"{entry['file']}: {label!r} is also in {seen[label]}")
            seen[label] = entry["file"]
    return entries


def load(manifest, subset="all", part=(0, 1), problems=None):
    entries = manifest_entries(manifest, problems)
    if subset != "all":
        entries = [entry for entry in entries if entry.get("windows", False) == (subset == "windows")]
    main_rs = (ROOT / "xtask/src/main.rs").read_text(encoding="utf-8")
    for entry in entries:
        for tool in entry.get("tools", []):
            if not (ROOT / tool).is_file():
                raise SystemExit(f"{manifest}: {entry['name']}: missing tool {tool}")
        if f'Some("{entry["xtask"][0]}")' not in main_rs and not fallback_topic(entry["xtask"][0]):
            raise SystemExit(f"{manifest}: {entry['name']}: unknown xtask command {entry['xtask'][0]}")
        entry["folders"] = None if entry.get("exclusive") else command_folders(entry["xtask"][0], main_rs)
    if part[1] > 1:
        entries = shard(entries, *part)
    for i, entry in enumerate(entries):
        entry["waits"] = [
            j
            for j in range(i)
            if entry["folders"] is None
            or entries[j]["folders"] is None
            or entry["folders"] & entries[j]["folders"]
        ]
    return entries


def build_xtask():
    """Build xtask once and return its executable (not `cargo run` per entry)."""
    result = subprocess.run(
        ["cargo", "build", "--locked", "-p", "xtask", "--message-format=json-render-diagnostics"],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        check=True,
    )
    for line in result.stdout.decode().splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message["target"]["name"] == "xtask" and message.get("executable"):
            return message["executable"]
    raise SystemExit("cargo did not report the xtask executable")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="accepted for symmetry: every entry already checks")
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--manifest", type=pathlib.Path, default=ROOT / "oracle/ci.toml")
    parser.add_argument("--subset", choices=["all", "portable", "windows"], default="all")
    parser.add_argument("--shard", default="1/1", help="run part I of N (1-based), e.g. 2/2")
    parser.add_argument("--markers", type=pathlib.Path, help="record passing pure checks here and skip unchanged ones")
    parser.add_argument("--no-skip", action="store_true", help="with --markers: run everything, still record")
    parser.add_argument("--check-inputs", action="store_true", help="check every entry's input declaration, run nothing")
    options = parser.parse_args()
    index, count = (int(x) for x in options.shard.split("/"))
    if not 1 <= index <= count:
        raise SystemExit(f"--shard {options.shard}: need 1 <= I <= N")
    tracked = tracked_files()
    main_rs = (ROOT / "xtask/src/main.rs").read_text(encoding="utf-8")
    if options.check_inputs:
        problems = []
        everything = load(options.manifest, problems=problems)
        problems += check_inputs(everything, set(tracked), main_rs)
        for problem in problems:
            print(f"oracle/ci.toml: {problem}")
        pure = sum("inputs" in e for e in everything)
        print(f"{len(everything)} entries: {pure} with inputs, {len(everything) - pure} always run; "
              f"{len(problems)} problem(s)")
        return 1 if problems else 0
    entries = load(options.manifest, options.subset, (index - 1, count))

    if options.plan:
        for i, entry in enumerate(entries):
            folders = "everything (barrier)" if entry["folders"] is None else ", ".join(sorted(entry["folders"])) or "-"
            waits = [entries[j]["xtask"][0] for j in entry["waits"]]
            print(f"{i + 1:3} {entry['xtask'][0]}\n      folders: {folders}\n      waits for: {', '.join(waits) or '-'}")
        return 0

    problems = check_inputs(entries, set(tracked), main_rs)
    if problems:
        for problem in problems:
            print(f"oracle/ci.toml: {problem}")
        raise SystemExit("fix the input declarations first (--check-inputs)")

    # What each pure entry depends on, and its hash.
    env = environment()
    global_files = set().union(*(matches(p, tracked) for p in GLOBAL))
    for entry in entries:
        entry["covered"] = entry["hash"] = None
        if "inputs" in entry:
            files, text, _ = driver(entry, main_rs)
            covered = global_files | files | set().union(*(matches(p, tracked) for p in entry["inputs"]))
            entry["covered"] = covered
            entry["hash"] = entry_hash(entry, covered, text, env)

    # Skip a whole folder group only when every member is pure and has passed
    # with these exact inputs before.
    skip = set()
    marked = lambda e: options.markers and e["hash"] and (options.markers / e["hash"]).is_file()
    if options.markers and not options.no_skip:
        for key, members in groups(entries).items():
            if key != "barrier" and all(marked(entries[i]) for i in members):
                skip.update(members)
    if options.markers:
        options.markers.mkdir(parents=True, exist_ok=True)

    by_case = {os.path.normcase(str(ROOT / p)): p for p in tracked}

    def undeclared(entry, log):
        if not log.is_file():
            return []
        seen = set()
        for line in log.read_text(encoding="utf-8", errors="surrogateescape").splitlines():
            kind, _, path = line.partition("\t")
            if kind == "exec" and pathlib.Path(path).stem.lower() in ("cargo", "rustc"):
                # Building or running our Rust makes the result depend on it.
                seen.add(f"(started {pathlib.Path(path).name}: declare `always` instead of `inputs`)")
                continue
            rel = by_case.get(os.path.normcase(os.path.abspath(path)))
            if rel and rel not in entry["covered"]:
                seen.add(rel)
        return sorted(seen)

    xtask = build_xtask()
    done = [threading.Event() for _ in entries]
    results = [None] * len(entries)
    lock = threading.Lock()

    def run(i):
        # Always record a result and release the entries waiting on this one, even if starting a command
        # raises (a missing executable, a decode error): otherwise they would wait forever.
        try:
            execute(i)
        except BaseException as error:
            results[i] = (False, 0.0)
            with lock:
                print(f"FAIL    0.0s {entries[i]['name']}: {error!r}")
                sys.stdout.flush()
        finally:
            if results[i] is None:
                results[i] = (False, 0.0)
            done[i].set()

    def execute(i):
        entry = entries[i]
        for j in entry["waits"]:
            done[j].wait()
        if i in skip:
            results[i] = ("skip", 0.0)
            done[i].set()
            return
        start = time.perf_counter()
        commands = [[xtask, *entry["xtask"]]] + [[sys.executable, tool, "--check"] for tool in entry.get("tools", [])]
        output, ok = [], True
        trace = None
        environ = dict(os.environ)
        # Every check gets tools/oracle_trace/sitecustomize.py: it traces when
        # RS09_ORACLE_TRACE is set (below) and serves pinned downloads from
        # the shared store when RS09_ARTIFACT_CACHE is (locked_downloads.py).
        environ["PYTHONPATH"] = os.pathsep.join(filter(None, [str(TRACE), environ.get("PYTHONPATH")]))
        pycache = None
        if entry["covered"] is not None:
            handle, trace = tempfile.mkstemp(prefix="oracle-trace-", suffix=".log")
            os.close(handle)
            trace = pathlib.Path(trace)
            environ["RS09_ORACLE_TRACE"] = str(trace)
            # A module imported from a valid __pycache__/*.pyc is never opened
            # as source, so the trace would miss it (another entry may have
            # compiled oracle/login/generate.py before). An empty cache prefix
            # makes Python ignore every existing .pyc, and nothing is written.
            pycache = tempfile.mkdtemp(prefix="oracle-pycache-")
            environ["PYTHONPYCACHEPREFIX"] = pycache
            environ["PYTHONDONTWRITEBYTECODE"] = "1"
        for command in commands:
            process = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=environ)
            output.append(f"$ {' '.join(map(str, command[1:] if command[0] == xtask else command))}\n")
            output.append(process.stdout.decode("utf-8", errors="replace"))
            if process.returncode:
                ok = False
                break
        if pycache:
            shutil.rmtree(pycache, ignore_errors=True)
        if trace:
            missing = undeclared(entry, trace)
            trace.unlink(missing_ok=True)
            if missing:
                ok = False
                output.append("\nread tracked files its `inputs` in oracle/ci.toml do not cover:\n")
                output.extend(f"  {path}\n" for path in missing)
        if ok and options.markers and entry["hash"]:
            (options.markers / entry["hash"]).write_text(entry["name"] + "\n", encoding="utf-8")
        seconds = time.perf_counter() - start
        results[i] = (ok, seconds)
        with lock:
            status = "ok  " if ok else "FAIL"
            if GROUPS:
                print(f"::group::{status} {seconds:6.1f}s {entry['name']}")
                print("".join(output).rstrip())
                print("::endgroup::")
                if not ok:
                    print(f"::error title=Oracle check failed::{entry['name']}")
            else:
                print(f"{status} {seconds:6.1f}s {entry['name']}")
                if not ok:
                    print("".join(output).rstrip())
            sys.stdout.flush()

    start = time.perf_counter()
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, options.jobs)) as pool:
        list(pool.map(run, range(len(entries))))
    wall = time.perf_counter() - start

    # Every entry, run or skipped, so a skip is never silent.
    print("\nentry                               result  why")
    for i, entry in enumerate(entries):
        ok, seconds = results[i]
        if ok == "skip":
            result, why = "skip", f"passed before with inputs {entry['hash'][:12]}"
        else:
            result = f"{'ok' if ok else 'FAIL'} {seconds:5.1f}s"
            if entry["hash"] is None:
                why = f"always: {entry['always']}"
            elif options.markers and options.no_skip:
                why = f"ran: --no-skip (inputs {entry['hash'][:12]})"
            elif options.markers:
                why = f"ran: inputs {entry['hash'][:12]} new to this group"
            else:
                why = "ran: no --markers"
        print(f"{entry['xtask'][0]:35} {result:10} {why}")

    ran = [i for i in range(len(entries)) if results[i][0] != "skip"]
    failed = [entries[i]["name"] for i in ran if not results[i][0]]
    total = sum(results[i][1] for i in ran)
    print(f"\n{len(ran) - len(failed)} of {len(ran)} oracle checks run passed, {len(skip)} skipped as unchanged, "
          f"in {wall:.0f}s ({total:.0f}s of work, {options.jobs} at a time). Slowest:")
    for i in sorted(ran, key=lambda i: -results[i][1])[:5]:
        print(f"  {results[i][1]:6.1f}s {entries[i]['name']}")
    for name in failed:
        print(f"FAILED: {name}")
    if options.markers:
        # Keep the markers of this run's entries only, so the cache stays small.
        keep = {entries[i]["hash"] for i in range(len(entries)) if entries[i]["hash"] and results[i][0]}
        for marker in options.markers.iterdir():
            if marker.name not in keep:
                marker.unlink()
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
