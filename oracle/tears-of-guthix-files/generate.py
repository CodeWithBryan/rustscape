"""Run the original Tears of Guthix listeners and dialogue (content/region/misthalin/lumbridge/quest/tearsofguthix:
JunaDialogue.kt's JunaDialogue and JunaDialogueFile, TearsOfGuthixListeners.kt) on JDK 11 over the listener kit
(oracle/content-kit/listener.py) with the quest kit's overlay (oracle/quest-kit/stand-ins: TearsOfGuthix registered
through ClassScanner's QUEST branch) and this folder's stand-ins (stand-ins/: the quest package's System clock, a
recording TearsOfGuthixMinigame.startGame and LightCreatureBehavior.moveLightCreature, a recording ForceMovement.run),
and record what they do.

Patches of shared stand-ins, applied in this build only: the overlay Skills gains `getTotalXp()` (recorded "totalXp",
answered from the case's "totalXp", which it must give); the overlay Location gains `create(Location)` (unrecorded,
a copy, as the original's); the overlay Player gains `teleport(Location)` (recorded "teleport" with the player's oid and
the location: the light creature's "Into the Chasm"); the kit Animation gains `RESET` (the original's line); the overlay ContentAPI gains
`getItemFromEquipment` as original text (over the overlay equipment's get(slot), answered from the case's "worn") and
a recorded `forceMove` ("ContentAPI.forceMove" with the player's oid, both locations, both arrival ticks, the
direction's name or null and the animation; the callback is not run). EquipmentSlot.kt is compiled unchanged.

The sources are compiled unchanged on top of the dialogue kit build. Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/tears-of-guthix-files-oracle'  # where the kit builds (tools/run_oracles.py reads this name)
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('tears_of_guthix_files_cases', HERE / 'cases.py')

SKILLS = 'core/game/node/entity/skill/Skills.java'
SKILLS_ANCHOR = ' public void addExperience(int skill,double amount){Rec.emit("addExperience",oid,skill,amount);}\n'
SKILLS_ADDED = (' public int getTotalXp(){Rec.emit("totalXp",oid);Object v=oracle.Oracle.worldValue("totalXp");'
                'if(v==null)throw new IllegalStateException("the case has no totalXp");return Rec.n(v);}\n')
LOCATION = 'core/game/world/map/Location.java'
LOCATION_ANCHOR = ' public static Location create(int x,int y,int z){return new Location(x,y,z);}\n'
LOCATION_ADDED = ' public static Location create(Location l){return new Location(l.x,l.y,l.z);}\n'
ANIMATION = 'core/game/world/update/flag/context/Animation.java'
ANIMATION_ANCHOR = ' public static Animation create(int id){return new Animation(id);}\n'
ANIMATION_ADDED = ('/* ORIGINAL_LINE core/game/world/update/flag/context/Animation.java :: '
                   'public static final Animation RESET */\n')
PLAYER = 'core/game/node/entity/player/Player.java'
PLAYER_ANCHOR = ' public core.game.node.entity.skill.Skills getSkills(){return skills;}\n'
PLAYER_ADDED = (' public void teleport(Location location){Rec.emit("teleport",oid,location.x,location.y,location.z);}\n')
API = 'core/api/ContentAPI.kt'
API_ADDED = ('\n/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun getItemFromEquipment(player: Player, '
             'slot: EquipmentSlot): Item? { */\n'
             'fun forceMove(player: Player, start: Location, dest: Location, startArrive: Int, destArrive: Int, '
             'dir: core.game.world.map.Direction? = null, anim: Int = 819, callback: (() -> Unit)? = null) { '
             'Rec.emit("ContentAPI.forceMove", player.oid, listOf(start.x, start.y, start.z), '
             'listOf(dest.x, dest.y, dest.z), startArrive, destArrive, dir?.name, anim) }\n')


def _once(text, old, new, what):
    if text.count(old) != 1:
        raise RuntimeError(f'{what} changed: the tears-of-guthix-files patch no longer applies')
    return text.replace(old, new)


# As the Creature of Fenkenstrain files build (oracle/fenkenstrain-files): the overlay's InterfaceManager already
# has open(Component), and the quest kit's anyInEquipment is dropped for the listener kit's copy.
kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
_kit_patch = kit.patch


def _patch(name, text):
    text = _kit_patch(name, text)
    if name == 'core/api/ContentAPI.kt':
        at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
        if at >= 0:
            text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
    return text


kit.patch = _patch
_base = kit.ListenerKit


class Kit(_base):
    def __init__(self, unchanged=(), overlay=None):
        super().__init__(unchanged, overlay)
        self.overlay[SKILLS] = _once(self.overlay[SKILLS], SKILLS_ANCHOR, SKILLS_ANCHOR + SKILLS_ADDED,
                                     'the quest kit Skills')
        self.overlay[LOCATION] = _once(self.overlay[LOCATION], LOCATION_ANCHOR, LOCATION_ANCHOR + LOCATION_ADDED,
                                       'the quest kit Location')
        self.overlay[PLAYER] = _once(self.overlay[PLAYER], PLAYER_ANCHOR, PLAYER_ANCHOR + PLAYER_ADDED,
                                     'the quest kit Player')
        added = {}
        self.stand_ins[ANIMATION] = _once(self.stand_ins[ANIMATION], ANIMATION_ANCHOR,
                                          ANIMATION_ANCHOR + self.insert_original(ANIMATION_ADDED, added),
                                          'the kit Animation')
        self.overlay[API] = self.overlay[API] + self.insert_original(API_ADDED, added)
        kit.c.SOURCES.update(added)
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

PKG = 'content/region/misthalin/lumbridge/quest/tearsofguthix/'
SOURCES = [
    PKG + 'JunaDialogue.kt',
    PKG + 'TearsOfGuthixListeners.kt',
    PKG + 'TearsOfGuthix.kt',
    'core/api/EquipmentSlot.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('tears-of-guthix-files', SOURCES, cases, SCOPE, __doc__, overlay=QUEST_OVERLAY)
