"""Shared generator for listener content oracles: the listener kit (docs/content-porting.md, "The listener kit").

Content written as an InteractionListener (`on(id, NPC, "talk-to") { player, node -> ... }`, scenery, item, use-with,
equip and destination-override listeners) runs on the InteractionListeners registry and, usually, on the dialogue
library and the ContentAPI. This module builds such a port's oracle on top of the dialogue kit (oracle/content-kit/
dialogue.py, itself on the dialogue-dsl build), so a listener that opens a dialogue, sends a message or opens a shop
records exactly what a dialogue port does. It adds, for listener topics only:

- the unchanged InteractionListener.kt, IntType.kt and ContentInterface.kt;
- the listener stand-ins (`listener-stand-ins/`): a recording InteractionListeners registry (every registration
  recorded as called, its handler kept under the original's key), Scenery, a Node with the original's casts, Location
  with create, ContentAPI members listener content calls (replaceScenery) and SpadeDigListener; each replaces a
  dialogue-dsl or dialogue kit stand-in of the same path in this build only, so no dialogue port's provenance changes;
- two patches of the shared stand-ins, applied here only: Item is a Node (an item listener's node), and
  InterfaceManager.open(component) (recorded "openInterface");
- the harness actions of ListenerOps.java (`define`, `interact`, `use`, `equip`, `dest`), spliced in after the dialogue
  kit's own (DialogueOps.java stays as it is).

A topic's generate.py names its sources and cases module and calls `main`, as a dialogue port's does. The dialogue-dsl
and dialogue kit fixtures are not touched: this build writes to runs/<topic>-oracle. Java/Kotlin are test oracles
only; --check never rewrites a fixture.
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

# The listener library itself, compiled unchanged.
LISTENER_UNCHANGED = [
    'core/game/interaction/InteractionListener.kt',
    'core/game/interaction/IntType.kt',
    'core/api/ContentInterface.kt',
]

# Patches of shared stand-ins, applied in listener builds only: (bundle name, the one text it must contain, its
# replacement).
PATCHES = [
    ('core/game/node/item/Item.java', 'public class Item {', 'public class Item extends core.game.node.Node {'),
    ('core/game/node/entity/player/link/InterfaceManager.java',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n'
     ' /** InterfaceManager.open(component): recorded "openInterface" with the component\'s ref; answers it. */\n'
     ' public Component open(Component c){Rec.emit("openInterface",oid,c==null?null:c.ref);return c;}\n'),
]


def listener_stand_ins():
    folder = KIT / 'listener-stand-ins'
    return {p.relative_to(folder).as_posix(): p for p in sorted(folder.rglob('*')) if p.is_file()}


def listener_bundles(kit_bundles):
    """The dialogue kit's bundles with the listener stand-ins in place of their namesakes, the patches applied, the
    listener actions spliced into Oracle.act after the kit's and the harness classes of ListenerOps.java added."""
    replacements = {name: dialogue.insert_original(c.read(path)) for name, path in listener_stand_ins().items()}
    stems = {name.rsplit('.', 1)[0] for name in replacements}
    ops = c.read(KIT / 'ListenerOps.java')
    actions, helpers = ops.split('//// actions\n', 1)[1].split('//// helpers\n', 1)
    parts = re.split(r'(?m)^//// (\S+)\n', helpers)
    classes = list(zip(parts[1::2], parts[2::2]))

    def bundles(inserted):
        out = []
        for name, text in kit_bundles(inserted):
            if name.rsplit('.', 1)[0] in stems:
                continue
            for patched, old, new in PATCHES:
                if name == patched:
                    if text.count(old) != 1:
                        raise RuntimeError(f'the stand-in {name} changed: the listener kit patch no longer applies')
                    text = text.replace(old, new)
            if name == 'oracle/Oracle.java':
                if text.count(dialogue.OPS_MARK) != 1:
                    raise RuntimeError('the dialogue-dsl harness changed: the listener actions no longer splice in')
                text = text.replace(dialogue.OPS_MARK, actions + dialogue.OPS_MARK)
            out.append((name, text))
        return out + classes + sorted(replacements.items())
    return bundles


def main(topic, unchanged, cases, scope, doc=None):
    """Build, run and compare (or write) the topic's corpus: as dialogue.main, over the listener build.

    topic      the folder name under oracle/ and fixtures/ (`runs/<topic>-oracle` is the build directory)
    unchanged  the content sources, relative to the pinned server's src/main, compiled unchanged
    cases      the topic's cases module: `cases()` yields (case, sweep), sweep being the index of the action whose
               recorded calls each fail once in turn (None for no sweep)
    scope      what the corpus establishes and what it does not (provenance `scope`)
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
    dsl.bundles = listener_bundles(dialogue.kit_bundles(dsl.bundles))
    check_constants = dsl.constants_match_names
    dsl.constants_match_names = lambda classpath, texts: check_constants(classpath, texts + [c.read(SERVER / n) for n in unchanged])
    dialogue.pinned_jars(dsl.RUN)
    lock, classpath, checked = dsl.build()
    planned = list(cases.cases())
    rows = dsl.execute(classpath, [case for case, _ in planned]) if planned else []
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
        rows += dsl.execute(classpath, failing)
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
    for path in [ROOT / 'oracle' / topic / 'generate.py', pathlib.Path(cases.__file__), KIT / 'listener.py', KIT / 'ListenerOps.java',
                 KIT / 'dialogue.py', KIT / 'DialogueOps.java', ROOT / 'oracle/dialogue-dsl/generate.py', ROOT / 'oracle/login/generate.py',
                 *dialogue.stand_ins().values(), *listener_stand_ins().values()]:
        c.read(path)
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
        if (fixtures / 'oracle.jsonl').read_bytes() != data or json.loads((fixtures / 'provenance.json').read_text(encoding='utf-8')) != provenance:
            raise RuntimeError(f'{topic} fixtures/provenance differ; inspect before regeneration')
        print(f'{summary} reproduced.')
    else:
        fixtures.mkdir(parents=True, exist_ok=True)
        (fixtures / 'oracle.jsonl').write_bytes(data)
        (fixtures / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8', newline='\n')
        print(f'Generated {summary}.')
        if not planned or 'TODO' in scope:
            print('Not a port yet: --check and the replay refuse it until cases.py has designed cases and SCOPE no TODO.')
