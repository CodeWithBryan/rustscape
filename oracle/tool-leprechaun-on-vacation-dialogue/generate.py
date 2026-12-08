"""Run the original ToolLeprechaunOnVacationDialogue (content/global/skill/farming/ToolLeprechaunDialogue.kt) on JDK 11 over the dialogue
content kit (oracle/content-kit/dialogue.py) and record what it does. The file's other two classes have their own
corpora (oracle/tool-leprechaun*-dialogue).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/tool-leprechaun-on-vacation-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('tool_leprechaun_on_vacation_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/global/skill/farming/ToolLeprechaunDialogue.kt']
SCOPE = (
    'content/global/skill/farming/ToolLeprechaunDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the dialogue content kit: the dialogue-dsl build (its unchanged dialogue core and DSLs, '
    'inserted original text and recording stand-ins) with the kit stand-ins (ContentAPI openInterface recorded, '
    'NPC.openShop answered from the case, Vinesweeper.VinesweeperTeleport.teleport recorded). Registration of '
    'ToolLeprechaunOnVacationDialogue is the DIALOGUE branch of ClassScanner (the no-argument constructor, init()); talking is '
    'DialogueInterpreter.open(id, npc). The cases cover the greeting, both topic menus with each topic (the store, why up a mountain, no thanks, the trade with the shop answered either way), a topic out of range, the ends, an unregistered key, an open without an NPC (the shop reads npc) and a close mid-way, with failure sweeps. Not packet bytes, real interfaces or definitions, the tool store '
    'itself (fixtures/farming), the teleport or a live session.'
)

if __name__ == '__main__':
    kit.main('tool-leprechaun-on-vacation-dialogue', SOURCES, cases, SCOPE, __doc__)
