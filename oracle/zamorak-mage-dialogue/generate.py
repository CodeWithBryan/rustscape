"""Run the original ZamorakMageDialogue (content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/zamorak-mage-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('zamorak_mage_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java',
    'content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ZamorakMageDialogue, RuneMysteries, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on '
    'JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s overlay '
    '(oracle/zamorak-mage-dialogue/stand-ins: the quest kit\'s overlay copied, plus Player.hasItem, recorded). '
    "RuneMysteries is registered through ClassScanner's QUEST branch; registration of the dialogue is ClassScanner's "
    'DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover Rune Mysteries not complete, '
    'the Edgeville and wilderness mages at each varp 492 stage, the Varrock mage\'s whole Enter the Abyss chain '
    '(stage 1 with every option, the scrying orb handed out and lost, the charged orb handed in, the reward at stage 3 '
    'with and without room, the stage 4 questions), with failure sweeps. Not the orb\'s charging (EssenceTeleport, '
    'world::runecrafting\'s corpus), packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('zamorak-mage-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
