"""Run the original entity event hooks (Entity.hook, unhook and dispatch) on JDK 11.

Compiled unchanged: core/game/event/Event.kt, EventHook.kt, Events.kt and core/api/Event.kt. Original text inserted
into the Entity adapter at generation time: the `hooks` field and the members dispatch, unhook, hook(Event, EventHook)
and hook(Class, EventHook) (Entity.java). The types Events.kt names (Node, NPC, Component, DialoguePlugin, the spell
book, teleport, prayer, job, fairy ring and teleport method types, Item, Location) are empty adapters; the hooks are
scripted EventHook implementations recording each call. Each case runs in a class loader of its own
(oracle/content-api/Boot.java). Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import random
import re
import shutil
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
RUN = ROOT / 'runs/entity-events-oracle'
SERVER = ROOT / 'reference/server/Server/src/main'
FIXTURES = ROOT / 'fixtures/entity-events'


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


c = load('compiler', ROOT / 'oracle/login/generate.py')

UNCHANGED = [
    'core/game/event/Event.kt',
    'core/game/event/EventHook.kt',
    'core/game/event/Events.kt',
    'core/api/Event.kt',
]
SCOPE = (
    'Event.kt, EventHook.kt, Events.kt and core/api/Event.kt compiled unchanged on JDK 11 with Kotlin 1.8.20; '
    "Entity's hooks field and its dispatch, unhook, hook(Event, EventHook) and hook(Class, EventHook) inserted verbatim. "
    'Hooks are scripted EventHook implementations (one action list per call: hook, hook by an event instance or a '
    'core.api.Event constant, unhook, a nested dispatch, a throw) over two entities. Every hook call in order with the '
    "entity and the event instance it was given, each entity's hook map after every operation (keys by simple name, "
    'lists in order, empty lists kept), failures, and an injected failure at every hook call of the designed cases. '
    'Not covered: hook bodies of content, Entity construction and clear, any dispatch site.'
)

ADAPTERS = {
    'core/game/node/Node.java': r'''package core.game.node;
public class Node {
    protected String name;
    public Node(String name) { this.name = name; }
    @Override public String toString() { return name; }
}
''',
    'core/game/node/entity/Entity.java': r'''package core.game.node.entity;
import core.game.event.Event;
import core.game.event.EventHook;
import java.util.ArrayList;
import java.util.HashMap;
public class Entity extends core.game.node.Node {
    /* ORIGINAL_HOOKS_FIELD */
    public Entity(String name) { super(name); }
    /* ORIGINAL_DISPATCH */
    /* ORIGINAL_UNHOOK */
    /* ORIGINAL_HOOK_EVENT */
    /* ORIGINAL_HOOK_CLASS */
}
''',
    'core/game/node/entity/npc/NPC.java': 'package core.game.node.entity.npc;\npublic class NPC extends core.game.node.entity.Entity { public NPC(String name) { super(name); } }\n',
    'core/game/component/Component.java': 'package core.game.component;\npublic class Component { public final int id; public Component(int id) { this.id = id; } }\n',
    'core/game/dialogue/DialoguePlugin.java': 'package core.game.dialogue;\npublic class DialoguePlugin {}\n',
    'core/game/node/item/Item.java': 'package core.game.node.item;\npublic class Item {}\n',
    'core/game/world/map/Location.java': 'package core.game.world.map;\npublic class Location {}\n',
    'core/game/node/entity/player/link/SpellBookManager.java': r'''package core.game.node.entity.player.link;
public class SpellBookManager {
    public enum SpellBook { MODERN, ANCIENT, LUNAR }
    public enum SpellbookChangeSource { ALTAR }
}
''',
    'core/game/node/entity/player/link/TeleportManager.java': 'package core.game.node.entity.player.link;\npublic class TeleportManager { public enum TeleportType { NORMAL } }\n',
    'core/game/node/entity/player/link/prayer/PrayerType.java': 'package core.game.node.entity.player.link.prayer;\npublic enum PrayerType { THICK_SKIN, BURST_OF_STRENGTH }\n',
    'content/global/activity/jobs/JobType.java': 'package content.global.activity.jobs;\npublic enum JobType { COMBAT }\n',
    'content/global/handlers/iface/FairyRing.java': 'package content.global.handlers.iface;\npublic enum FairyRing { AIQ }\n',
    'content/global/skill/magic/TeleportMethod.java': 'package content.global.skill.magic;\npublic enum TeleportMethod { SPELL }\n',
}


def field(text, declaration):
    start = text.index(declaration)
    return text[start:text.index(';', start) + 1]


def markers():
    entity = c.read(SERVER / 'core/game/node/entity/Entity.java')
    return {
        'ORIGINAL_HOOKS_FIELD': field(entity, 'private HashMap<Class<?>, ArrayList<EventHook>> hooks'),
        'ORIGINAL_DISPATCH': c.method(entity, 'public void dispatch(Event event)'),
        'ORIGINAL_UNHOOK': c.method(entity, 'public void unhook(EventHook hook)'),
        'ORIGINAL_HOOK_EVENT': c.method(entity, 'public void hook(Event event, EventHook hook)'),
        'ORIGINAL_HOOK_CLASS': c.method(entity, 'public void hook(Class<?> event, EventHook hook)'),
    }


def libraries():
    name, lock_path = 'json-simple-1.1.1.jar', 'oracle/auth/json.lock.json'
    pin = json.loads(c.read(ROOT / lock_path))['sha256']
    candidates = [RUN / name] + sorted((ROOT / 'runs').glob(f'*-oracle/{name}'))
    jar = next((p for p in candidates if p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest() == pin), None)
    if jar is None:
        raise RuntimeError(f'{name} matching its pin was not found in runs/*-oracle (this generator never downloads)')
    if jar != RUN / name:
        shutil.copyfile(jar, RUN / name)
    return [RUN / name]


def build():
    lock = json.loads(c.read(ROOT / 'upstream.lock.json'))
    reference = ROOT / 'reference' / 'server'
    if c.run(['git', '-C', reference, 'rev-parse', 'HEAD']).stdout.decode().strip() != lock['server']['commit']:
        raise RuntimeError('Reference pin differs')
    c.run(['git', '-C', reference, 'diff', '--quiet', 'HEAD', '--'])
    RUN.mkdir(parents=True, exist_ok=True)
    jars = c.artifacts()
    stdlib = next(path for path in jars if path.name.startswith('kotlin-stdlib-'))
    annotations = next(path for path in jars if path.name.startswith('annotations-'))
    libs = [stdlib, annotations, *libraries()]
    kotlin, java = [], []
    for name in UNCHANGED:
        path = SERVER / name
        c.read(path)
        (kotlin if path.suffix == '.kt' else java).append(path)
    inserted = markers()
    folder = RUN / 'adapters'
    if folder.exists():
        shutil.rmtree(folder)
    for name, text in sorted(ADAPTERS.items()):
        for marker, original in inserted.items():
            text = text.replace(f'/* {marker} */', original)
        if 'ORIGINAL_' in text:
            raise RuntimeError(f'Unfilled marker in {name}')
        target = folder / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding='utf-8', newline='\n')
        (kotlin if target.suffix == '.kt' else java).append(target)
    c.read(HERE / 'Support.java')
    java.append(HERE / 'Support.java')
    boot_source = ROOT / 'oracle/content-api/Boot.java'
    c.read(boot_source)
    classes = RUN / 'classes'
    if classes.exists():
        shutil.rmtree(classes)
    classes.mkdir()
    c.run(['java', '-Xmx1g', '-cp', os.pathsep.join(map(str, jars)), 'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler', '-no-stdlib', '-no-reflect',
           '-jvm-target', '11', '-nowarn', '-classpath', os.pathsep.join(map(str, libs)), '-d', classes, *kotlin, *java])
    classpath = os.pathsep.join(map(str, [classes, *libs]))
    c.run(['javac', '--release', '11', '-encoding', 'UTF-8', '-nowarn', '-cp', classpath, '-d', classes, *java])
    boot = RUN / 'boot'
    if boot.exists():
        shutil.rmtree(boot)
    boot.mkdir()
    c.run(['javac', '--release', '11', '-encoding', 'UTF-8', '-nowarn', '-d', boot, boot_source])
    return lock, os.pathsep.join(map(str, [boot, *libs])), classes


def execute(classpath, classes, cases):
    executable = c.JAVA_HOME / 'bin' / ('java.exe' if os.name == 'nt' else 'java') if c.JAVA_HOME else 'java'
    payload = ''.join(json.dumps(case) + '\n' for case in cases).encode()
    result = subprocess.run([str(executable), '-Xmx1g', '-Dfile.encoding=UTF-8', '-Duser.language=en', '-Duser.country=US', '-cp', classpath,
                             'oracle.boot.Boot', str(classes)], input=payload, cwd=ROOT, capture_output=True, timeout=1800)
    if result.returncode:
        raise RuntimeError(result.stderr.decode(errors='replace') + result.stdout.decode(errors='replace')[-2000:])
    rows = [json.loads(text) for text in result.stdout.decode('utf-8').splitlines() if text]
    if len(rows) != len(cases):
        raise RuntimeError(f'{len(rows)} results for {len(cases)} cases')
    for row, case in zip(rows, cases):
        if {k: v for k, v in row.items() if k != 'expected'} != case:
            raise RuntimeError('the oracle transport changed a case')
    return rows


# ------------------------------------------------------------------ cases
BUTTON = ['ButtonClickEvent', 548, 12]
EQUIP = ['ItemEquipEvent', 1351, 3]
UNEQUIP = ['ItemUnequipEvent', 1351, 3]
INTERACT = ['InteractionEvent', ['node', 1], 'talk-to']
OPEN = ['InterfaceOpenEvent', ['component', 620]]
CLOSE = ['InterfaceCloseEvent', ['component', 620]]
OPTION = ['DialogueOptionSelectionEvent', ['node', 2], 3, 1]
DCLOSE = ['DialogueCloseEvent', ['dialogue']]
PICK = ['PickUpEvent', 1511]
TICK = ['TickEvent', 7]
XP = ['XPGainEvent', 8, 25.0]
PRAYER = ['PrayerActivatedEvent', ['prayer', 'THICK_SKIN']]
DEATH = ['SelfDeathEvent', ['entity', 1]]
KILL = ['NPCKillEvent', ['npc', 3]]
USE = ['UseWithEvent', 590, 1511]
EVENTS = [BUTTON, EQUIP, UNEQUIP, INTERACT, OPEN, CLOSE, OPTION, DCLOSE, PICK, TICK, XP, PRAYER, DEATH, KILL, USE]
CLASSES = [e[0] for e in EVENTS]
API = {'Interacted': 'InteractionEvent', 'ButtonClicked': 'ButtonClickEvent', 'ItemEquipped': 'ItemEquipEvent', 'ItemUnequipped': 'ItemUnequipEvent',
       'InterfaceOpened': 'InterfaceOpenEvent', 'InterfaceClosed': 'InterfaceCloseEvent', 'DialogueOptionSelected': 'DialogueOptionSelectionEvent',
       'DialogueClosed': 'DialogueCloseEvent', 'PickedUp': 'PickUpEvent', 'Tick': 'TickEvent', 'XpGained': 'XPGainEvent',
       'PrayerActivated': 'PrayerActivatedEvent', 'SelfDeath': 'SelfDeathEvent', 'NPCKilled': 'NPCKillEvent', 'UsedWith': 'UseWithEvent'}


def case(name, ops, hooks=None, entities=2, sweep=True):
    return dict(name=name, entities=entities, hooks=hooks or {}, ops=ops), sweep


def designed():
    out = []
    plain = {f'h{i}': [] for i in range(4)}
    out.append(case('single', [['hook', 0, 'ButtonClickEvent', 'h0'], ['dispatch', 0, BUTTON], ['dispatch', 0, BUTTON]], plain))
    out.append(case('order', [['hook', 0, 'ButtonClickEvent', h] for h in ['h2', 'h0', 'h3', 'h1']] + [['dispatch', 0, BUTTON]], plain))
    out.append(case('duplicate', [['hook', 0, 'ButtonClickEvent', 'h0'], ['hook', 0, 'ButtonClickEvent', 'h1'], ['hook', 0, 'ButtonClickEvent', 'h0'],
                                  ['dispatch', 0, BUTTON]], plain))
    out.append(case('two-classes', [['hook', 0, 'ButtonClickEvent', 'h0'], ['hook', 0, 'ItemEquipEvent', 'h0'], ['hook', 0, 'ItemEquipEvent', 'h1'],
                                    ['dispatch', 0, EQUIP], ['unhook', 0, 'h0'], ['dispatch', 0, EQUIP], ['dispatch', 0, BUTTON]], plain))
    out.append(case('by-instance', [['hookEvent', 0, INTERACT, 'h0'], ['hookEvent', 0, ['InteractionEvent', ['node', 9], 'attack'], 'h1'],
                                    ['dispatch', 0, INTERACT], ['hookEvent', 0, CLOSE, 'h2'], ['dispatch', 0, OPEN], ['dispatch', 0, CLOSE]], plain))
    out.append(case('api-constants', [['hookApi', 0, name, f'h{i % 4}'] for i, name in enumerate(API)] + [['dispatch', 0, e] for e in EVENTS], plain))
    out.append(case('no-key', [['dispatch', 0, BUTTON], ['unhook', 0, 'h0'], ['dispatch', 1, PICK]], plain))
    out.append(case('empty-list-kept', [['hook', 0, 'PickUpEvent', 'h0'], ['unhook', 0, 'h0'], ['dispatch', 0, PICK], ['hook', 0, 'PickUpEvent', 'h1'],
                                        ['dispatch', 0, PICK]], plain))
    out.append(case('exact-class', [['hook', 0, 'Event', 'h0'], ['hook', 0, 'Object', 'h1'], ['dispatch', 0, BUTTON], ['dispatch', 0, TICK],
                                    ['unhook', 0, 'h0'], ['unhook', 0, 'h1']], plain))
    out.append(case('per-entity', [['hook', 0, 'TickEvent', 'h0'], ['hook', 1, 'TickEvent', 'h1'], ['hook', 1, 'TickEvent', 'h0'], ['dispatch', 0, TICK],
                                   ['dispatch', 1, TICK], ['unhook', 1, 'h0'], ['dispatch', 0, TICK], ['dispatch', 1, TICK]], plain))
    out.append(case('every-class', [['hook', 0, cls, 'h0'] for cls in CLASSES] + [['dispatch', 0, e] for e in EVENTS] + [['unhook', 0, 'h0']] +
                    [['dispatch', 0, e] for e in EVENTS[:3]], plain))
    out.append(case('self-unhook', [['hook', 0, 'InterfaceCloseEvent', h] for h in ['h0', 'h1', 'h2']] + [['dispatch', 0, CLOSE], ['dispatch', 0, CLOSE]],
                    {'h0': [], 'h1': [[['unhook', 0, 'h1']]], 'h2': []}))
    out.append(case('unhook-later', [['hook', 0, 'ButtonClickEvent', h] for h in ['h0', 'h1', 'h2']] + [['dispatch', 0, BUTTON], ['dispatch', 0, BUTTON]],
                    {'h0': [[['unhook', 0, 'h2'], ['unhook', 0, 'h1']]], 'h1': [], 'h2': []}))
    out.append(case('unhook-earlier', [['hook', 0, 'ButtonClickEvent', h] for h in ['h0', 'h1', 'h2']] + [['dispatch', 0, BUTTON], ['dispatch', 0, BUTTON]],
                    {'h0': [], 'h1': [], 'h2': [[['unhook', 0, 'h0']]]}))
    out.append(case('add-during', [['hook', 0, 'PickUpEvent', 'h0'], ['dispatch', 0, PICK], ['dispatch', 0, PICK], ['dispatch', 0, PICK]],
                    {'h0': [[['hook', 0, 'PickUpEvent', 'h1'], ['hook', 0, 'TickEvent', 'h2']]], 'h1': [[['hook', 0, 'PickUpEvent', 'h3']]], 'h2': [], 'h3': []}))
    out.append(case('rehook-moves-last', [['hook', 0, 'XPGainEvent', h] for h in ['h0', 'h1', 'h2']] + [['dispatch', 0, XP], ['dispatch', 0, XP]],
                    {'h0': [[['unhook', 0, 'h0'], ['hook', 0, 'XPGainEvent', 'h0']]], 'h1': [], 'h2': []}))
    out.append(case('rehook-present', [['hook', 0, 'XPGainEvent', h] for h in ['h0', 'h1']] + [['dispatch', 0, XP], ['dispatch', 0, XP]],
                    {'h0': [[['hook', 0, 'XPGainEvent', 'h0'], ['hook', 0, 'XPGainEvent', 'h1']]], 'h1': []}))
    out.append(case('nested-same-class', [['hook', 0, 'TickEvent', 'h0'], ['hook', 0, 'TickEvent', 'h1'], ['dispatch', 0, TICK]],
                    {'h0': [[['dispatch', 0, TICK]]], 'h1': [[['unhook', 0, 'h0']], [['hook', 0, 'TickEvent', 'h2']]], 'h2': []}))
    out.append(case('nested-other-entity', [['hook', 0, 'SelfDeathEvent', 'h0'], ['hook', 1, 'NPCKillEvent', 'h1'], ['dispatch', 0, DEATH], ['dispatch', 1, KILL]],
                    {'h0': [[['dispatch', 1, KILL], ['unhook', 1, 'h1']]], 'h1': [[['hook', 0, 'SelfDeathEvent', 'h2']]], 'h2': []}))
    out.append(case('throw-stops', [['hook', 0, 'UseWithEvent', h] for h in ['h0', 'h1', 'h2']] + [['dispatch', 0, USE], ['dispatch', 0, USE]],
                    {'h0': [], 'h1': [[['unhook', 0, 'h2'], ['hook', 0, 'TickEvent', 'h3'], ['throw']]], 'h2': [], 'h3': []}))
    out.append(case('nested-throw', [['hook', 0, 'ButtonClickEvent', 'h0'], ['hook', 0, 'ButtonClickEvent', 'h1'], ['hook', 0, 'PickUpEvent', 'h2'],
                                     ['dispatch', 0, BUTTON], ['dispatch', 0, BUTTON]],
                    {'h0': [[['dispatch', 0, PICK]]], 'h1': [], 'h2': [[['throw']]]}))
    out.append(case('dialogue-close-hook', [['hook', 0, 'DialogueCloseEvent', 'h0'], ['hook', 0, 'DialogueCloseEvent', 'h1'], ['dispatch', 0, DCLOSE],
                                            ['dispatch', 0, DCLOSE]],
                    {'h0': [[['unhook', 0, 'h0']]], 'h1': [[['unhook', 0, 'h1']]]}))
    out.append(case('unhook-elsewhere', [['hook', 0, 'ButtonClickEvent', 'h0'], ['hook', 1, 'ButtonClickEvent', 'h0'], ['unhook', 1, 'h0'],
                                         ['dispatch', 0, BUTTON], ['dispatch', 1, BUTTON]], plain))
    return out


def random_case(rng, n):
    names = [f'h{i}' for i in range(5)]
    classes = CLASSES[:6]
    events = EVENTS[:6]

    def action(depth):
        kind = rng.choice(['hook', 'hook', 'unhook', 'unhook', 'dispatch', 'hookEvent', 'throw'] if depth < 2 else ['hook', 'unhook'])
        e = rng.randrange(2)
        if kind == 'hook':
            return ['hook', e, rng.choice(classes), rng.choice(names)]
        if kind == 'hookEvent':
            return ['hookEvent', e, rng.choice(events), rng.choice(names)]
        if kind == 'unhook':
            return ['unhook', e, rng.choice(names)]
        if kind == 'dispatch':
            return ['dispatch', e, rng.choice(events)]
        return ['throw']

    hooks = {}
    for name in names:
        hooks[name] = [[action(1) for _ in range(rng.randrange(3))] for _ in range(rng.randrange(4))]
    ops = []
    for _ in range(rng.randrange(6, 20)):
        r = rng.random()
        e = rng.randrange(2)
        if r < 0.4:
            ops.append(['hook', e, rng.choice(classes), rng.choice(names)])
        elif r < 0.5:
            ops.append(['hookApi', e, rng.choice(list(API)[:6]), rng.choice(names)])
        elif r < 0.6:
            ops.append(['unhook', e, rng.choice(names)])
        else:
            ops.append(['dispatch', e, rng.choice(events)])
    return case(f'random/{n}', ops, hooks, sweep=False)


def cases():
    out = designed()
    rng = random.Random(7215)
    out += [random_case(rng, n) for n in range(400)]
    return out


EXPECTED_ERRORS = (None, 'Injected', 'Scripted')


def generate(check):
    lock, classpath, classes = build()
    planned = cases()
    rows = execute(classpath, classes, [x for x, _ in planned])
    failing = []
    for (row_case, sweep), row in zip(planned, rows):
        if not sweep:
            continue
        for at in range(1, row['expected']['calls'] + 1):
            failing.append(dict(row_case, failAt=at, name=row_case['name'] + f'/fail{at}'))
    rows += execute(classpath, classes, failing)
    mistakes = {}
    for row in rows:
        for step in row['expected']['steps']:
            error = step.get('error')
            if error not in EXPECTED_ERRORS:
                mistakes.setdefault(error, row['name'])
            if error == 'Injected' and 'failAt' not in row:
                mistakes.setdefault(error, row['name'])
    if mistakes:
        raise RuntimeError(f'unexpected outcomes (corpus or stand-in mistakes): {mistakes}')
    data = ''.join(json.dumps(row, sort_keys=True, separators=(',', ':'), ensure_ascii=False) + '\n' for row in rows).encode('utf-8')
    c.read(pathlib.Path(__file__))
    c.read(ROOT / 'oracle/login/generate.py')
    operations, errors, events = {}, {}, {}
    steps = 0
    for row in rows:
        for op, step in zip(row['ops'], row['expected']['steps']):
            steps += 1
            operations[op[0]] = operations.get(op[0], 0) + 1
            if step.get('error'):
                errors[step['error']] = errors.get(step['error'], 0) + 1
            for event in step['events']:
                events[event[0]] = events.get(event[0], 0) + 1
    coverage = dict(cases=len(rows), operations=dict(sorted(operations.items())), steps=steps, recorded=sum(events.values()),
                    events=dict(sorted(events.items())), errors=dict(sorted(errors.items())), failureCases=len(failing))
    provenance = dict(format=1, upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows),
                      fixtureSha256=hashlib.sha256(data).hexdigest(), coverage=coverage, sourceHashAlgorithm='sha256, CR removed',
                      kotlinCompiler='1.8.20', unchanged=UNCHANGED, scope=SCOPE,
                      eventClasses=re.findall(r'^data class (\w+)', c.read(SERVER / 'core/game/event/Events.kt'), re.M))
    summary = f'{len(rows)} original entity event cases ({steps} operations, {events.get("process", 0)} hook calls, {len(failing)} failure cases)'
    if check:
        if (FIXTURES / 'oracle.jsonl').read_bytes() != data or json.loads((FIXTURES / 'provenance.json').read_text(encoding='utf-8')) != provenance:
            raise RuntimeError('entity-events fixtures/provenance differ; inspect before regeneration')
        print(f'{summary} reproduced.')
    else:
        FIXTURES.mkdir(parents=True, exist_ok=True)
        (FIXTURES / 'oracle.jsonl').write_bytes(data)
        (FIXTURES / 'provenance.json').write_text(json.dumps(provenance, sort_keys=True, indent=2) + '\n', encoding='utf-8')
        print(f'Generated {summary}.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    generate(args.check)
