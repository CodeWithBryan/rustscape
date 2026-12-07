"""Run the original EstateAgentDialogue (content/global/skill/construction/EstateAgentDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/estate-agent-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('estate_agent_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/global/skill/construction/EstateAgentDialogue.kt']
SCOPE = (
    'content/global/skill/construction/EstateAgentDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). New kit stand-ins: HouseManager (recording hasHouse, getLocation, '
    'setLocation, getStyle, redecorate and createNewHouseAt over the case\'s house), HouseLocation and HousingStyle '
    '(the pinned constants with the original hasLevel and getName). The port\'s overlay adds Player.getHouseManager, '
    'Player.hasItem (original body), Player.getLocation from the case\'s "at", Location.isInRegion, '
    'DiaryType.VARROCK, AchievementDiaryManager.hasCompletedTask and Skillcape.isMaster (original bodies). The '
    'cases cover the greeting (with and without settings), registration alone, an unregistered key, a null and a '
    'non-NPC argument, buying the starter house (enough coins, too few, none, no thanks), the lore of houses, '
    'every move and every redecoration (success, level too low, already there, too poor, the Varrock diary task '
    'in and out of the Varrock region, done or not, no location), the More/Previous/Back pages, the guidebook '
    '(given, held, banked, worn, a full inventory), the skillcape (not a master, a master buying, refused or '
    'declining), buttons out of range and closing mid-way, with failure sweeps. Not the real HouseManager (checked '
    'by oracle/construction), diary, skillcape purchase or containers (case inputs and recorded calls). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('estate-agent-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
