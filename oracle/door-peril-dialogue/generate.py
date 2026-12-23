"""Run the original DoorPerilDialogue (content/region/misthalin/quest/priestinperil/DoorPerilDialogue.java) and
PriestInPerilOptionPlugin, the option handler that opens it, on JDK 11 with the original PriestInPeril quest class over
the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins),
and record what they do. Priest in Peril (docs/priest-in-peril.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/door-peril-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('door_peril_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), the option handler, then the
# quest class and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/quest/priestinperil/DoorPerilDialogue.java',
    'content/region/misthalin/quest/priestinperil/PriestInPerilOptionPlugin.java',
    'content/region/misthalin/quest/priestinperil/PriestInPeril.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'DoorPerilDialogue, PriestInPerilOptionPlugin, PriestInPeril, Quests, Quest, QuestRepository and Requirement.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest '
    'kit overlay (oracle/quest-kit/stand-ins: the original QuestRepository registering PriestInPeril through '
    "ClassScanner's QUEST branch; recorded setVarp, the game attributes, openComponent, NPC.create, handleDoor, "
    'setTeleportLocation, handleImpact, the combat pulse\'s attack and stop). Registration of the dialogue is '
    "ClassScanner's DIALOGUE branch; of the option handler its OPTION_HANDLER branch (newInstance(null): the "
    'scenery and NPC definition handler puts). The option handler runs through the kit\'s `sceneryOption` (a '
    'Scenery of the id at a location, the handler stored under "option:NAME" in its definition) and `option` (the '
    "dog's attack) actions. The cases cover every registered scenery option at the quest's stage bands (the doors' "
    "locks and handleDoor, the knock that opens DoorPerilDialogue with the door, Drezel's talk-through, the trapdoor, "
    'ladders and barrier teleports, the well, the coffin, the seven monuments\' study screen with and without each '
    "attribute, and take-from's impact), the dog's attack at each band, an unregistered option and the knock's "
    'dialogue through every stage (11 set; the door at stage 13), with failure sweeps. '
    "Not packet bytes, real interfaces, definitions, doors, combat or a live session."
)

if __name__ == '__main__':
    kit.main('door-peril-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
