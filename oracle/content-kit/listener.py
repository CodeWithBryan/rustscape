"""Shared generator for listener content oracles: the listener kit (docs/content-porting.md, "The listener kit").

Content written as an InteractionListener (`on(id, NPC, "talk-to") { player, node -> ... }`, scenery, item, use-with,
equip and destination-override listeners) runs on the InteractionListeners registry and, usually, on the dialogue
library and the ContentAPI. This module builds such a port's oracle on the dialogue kit (oracle/content-kit/dialogue.py:
its `Kit`, the dialogue-dsl build, per-port provenance), so a listener that opens a dialogue, sends a message or opens a
shop records exactly what a dialogue port does. `ListenerKit` adds, for listener topics only:

- the unchanged InteractionListener.kt, IntType.kt and ContentInterface.kt;
- the listener stand-ins (`listener-stand-ins/`, laid out as `stand-ins/`): a recording InteractionListeners registry
  (every registration recorded as called, its handler kept under the original's key), Scenery, a Node with the
  original's casts, Location with create, ContentAPI members listener content calls (replaceScenery) and
  SpadeDigListener. Each replaces a kit or dialogue-dsl stand-in of the same path, or is new;
- two patches of shared stand-ins, applied here only: Item is a Node (an item listener's node), and
  InterfaceManager.open(component) (recorded "openInterface");
- the listener actions (`listener-ops/<op>.java`, one action per file under the kit's rule: `define`, `interact`,
  `use`, `equip`, `dest`) and the harness helper `Listen` (`listener-helpers/`).

None of these is in the dialogue kit's folders, so no dialogue port loads, calls or hashes them. A listener port's
provenance lists, as a dialogue port's does (dialogue.used_kit), the kit and listener actions its cases call, the
stand-ins its JVM initialised (or may have copied from), the original text inserted into those, every kit and listener
helper, and this file. A topic's generate.py names its sources and cases module and calls `main`. Java/Kotlin are
test oracles only; --check never rewrites a fixture.
"""
import argparse
import hashlib
import json
import os
import pathlib
import re

KIT = pathlib.Path(__file__).resolve().parent
ROOT = KIT.parents[1]


def _load(name, path):
    import importlib.util
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The dialogue kit, which loads the dialogue-dsl generator (`dialogue.dsl`) and the shared compiler (`dialogue.c`).
dialogue = _load('content_kit_dialogue', KIT / 'dialogue.py')
dsl = dialogue.dsl
c = dialogue.c
SERVER = dialogue.SERVER
rel = dialogue.rel

# The listener library itself, compiled unchanged.
LISTENER_UNCHANGED = [
    'core/game/interaction/InteractionListener.kt',
    'core/game/interaction/IntType.kt',
    'core/api/ContentInterface.kt',
]

# Patches of shared stand-ins, applied in listener builds only: (stand-in path, the one text it must contain, its
# replacement). The patched file stays in the provenance as itself (when the JVM initialises it); the patch is this file's.
PATCHES = [
    ('core/game/node/item/Item.java', 'public class Item {', 'public class Item extends core.game.node.Node {'),
    ('core/game/node/entity/player/link/InterfaceManager.java',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n'
     ' /** InterfaceManager.open(component): recorded "openInterface" with the component\'s ref; answers it. */\n'
     ' public Component open(Component c){Rec.emit("openInterface",oid,c==null?null:c.ref);return c;}\n'),
]


def patch(name, text):
    for patched, old, new in PATCHES:
        if name == patched:
            if text.count(old) != 1:
                raise RuntimeError(f'the stand-in {name} changed: the listener kit patch no longer applies')
            text = text.replace(old, new)
    return text


