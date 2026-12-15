"""Run the original GardenerDialoguePlugin (content/global/dialogue/GardenerDialoguePlugin.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/gardener-dialogue-plugin-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('gardener_dialogue_plugin_cases', HERE / 'cases.py')

SOURCES = [
    'content/global/dialogue/GardenerDialoguePlugin.kt',
    'content/global/skill/farming/Farmers.kt',
    'content/global/skill/farming/PatchType.kt',
]
SCOPE = (
    'content/global/dialogue/GardenerDialoguePlugin.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins, the unchanged Farmers.kt and PatchType.kt, and the kit\'s farming stand-ins (FarmingPatch with '
    'its constants inserted from the pinned source, getPatchFor recorded; Patch\'s plantable, isGrown and clear recorded '
    'and answered from the case\'s "patches"; FarmerPayOptionDialogue recorded at its construction and its first '
    'handle; Array.random() answered from the case\'s "kdraws"). Registration is ClassScanner\'s DIALOGUE branch (the '
    'no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc). The cases cover the first topics '
    'for an allotment, a tree patch grown, not grown and empty, a fruit tree and hops gardener; the crop protection '
    'for the four two-patch gardeners (both allotments) and a one-patch gardener (the pay dialogue opened); the tree '
    'chopping (paid with and without 200 coins, the removal failing, declined); every advice line for a male and a '
    'female player and the topics after it; the six items for sale (bought, too few coins, declined), both item pages '
    'and Forget it; That\'s all; a non-gardener NPC; an unregistered key, an open without an NPC and closing mid-way; '
    'each designed case with its recorded calls failing in turn. The real getPatchFor, Patch and the payment '
    'conversation are fixtures/farming\'s. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('gardener-dialogue-plugin', SOURCES, cases, SCOPE, __doc__)
