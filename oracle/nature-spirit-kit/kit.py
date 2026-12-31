"""The listener kit (oracle/content-kit/listener.py) over the quest kit's overlay (oracle/quest-kit/stand-ins), as the
Nature Spirit ports build it: NatureSpiritQuest registered through ClassScanner's QUEST branch, and this folder's
stand-ins (stand-ins/) added on top: ContentAPI's lock, unlock and submitIndividualPulse as original text and a
recording spawnProjectile and playAudio (core/api/ContentAPINatureSpirit.kt), NSUtils' members the dialogues call as
original text, and a compile-only MortMyreGhastNPC. Each own stand-in replaces the overlay file of its path, or adds a
file no other build has, in these builds only (recorded in each port's provenance at its own path).

Patches of shared stand-ins, applied here only: the overlay Player's `lock()` (Entity.lock(): `locks.lock()`, no
duration) is recorded "lockAll" instead of failing and it gains a compile-only `teleport(Location)` (CompleteSpellPulse's, a
pulse no case runs), and its tile starts at the case's "at" ([x, y, z], as the native model reads it; Lumbridge
without one); the overlay Location gains Location.kt's `equals(x, y, z)` (the
packed hash's comparison: here the three fields, as its `equals(Object)` already compares them) and a
`getSurroundingTiles()` whose list is empty (only the sickle's blessing pulse reads it, and no case runs that pulse);
the kit Pulse and the overlay NPC gain a compile-only `stop()` and `getOriginalId()` (members of pulses no case runs).

`load()` returns the listener kit module with the class patched; the port's generate.py calls its `main`.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'

# The quest framework's sources, replacing the dialogue-dsl stand-ins of the same paths, and the quest class.
QUEST_SOURCES = [
    'content/region/morytania/quest/naturespirit/NatureSpiritQuest.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
# Every Nature Spirit source with a dialogue: each build compiles them all (NSListeners.kt holds two of the files).
DIALOGUE_SOURCES = [
    'content/region/morytania/quest/naturespirit/NatureSpiritDialogue.kt',
    'content/region/morytania/quest/naturespirit/NSTarlockDialogue.kt',
    'content/region/morytania/quest/naturespirit/NSDrezelDialogue.kt',
]

PLAYER_AT = ' public Location rawLocation=new Location(3222,3218,0);\n'
PLAYER_AT_CASE = (' public Location rawLocation=caseAt();\n'
                  ' private static Location caseAt(){Object a=oracle.Oracle.worldValue("at");if(!(a instanceof java.util.List))'
                  'return new Location(3222,3218,0);java.util.List l=(java.util.List)a;'
                  'return new Location(Rec.n(l.get(0)),Rec.n(l.get(1)),Rec.n(l.get(2)));}\n')
PLAYER_LOCK = ' public void lock(){throw new UnsupportedOperationException("Entity.lock()");}\n'
PLAYER_LOCK_RECORDED = (' public void lock(){Rec.emit("lockAll",oid);}\n'
                        ' public void teleport(core.game.world.map.Location l){throw new IllegalStateException('
                        '"Entity.teleport is compile-only here");}\n')
LOCATION = 'core/game/world/map/Location.java'
LOCATION_ANCHOR = ' @Override public int hashCode(){return z<<30|x<<15|y;}\n'
PULSE = 'core/game/system/task/Pulse.java'
PULSE_ANCHOR = ' public abstract boolean pulse();\n'
PULSE_ADDED = ' public void stop(){throw new IllegalStateException("Pulse.stop is compile-only here");}\n'
NPC = 'core/game/node/entity/npc/NPC.java'
NPC_ANCHOR = ' public void init(){Rec.emit("npcInit",oid,rawId);}\n'
NPC_ADDED = ' public int getOriginalId(){throw new IllegalStateException("NPC.getOriginalId is compile-only here");}\n'
LOCATION_ADDED = (' public boolean equals(int x,int y,int z){return this.x==x&&this.y==y&&this.z==z;}\n'
                  ' public java.util.ArrayList<Location> getSurroundingTiles(){return new java.util.ArrayList<>();}\n')


def _once(text, old, new, what):
    if text.count(old) != 1:
        raise RuntimeError(f'{what} changed: the Nature Spirit patch no longer applies')
    return text.replace(old, new)


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load():
    kit = _load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
    # As the Horror from the Deep builds: the overlay's InterfaceManager already has open(Component), and the quest
    # kit's anyInEquipment is dropped for the listener kit's copy.
    kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
    kit_patch = kit.patch

    def patch(name, text):
        text = kit_patch(name, text)
        if name == 'core/api/ContentAPI.kt':
            at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
            if at >= 0:
                text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
        if name == PULSE:
            text = _once(text, PULSE_ANCHOR, PULSE_ANCHOR + PULSE_ADDED, 'the content kit Pulse')
        return text

    kit.patch = patch
    base = kit.ListenerKit

    class Kit(base):
        def __init__(self, unchanged=(), overlay=None):
            super().__init__(unchanged, overlay)
            player = 'core/game/node/entity/player/Player.java'
            self.overlay[player] = _once(self.overlay[player], PLAYER_LOCK, PLAYER_LOCK_RECORDED, 'the quest kit Player')
            self.overlay[player] = _once(self.overlay[player], PLAYER_AT, PLAYER_AT_CASE, 'the quest kit Player')
            self.overlay[LOCATION] = _once(self.overlay[LOCATION], LOCATION_ANCHOR, LOCATION_ANCHOR + LOCATION_ADDED,
                                           'the quest kit Location')
            self.overlay[NPC] = _once(self.overlay[NPC], NPC_ANCHOR, NPC_ANCHOR + NPC_ADDED, 'the quest kit NPC')
            own, deps = self.read_stand_ins(OWN)
            for name, text in own.items():
                if name in self.overlay:
                    del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
                    self.overlay[name] = text
                    kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
                    kit.c.SOURCES.update(deps[name])
                else:
                    self.stand_ins[name], self.deps[name] = text, deps[name]
                    self.paths[name] = kit.rel(OWN / name)

    kit.ListenerKit = Kit
    return kit
