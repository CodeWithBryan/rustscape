"""Run the original Alfred Grimhand's Barcrawl (content/region/kandarin/barcrawl: BarcrawlManager, BarcrawlType,
BarcrawlDialogue) and the Barbarian Outpost guard's BarbarianGuardDialogue on JDK 11 over the dialogue content kit
(oracle/content-kit, the dialogue kit) and record what they do (docs/barcrawl.md).

BarcrawlManager, BarcrawlType, BarcrawlDialogue, LoginListener, PersistPlayer and ContentInterface are compiled
unchanged; BarbarianGuardDialogue's text is inserted unchanged from the pinned BarbarianOutpostCourse.kt into an empty
stand-in course class (the course itself is the agility oracle's). The barcrawl's own stand-ins and actions live here,
not in the kit, so no other port compiles, loads or hashes them:

- stand-ins/ (new classes, or replacing a kit or dialogue-dsl stand-in of the same path): the guard's course class,
  GameWorld with a Pulser that keeps submitted pulses for the `pulses` action, ImpactHandler (manualHit),
  CameraContext and CameraViewPacket, PacketRepository with the camera record;
- PATCHES of kit and dialogue-dsl stand-ins, applied in this build only: Player.lock and getImpactHandler,
  Skills.updateLevel, PacketDispatch.sendMessages (the original's body), InterfaceManager.open(component), a
  Component built by a class initialiser (BarcrawlManager.COMPONENT) neither listed nor given a ref (as the kit's
  Item), Container.add(item, player) and GroundItemManager.create(item, player) (as the quest kit's), and
  StringUtils.isPlusN (the original's body);
- ops/: `login` (the LoginListener), `parse` and `save` (the PersistPlayer hooks over a JSON save), `read` (the card),
  `talkBar` (NPCTalkListener's barcrawl talk: open("barcrawl dialogue", id, BarcrawlType.forId(id))), `bar` (a type's
  message or effect called directly) and `pulses` (the kept pulses run).

Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/barcrawl-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The listener kit (for its used_kit) and the dialogue kit it loads.
listener = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
dialogue = listener.dialogue
cases = load('barcrawl_cases', HERE / 'cases.py')
dsl, c, rel = dialogue.dsl, dialogue.c, dialogue.rel
KIT = dialogue.KIT

SOURCES = [
    'content/region/kandarin/barcrawl/BarcrawlManager.java',
    'content/region/kandarin/barcrawl/BarcrawlType.java',
    'content/region/kandarin/barcrawl/BarcrawlDialogue.java',
    'core/api/LoginListener.kt',
    'core/api/PersistPlayer.kt',
    'core/api/ContentInterface.kt',
]

# (stand-in path, the one text it must contain, its replacement): kit and dialogue-dsl stand-ins patched in this build.
# A replacement's ORIGINAL_METHOD markers are filled from the pinned source as a kit stand-in's are.
PATCHES = [
    ('core/game/node/entity/player/Player.java',
     ' public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}\n',
     ' public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}\n'
     ' /** Entity.lock(time): recorded "lock" with the oid and the ticks. */\n'
     ' public void lock(int time){Rec.emit("lock",oid,time);}\n'
     ' /** Entity.getImpactHandler(): unrecorded; its manualHit is. */\n'
     ' public core.game.node.entity.combat.ImpactHandler getImpactHandler(){return new core.game.node.entity.combat.ImpactHandler(oid);}\n'),
    ('core/game/node/entity/skill/Skills.java',
     ' public int getMasteredSkills()',
     ' /** updateLevel(skill, amount, maximum): recorded "updateLevel" with the oid; answers 0 (unread). */\n'
     ' public int updateLevel(int skill,int amount,int maximum){Rec.emit("updateLevel",oid,skill,amount,maximum);return 0;}\n'
     ' public int getMasteredSkills()'),
    ('core/game/node/entity/player/link/PacketDispatch.java',
     ' public void sendMessage(String s){Rec.emit("dmessage",oid,Rec.units(s));}\n',
     ' public void sendMessage(String s){Rec.emit("dmessage",oid,Rec.units(s));}\n'
     ' /* ORIGINAL_METHOD core/game/node/entity/player/link/PacketDispatch.java :: public void sendMessages(final String... messages) { */\n'),
    ('core/game/node/entity/player/link/InterfaceManager.java',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n',
     ' public Component getChatbox(){Rec.emit("chatbox",oid);return chatbox;}\n'
     ' /** open(component): recorded "openInterface" with the component\'s id; answers it. */\n'
     ' public Component open(Component c){Rec.emit("openInterface",oid,c==null?null:c.rawId());return c;}\n'),
    ('core/game/component/Component.java',
     ' public Component(int id){this.id=id;this.ref=all.size();all.add(this);}\n',
     ' public Component(int id){this.id=id;\n'
     '  // A static constant (BarcrawlManager.COMPONENT) is built once, at its class\'s initialisation, in whichever case\n'
     '  // first touches the class: as the kit\'s Item, it is neither listed nor given a ref.\n'
     '  boolean constant=false;for(StackTraceElement e:Thread.currentThread().getStackTrace())constant|="<clinit>".equals(e.getMethodName())&&!e.getClassName().startsWith("oracle.");\n'
     '  if(constant){this.ref=-1;return;}\n'
     '  this.ref=all.size();all.add(this);}\n'),
    ('core/game/container/Container.java',
     ' public boolean remove(Item item)',
     ' /** add(item, player): the add, else GroundItemManager.create(item, player) (the quest kit\'s). */\n'
     ' public boolean add(Item item,core.game.node.entity.player.Player player){if(!add(item)){core.game.node.item.GroundItemManager.create(item,player);return false;}return true;}\n'
     ' public boolean remove(Item item)'),
    ('core/game/node/item/GroundItemManager.java',
     ' public static GroundItem get(',
     ' /** create(item, player): recorded "groundCreatePlayer" (the quest kit\'s). */\n'
     ' public static GroundItem create(Item item,Player player){Rec.emit("groundCreatePlayer",item.getId(),item.getAmount(),player==null?null:player.oid);\n'
     '  return new GroundItem(-1,item.getId(),0,0,0,false,player);}\n'
     ' public static GroundItem get('),
    ('core/tools/StringUtils.java',
     'public final class StringUtils {\n',
     'public final class StringUtils {\n'
     ' /* ORIGINAL_METHOD core/tools/StringUtils.java :: public static boolean isPlusN(String word) { */\n'),
]


class BarcrawlKit(dialogue.Kit):
    """The dialogue kit with this oracle's stand-ins, patches and actions (each recorded at its own path)."""

    def __init__(self, unchanged=()):
        super().__init__(None, unchanged)
        self.paths = {name: rel(KIT / 'stand-ins' / name) for name in self.stand_ins}
        texts, deps = self.read_stand_ins(HERE / 'stand-ins')
        for name, text in texts.items():
            self.stand_ins[name], self.deps[name] = text, deps[name]
            self.paths[name] = rel(HERE / 'stand-ins' / name)
        self.patched = {}
        self.stand_ins = {name: self.patch(name, text) for name, text in self.stand_ins.items()}
        self.op_paths = {op: f'oracle/content-kit/ops/{op}.java' for op in self.ops}
        for path in sorted((HERE / 'ops').glob('*.java')):
            text, digest = dialogue.quiet(path)
            label = f'case"{path.stem}":'
            body = text.strip()
            if path.stem in self.ops or not body.startswith(label) or len(re.findall(r'\bcase\s*"', text)) != 1 \
                    or re.search(r'\bdefault\s*:', text) or not body[len(label):].lstrip().startswith('{') or not body.endswith('}'):
                raise RuntimeError(f'barcrawl ops/{path.name} must be the one action `{label}{{...}}` of a name no kit action has')
            self.files[rel(path)] = digest
            self.ops[path.stem] = (f'   {label}if(true){body[len(label):].strip()}'
                                   f'throw new AssertionError("barcrawl action {path.stem} completed without returning");\n')
            self.op_paths[path.stem] = rel(path)
        self.helper_paths = [f'oracle/content-kit/helpers/{h}.java' for h in self.helpers]

    def patch(self, name, text):
        for patched, old, new in PATCHES:
            if name == patched:
                if text.count(old) != 1:
                    raise RuntimeError(f'the stand-in {name} changed: the barcrawl patch no longer applies')
                deps = {}
                text = text.replace(old, self.insert_original(new, deps))
                c.SOURCES.update(deps)
                self.patched[name] = True
        return text

    def bundles(self, original_bundles):
        kit = super().bundles(original_bundles)
        own = set(self.stand_ins)

        def bundles(inserted):
            out = [(name, text if name in own else self.patch(name, text)) for name, text in kit(inserted)]
            missing = {name for name, _, _ in PATCHES} - set(self.patched)
            if missing:
                raise RuntimeError(f'barcrawl patches matched no stand-in: {sorted(missing)}')
            return out
        return bundles


