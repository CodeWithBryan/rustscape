"""Run the original ElnockInquisitorDialogue (content/minigame/puropuro/ElnockInquisitorDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/elnock-inquisitor-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('elnock_inquisitor_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/minigame/puropuro/ElnockInquisitorDialogue.java', 'core/game/component/ComponentPlugin.java']
SCOPE = (
    'content/minigame/puropuro/ElnockInquisitorDialogue.java and core/game/component/ComponentPlugin.java compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s overlay '
    '(oracle/elnock-inquisitor-dialogue/stand-ins: Player.hasItem as original text, SavedData.getActivityData, '
    'Container.add(item, player), remove(Item...) and containsItems as original text, GroundItemManager.create(item, '
    'player), InterfaceManager.open(Component) and close(), setVarp through ContentAPIKt) and the kit stand-ins it adds '
    '(ActivityData, ComponentDefinition, BNetTypes and ImplingNode with the ten impling jars). Registration is '
    'ClassScanner\'s DIALOGUE branch (the no-argument constructor, init(): super.init() and definePlugin recorded); '
    'talking is DialogueInterpreter.open(id, npc). Cases: the scroll offered (no scroll, a scroll in the bank or worn), '
    'given or dropped, refused; the menu\'s three options: the lecture to its end, the trade (openShop: interface 540 '
    'and the four item zooms), the free equipment (given, dropped when full) and, once given, five jars for 25,000 '
    'coins (enough, exactly, too few, no room); closing mid-way and continuing after the end. The exchange handler '
    '(newInstance setting 540\'s plugin, then handle): no handler, another interface, every exchange button selected and '
    'reselected, an unknown button, confirm without a selection, each trade with its jars, short, missing one, without '
    'room, dropped, twice; the jar generator already held, banked or worn; IMPLING_JAR with one jar of three kinds, two '
    'kinds, none, no room, dropped; the dialogue\'s trade then the exchange. With a failure sweep of one action per '
    'case. Not packet bytes, the interface\'s real definitions or a live session.'
)

if __name__ == '__main__':
    kit.main('elnock-inquisitor-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
