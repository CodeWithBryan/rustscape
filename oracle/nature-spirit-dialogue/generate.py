"""Run the original NatureSpiritDialogue (content/region/morytania/quest/naturespirit/NatureSpiritDialogue.kt) on JDK 11
over the listener kit (oracle/content-kit/listener.py) with the quest kit's overlay (oracle/quest-kit/stand-ins:
NatureSpiritQuest registered through ClassScanner's QUEST branch) and the Nature Spirit stand-ins
(oracle/nature-spirit-kit), and record what it does.

The sources are compiled unchanged on top of the dialogue kit build. Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/nature-spirit-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ns = load('nature_spirit_kit', ROOT / 'oracle/nature-spirit-kit/kit.py')
kit = ns.load()
cases = load('nature_spirit_dialogue_cases', HERE / 'cases.py')

SOURCES = ns.DIALOGUE_SOURCES + ns.QUEST_SOURCES
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('nature-spirit-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
