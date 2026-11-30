"""Shared generator for dialogue content oracles (docs/content-porting.md).

A content dialogue (a DialoguePlugin, DialogueLabeller or DialogueBuilderFile subclass) runs on the dialogue core and
DSLs the dialogue-dsl oracle already compiles unchanged over recording stand-ins. This module reuses that build
(oracle/dialogue-dsl/generate.py: its unchanged list, markers, stand-ins, adapters, scripts and harness) and adds:

- the content sources, compiled unchanged;
- the kit's replacement stand-ins (`stand-ins/`), which take the place of a dialogue-dsl stand-in of the same path
  (GameWorld becomes a Kotlin object, so content's `GameWorld.settings?.name` compiles as it does against the
  original);
- harness actions spliced into the dialogue-dsl Oracle.act (`ops/<op>.java`, one file per action): `register`
  (ClassScanner's DIALOGUE branch: the no-argument constructor, then init()), `openId` (DialogueInterpreter.open(id,
  npc), the call NPCTalkListener makes), `openArgs` (DialogueInterpreter.open(id, args...)), `registerOption` and
  `option`; and helpers added to the Oracle class (`helpers/<name>.java`) that the stand-ins and actions call.

A port's provenance hashes only the kit files its corpus depends on (`used_kit`): the actions its cases call, the
stand-ins its JVM run initialised (plus, conservatively, those whose compile-time constants or inline functions a used
class may have copied), the original text inserted into those, and every helper (the Oracle class is loaded in every
run). A change to any other kit
file cannot change the corpus, so it leaves the port's provenance alone; a change that makes the port load or call
something new changes the recomputed provenance, which --check refuses.

A topic's generate.py names its sources and cases module and calls `main`. The dialogue-dsl fixtures are not
touched: this build writes to runs/<topic>-oracle. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
KIT = pathlib.Path(__file__).resolve().parent
SERVER = ROOT / 'reference/server/Server/src/main'


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The dialogue-dsl generator; its module globals are pointed at the topic before the build.
dsl = load('dialogue_dsl_generate', ROOT / 'oracle/dialogue-dsl/generate.py')
c = dsl.c

OPS_MARK = '   default:throw new AssertionError(a);'
HELPERS_MARK = ' static Object comp(Component c)'


def quiet(path):
    """A kit file's text (CR removed) and its hash, not yet recorded in the provenance (`used_kit` records it)."""
    data = path.read_bytes().replace(b'\r', b'')
    return data.decode('utf-8'), hashlib.sha256(data).hexdigest()


def rel(path):
    return path.relative_to(ROOT).as_posix()


ORIGINAL_MARKER = re.compile(r'/\* ORIGINAL_(METHOD|LINE) (\S+) :: (.+?) \*/')
PACKAGE = re.compile(r'^package\s+([\w.]+)\s*;?\s*$', re.M)
# Members another class may copy at compile time. javac inlines a Java constant (a static final primitive or String
# field, in any modifier order, or any interface field) into the classes that name its class; kotlinc copies a const
# val and anything inline (inline fun, inline operator/infix fun, inline properties, inline classes) into callers
# that need not name the file.
JAVA_FIELD = re.compile(r'((?:\b(?:public|protected|private|static|final|transient|volatile)\s+)+)'
                        r'(?:int|long|short|byte|char|boolean|float|double|String|java\.lang\.String)\s+\w+')
KOTLIN_COPIED = re.compile(r'\bconst\b|\binline\b')


def java_constants(text):
    """Whether a Java stand-in declares something javac may inline into another class."""
    return bool(re.search(r'\binterface\b', text)) or any(
        {'static', 'final'} <= set(m.group(1).split()) for m in JAVA_FIELD.finditer(text))


def copied_at_compile_time(name, text):
    return KOTLIN_COPIED.search(text) is not None if name.endswith('.kt') else java_constants(text)


