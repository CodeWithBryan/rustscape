"""Run the original LeelaDialogue (content/region/misthalin/draynor/dialogue/LeelaDialogue.java) on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py)
with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it does. Leela, the spy who plans the escape. Prince Ali Rescue
(docs/prince-ali-rescue.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/leela-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('leela_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the framework sources
# replacing the dialogue-dsl stand-ins. PrinceAliRescue itself is not compiled here: its constructor values are the
# case's questDefinitions (a base-only quest), and its own members are the quests corpus's (oracle/quests).
SOURCES = [
    'content/region/misthalin/draynor/dialogue/LeelaDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'LeelaDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, with PRINCE_ALI_RESCUE registered "
    'from its constructor values as a base-only quest). '
    "Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    'The cases cover Leela at every stage band (0 and others; 20: the four topics, each disguise item held or not, the rope; 30: the key given or dropped, stage 40; 40 and 50: the key held, banked or lost, a new key bought or not, the four plans; 60 and 100), the quest unregistered and a null NPC, with failure sweeps. '
    "Not PrinceAliRescue's own members (the quests corpus), packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('leela-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
