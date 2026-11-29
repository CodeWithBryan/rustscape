"""Run the original HarlanDialogue (content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/harlan-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('harlan_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java']
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover every stage: the opening options, the weapon '
    'types pages, the grant at stage 16 with nothing, the sword, the shield, both, two of one item in two containers, '
    'no inventory room and room for one, the shield of stage 17, the skillcape pages below and at 99 Defence with the '
    'purchase answered both ways and refused, Bye, not registered, opened without arguments, closed mid-way and an '
    'unhandled button. The containers, levels, Skillcape.purchase and adds answer from the case (the kit stand-ins), '
    'not from real containers; the training items are static constants built once per JVM (not recorded). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('harlan-dialogue', SOURCES, cases, SCOPE, __doc__)
