"""Run the original JossikLighthouseDialogue (content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) with the quest kit's
overlay (oracle/quest-kit/stand-ins: HorrorFromTheDeep registered through ClassScanner's QUEST branch) and the Horror
from the Deep stand-ins (oracle/horror-from-the-deep-kit), and record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/jossik-lighthouse-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


hftd = load('horror_from_the_deep_kit', ROOT / 'oracle/horror-from-the-deep-kit/kit.py')
kit = hftd.load()
cases = load('jossik_lighthouse_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt'] + hftd.QUEST_SOURCES
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('jossik-lighthouse-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
