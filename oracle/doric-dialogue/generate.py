"""Run the original DoricDialogue (content/region/asgarnia/falador/dialogue/DoricDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/doric-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('doric_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class and
# the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/falador/dialogue/DoricDialogue.kt',
    'content/region/asgarnia/falador/quest/doricsquest/DoricDoricsQuestDialogue.kt',
    'content/region/asgarnia/falador/quest/doricsquest/DoricsQuest.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'DoricDialogue (with its PDC cutscene class) and DoricDoricsQuestDialogue with DoricsQuest, Quests, Quest, '
    'QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the '
    "dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is "
    "the original, registering DoricsQuest through ClassScanner's QUEST branch), the kit's Cutscene (start() recorded, "
    "its stages not run) and its ContentAPI sendItemZoomOnInterface. Registration of the dialogue is ClassScanner's "
    'DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the greeting before the quest and '
    'its five topics (the rude one only until pre-dq:doric-calm, counting pre-dq:doric-angy-count to ten and then '
    'PDC(player).start(); the landscape and pre-dq:said-hi; the pickaxes with the server name), the Doric\'s Quest '
    'file for the anvils and the whetstone (declined; accepted: startQuest and the bronze pickaxe added unless held), '
    'the materials at stage 10 (none, some or all held; the removal succeeding: the item dialogue and finishQuest '
    'with its reward screen, Mining experience, coins and attribute; or failing), the advice, the greeting after the '
    'quest with and without pre-dq:said-hi (the Mining experience), the quest unregistered and a null NPC, with '
    'failure sweeps. Not the cutscene itself, packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('doric-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
