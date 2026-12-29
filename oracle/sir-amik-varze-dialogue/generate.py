"""Run the original SirAmikVarzeDialogue (content/region/asgarnia/falador/quest/blackknightsfortress/SirAmikVarzeDialogue.java)
with BlackKnightsFortress on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with Black Knights'
Fortress's overlay (oracle/black-knights-fortress/stand-ins, shared by the quest's corpora), and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sir-amik-varze-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sir_amik_varze_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/falador/quest/blackknightsfortress/SirAmikVarzeDialogue.java',
    'content/region/asgarnia/falador/quest/recruitmentdrive/SirAmikVarzeDialogueFile.kt',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BlackKnightsFortress.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BKCabbagePlugin.java',
    'content/region/asgarnia/falador/quest/blackknightsfortress/BKFortressPlugin.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "SirAmikVarzeDialogue with BlackKnightsFortress (and the classes it defines: BKCabbagePlugin, BKFortressPlugin), Recruitment Drive's SirAmikVarzeDialogueFile, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Black Knights' Fortress's overlay (oracle/black-knights-fortress/stand-ins: Ernest the Chicken's overlay with RegionManager's getObject(x, y, z) and getLocalNPCs recorded). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover Sir Amik at stage 0 (fewer and at least 12 quest points; the danger and the cowering branches; the start with the dossier added, or a full inventory), 10 (the dossier held, banked or lost and handed back), 20, 30 (the reward: the coins added or dropped, the finish and the tab), the opening at 100 and any other stage, unknown buttons, Continues past the ends, the quest unregistered and a null NPC, with failure sweeps. Stage 100's handle (the Recruitment Drive DialogueFile) is not replayed: the native port refuses it by name. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('sir-amik-varze-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/black-knights-fortress/stand-ins')
