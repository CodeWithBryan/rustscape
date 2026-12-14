"""Run the original BlastFurnaceForemanDialogue (content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/blast-furnace-foreman-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('blast_furnace_foreman_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt']
SCOPE = (
    'content/region/misc/keldagrim/dialogue/BlastFurnaceForemanDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases walk every reachable stage (0 to 46, 51, 101, 102) one '
    'Continue at a time along every topic, each step swept, plus buttons that are no option, closing mid-plan, talking '
    'again, the female player and the plugin lifecycle. The port\'s overlay records setComponentVisibility and '
    'submitIndividualPulse (the pulse\'s delay), and runs each submitted pulse twice, standing for its first two '
    'ticks. Not established: the pulses\' scheduling and their stop when the next is run, stages 52 to 73 (no topic '
    'leads there), packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('blast-furnace-foreman-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
