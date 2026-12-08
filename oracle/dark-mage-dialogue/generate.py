"""Run the original DarkMageDialogue (content/global/skill/runecrafting/abyss/DarkMageDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/dark-mage-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('dark_mage_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/global/skill/runecrafting/abyss/DarkMageDialogue.java']
SCOPE = (
    'content/global/skill/runecrafting/abyss/DarkMageDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc) and AbyssPlugin\'s "repair-pouches" is open(id, npc, true). The cases: '
    'talking through every option, the repair asked in the conversation and through repair-pouches (a pouch needing '
    'repair or none), closing mid-way and continuing after the end, each with its recorded calls failing in turn. '
    'player.pouchManager is the port\'s overlay of the kit\'s Player with the kit\'s PouchManager stand-in (repair() '
    'answers the case\'s "pouchRepair"; the real PouchManager.repair is pinned by the runecrafting corpus). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('dark-mage-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
