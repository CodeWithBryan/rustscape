"""Run the original LumbridgeGuideDialogue (content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/lumbridge-guide-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('lumbridge_guide_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt']
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). '
    'The kit stand-ins add Player.isStaff, IronmanManager (isIronman keeping the original body, getMode, '
    'setMode), Properties.getCurrentCombatLevel, AchievementDiaryManager.finishTask, DiaryType, '
    'ModeratorZone.teleport and Graphics.send, and insert isQuestComplete and sendGraphics from '
    'ContentAPI.kt and the Quests constants from Quests.kt. The cases cover the greeting and every topic '
    "(the quest answers by the Cook's Assistant and Sheep Shearer stages, the monsters by combat level 29"
    ' and 30, money, security with its diary task, the bank), the staff and ironman second menu with the '
    'P-Mod room (end, a second isStaff read, the teleport), de-ironing with the warnings, yes and no, the'
    ' hardcore refusal, standard, ultimate and null modes and a missing location, a topic button out of '
    'range, an unregistered key, an open without an NPC, a close mid-way and registration alone, with '
    'failure sweeps. Not the real rights, ironman manager, diary, zone or graphics (case inputs and '
    'recorded calls). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('lumbridge-guide-dialogue', SOURCES, cases, SCOPE, __doc__)
