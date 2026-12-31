"""Run the original BaraekDialogue (content/region/misthalin/varrock/dialogue/BaraekDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/baraek-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('baraek_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/dialogue/BaraekDialogue.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "BaraekDialogue with Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin "
    "1.8.20 and ConstLib 1.4.28 over the dialogue content kit with Reldo's overlay (oracle/reldo-dialogue/stand-ins). "
    "Shield of Arrav is a base-only quest by its constructor values (questDefinitions). Registration of the dialogue "
    "is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the menus with "
    "and without a fur at stages without the quest's branch and at 30 and 40 (40's branch falling into 30's): a fur "
    "sold (paid, too poor, full: dropped; the outrage), bought (sold, kept, full), the quest topic, the Phoenix Gang's "
    "bribe (paid: setStage 40 and the directions; too poor; the coins not removed; refused both ways), unknown "
    "buttons, Continues past the ends, the quest unregistered and a null NPC, with failure sweeps. Not packet bytes, "
    "real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('baraek-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
