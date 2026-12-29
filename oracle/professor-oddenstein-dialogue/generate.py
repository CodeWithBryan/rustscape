"""Run the original ProfessorOddensteinPlugin (content/region/misthalin/draynor/dialogue/ProfessorOddensteinPlugin.java)
with ErnestTheChicken and ErnestDialogue on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with
Ernest the Chicken's overlay (oracle/ernest-the-chicken/stand-ins), and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/professor-oddenstein-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('professor_oddenstein_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/draynor/dialogue/ProfessorOddensteinPlugin.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestDialogue.java',
    'content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "ProfessorOddensteinPlugin with ErnestDialogue, ErnestTheChicken, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Ernest the Chicken's overlay (oracle/ernest-the-chicken/stand-ins: The Restless Ghost's copy of the quest kit's overlay, with NPC.clear recorded, the kit's Projectile stand-in, Player.lock() and unlock() recorded and an AbstractNPC prototype for ErnestTheChicken's two NPC classes). Registration of the dialogues is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc); the machine's pulse (submitted to the quest kit's Pulser) is run by the pulse action. The cases cover the professor at stages 0, 10 (Ernest is the chicken: stage 20; the machine option's quirk into the stage-10 branch's line 11; the house), 20 (the parts held or not, any one missing; given: the lock, the messages, the chicken found or not, the pulse run to its end: the animation, the face, the graphics, the projectile, Ernest made at the chicken with his target, the attribute, the parts removed (or not, when one is gone) and Ernest's dialogue opened, the end graphics) and 100 (the machine, the house), unknown buttons, Continues past the ends, the quest unregistered and a null NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('professor-oddenstein-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/ernest-the-chicken/stand-ins')
