"""Run the original DeathPlateauInteractionListener (content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateauInteractionListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/death-plateau-interaction-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('death_plateau_interaction_listener_cases', HERE / 'cases.py')

# The quest kit's overlay InterfaceManager already has open(Component) (recorded "openComponent"): the listener kit's
# patch adding one (recorded "openInterface") is not applied to this build.
kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
# The quest kit's ContentAPI has anyInEquipment (Peer the Seer's), which the listener kit's ContentAPIDoors.kt also
# has: this build drops the quest kit's copy, so the member is defined once (the listener kit's).
_kit_patch = kit.patch


def _patch(name, text):
    text = _kit_patch(name, text)
    if name == 'core/api/ContentAPI.kt':
        # the original text the marker inserted: the member up to its closing brace
        at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
        if at >= 0:
            text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
    return text


kit.patch = _patch

# This port's own stand-ins (stand-ins/: a Node with the original's casts) on top of the quest kit's overlay: each
# replaces the overlay file of its path in this build only, recorded in this port's provenance at its own path, so the
# quest kit's other corpora are not affected.
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'


class Kit(kit.ListenerKit):
    def __init__(self, unchanged=(), overlay=None):
        super().__init__(unchanged, overlay)
        own, deps = self.read_stand_ins(OWN)
        for name, text in own.items():
            if name not in self.overlay:
                raise RuntimeError(f'{name} replaces no quest kit overlay file')
            del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
            self.overlay[name] = text
            kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
            kit.c.SOURCES.update(deps[name])


kit.ListenerKit = Kit

SOURCES = [
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateauInteractionListener.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateauDoorDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/IOUNoteDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/SecretWayLocation.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DiceGameInterfaceListener.kt',
    'core/game/interaction/InterfaceListener.kt',
    'core/game/interaction/InterfaceListeners.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'DeathPlateauInteractionListener, DeathPlateauDoorDialogueFile, IOUNoteDialogueFile, SecretWayLocation, '
    'DiceGameInterfaceListener, InterfaceListener.kt, InterfaceListeners.kt, DeathPlateau, '
    'Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 '
    'over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins, DeathPlateau registered through '
    "ClassScanner's QUEST branch) and this port's Node (the original's casts). The listener kit's InteractionListeners.run "
    '(recorded "listen.run", the ITEM lambda invoked), getScenery (answered from the case scenery), produceGroundItem '
    '(original text over the recording GroundItemManager.create), GroundItemManager.get (answered from the case ground '
    "items: a ball produced in the case is not added to them), and the mapArea action (MapArea's defineAreaBorders, "
    'areaEnter and areaLeave over a ZoneBorders stand-in), the iface action (defineInterfaceListeners, then '
    "InterfaceListeners' runOpen, runClose and run on a new Component) and the kit's pulse action (one pulse() of a pulse "
    "the quest kit's Pulser kept from submitWorldPulse). The cases cover the registration (twice, and each handler before "
    "it), Harold's door from its three knocking tiles and five others (the knock, Harold's line, the walk through the door "
    'getScenery finds or a null door), Tenzing\'s first door and the chicken pen at ten stages and another of his doors, the '
    'IOU read at six stages (the combination found and read at 15 and 16, the IOU kept, twice, the quest unregistered), '
    'the combination read, each ball on each mechanism, the order check at stages 15, 16, 17 and 19 with each ball '
    'missing, two swapped and the green one off its plate, the large door at six stages, and SecretWayLocation\'s borders '
    'and a player entering at five stages (stage 25: the line and stage 26), twice, an NPC and a leave, and the dice game '
    "opened with seventeen stakes and six rolls (Kotlin's (1..5).random() from the case's draws, ties re-rolled), each "
    "roll pulse ticked through and past its end, the player's roll, the close button without a callback, another button, "
    'the close listener and the rolls before opening, with failure sweeps. Not walking through doors, ground item visibility, the interface itself, packet bytes or a live session.'
)

if __name__ == '__main__':
    kit.main('death-plateau-interaction-listener', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