class Kit:
    """The kit's files: stand-ins (with the original text inserted), actions and helpers, read without recording."""

    def __init__(self, overlay=None, unchanged=()):
        """`overlay`: a port's own stand-in folder (laid out as stand-ins/), whose files replace a kit or dialogue-dsl
        stand-in of the same path and are all recorded in that port's provenance. `unchanged`: the port's pinned
        sources, each of which likewise replaces a stand-in of its path (the original compiled in place of the stub)."""
        self.files = {}  # repo path -> hash
        self.stand_ins, self.deps = self.read_stand_ins(KIT / 'stand-ins')  # path (relative to stand-ins/) -> text
        self.overlay, overlay_deps = self.read_stand_ins(overlay) if overlay else ({}, {})
        for name in self.overlay:
            c.SOURCES[rel(overlay / name)] = self.files[rel(overlay / name)]
            c.SOURCES.update(overlay_deps[name])
        # Stems (paths without the extension) a port's own file replaces: the bundles and kit stand-ins of those paths
        # are not compiled.
        self.replaced = {name.rsplit('.', 1)[0] for name in self.overlay} | {name.rsplit('.', 1)[0] for name in unchanged}
        self.ops = {}
        for path in sorted((KIT / 'ops').glob('*.java')):
            text, digest = quiet(path)
            label = f'case"{path.stem}":'
            body = text.strip()
            # One action per file, a block body: spliced as `case"op":if(true){...}throw ...;`, so an action that
            # completes normally fails instead of falling through into the next file's action (which this port's
            # provenance need not list).
            if not body.startswith(label) or len(re.findall(r'\bcase\s*"', text)) != 1 or re.search(r'\bdefault\s*:', text) \
                    or not body[len(label):].lstrip().startswith('{') or not body.endswith('}'):
                raise RuntimeError(f'ops/{path.name} must be the one action `{label}{{...}}` (no other case label, no default)')
            self.files[rel(path)] = digest
            self.ops[path.stem] = (f'   {label}if(true){body[len(label):].strip()}'
                                   f'throw new AssertionError("kit action {path.stem} completed without returning");\n')
        # Helpers are members of the Oracle class every port loads: all of them are in every port's provenance.
        self.helpers = {}
        for path in sorted((KIT / 'helpers').glob('*.java')):
            text, digest = quiet(path)
            self.files[rel(path)] = digest
            self.helpers[path.stem] = text

    def read_stand_ins(self, folder):
        texts, deps = {}, {}
        for path in sorted(pathlib.Path(folder).rglob('*')):
            if not path.is_file():
                continue
            name = path.relative_to(folder).as_posix()
            text, digest = quiet(path)
            package = PACKAGE.search(text)
            if (package.group(1).replace('.', '/') if package else '') != name.rpartition('/')[0]:
                raise RuntimeError(f'stand-in {name}: its package must match its folder (the provenance maps an initialised class to its file by both)')
            self.files[rel(path)] = digest
            deps[name] = {}
            texts[name] = self.insert_original(text, deps[name])
        return texts, deps

    def compiled_stand_ins(self):
        """The kit stand-ins this port compiles: those no file of the port's own replaces."""
        return {name: text for name, text in self.stand_ins.items() if name.rsplit('.', 1)[0] not in self.replaced}

    def insert_original(self, text, deps):
        """Replace each `/* ORIGINAL_METHOD <path> :: <signature> */` with that member of the pinned source (from the
        signature to its closing brace) and each `/* ORIGINAL_LINE <path> :: <prefix> */` with the one line of the
        pinned source that starts with the prefix: original text a kit stand-in needs, read at generation time, not
        retyped. The pinned files read are the stand-in's `deps`."""
        def original(m):
            path = SERVER / m.group(2)
            source, digest = quiet(path)
            deps[rel(path)] = digest
            if m.group(1) == 'METHOD':
                return c.method(source, m.group(3))
            found = [line.strip() for line in source.split('\n') if line.strip().startswith(m.group(3))]
            if len(found) != 1:
                raise RuntimeError(f'expected one line of {m.group(2)} starting with {m.group(3)}: {found}')
            return found[0]
        return ORIGINAL_MARKER.sub(original, text)

    def bundles(self, original_bundles):
        """The dialogue-dsl bundles with the kit's stand-ins and the port's overlay in place of their namesakes (a bundle
        or kit stand-in a pinned source of the port replaces left out) and the kit actions spliced in."""
        own = {**self.compiled_stand_ins(), **self.overlay}
        stems = {name.rsplit('.', 1)[0] for name in self.stand_ins} | self.replaced
        actions = ''.join(self.ops.values())
        helpers = ''.join(self.helpers.values())

        def bundles(inserted):
            out = []
            originals = list(original_bundles(inserted))
            # An overlay file replaces a stand-in; one that replaces nothing is a misplaced path, not a new class.
            known = {name.rsplit('.', 1)[0] for name, _ in originals} | {name.rsplit('.', 1)[0] for name in self.stand_ins}
            for name in self.overlay:
                if name.rsplit('.', 1)[0] not in known:
                    raise RuntimeError(f'overlay {name} replaces no kit or dialogue-dsl stand-in (a new stand-in belongs in the kit)')
            for name, text in originals:
                if name.rsplit('.', 1)[0] in stems:
                    continue
                if name == 'oracle/Oracle.java':
                    if text.count(OPS_MARK) != 1 or text.count(HELPERS_MARK) != 1:
                        raise RuntimeError('the dialogue-dsl harness changed: the kit actions no longer splice in')
                    text = text.replace(OPS_MARK, actions + OPS_MARK).replace(HELPERS_MARK, helpers + HELPERS_MARK)
                out.append((name, text))
            return out + sorted(own.items())
        return bundles


