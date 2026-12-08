"""Run the original MathiasFlaconryDialogue (content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with this port's overlay (stand-ins/: the kit's Container with the three
overloads the dialogue reaches) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/mathias-flaconry-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('mathias_flaconry_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java']
SCOPE = (
    'content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc), quick-falconry open(5093, null, true). The cases cover every '
    'stage: the greeting and both option menus, the Hunter level 43 check, the hire (500 coins taken, the falcon '
    'added to the equipment with fire and not from the inventory; refused coins, a falcon already banked, worn or '
    'carried, gloves, shield or weapon worn, the equipment add refused), quick-falconry with one and two arguments, '
    'the lost falcon (the glove worn: bank and inventory removes of the falcon and glove, the falcon worn again) and '
    'the return of the falcon, with each call failing in turn at the hire. The containers are the kit\'s recording '
    'Container (this port\'s overlay adds add(item, fire, fromInventory), remove(item, fire) and the original '
    'remove(items...)): EquipmentContainer\'s equip logic (slots, requirements, unequipping) is not run. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('mathias-flaconry-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
