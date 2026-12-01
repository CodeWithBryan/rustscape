"""Run the original FredChestListener (content/region/misthalin/lumbridge/handlers/FredChestListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and record
what it does.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/fred-chest-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('fred_chest_listener_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/handlers/FredChestListener.kt']
SCOPE = (
    'content/region/misthalin/lumbridge/handlers/FredChestListener.kt compiled unchanged on JDK 11 with Kotlin '
    '1.8.20 and ConstLib 1.4.28 over the listener kit: the dialogue kit build with the unchanged '
    "InteractionListener, IntType and ContentInterface and the kit's recording InteractionListeners. Registration "
    "is ClassScanner's InteractionListener branch (the no-argument constructor, defineListeners(), "
    "defineDestinationOverrides()), each registration recorded as called with its handler's identity; firing is the "
    'handler the registry finds for the id, type and option (a destination override: for the type, id and option), '
    "invoked as the listener's arrival does. The cases cover the registration (and each partial registration a "
    'failing call leaves), Open on the closed chest and Shut and Search on the open one (each scenery read and each '
    "replaceScenery recorded with its arguments), the options' case, options the other chest does not have, a node "
    "that is not a scenery (the original's ClassCastException) and firing before registration, with failure sweeps "
    'of each handler. replaceScenery is a recording stand-in (the call and its arguments), not SceneryBuilder. Not '
    "the registry's own lookups, locks, events or movement (interaction-listeners-oracle), packet bytes, or a live "
    'session.'
)

if __name__ == '__main__':
    kit.main('fred-chest-listener', SOURCES, cases, SCOPE, __doc__)
