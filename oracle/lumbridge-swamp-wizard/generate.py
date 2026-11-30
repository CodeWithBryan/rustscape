"""Run the original LumbridgeSwampWizard (content/region/misthalin/lumbridge/dialogue/LumbridgeSwampWizard.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/lumbridge-swamp-wizard-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('lumbridge_swamp_wizard_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/dialogue/LumbridgeSwampWizard.java']
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/LumbridgeSwampWizard.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    "The cases cover getIds (652): the player's question at open, every Continue to end() and one after it, buttons and an interface the class never reads, an NPC whose id differs from the key, a female player, a close at every stage followed by a Continue, an unregistered key, another key, an open without an NPC and registration alone, with failure sweeps of the open and of every Continue. "
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('lumbridge-swamp-wizard', SOURCES, cases, SCOPE, __doc__)
