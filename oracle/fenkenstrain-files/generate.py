"""Run the original Creature of Fenkenstrain dialogue files (content/region/morytania/quest/creatureoffenkenstrain:
BookcaseDialogueFile.kt's BookcaseWestDialogueFile and BookcaseEastDialogueFile with ChimneySweepingOnABudgetBook,
RoavarDialogueFile.kt and GardenerGhostDialogue.kt's GardenerGhostDialogueFile) on JDK 11 over the listener kit
(oracle/content-kit/listener.py) with the quest kit's overlay (oracle/quest-kit/stand-ins: CreatureOfFenkenstrain
registered through ClassScanner's QUEST branch) and this folder's stand-ins (stand-ins/: BookInterface with a recorded
pageSetup and the original PageSet, Page and BookLine; a compile-only GardenerGhostNPC), and record what they do.
Files a live-only listener (CreatureOfFenkenstrainListeners, GardenerGhostDialogue) opens: the cases open each with
the listener kit's openFileArgs.

Patches of shared stand-ins, applied in this build only: the overlay Location gains a compile-only
`withinDistance(Location, Int)` and `deriveDirection(Location)` (GardenerGhostDialogue's handle, which casts its NPC
to GardenerGhostNPC first and never reaches them here); the overlay Container gains `containsAtLeastOneItem(int)`
(the gardener's amulet check: recorded "containsAtLeastOneItem" with the kind and the id, answered by the held
amount, which is the original loop's answer over the case's containers), and the overlay ContentAPI gains
`sendDialogueOptions` as original text. ApiExtensions.kt (`IntProgression.toIntArray`) is compiled unchanged.

The sources are compiled unchanged on top of the dialogue kit build. Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/fenkenstrain-files-oracle'  # where the kit builds (tools/run_oracles.py reads this name)
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('fenkenstrain_files_cases', HERE / 'cases.py')

LOCATION = 'core/game/world/map/Location.java'
LOCATION_ANCHOR = ' @Override public int hashCode(){return z<<30|x<<15|y;}\n'
CONTAINER = 'core/game/container/Container.java'
CONTAINER_ANCHOR = ' public int getAmount(int id){Rec.emit("getAmount",kind,id);return held(id);}\n'
CONTAINER_ADDED = (' public boolean containsAtLeastOneItem(int itemId){Rec.emit("containsAtLeastOneItem",kind,itemId);'
                   'return held(itemId)>0;}\n')
API = 'core/api/ContentAPI.kt'
API_ADDED = ('\n/* ORIGINAL_METHOD core/api/ContentAPI.kt :: fun sendDialogueOptions(player: Player, title: String, '
             'vararg options: String) { */\n')
LOCATION_ADDED = (' public boolean withinDistance(Location other,int dist){throw new IllegalStateException('
                  '"Location.withinDistance is compile-only here");}\n'
                  ' public Direction deriveDirection(Location other){throw new IllegalStateException('
                  '"Location.deriveDirection is compile-only here");}\n')


def _once(text, old, new, what):
    if text.count(old) != 1:
        raise RuntimeError(f'{what} changed: the fenkenstrain-files patch no longer applies')
    return text.replace(old, new)


# As the Nature Spirit builds (oracle/nature-spirit-kit): the overlay's InterfaceManager already has open(Component),
# and the quest kit's anyInEquipment is dropped for the listener kit's copy.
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
        self.overlay[LOCATION] = _once(self.overlay[LOCATION], LOCATION_ANCHOR, LOCATION_ANCHOR + LOCATION_ADDED,
                                       'the quest kit Location')
        self.overlay[CONTAINER] = _once(self.overlay[CONTAINER], CONTAINER_ANCHOR, CONTAINER_ANCHOR + CONTAINER_ADDED,
                                        'the quest kit Container')
        api_deps = {}
        self.overlay[API] = self.overlay[API] + self.insert_original(API_ADDED, api_deps)
        kit.c.SOURCES.update(api_deps)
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

PKG = 'content/region/morytania/quest/creatureoffenkenstrain/'
SOURCES = [
    PKG + 'BookcaseDialogueFile.kt',
    PKG + 'RoavarDialogueFile.kt',
    PKG + 'GardenerGhostDialogue.kt',
    PKG + 'CreatureOfFenkenstrain.kt',
    'core/api/ApiExtensions.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('fenkenstrain-files', SOURCES, cases, SCOPE, __doc__, overlay=QUEST_OVERLAY)