SCOPE = (
    'BarcrawlManager, BarcrawlType, BarcrawlDialogue, LoginListener, PersistPlayer and ContentInterface compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20, json-simple 1.1.1 and ConstLib 1.4.28, and BarbarianGuardDialogue (384) '
    'inserted unchanged from the pinned BarbarianOutpostCourse.kt into an empty stand-in course class, over the '
    'dialogue content kit with the barcrawl oracle\'s stand-ins and patches (oracle/barcrawl/generate.py: GameWorld\'s '
    'Pulser keeping submitted pulses for the pulses action, ImpactHandler.manualHit, the camera packet, Player.lock, '
    'Skills.updateLevel, the original PacketDispatch.sendMessages and StringUtils.isPlusN, InterfaceManager.open, '
    'Container.add(item, player) with GroundItemManager.create). The cases cover the login listener and both save '
    'hooks (a missing key, every malformed value, eleven bars, the save written), the card read (finished, each bar '
    'state, no manager), every type\'s start and end messages and effect (the Foresters Arms bonus of 0, the Blueberry '
    'article, the Flying Horse hit from the Hitpoints level, the Rising Sun camera shake and its reset pulse), the '
    'barcrawl dialogue for every bartender id with and without the coins, its pulse run, a talk with no type, and '
    'every stage of the guard\'s dialogue (the challenge, the money, the card given or dropped, a lost card, not '
    'finished, the hand-in with the card in the bank, the inventory or neither) opened by the course (no args) and by '
    'Talk-to, with failure sweeps. Not the course\'s gates or the card\'s item option (the agility oracle), '
    'NPCTalkListener (the npc-classes oracle), the real pulse ticks or Pulse checks, packet bytes or a live session.'
)


