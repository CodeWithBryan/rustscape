"""Run the original LumbridgeShopKeeperDialogue (content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/lumbridge-shop-keeper-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('lumbridge_shop_keeper_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java']
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    'The cases cover the keeper (520) and the assistant (521): the greeting, the options, each option to its end and a Continue after it (option 1: end() then NPC.openShop(player), recorded by the kit stand-in, whose own body is not compiled; option 2: the three-line answer; option 3: the end), openShop answering false, buttons that are no option, an unread button on the greeting, talking again, an id outside getIds, an unregistered key, an open without an NPC (and its shop option), a close mid-way and registration alone, with failure sweeps. Not NPC.openShop itself (the assistant\'s keeper lookup, Shops). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('lumbridge-shop-keeper-dialogue', SOURCES, cases, SCOPE, __doc__)
