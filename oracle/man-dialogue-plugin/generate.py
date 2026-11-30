"""Run the original ManDialoguePlugin (content/global/dialogue/ManDialoguePlugin.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/man-dialogue-plugin-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('man_dialogue_plugin_cases', HERE / 'cases.py')

SOURCES = ['content/global/dialogue/ManDialoguePlugin.java']
SCOPE = (
    'content/global/dialogue/ManDialoguePlugin.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    'The cases cover the greeting and its RandomFunction.random(0, 5) draw (RANDOM.nextInt(5) answers 0 to 4, a draw of 1 becoming stage 0), each stage it selects line by line to its end and a Continue after it, stage 5 through a draw of 5 (which nextInt(5) never answers), no draws listed, two conversations in a row, an ignored button and interface, every id of NPC_IDS and one outside it, an unregistered key, an open without an NPC, a close mid-way and registration alone, with failure sweeps. Not the cider branch: it needs an Item second argument to open, which no caller of the pinned source passes. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('man-dialogue-plugin', SOURCES, cases, SCOPE, __doc__)