def source_file(data):
    """The SourceFile attribute of a class file (the name of the file it was compiled from), or None."""
    def u2(at):
        return int.from_bytes(data[at:at + 2], 'big')
    count, at, utf8, index = u2(8), 10, {}, 1
    while index < count:
        tag = data[at]
        if tag == 1:
            length = u2(at + 1)
            utf8[index] = data[at + 3:at + 3 + length].decode('utf-8', errors='replace')
            at += 3 + length
        else:
            at += 1 + {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4, 12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}[tag]
        index += 2 if tag in (5, 6) else 1
    at += 6  # access flags, this class, super class
    at += 2 + 2 * u2(at)  # interfaces
    for _ in range(2):  # fields, then methods
        members, at = u2(at), at + 2
        for _ in range(members):
            attributes, at = u2(at + 6), at + 8
            for _ in range(attributes):
                at += 6 + int.from_bytes(data[at + 2:at + 6], 'big')
    attributes, at = u2(at), at + 2
    for _ in range(attributes):
        name, length = utf8.get(u2(at)), int.from_bytes(data[at + 2:at + 6], 'big')
        if name == 'SourceFile':
            return utf8[u2(at + 6)]
        at += 6 + length
    return None


def execute(classpath, cases, log):
    """dsl.execute, with the JVM logging every class it initialises to `log` (JAVA_TOOL_OPTIONS reaches the java
    dsl.execute starts, and only it; the log adds nothing to the corpus).

    Initialisation, not loading: the JVM initialises a class exactly when the program first uses it (an instance, a
    static member, a subclass), so the set follows the corpus and is the same on every platform and JDK build. Loading
    is not: the verifier and the compilers load classes they never run, differently from machine to machine (a
    stand-in loaded on Windows and not on Linux for the same corpus). A class whose code ran was initialised."""
    log.unlink(missing_ok=True)
    # Only this flag: an inherited JAVA_TOOL_OPTIONS could change the run. The log goes to its file, never stdout, so
    # it cannot mix with the rows.
    before = os.environ.get('JAVA_TOOL_OPTIONS')
    os.environ['JAVA_TOOL_OPTIONS'] = f'-Xlog:class+init=info:file={rel(log)}:none:filecount=0'
    try:
        return dsl.execute(classpath, cases)
    finally:
        if before is None:
            del os.environ['JAVA_TOOL_OPTIONS']
        else:
            os.environ['JAVA_TOOL_OPTIONS'] = before


INITIALISING = re.compile(r"\bInitializing '([^']+)'")


def exact_file(root, name):
    """Whether `root/name` is a file with exactly that spelling (Windows matches paths in any case; Linux does not)."""
    folder = pathlib.Path(root)
    for part in name.split('/'):
        if not folder.is_dir() or part not in os.listdir(folder):
            return False
        folder = folder / part
    return folder.is_file()


