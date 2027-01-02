"""Run the original TearsOfGuthixListeners (content/region/misthalin/lumbridge/quest/tearsofguthix) on JDK 11 over the
listener kit, built exactly as oracle/tears-of-guthix-files/generate.py builds it (the same quest kit overlay,
stand-ins and patches, described there), and record what it does. The cases are oracle/tears-of-guthix-files/cases.py's
listener cases (this folder's cases.py selects them).

Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/tears-of-guthix-listeners-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


files = load('tears_of_guthix_files_generate', ROOT / 'oracle/tears-of-guthix-files/generate.py')
cases = load('tears_of_guthix_listeners_cases', HERE / 'cases.py')

if __name__ == '__main__':
    # The shared generator and cases, hashed into this corpus's sources too.
    files.kit.c.read(ROOT / 'oracle/tears-of-guthix-files/generate.py')
    files.kit.c.read(ROOT / 'oracle/tears-of-guthix-files/cases.py')
    files.kit.main('tears-of-guthix-listeners', files.SOURCES, cases, cases.SCOPE, __doc__, overlay=files.QUEST_OVERLAY)
