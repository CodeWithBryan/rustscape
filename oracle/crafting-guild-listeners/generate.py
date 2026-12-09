"""Run the original CraftingGuildListeners (content/region/asgarnia/handlers/CraftingGuildListeners.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/crafting-guild-listeners-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('crafting_guild_listeners_cases', HERE / 'cases.py')

SOURCES = ['content/region/asgarnia/handlers/CraftingGuildListeners.kt', 'content/region/asgarnia/dialogue/TheDoorDialogues.kt']
SCOPE = (
    'content/region/asgarnia/handlers/CraftingGuildListeners.kt and content/region/asgarnia/dialogue/TheDoorDialogues.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit (its Location with the '
    'original equality; hasLevelStat and anyInEquipment original text over the kit\'s recorded static level and '
    'inEquipment; handleAutowalkDoor recorded, the door walk not modelled; the kit\'s TanningProduct stand-in). The '
    'cases cover the registration, the guild door from the entrance tile (level 40 with the brown apron or either '
    'crafting cape: the welcome and the door; no apron; below level 40) with each TheDoorDialogues page, from any other '
    'tile (the door alone), the tanner\'s trade, the options\' case, unregistered options, firing before registration, '
    'a node of another kind and a second definition, each handler\'s recorded calls failing in turn. Not the door\'s '
    'walk (DoorActionHandler), packets or a live session.'
)

if __name__ == '__main__':
    kit.main('crafting-guild-listeners', SOURCES, cases, SCOPE, __doc__)