def loaded_sources(logs):
    """The source files (relative to their source root) of every class of runs/<topic>-oracle/classes the JVM
    initialised, with their text. Each class is matched by its exact binary name and mapped to its file by package and
    SourceFile attribute, in exact case."""
    classes, out = dsl.RUN / 'classes', {}
    for log in logs:
        for line in log.read_text(encoding='utf-8').splitlines():
            found = INITIALISING.search(line)
            if not found or not exact_file(classes, found.group(1) + '.class'):
                continue  # a JDK or library class
            name = found.group(1)
            source = source_file((classes / (name + '.class')).read_bytes())
            if source is None:
                raise RuntimeError(f'{name} has no SourceFile attribute: its source cannot be named')
            package = name.rpartition('/')[0]
            out.setdefault(f'{package}/{source}' if package else source, None)
    for name in out:
        for root in (dsl.RUN / 'adapters', SERVER):
            if exact_file(root, name):
                out[name] = (root / name).read_text(encoding='utf-8')
                break
        else:
            raise RuntimeError(f'an initialised class was compiled from {name}, found in neither the adapters nor the pinned source')
    return out


def used_kit(kit, rows, loaded):
    """Record the kit files the corpus depends on in the provenance (docs/content-porting.md, "Per-port provenance"):
    the actions its cases call; the stand-ins the JVM initialised; the stand-ins a compiler may have copied from without
    loading them (a Java stand-in with compile-time constants whose class name appears in a loaded source or in another
    stand-in so included, followed to a fixed point, and every Kotlin stand-in with a const or anything inline); the
    pinned files inserted into those stand-ins; and every helper (members of the Oracle class, which every run loads)."""
    ops = sorted({action['op'] for row in rows for action in row['actions']} & set(kit.ops))
    compiled = kit.compiled_stand_ins()
    stand_ins = {name for name in compiled if name in loaded}
    stand_ins |= {name for name, text in compiled.items() if name.endswith('.kt') and copied_at_compile_time(name, text)}
    named = '\n'.join(loaded.values())
    grew = True
    while grew:
        grew = False
        for name, text in compiled.items():
            stem = name.rsplit('/', 1)[-1].rsplit('.', 1)[0]
            if name not in stand_ins and copied_at_compile_time(name, text) and re.search(r'\b' + re.escape(stem) + r'\b', named):
                stand_ins.add(name)
                named += '\n' + text
                grew = True
    paths = [f'oracle/content-kit/ops/{op}.java' for op in ops] + [f'oracle/content-kit/stand-ins/{n}' for n in sorted(stand_ins)]
    paths += [f'oracle/content-kit/helpers/{h}.java' for h in kit.helpers]
    for path in paths:
        c.SOURCES[path] = kit.files[path]
    for name in stand_ins:
        c.SOURCES.update(kit.deps[name])


def pinned_jars(run):
    """Place the pinned jars dialogue-dsl's build() reads (json-simple, ConstLib) in `run` when no runs/*-oracle
    folder has a copy matching its pin. The DSL generator never downloads and takes them from another oracle's run
    folder; on a CI shard where that oracle did not run (or was skipped), fetch them by their locks, size and SHA-256
    checked, as oracle/bank/generate.py does."""
    for name, lock_path in [('json-simple-1.1.1.jar', 'oracle/auth/json.lock.json'), ('ConstLib-1.4.28.jar', 'oracle/bank/constants.lock.json')]:
        lock = json.loads((ROOT / lock_path).read_text(encoding='utf-8'))
        candidates = [run / name] + sorted((ROOT / 'runs').glob(f'*-oracle/{name}'))
        if any(p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest() == lock['sha256'] for p in candidates):
            continue
        with urllib.request.urlopen(lock['url'], timeout=60) as response:
            data = response.read(lock['size'] + 1)
        if len(data) != lock['size'] or hashlib.sha256(data).hexdigest() != lock['sha256']:
            raise RuntimeError(f'{name} from {lock["url"]} differs from its pin ({lock_path})')
        run.mkdir(parents=True, exist_ok=True)
        (run / name).write_bytes(data)


