"""Run the original SmithingApparenticeDialogue (content/region/misthalin/varrock/dialogue/SmithingApparenticeDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/smithing-apparentice-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('smithing_apparentice_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/varrock/dialogue/SmithingApparenticeDialogue.java']
SCOPE = (
    'content/region/misthalin/varrock/dialogue/SmithingApparenticeDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    'The cases cover both ids of getIds (7959, the Varrock Smithing apprentice; 4904, the Lumbridge Smelting '
    "tutor): the player's question at open, the NPC's answer, end() at stage 1, a Continue after the end, a "
    'button the class never reads, an NPC whose id differs from the key, an unregistered key, an open without an '
    'NPC, a close before and after the answer and registration alone, with failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('smithing-apparentice-dialogue', SOURCES, cases, SCOPE, __doc__)
