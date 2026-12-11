"""Run the original AsyffDialogue (content/region/misthalin/varrock/dialogue/AsyffDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/asyff-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('asyff_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/varrock/dialogue/AsyffDialogue.kt']
SCOPE = (
    'content/region/misthalin/varrock/dialogue/AsyffDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The port\'s overlay (stand-ins/) is the dialogue-dsl InterfaceManager '
    'plus open(Component), recorded as "openComponent" (the quest kit\'s); NPC.openShop is the kit\'s recording stand-in '
    '(answering the world\'s `shop`). The cases cover every stage: the greeting, the question and two laughs, the four '
    'options and each answer (the shop: end() then openShop; the hunting clothing: end() then open(Component(477)); '
    'leaving; the two pages on materials, then the player\'s line and the shop), buttons that are no option, the '
    'shop refused, talking again, with each recorded call failing in turn; not registered, another id, opened without '
    'the npc (Kotlin\'s cast of null throws), closed mid-way. Not FurClothingInterface, the component\'s plugin '
    '(fixtures/skill-items), nor the shop itself (world::shops). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('asyff-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
