"""Run the original ErnestDialogue (content/region/misthalin/draynor/quest/ernest/ErnestDialogue.java) with
ErnestTheChicken on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with Ernest the Chicken's
overlay (oracle/ernest-the-chicken/stand-ins, shared by the quest's corpora), and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/ernest-the-chicken-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('ernest_the_chicken_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/draynor/quest/ernest/ErnestDialogue.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "ErnestDialogue with ErnestTheChicken, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Ernest the Chicken's overlay (oracle/ernest-the-chicken/stand-ins: The Restless Ghost's copy of the quest kit's overlay, with NPC.clear recorded, Player.lock() and unlock() recorded and an AbstractNPC prototype for ErnestTheChicken's two NPC classes). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover Ernest's thanks to the end (the NPC cleared, then the close: the NPC cleared again and the quest finished: the coins added or dropped, the reward screen, varbit 1766) at stages 0, 10 and 20, with the quest complete (cleared only), unregistered and a null NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('ernest-the-chicken', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
