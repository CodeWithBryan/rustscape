"""Run the original CabinBoyJenkins (content/region/misthalin/varrock/quest/dragonslayer/CabinBoyJenkins.java) on JDK 11 with the original
DragonSlayer quest class over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. Jenkins, the Lady Lumbridge's cabin boy (docs/dragon-slayer.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/cabin-boy-jenkins-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('cabin_boy_jenkins_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/dragonslayer/CabinBoyJenkins.java',
    'content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'CabinBoyJenkins, DragonSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(ContentAPI's getQuestStage the original text). Registration of the dialogue is ClassScanner's DIALOGUE branch; "
    'talking is DialogueInterpreter.open(6085, npc). The cases cover stage 20 to its end, 30 and 40 (Ned speaking '
    'as 918), a stage with no branch (nothing sent), an unregistered quest and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('cabin-boy-jenkins', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
