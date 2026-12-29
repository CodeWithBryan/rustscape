"""Run the original ApothecaryDialogue and FatherLawrenceDialogue (content/region/misthalin/varrock/dialogue/) with
RomeoJuliet on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) with The Knight's Sword's overlay
(oracle/the-knights-sword/stand-ins, a quest kit overlay this corpus shares), and record what they do.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/apothecary-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('apothecary_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/dialogue/ApothecaryDialogue.java',
    'content/region/misthalin/varrock/dialogue/FatherLawrenceDialogue.java',
    'content/region/misthalin/varrock/quest/romeo/RomeoJuliet.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "ApothecaryDialogue and FatherLawrenceDialogue with RomeoJuliet, Quests, Quest, QuestRepository and Requirement.kt "
    "compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with The "
    "Knight's Sword's overlay (oracle/the-knights-sword/stand-ins). The dialogues are registered by ClassScanner's "
    "DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the Apothecary's four topics (the "
    "strength potion with and without the ingredients and coins: the potion made and the Varrock diary's task), "
    "Romeo & Juliet's stage 40 (the berries asked for: stage 50), 50 and 60 (the berries held or not, the potion held "
    "or banked: the berries handed over, the potion given or dropped, stage 60), unknown buttons, Continues past the ends, the quest unregistered "
    "and a null NPC, with failure sweeps (Father Lawrence is oracle/father-lawrence-dialogue's). Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('apothecary-dialogue', SOURCES, cases, SCOPE, __doc__,
             overlay=ROOT / 'oracle/the-knights-sword/stand-ins')
