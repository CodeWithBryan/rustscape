"""Run the original ManorFountainDialogue (content/region/misthalin/draynor/handlers/ManorFountainDialogue.java) with
DraynorManorPlugin, ErnestTheChickenPlugin (its LeverZone) and FishfoodPlugin on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with
Ernest the Chicken's overlay (oracle/ernest-the-chicken/stand-ins), and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/manor-fountain-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('manor_fountain_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/draynor/handlers/ManorFountainDialogue.java',
    'content/region/misthalin/draynor/handlers/DraynorManorPlugin.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestTheChickenPlugin.java',
    'content/global/handlers/item/withitem/FishfoodPlugin.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "ManorFountainDialogue with DraynorManorPlugin, ErnestTheChickenPlugin, FishfoodPlugin, ErnestTheChicken, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Ernest the Chicken's overlay (oracle/ernest-the-chicken/stand-ins: The Restless Ghost's copy of the quest kit's overlay, with the manor's members recorded: SceneryBuilder's replace with ticks, remove and add, Scenery.transform with a rotation, setCharge and setLocation, Pathfinder, DoorActionHandler.getSecondDoor, ImpactHandler.manualHit, the player's extensions, QuestData.getDraynorLevers, ContentAPI.handleAutowalkDoor and getLocation from the case; the kit's MapZone and ZoneBuilder stand-ins). The fountain's dialogue is registered by ClassScanner's DIALOGUE branch, the three handlers by their newInstance (registerOption); the scenery options are the sceneryOption action, the item uses the useItem action, LeverZone's enter and leave the zone action and the pulses (the Pulser's and the pulse manager's) the pulse action. The cases cover the fountain (piranhas alive: the hit; dead: the gauge, a full inventory; taken and held: dead fish), the manor's front doors from either side, the locked door with and without the key, the ladders, the compost heap (no spade; the key found, already held, a full inventory), the bookcases and the lever (each side, the objects gone, every pulse step), the squeeze-through wall, the six levers' pull and inspect, the basement doors' walk at every tile and elsewhere (with and without a second door), LeverZone's enter and leave over saved levers, the lever and door configs for every lever combination, and every FishFoodUses pair (held, missing, the wrong pair), with failure sweeps. Not packet bytes, real interfaces, scenery or definitions, the walks themselves, or a live session."
)

if __name__ == '__main__':
    kit.main('manor-fountain-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/ernest-the-chicken/stand-ins')
