"""Run the original FredTheFarmerDialogue (content/region/misthalin/lumbridge/dialogue/FredTheFarmerDialogue.kt) and
the Sheep Shearer file it opens (SSFredTheFarmerDialogue) with the original SheepShearer quest class on JDK 11 over the
dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and
record what it does. Sheep Shearer (docs/sheep-shearer.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/fred-the-farmer-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('fred_the_farmer_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class and
# the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/lumbridge/dialogue/FredTheFarmerDialogue.kt',
    'content/region/misthalin/lumbridge/quest/sheepshearer/SSFredTheFarmerDialogue.kt',
    'content/region/misthalin/lumbridge/quest/sheepshearer/SheepShearer.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'FredTheFarmerDialogue and SSFredTheFarmerDialogue with SheepShearer, Quests, Quest, QuestRepository and '
    'Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit '
    "with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, "
    "registering SheepShearer through ClassScanner's QUEST branch). Registration of the dialogue is ClassScanner's "
    'DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the greeting and its three topics '
    '(the quest topic only before the quest), the Sheep Shearer file at stage 0 (the offer, the Thing, declined, '
    'accepted with startQuest, then the shearing and spinning advice with the shears held or not), at stage 10 (the '
    'penguin sheep sheared or not and the Thing explained, the wool asked after with balls, wool or nothing held, the '
    'balls delivered through SheepShearer.deliverBallsOfWool with the saved count, the removal failing, and the last '
    'of them: setQuestStage 90), at 90 (finishQuest: the reward screen, the Crafting experience, the coins added or '
    'dropped, the two attributes removed) and at a stage without its own branch, the quest unregistered, a null NPC, '
    'with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('fred-the-farmer-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
