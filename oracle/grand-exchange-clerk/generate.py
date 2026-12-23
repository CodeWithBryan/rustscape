"""Run the original GrandExchangeClerk (content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/grand-exchange-clerk-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('grand_exchange_clerk_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java']
SCOPE = (
    'content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the greeting (male and female salutations), each of the five options to its end and a Continue after it, every id of getIds, open() with no argument, a non-NPC argument, null, extra arguments and another NPC, buttons the options do not have, closing mid-way and a missing registration, with failure sweeps of each recorded call. The four Grand Exchange calls (StockMarket.openFor, GrandExchangeRecords.getInstance with openCollectionBox and openHistoryLog, ExchangeItemSets.openFor) are recording stand-ins: what they open is the Grand Exchange port\'s, not this corpus\'s. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('grand-exchange-clerk', SOURCES, cases, SCOPE, __doc__)
