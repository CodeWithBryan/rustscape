"""Run the original ThuroDialogue (content/region/asgarnia/dialogue/ThuroDialogue.java) with TheKnightsSword on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) with The Knight's Sword's overlay
(oracle/the-knights-sword/stand-ins, shared by the quest's corpora), and record what they do.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/thuro-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('thuro_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/dialogue/ThuroDialogue.java',
    'content/region/asgarnia/falador/quest/TheKnightsSword.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "ThuroDialogue with TheKnightsSword, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 "
    "with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with The Knight's Sword's overlay "
    "(oracle/the-knights-sword/stand-ins). The dialogue is registered by ClassScanner's DIALOGUE branch; talking is "
    "DialogueInterpreter.open(id, npc). The cases cover the Skillcape of Smithing (under and at level 99: bought, "
    "declined, a full pack, the coins short or missing, one or more mastered skills; the thurgo:1 attribute's "
    "branch and the quest switch's default) and The Knight's Sword at stages 20 (the pie held or not: setStage(30)), "
    "30 (setStage(40)), 40, 50 (the portrait held: setStage(60); or not, and the stage without a case), 60 (the "
    "sword held, worn or banked; the materials held, short or missing: the sword made) and the others, unknown "
    "buttons, Continues past the ends, the quest unregistered and a null NPC, with failure sweeps. Not packet "
    "bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('thuro-dialogue', SOURCES, cases, SCOPE, __doc__,
             overlay=ROOT / 'oracle/the-knights-sword/stand-ins')
