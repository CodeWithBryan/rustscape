"""Run the original CandleSellerDialogue (content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/candle-seller-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('candle_seller_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java']
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    'The cases cover the offer, the three options and each way to buy (the first "Yes please." with its doubled '
    'contains, the haggle\'s "All right, you win" and the lantern lecture\'s), each with coins, without coins and '
    'without a free slot, the refusals and every line to the end and past it, buttons outside the options\' ranges, '
    'an unregistered key, an open without an NPC, a close mid-way and registration alone, with failure sweeps. '
    'The inventory is the kit\'s Container stand-in (freeSlots, contains and remove answered from the case), not '
    'the original Container. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('candle-seller-dialogue', SOURCES, cases, SCOPE, __doc__)
