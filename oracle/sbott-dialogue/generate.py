"""Run the original SbottDialogue (content/region/morytania/canifis/dialogue/SbottDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sbott-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sbott_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/morytania/canifis/dialogue/SbottDialogue.kt']
SCOPE = (
    'content/region/morytania/canifis/dialogue/SbottDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The kit\'s TanningProduct stand-in has the original enum table '
    '(values() and getItem() as the original) and records open(player, npc). The cases cover every stage: '
    'the greeting, the prices, the hide check with no hides (every inInventory in values() order, then the player declines), the first, a middle and the last hide, the menu, the tanning trade (end() then TanningProduct.open), \"sir\" and \"madam\", '
    'with each recorded call failing in turn; not registered, opened without the npc, closed mid-way, an unhandled '
    'button. Not the tanning interface itself (world::crafting_tanning, fixtures/crafting-armour). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('sbott-dialogue', SOURCES, cases, SCOPE, __doc__)