def used_kit(kit, rows, loaded):
    """listener.used_kit over this kit (the kit actions and stand-ins the corpus uses, every helper), plus every file of
    this oracle's own (its stand-ins and actions), used or not."""
    listener.used_kit(kit, rows, loaded)
    for path in sorted(HERE.rglob('*')):
        if path.is_file() and path.suffix in ('.java', '.kt') and rel(path) in kit.files:
            c.SOURCES[rel(path)] = kit.files[rel(path)]
    for name, deps in kit.deps.items():
        if kit.paths.get(name, '').startswith('oracle/barcrawl/'):
            c.SOURCES.update(deps)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    topic = 'barcrawl'
    fixtures = ROOT / 'fixtures' / topic
    dsl.RUN = ROOT / RUN
    dsl.UNCHANGED = list(dsl.UNCHANGED) + [name for name in SOURCES if name not in dsl.UNCHANGED]
    kit = BarcrawlKit(SOURCES)
    dsl.bundles = kit.bundles(dsl.bundles)
    check_constants = dsl.constants_match_names
    dsl.constants_match_names = lambda classpath, texts: check_constants(classpath, texts + [c.read(dialogue.SERVER / n) for n in SOURCES])
    dialogue.pinned_jars(dsl.RUN)
    lock, classpath, checked = dsl.build()
    planned = list(cases.cases())
    logs = [dsl.RUN / 'initialised-designed.log', dsl.RUN / 'initialised-failure.log']
    for log in logs:
        log.unlink(missing_ok=True)
    rows = dialogue.execute(classpath, [case for case, _ in planned], logs[0])
    failing, seen, failed_events = [], set(), {}
    for (case, sweep), row in zip(planned, rows):
        if sweep is None:
            continue
        events = row['expected'][sweep]['events']
        for at, event in enumerate(events, 1):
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
    for path in [HERE / 'generate.py', HERE / 'cases.py', KIT / 'listener.py', KIT / 'dialogue.py',
                 ROOT / 'oracle/dialogue-dsl/generate.py', ROOT / 'oracle/login/generate.py']:
        c.read(path)
    used_kit(kit, rows, dialogue.loaded_sources([log for log in logs if log.is_file()]))
    for needed in cases.NEEDED_EVENTS:
        if needed not in events:
            raise RuntimeError(f'the corpus never reaches {needed}')
    coverage = dict(actions=sum(operations.values()), operations=dict(sorted(operations.items())), recordedCalls=sum(events.values()),
                    events=dict(sorted(events.items())), errors=dict(sorted(errors.items())), designedCases=len(planned),
                    failureCases=len(failing), failedEvents=dict(sorted(failed_events.items())))
    provenance = dict(
        format=1, kit='barcrawl', upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows),
        fixtureSha256=hashlib.sha256(data).hexdigest(), coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20',
        locale='en-US', content=list(SOURCES) + ['content/global/skill/agility/BarbarianOutpostCourse.kt (BarbarianGuardDialogue)'],
        unchanged=dsl.UNCHANGED, constantsJar=dict(lock='oracle/bank/constants.lock.json', checkedAgainstNames=checked), scope=SCOPE)
    summary = (f'{len(rows)} original {topic} cases ({len(planned)} designed, {len(failing)} failure cases, '
               f'{coverage["actions"]} actions, {coverage["recordedCalls"]} recorded calls)')
    if args.check:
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


if __name__ == '__main__':
    main()
