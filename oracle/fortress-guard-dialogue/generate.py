"""Run the original FortressGuardDialogue (registered with BKListenDialogue, BKFortressPlugin and BKCabbagePlugin)
(content/region/asgarnia/falador/quest/blackknightsfortress/) with BlackKnightsFortress on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with Black Knights'
Fortress's overlay (oracle/black-knights-fortress/stand-ins, shared by the quest's corpora), and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/fortress-guard-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('fortress_guard_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/falador/quest/blackknightsfortress/BKListenDialogue.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/FortressGuardDialogue.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BKFortressPlugin.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BKCabbagePlugin.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/SirAmikVarzeDialogue.java',
    'content/region/asgarnia/falador/quest/recruitmentdrive/SirAmikVarzeDialogueFile.kt',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BlackKnightsFortress.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "BKListenDialogue, FortressGuardDialogue, BKFortressPlugin and BKCabbagePlugin with BlackKnightsFortress, SirAmikVarzeDialogue (and Recruitment Drive's SirAmikVarzeDialogueFile, compiled for it), Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Black Knights' Fortress's overlay (oracle/black-knights-fortress/stand-ins: Ernest the Chicken's overlay with RegionManager's getObject(x, y, z) and getLocalNPCs recorded). The two dialogues are registered by ClassScanner's DIALOGUE branch, the two handlers by their newInstance (registerOption); the scenery options are the sceneryOption action, the dossier's read the itemOption action, the cabbages on the hole the useWith action and the Pulser's pulses the pulse action. The cases cover the guards' talk-to out of and in uniform (the helm alone, unknown buttons), the guards' door's opening (each answer) and the meeting room's (won't, going in anyway: the door walked, the Black Knight's attack and chat, none there), and a null NPC, with failure sweeps; BKListenDialogue and the two handlers are oracle/bk-listen-dialogue's. Not packet bytes, real interfaces, scenery or definitions, the walks themselves, or a live session."
)

if __name__ == '__main__':
    kit.main('fortress-guard-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/black-knights-fortress/stand-ins')
