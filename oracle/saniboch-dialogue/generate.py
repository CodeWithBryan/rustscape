"""Run the original SanibochDialogue (content/region/karamja/brimhaven/dialogue/SanibochDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/saniboch-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('saniboch_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/karamja/brimhaven/dialogue/SanibochDialogue.java']
SCOPE = (
    'content/region/karamja/brimhaven/dialogue/SanibochDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover every stage: the greeting and its four options, the fee asked (paid or not, with and without 875 coins), each answer of the fee menu, the payment (its coins removed, the message, the attribute, the item message; a failing remove ends the dialogue), the dungeon talk, the tree, and SanibochPlugin\'s and the listener\'s open(1595, npc or null, 35) (already paid, no coins: the riff raff exchange; coins: straight to the payment), with failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('saniboch-dialogue', SOURCES, cases, SCOPE, __doc__)