class ListenerKit(dialogue.Kit):
    """The dialogue kit with the listener stand-ins, actions and helper added (each recorded at its own path)."""

    def __init__(self, unchanged=(), overlay=None):
        super().__init__(overlay, unchanged)
        # Where each stand-in comes from: the kit's folder, or the listener kit's.
        self.paths = {name: rel(KIT / 'stand-ins' / name) for name in self.stand_ins}
        texts, deps = self.read_stand_ins(KIT / 'listener-stand-ins')
        for name, text in texts.items():
            self.stand_ins[name], self.deps[name] = text, deps[name]
            self.paths[name] = rel(KIT / 'listener-stand-ins' / name)
        self.stand_ins = {name: patch(name, text) for name, text in self.stand_ins.items()}
        self.op_paths = {op: f'oracle/content-kit/ops/{op}.java' for op in self.ops}
        for path in sorted((KIT / 'listener-ops').glob('*.java')):
            text, digest = dialogue.quiet(path)
            label = f'case"{path.stem}":'
            body = text.strip()
            # The kit's rule: one action per file, a block body, spliced so that one completing normally fails.
            if path.stem in self.ops or not body.startswith(label) or len(re.findall(r'\bcase\s*"', text)) != 1 \
                    or re.search(r'\bdefault\s*:', text) or not body[len(label):].lstrip().startswith('{') or not body.endswith('}'):
                raise RuntimeError(f'listener-ops/{path.name} must be the one action `{label}{{...}}` of a name no kit action has')
            self.files[rel(path)] = digest
            self.ops[path.stem] = (f'   {label}if(true){body[len(label):].strip()}'
                                   f'throw new AssertionError("kit action {path.stem} completed without returning");\n')
            self.op_paths[path.stem] = rel(path)
        self.helper_paths = [f'oracle/content-kit/helpers/{h}.java' for h in self.helpers]
        for path in sorted((KIT / 'listener-helpers').glob('*.java')):
            text, digest = dialogue.quiet(path)
            if path.stem in self.helpers:
                raise RuntimeError(f'listener-helpers/{path.name} has the name of a kit helper')
            self.files[rel(path)] = digest
            self.helpers[path.stem] = text
            self.helper_paths.append(rel(path))

    def bundles(self, original_bundles):
        """The kit's bundles, with the dialogue-dsl stand-ins the patches name patched (the kit's own stand-ins
        already are)."""
        kit = super().bundles(original_bundles)
        own = set(self.stand_ins)
        return lambda inserted: [(name, text if name in own else patch(name, text)) for name, text in kit(inserted)]


def used_kit(kit, rows, loaded):
    """dialogue.used_kit over the listener kit: the actions the cases call, the stand-ins initialised (or copied from at
    compile time) with their inserted original text, and every helper, each recorded at the path it came from."""
    ops = sorted({action['op'] for row in rows for action in row['actions']} & set(kit.ops))
    compiled = kit.compiled_stand_ins()
    stand_ins = {name for name in compiled if name in loaded}
    stand_ins |= {name for name, text in compiled.items() if name.endswith('.kt') and dialogue.copied_at_compile_time(name, text)}
    named = '\n'.join(loaded.values())
    grew = True
    while grew:
        grew = False
        for name, text in compiled.items():
            stem = name.rsplit('/', 1)[-1].rsplit('.', 1)[0]
            if name not in stand_ins and dialogue.copied_at_compile_time(name, text) and re.search(r'\b' + re.escape(stem) + r'\b', named):
                stand_ins.add(name)
                named += '\n' + text
                grew = True
    paths = [kit.op_paths[op] for op in ops] + [kit.paths[n] for n in sorted(stand_ins)] + kit.helper_paths
    for path in paths:
        c.SOURCES[path] = kit.files[path]
    for name in stand_ins:
        c.SOURCES.update(kit.deps[name])


