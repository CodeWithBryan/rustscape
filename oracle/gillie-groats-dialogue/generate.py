"""Run the original GillieGroatsDialogue (content/region/misthalin/lumbridge/quest/cooksassistant/GillieGroatsDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/gillie-groats-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('gillie_groats_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/quest/cooksassistant/GillieGroatsDialogue.kt']
SCOPE = (
    'content/region/misthalin/lumbridge/quest/cooksassistant/GillieGroatsDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover Talk-to (one argument, the NPC): the greeting, the three options and each branch to its end and past it, a button outside the options range, an unregistered key, an open without arguments, a close mid-way and registration alone, with failure sweeps; and the milking lesson '
    'through DialogueInterpreter.open(3807, true, true) as CowMilkingPlugin opens it (stage 100 to its end at 1000 and past '
    'it), two false arguments, one, three and no arguments (the greeting) and the milking open unregistered, with failure '
    'sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('gillie-groats-dialogue', SOURCES, cases, SCOPE, __doc__)
