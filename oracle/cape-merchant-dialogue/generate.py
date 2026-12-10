"""Run the original CapeMerchantDialogue (content/region/wilderness/dialogue/CapeMerchantDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/cape-merchant-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('cape_merchant_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/wilderness/dialogue/CapeMerchantDialogue.java']
SCOPE = (
    'content/region/wilderness/dialogue/CapeMerchantDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). NPC.openShop is answered from the case and recorded. The cases cover the greeting for each of the ten ids, the options with each answer (the two pages, the shop answered either way, no thanks), an option out of range, Continue after each end, a close mid-way, an unregistered key, an open without an NPC, with a null, an int or no argument, with failure sweeps. Not the shops themselves (fixtures/shops). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('cape-merchant-dialogue', SOURCES, cases, SCOPE, __doc__)