def differences(corpus, data, committed, provenance):
    """What a failed --check differs in: the first corpus row, then each provenance key (and each source)."""
    out = []
    old, new = corpus.decode('utf-8').splitlines(), data.decode('utf-8').splitlines()
    first = next((i for i, (a, b) in enumerate(zip(old, new)) if a != b), None if len(old) == len(new) else min(len(old), len(new)))
    if first is not None:
        out.append(f'corpus: {len(old)} committed rows, {len(new)} now; first difference at row {first}')
    for key in sorted(set(committed) | set(provenance)):
        if key == 'sources':
            was, now = committed.get(key, {}), provenance.get(key, {})
            for path in sorted(set(was) | set(now)):
                if was.get(path) != now.get(path):
                    out.append(f'sources[{path}]: committed {was.get(path)}, now {now.get(path)}')
        elif committed.get(key) != provenance.get(key):
            out.append(f'{key}: committed {json.dumps(committed.get(key))[:300]}, now {json.dumps(provenance.get(key))[:300]}')
    return out


def main(topic, unchanged, cases, scope, doc=None, overlay=None):
    """Build, run and compare (or write) the topic's corpus.

    topic      the folder name under oracle/ and fixtures/ (`runs/<topic>-oracle` is the build directory)
    unchanged  the content sources, relative to the pinned server's src/main, compiled unchanged
    cases      the topic's cases module: `cases()` yields (case, sweep) as the dialogue-dsl corpus does, sweep being
               the index of the action whose recorded calls each fail once in turn (None for no sweep)
    scope      what the corpus establishes and what it does not (provenance `scope`)
    overlay    optional folder of the port's own stand-ins, laid out as oracle/content-kit/stand-ins: each replaces the
               kit or dialogue-dsl stand-in of its path, and all of them are hashed into this port's provenance. A
               pinned source in `unchanged` likewise replaces the stand-in of its path (QuestRepository.java compiled
               in place of the dialogue-dsl stub).
    """
    parser = argparse.ArgumentParser(description=doc)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    fixtures = ROOT / 'fixtures' / topic
    dsl.RUN = ROOT / 'runs' / f'{topic}-oracle'
    dsl.UNCHANGED = list(dsl.UNCHANGED) + [name for name in unchanged if name not in dsl.UNCHANGED]
    kit = Kit(overlay and pathlib.Path(overlay), unchanged)
    dsl.bundles = kit.bundles(dsl.bundles)
    # The content sources name ConstLib constants (NPCs.DONIE_2238): check their values against their names too.
    check_constants = dsl.constants_match_names
    dsl.constants_match_names = lambda classpath, texts: check_constants(classpath, texts + [c.read(SERVER / n) for n in unchanged])
    pinned_jars(dsl.RUN)
    lock, classpath, checked = dsl.build()
    planned = list(cases.cases())
    logs = [dsl.RUN / 'initialised-designed.log', dsl.RUN / 'initialised-failure.log']
    for log in logs:
        log.unlink(missing_ok=True)
    rows = execute(classpath, [case for case, _ in planned], logs[0]) if planned else []
    # A failure case is the designed case cut after its swept action, with the at-th recorded call of that action
    # failing. Two designed cases with the same world and prefix give the same failure cases: keep the first only
    # (`failedEvents` then counts distinct failures).
    failing, seen, failed_events = [], set(), {}
    for (case, sweep), row in zip(planned, rows):
        if sweep is None:
            continue
        events = row['expected'][sweep]['events']
        # `sweepLast`: only the last N recorded calls of the swept action fail (an action whose first calls repeat
        # one call many times, such as a scan of 256 tiles, would otherwise give a failure case per repetition).
        first = len(events) - case['sweepLast'] + 1 if 'sweepLast' in case else 1
        for at, event in enumerate(events, 1):
            if at < first:
                continue
            actions = [dict(a, failAt=at) if k == sweep else a for k, a in enumerate(case['actions'][:sweep + 1])]
            key = json.dumps(dict(case, name=None, actions=actions), sort_keys=True)
            if key in seen:
                continue
            seen.add(key)
            failed_events[event[0]] = failed_events.get(event[0], 0) + 1
            failing.append(dict(case, name=f"{case['name']} fail {at}", actions=actions))
    if failing:
        rows += execute(classpath, failing, logs[1])
    mistakes = {}
    for number, row in enumerate(rows):
        for action, step in zip(row['actions'], row['expected']):
            error = step['error']
            if error not in dsl.EXPECTED_ERRORS or (error == 'Binding' and 'failAt' not in action):
                mistakes.setdefault(error, (number, row.get('name'), action))
    if mistakes:
        raise RuntimeError(f'unexpected outcomes (corpus or stand-in mistakes): {mistakes}')
    operations, events, errors = {}, {}, {}
    for row in rows:
        for action, step in zip(row['actions'], row['expected']):
            operations[action['op']] = operations.get(action['op'], 0) + 1
            if step['error']:
                errors[step['error']] = errors.get(step['error'], 0) + 1
            for event in step['events']:
                events[event[0]] = events.get(event[0], 0) + 1
    # A failure case repeats its designed case up to the swept action: keep only that action's snapshot.
    for row in rows[len(planned):]:
        row['expected'] = row['expected'][-1:]
        row['onlyLast'] = True
    data = ''.join(json.dumps(row, sort_keys=True, separators=(',', ':'), ensure_ascii=False) + '\n' for row in rows).encode('utf-8')
    for path in [ROOT / 'oracle' / topic / 'generate.py', pathlib.Path(cases.__file__), KIT / 'dialogue.py', ROOT / 'oracle/dialogue-dsl/generate.py',
                 ROOT / 'oracle/login/generate.py']:
        c.read(path)
    used_kit(kit, rows, loaded_sources([log for log in logs if log.is_file()]))
    for needed in getattr(cases, 'NEEDED_EVENTS', []):
        if needed not in events:
            raise RuntimeError(f'the corpus never reaches {needed}')
    coverage = dict(actions=sum(operations.values()), operations=dict(sorted(operations.items())), recordedCalls=sum(events.values()),
                    events=dict(sorted(events.items())), errors=dict(sorted(errors.items())), designedCases=len(planned),
                    failureCases=len(failing), failedEvents=dict(sorted(failed_events.items())))
    provenance = dict(
        format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows), fixtureSha256=hashlib.sha256(data).hexdigest(),
        coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20', locale='en-US', content=list(unchanged),
        unchanged=dsl.UNCHANGED, constantsJar=dict(lock='oracle/bank/constants.lock.json', checkedAgainstNames=checked), scope=scope)
    summary = (f'{len(rows)} original {topic} cases ({len(planned)} designed, {len(failing)} failure cases, '
               f'{coverage["actions"]} actions, {coverage["recordedCalls"]} recorded calls)')
    if args.check:
        # An empty or unfinished corpus is not a port: refuse it here and in the replay (oracle/content-kit/dialogue.rs).
        if not planned:
            raise RuntimeError(f'{topic} has no designed cases: write oracle/{topic}/cases.py first')
        if 'TODO' in scope:
            raise RuntimeError(f'{topic}: the scope still says TODO: write what the cases cover and what they do not')
        if not (fixtures / 'oracle.jsonl').exists():
            raise RuntimeError(f'fixtures/{topic} has no corpus yet: run the generator without --check first')
        committed = json.loads((fixtures / 'provenance.json').read_text(encoding='utf-8'))
        corpus = (fixtures / 'oracle.jsonl').read_bytes()
        if corpus != data or committed != provenance:
            raise RuntimeError(f'{topic} fixtures/provenance differ; inspect before regeneration:\n'
                               + '\n'.join(differences(corpus, data, committed, provenance)))
        print(f'{summary} reproduced.')
    else:
        fixtures.mkdir(parents=True, exist_ok=True)
        (fixtures / 'oracle.jsonl').write_bytes(data)
        (fixtures / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8',
                                                     newline='\n')
        print(f'Generated {summary}.')
        if not planned or 'TODO' in scope:
            print(f'Not a port yet: --check and the replay refuse it until cases.py has designed cases and SCOPE no TODO.')
