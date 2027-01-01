"""Run the original Nature Spirit dialogue files (NSDrezelDialogue.kt; NSJournalDialogue and FillimanCompletionDialogue
of NSListeners.kt, content/region/morytania/quest/naturespirit) on JDK 11 over the listener kit
(oracle/content-kit/listener.py) with the quest kit's overlay (oracle/quest-kit/stand-ins: NatureSpiritQuest registered
through ClassScanner's QUEST branch) and the Nature Spirit stand-ins (oracle/nature-spirit-kit), and record what they
do.

The sources are compiled unchanged on top of the dialogue kit build (NSListeners.kt's two files and its pulse as
original text in the kit's stand-in). Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/nature-spirit-files-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ns = load('nature_spirit_kit', ROOT / 'oracle/nature-spirit-kit/kit.py')
kit = ns.load()
cases = load('nature_spirit_files_cases', HERE / 'cases.py')

SOURCES = ns.DIALOGUE_SOURCES + ns.QUEST_SOURCES
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('nature-spirit-files', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
