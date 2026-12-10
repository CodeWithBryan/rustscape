"""Run the original CarvedEvilTurnipListener (content/global/skill/summoning/CarvedEvilTurnipListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/carved-evil-turnip-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('carved_evil_turnip_listener_cases', HERE / 'cases.py')

SOURCES = ['content/global/skill/summoning/CarvedEvilTurnipListener.kt']

# The source has no package line, so its class is `CarvedEvilTurnipListener` at the root of the class path, and the
# kit's loaded_sources (package + SourceFile) would look for it at the source root. This is that function with the one
# package-less name mapped to its pinned file (kit files unchanged).
_PACKAGELESS = {'CarvedEvilTurnipListener.kt': SOURCES[0]}


def _loaded_sources(logs):
    d = kit.dialogue
    classes, out = d.dsl.RUN / 'classes', {}
    for log in logs:
        for line in log.read_text(encoding='utf-8').splitlines():
            found = d.INITIALISING.search(line)
            if not found or not d.exact_file(classes, found.group(1) + '.class'):
                continue  # a JDK or library class
            name = found.group(1)
            source = d.source_file((classes / (name + '.class')).read_bytes())
            if source is None:
                raise RuntimeError(f'{name} has no SourceFile attribute: its source cannot be named')
            package = name.rpartition('/')[0]
            key = f'{package}/{source}' if package else _PACKAGELESS.get(source, source)
            out.setdefault(key, None)
    for name in out:
        for root in (d.dsl.RUN / 'adapters', d.SERVER):
            if d.exact_file(root, name):
                out[name] = (root / name).read_text(encoding='utf-8')
                break
        else:
            raise RuntimeError(f'an initialised class was compiled from {name}, found in neither the adapters nor the pinned source')
    return out


kit.dialogue.loaded_sources = _loaded_sources
SCOPE = (
    'content/global/skill/summoning/CarvedEvilTurnipListener.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit: its registration, the carve (removeItem of the used item, both messages, '
    'addItem), a refused removal, a full inventory, the knife used on the turnip, another item and a use before '
    'registration. The containers are the kit\'s model, not the native ones.'
)

if __name__ == '__main__':
    kit.main('carved-evil-turnip-listener', SOURCES, cases, SCOPE, __doc__)
