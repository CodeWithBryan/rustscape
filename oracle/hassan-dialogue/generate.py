"""Run the original HassanDialogue (content/region/desert/alkharid/dialogue/HassanDialogue.java) on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py)
with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it does. Hassan, who starts and finishes the quest. Prince Ali Rescue
(docs/prince-ali-rescue.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/hassan-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('hassan_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the framework sources
# replacing the dialogue-dsl stand-ins. PrinceAliRescue itself is not compiled here: its constructor values are the
# case's questDefinitions (a base-only quest), and its own members are the quests corpus's (oracle/quests).
SOURCES = [
    'content/region/desert/alkharid/dialogue/HassanDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'HassanDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, with PRINCE_ALI_RESCUE registered "
    'from its constructor values as a base-only quest). '
    "Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    'The cases cover Hassan at every stage band (0: the three topics, the quest started, the water given or dropped; 10; 20 to 50; 60: the finish through the base Quest.finish with its reward screen; 100; another stage), the quest unregistered and a null NPC, with failure sweeps. '
    "Not PrinceAliRescue's own members (the quests corpus), packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('hassan-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
