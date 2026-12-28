"""Run the original HettyDialogue (content/region/asgarnia/rimmington/dialogue/HettyDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/hetty-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('hetty_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class and
# the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/rimmington/dialogue/HettyDialogue.kt',
    'content/region/asgarnia/rimmington/quest/witchpotion/HettyWitchsPotionDialogue.kt',
    'content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotion.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'HettyDialogue and HettyWitchsPotionDialogue with WitchsPotion, Quests, Quest, QuestRepository and Requirement.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest '
    "kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering WitchsPotion "
    "through ClassScanner's QUEST branch). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover the greeting before the quest and both topics, the offer '
    '(accepted, declined, the magic question with its three answers and the dark arts), the Witch\'s Potion file at '
    'stage 0 (startQuest, setQuestStage 20), at 20 (none, some or all of the four ingredients held; the ingredients '
    'removed and setQuestStage 40, or a removal failing), at 40, at a stage without its own branch, the greeting after '
    'the quest, the quest unregistered and a null NPC, with failure sweeps. Not packet bytes, real interfaces or '
    'definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('hetty-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
