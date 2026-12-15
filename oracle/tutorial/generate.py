"""Run the original Tutorial Island start and skip (content/region/misc/tutisland: TutorialStage, TutorialDialogs,
TutorialLoginCheck, SkippyNPC, SkipTutorialDialogue, TutorialMagicTutorDialogue, CharacterDesign and
CharacterDesignInterface) on JDK 11 over the dialogue content kit (oracle/content-kit, with the listener kit) and record
what they do (docs/tutorial-island.md).

The sources are compiled unchanged. The oracle's own stand-ins and actions live here, not in the kit, so no other port
compiles, loads or hashes them:

- stand-ins/ (new classes, or replacing a kit or dialogue-dsl stand-in of the same path);
- PATCHES of kit and dialogue-dsl stand-ins, applied in this build only;
- ops/: this oracle's actions.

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
RUN = 'runs/tutorial-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The listener kit (for its used_kit) and the dialogue kit it loads.
listener = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
dialogue = listener.dialogue
cases = load('tutorial_cases', HERE / 'cases.py')
dsl, c, rel = dialogue.dsl, dialogue.c, dialogue.rel
KIT = dialogue.KIT

SOURCES = [
    'content/region/misc/tutisland/handlers/TutorialStage.kt',
    'content/region/misc/tutisland/handlers/TutorialDialogs.kt',
    'content/region/misc/tutisland/handlers/TutorialLoginCheck.kt',
    'content/region/misc/tutisland/handlers/SkippyNPC.java',
    'content/region/misc/tutisland/dialogue/SkipTutorialDialogue.kt',
    'content/region/misc/tutisland/dialogue/TutorialMagicTutorDialogue.kt',
    'content/region/misc/tutisland/handlers/iface/CharacterDesign.java',
    'content/global/handlers/iface/CharacterDesignInterface.java',
    'core/api/LoginListener.kt',
    'core/api/ApiExtensions.kt',
]

# (stand-in path, the one text it must contain, its replacement): kit and dialogue-dsl stand-ins patched in this build.
# A replacement's ORIGINAL_METHOD markers are filled from the pinned source as a kit stand-in's are.
SHARED_VARS = '@JvmOverloads\nfun setVarp(player: Player, varpIndex: Int, value: Int, save: Boolean = false) {\n    oracle.Rec.emit("setVarp", player.oid, varpIndex, value, save)\n    oracle.Oracle.setKitVar("varps", varpIndex, value)\n}\n\n@JvmOverloads\nfun setVarbit(player: Player, varbitId: Int, value: Int, save: Boolean = false) {\n    oracle.Rec.emit("setVarbit", player.oid, varbitId, value, save)\n    oracle.Oracle.setKitVar("varbits", varbitId, value)\n}\n\n'

PATCHES = [
    ('core/game/node/entity/player/Player.java',
     ' public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}\n',
     ' public boolean sendChat(String s){Rec.emit("sendChat",oid,s);return true;}\n'
     ' // The tutorial oracle\'s members (oracle/tutorial/generate.py): what Tutorial Island\'s classes reach on a player.\n'
     ' private core.game.node.entity.player.link.appearance.Appearance tAppearance;private Object tExtension;\n'
     ' public core.game.node.entity.player.link.appearance.Appearance getAppearance(){if(tAppearance==null)tAppearance=new core.game.node.entity.player.link.appearance.Appearance(oid);return tAppearance;}\n'
     ' public core.game.node.entity.lock.ActionLocks getLocks(){return new core.game.node.entity.lock.ActionLocks(oid);}\n'
     ' public core.game.node.entity.player.link.Settings getSettings(){return new core.game.node.entity.player.link.Settings(oid);}\n'
     ' public core.game.system.communication.CommunicationInfo getCommunication(){return new core.game.system.communication.CommunicationInfo(oid);}\n'
     ' public core.game.node.entity.player.link.HintIconManager getHintIconManager(){return new core.game.node.entity.player.link.HintIconManager(oid);}\n'
     ' public core.game.node.entity.player.link.SpellBookManager getSpellBookManager(){return new core.game.node.entity.player.link.SpellBookManager();}\n'
     ' /** getName(): recorded "name"; the username. */\n'
     ' public String getName(){Rec.emit("name",oid);return getUsernameRaw();}\n'
     ' private String getUsernameRaw(){return "Player"+oid;}\n'
     ' /** isArtificial(): recorded, answered by the case\'s "artificial". */\n'
     ' public boolean isArtificial(){Rec.emit("isArtificial",oid);return oracle.Oracle.worldFlag("artificial");}\n'
     ' public void unlock(){Rec.emit("unlock",oid);}\n'
     ' public void lock(){Rec.emit("lockPlayer",oid);}\n'
     ' /** getExtension/addExtension: recorded with the class\'s simple name; the one extension kept (none at first). */\n'
     ' @SuppressWarnings("unchecked") public <T> T getExtension(Class<?> c){Rec.emit("getExtension",oid,c.getSimpleName());return (T)tExtension;}\n'
     ' public void addExtension(Class<?> c,Object o){Rec.emit("addExtension",oid,c.getSimpleName());tExtension=o;}\n'),
    ('core/game/node/entity/player/link/InterfaceManager.java',
     ' public Component rawChatbox(){return chatbox;}\n',
     ' public Component rawChatbox(){return chatbox;}\n'
     ' // The tutorial oracle\'s members: tabs, the main interface (openComponent, close) and the viewed tab.\n'
     ' static Object tab(Component c){return c==null?null:c instanceof core.game.node.entity.combat.equipment.WeaponInterface?"WeaponInterface":(Object)c.rawId();}\n'
     ' public void openTab(Component c){Rec.emit("openTab",oid,tab(c));}\n'
     ' public void removeTabs(int... tabs){java.util.List<Integer> l=new java.util.ArrayList<>();for(int t:tabs)l.add(t);Rec.emit("removeTabs",oid,l);}\n'
     ' /** getTabs(): the original\\\'s array of 15 slots (never empty). */\n'
     ' public Component[] getTabs(){Rec.emit("tabs",oid);return new Component[15];}\n'
     ' public void restoreTabs(){Rec.emit("restoreTabs",oid);}\n'
     ' public void setViewedTab(int i){Rec.emit("setViewedTab",oid,i);}\n'
     ' public Component openComponent(int id){Rec.emit("openComponent",oid,id);return new Component(id);}\n'
     ' public boolean close(){Rec.emit("closeInterface",oid);return true;}\n'),
    ('core/game/node/entity/skill/Skills.java',
     ' public int getMasteredSkills()',
     ' /** getTotalLevel(): recorded "totalLevel", the case\'s "totalLevel" (33, a new character\'s, when absent). */\n'
     ' public int getTotalLevel(){Rec.emit("totalLevel",oid);return oracle.Oracle.worldInt("totalLevel",33);}\n'
     ' private double tRate=1.0;\n'
     ' public double getExperienceMultiplier(){Rec.emit("experienceMultiplier",oid);return tRate;}\n'
     ' public void setExperienceMultiplier(double v){Rec.emit("setExperienceMultiplier",oid,v);tRate=v;}\n'
     ' public int getMasteredSkills()'),
    ('core/game/container/Container.java',
     ' public int freeSlots()',
     ' /** itemCount(): recorded with the kind, the case\'s "itemCounts"[kind], else the model\'s slots taken. */\n'
     ' public int itemCount(){Rec.emit("itemCount",kind);Object v=oracle.Oracle.mapValue("itemCounts",kind);if(v!=null)return Rec.n(v);\n'
     '  int n=0;for(Map.Entry<Integer,Integer> e:items.entrySet())n+=bank()||stackable(e.getKey())?1:e.getValue();return n;}\n'
     ' public void clear(){Rec.emit("clear",kind);items.clear();}\n'
     ' /** add(items...): recorded "addAll" with the kind and each [id, amount]; answers true, storing nothing. */\n'
     ' public boolean add(Item... all){List<Object> l=new ArrayList<>();for(Item i:all)l.add(Arrays.asList(i.getId(),i.getAmount()));Rec.emit("addAll",kind,l);return true;}\n'
     ' public int freeSlots()'),
    ('core/ServerConstants.kt',
     '        @JvmStatic\n        val SERVER_NAME: String\n',
     '        // The tutorial oracle\'s flags, read from the case world ("xpRates", "ironman" as a flag, "rules").\n'
     '        @JvmStatic\n        val XP_RATES: Boolean\n            get() = oracle.Oracle.worldFlag("xpRates")\n'
     '        @JvmStatic\n        val IRONMAN: Boolean\n            get() = oracle.Oracle.worldFlag("ironmanOption")\n'
     '        @JvmStatic\n        val RULES_AND_INFO_ENABLED: Boolean\n            get() = oracle.Oracle.worldFlag("rules")\n'
     '        @JvmStatic\n        val SERVER_NAME: String\n'),
    ('core/game/world/map/Location.java',
     ' public static Location create(int x,int y,int z){return new Location(x,y,z);}\n',
     ' public static Location create(int x,int y,int z){return new Location(x,y,z);}\n'
     ' /** Location.create(x, y): plane 0. */\n'
     ' public static Location create(int x,int y){return new Location(x,y,0);}\n'),
    ('core/game/node/entity/player/link/SpellBookManager.java',
     'public class SpellBookManager {\n',
     'public class SpellBookManager {\n'
     ' /** getSpellBook(): recorded "spellBook", the case\'s "spellBook" (192, the modern book\'s interface, when absent). */\n'
     ' public int getSpellBook(){oracle.Rec.emit("spellBook");return oracle.Oracle.worldInt("spellBook",192);}\n'),
    ('core/game/node/entity/npc/AbstractNPC.java',
     ' public core.plugin.Plugin<Object> newInstance(Object arg){return this;}\n',
     ' public core.plugin.Plugin<Object> newInstance(Object arg){return this;}\n'
     ' /** NPC.tick(): the base tick, recorded "baseTick" (SkippyNPC overrides it without calling it). */\n'
     ' public void tick(){oracle.Rec.emit("baseTick");}\n'),
    # Java content (CharacterDesign) reaches setVarp/setVarbit through `import static core.api.ContentAPIKt.*`, as in
    # the original, where every ContentAPI function is in ContentAPIKt: here the kit's two (unchanged) move from
    # ContentAPIShared.kt to the end of ContentAPI.kt, whose class is ContentAPIKt.
    ('core/api/ContentAPIShared.kt',
     SHARED_VARS,
     ''),
    ('core/api/ContentAPI.kt',
     '\nprivate class ContentAPI',
     '\n' + SHARED_VARS + 'private class ContentAPI'),
    ('core/game/component/ComponentDefinition.java',
     ' public ComponentPlugin getPlugin(){return plugin;}\n',
     ' public ComponentPlugin getPlugin(){return plugin;}\n'
     ' /** put(id, plugin) (CharacterDesignInterface\'s newInstance): forId(id).setPlugin(plugin), as the original. */\n'
     ' public static void put(int id,ComponentPlugin plugin){forId(id).setPlugin(plugin);}\n'),
]


class TutorialKit(listener.ListenerKit):
    """The listener kit (the dialogue kit with the listener stand-ins, actions and helper) with this oracle's stand-ins,
    patches and actions (each recorded at its own path)."""

    def __init__(self, unchanged=()):
        super().__init__(unchanged)
        texts, deps = self.read_stand_ins(HERE / 'stand-ins')
        for name, text in texts.items():
            self.stand_ins[name], self.deps[name] = text, deps[name]
            self.paths[name] = rel(HERE / 'stand-ins' / name)
        self.patched = {}
        self.stand_ins = {name: self.patch(name, text) for name, text in self.stand_ins.items()}
        for path in sorted((HERE / 'ops').glob('*.java')):
            text, digest = dialogue.quiet(path)
            label = f'case"{path.stem}":'
            body = text.strip()
            if path.stem in self.ops or not body.startswith(label) or len(re.findall(r'\bcase\s*"', text)) != 1 \
                    or re.search(r'\bdefault\s*:', text) or not body[len(label):].lstrip().startswith('{') or not body.endswith('}'):
                raise RuntimeError(f'tutorial ops/{path.name} must be the one action `{label}{{...}}` of a name no kit action has')
            self.files[rel(path)] = digest
            self.ops[path.stem] = (f'   {label}if(true){body[len(label):].strip()}'
                                   f'throw new AssertionError("tutorial action {path.stem} completed without returning");\n')
            self.op_paths[path.stem] = rel(path)

    def patch(self, name, text):
        for patched, old, new in PATCHES:
            if name == patched:
                if text.count(old) != 1:
                    raise RuntimeError(f'the stand-in {name} changed: the tutorial patch {old!r} no longer applies')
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
                raise RuntimeError(f'tutorial patches matched no stand-in: {sorted(missing)}')
            return out
        return bundles


SCOPE = (
    'Tutorial Island\'s start and its skip, as shipped: TutorialLoginCheck.login (complete, the stage-0 account with a '
    'total level over 33 or items marked complete, otherwise the 2-tick pulse that loads the stage), TutorialStage.load '
    'at every stage 0 to 71 and past it, at login (the six receivers and TutorialDialogPreserver hooked, the progress '
    'overlay) and not, with hideTabs, updateProgressBar, removeHintIcon and both registerHintIcon overloads, the '
    'stage-0 task, the stage-32 pulse and the stage-45 task; sendStageDialog of every stage (the server name, he/she, '
    'stage 14\'s second message) and TutorialDialogPreserver.process; CharacterDesign.open and handleButtons (every '
    'look, colour, gender, mouse, randomize and confirm button, artificial players); SkippyNPC.tick; '
    'SkipTutorialDialogue; TutorialMagicTutorDialogue\'s listener and TutorialMagicTutorDialogueFile (stages 67 to 71, '
    'the inauthentic XP-rate and ironman options, the leave with the default clan and the rules). Recorded on the '
    'listener kit with this oracle\'s stand-ins of the members they call (oracle/tutorial/stand-ins and the patches '
    'here). Not recorded: the six TutorialEventReceivers bodies, TutorialListeners and the other instructors\' '
    'dialogues (stand-ins only), CharacterDesign.reopen, CharacterDesignInterface (ported as a global handler), and '
    'the kit ContentAPI.setAttribute\'s storing of a "/save:" key under that key.'
)


def used_kit(kit, rows, loaded):
    """listener.used_kit over this kit (the kit actions and stand-ins the corpus uses, every helper), plus every file of
    this oracle's own (its stand-ins and actions), used or not."""
    listener.used_kit(kit, rows, loaded)
    for path in sorted(HERE.rglob('*')):
        if path.is_file() and path.suffix in ('.java', '.kt') and rel(path) in kit.files:
            c.SOURCES[rel(path)] = kit.files[rel(path)]
    for name, deps in kit.deps.items():
        if kit.paths.get(name, '').startswith('oracle/tutorial/'):
            c.SOURCES.update(deps)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--java-home', type=pathlib.Path)
    args = parser.parse_args()
    c.JAVA_HOME = args.java_home or (pathlib.Path(os.environ['RS09_ORACLE_JAVA_HOME']) if 'RS09_ORACLE_JAVA_HOME' in os.environ else None)
    topic = 'tutorial'
    fixtures = ROOT / 'fixtures' / topic
    dsl.RUN = ROOT / RUN
    extra = listener.LISTENER_UNCHANGED + list(SOURCES)
    dsl.UNCHANGED = list(dsl.UNCHANGED) + [name for name in extra if name not in dsl.UNCHANGED]
    kit = TutorialKit(extra)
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
        format=1, kit='tutorial', upstream=lock, sources=dict(sorted(c.SOURCES.items())), caseCount=len(rows),
        fixtureSha256=hashlib.sha256(data).hexdigest(), coverage=coverage, sourceHashAlgorithm='sha256, CR removed', kotlinCompiler='1.8.20',
        locale='en-US', content=list(SOURCES),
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
