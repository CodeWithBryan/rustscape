"""Run the original GrandExchangeTutor (content/region/misthalin/varrock/dialogue/GrandExchangeTutor.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/grand-exchange-tutor-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('grand_exchange_tutor_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/varrock/dialogue/GrandExchangeTutor.java']
SCOPE = (
    'content/region/misthalin/varrock/dialogue/GrandExchangeTutor.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the greeting, the three options, the whole four-step explanation to its end and a Continue after it (with the server\'s name and another name in step 4; with no settings the dialogue core fails in the open, so step 4\'s NullPointerException is reached by the failure sweep of its settings read), the Brugsen pointer and the goodbye, a button the options do not have, open() without an NPC, with null and with a string, closing mid-way and a missing registration, with failure sweeps of each recorded call. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('grand-exchange-tutor', SOURCES, cases, SCOPE, __doc__)