def main(topic, unchanged, cases, scope, doc=None, overlay=None):
    """Build, run and compare (or write) the topic's corpus: as dialogue.main, over the listener kit.

    topic      the folder name under oracle/ and fixtures/ (`runs/<topic>-oracle` is the build directory)
    unchanged  the content sources, relative to the pinned server's src/main, compiled unchanged
    cases      the topic's cases module: `cases()` yields (case, sweep), sweep being the index of the action whose
               recorded calls each fail once in turn (None for no sweep)
    scope      what the corpus establishes and what it does not (provenance `scope`)
    overlay    optional folder of the port's own stand-ins, as dialogue.main's (each replaces a kit stand-in of its path
               and is recorded in the port's provenance)
    """
    parser = argparse.ArgumentParser(description=doc)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    fixtures = ROOT / 'fixtures' / topic
    dsl.RUN = ROOT / 'runs' / f'{topic}-oracle'
    extra = LISTENER_UNCHANGED + list(unchanged)
    dsl.UNCHANGED = list(dsl.UNCHANGED) + [name for name in extra if name not in dsl.UNCHANGED]
    kit = ListenerKit(extra, overlay and pathlib.Path(overlay))
    dsl.bundles = kit.bundles(dsl.bundles)
    check_constants = dsl.constants_match_names
    dsl.constants_match_names = lambda classpath, texts: check_constants(classpath, texts + [c.read(SERVER / n) for n in unchanged])
    dialogue.pinned_jars(dsl.RUN)
    lock, classpath, checked = dsl.build()
    planned = list(cases.cases())
    logs = [dsl.RUN / 'initialised-designed.log', dsl.RUN / 'initialised-failure.log']
    for log in logs:
        log.unlink(missing_ok=True)
    rows = dialogue.execute(classpath, [case for case, _ in planned], logs[0]) if planned else []
    failing, seen, failed_events = [], set(), {}
    for (case, sweep), row in zip(planned, rows):
        if sweep is None:
            continue
        events = row['expected'][sweep]['events']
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
        rows += dialogue.execute(classpath, failing, logs[1])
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
    for row in rows[len(planned):]:
        row['expected'] = row['expected'][-1:]
        row['onlyLast'] = True
    data = ''.join(json.dumps(row, sort_keys=True, separators=(',', ':'), ensure_ascii=False) + '\n' for row in rows).encode('utf-8')
    for path in [ROOT / 'oracle' / topic / 'generate.py', pathlib.Path(cases.__file__), KIT / 'listener.py', KIT / 'dialogue.py',
                 ROOT / 'oracle/dialogue-dsl/generate.py', ROOT / 'oracle/login/generate.py']:
        c.read(path)
    used_kit(kit, rows, dialogue.loaded_sources([log for log in logs if log.is_file()]))
    for needed in getattr(cases, 'NEEDED_EVENTS', []):
        if needed not in events:
            raise RuntimeError(f'the corpus never reaches {needed}')
    coverage = dict(actions=sum(operations.values()), operations=dict(sorted(operations.items())), recordedCalls=sum(events.values()),
                    events=dict(sorted(events.items())), errors=dict(sorted(errors.items())), designedCases=len(planned),
                    failureCases=len(failing), failedEvents=dict(sorted(failed_events.items())))
    provenance = dict(
        format=1, kit='listener', upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows),
        fixtureSha256=hashlib.sha256(data).hexdigest(), coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20',
        locale='en-US', content=list(unchanged), unchanged=dsl.UNCHANGED,
        constantsJar=dict(lock='oracle/bank/constants.lock.json', checkedAgainstNames=checked), scope=scope)
    summary = (f'{len(rows)} original {topic} cases ({len(planned)} designed, {len(failing)} failure cases, '
               f'{coverage["actions"]} actions, {coverage["recordedCalls"]} recorded calls)')
    if args.check:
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
                               + '\n'.join(dialogue.differences(corpus, data, committed, provenance)))
        print(f'{summary} reproduced.')
    else:
        fixtures.mkdir(parents=True, exist_ok=True)
        (fixtures / 'oracle.jsonl').write_bytes(data)
        (fixtures / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8', newline='\n')
        print(f'Generated {summary}.')
        if not planned or 'TODO' in scope:
            print('Not a port yet: --check and the replay refuse it until cases.py has designed cases and SCOPE no TODO.')
