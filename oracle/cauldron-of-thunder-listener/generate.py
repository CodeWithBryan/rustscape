"""Run the original CauldronOfThunderListener (content/global/handlers/item/withobject/CauldronOfThunderListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and record
what it does.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/cauldron-of-thunder-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('cauldron_of_thunder_listener_cases', HERE / 'cases.py')

SOURCES = ['content/global/handlers/item/withobject/CauldronOfThunderListener.kt']
SCOPE = (
    'content/global/handlers/item/withobject/CauldronOfThunderListener.kt compiled unchanged on JDK 11 with Kotlin '
    '1.8.20 and ConstLib 1.4.28 over the listener kit: the dialogue kit build with the unchanged '
    "InteractionListener, IntType and ContentInterface and the kit's recording InteractionListeners. Registration "
    "is ClassScanner's InteractionListener branch (the no-argument constructor, defineListeners(), "
    "defineDestinationOverrides()), the one use-with registration recorded with its handler's identity; firing is the "
    "use-with handler the registry finds for the used item and the cauldron, invoked as the listener's arrival does. "
    'The cases cover the registration, each of the four raw meats dipped in the Cauldron of Thunder (removeItem, '
    "animate, addItem, the message with the item's name lowercased), the removal refused (the handler answers false), "
    'a meat the listener does not know (no handler), another scenery, the nodes swapped and firing before '
    "registration, with failure sweeps of the handler. ContentAPI removeItem, animate and addItem are the kit's "
    "recording stand-ins (content-api-oracle checks their bodies). Not the registry's own lookups, locks, events or "
    'movement (interaction-listeners-oracle), packet bytes, or a live session.'
)

if __name__ == '__main__':
    kit.main('cauldron-of-thunder-listener', SOURCES, cases, SCOPE, __doc__)
