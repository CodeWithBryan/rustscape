"""Run the original RedbeardFrankDialogue (content/region/asgarnia/portsarim/dialogue/RedbeardFrankDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/redbeard-frank-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('redbeard_frank_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest's plugin and class
# and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/portsarim/dialogue/RedbeardFrankDialogue.java',
    'content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasurePlugin.java',
    'content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasure.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'RedbeardFrankDialogue and PiratesTreasurePlugin with PiratesTreasure, Quests, Quest, QuestRepository and '
    'Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit '
    "with this port's overlay (oracle/redbeard-frank-dialogue/stand-ins: the quest kit's overlay copied, "
    "AchievementDiary's five statics Frank calls recorded and answered from the case's flags with DiaryType.FALADOR, "
    "Morgan's NPC with setRespawn and setAttribute recorded, QuestData's gardenerAttack and a recording "
    "HintIconManager; the kit's DigAction and DigSpadeHandler registry). PiratesTreasure is registered through "
    "ClassScanner's QUEST branch. Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases walk the greeting at stage 0 (the four options: the treasure and '
    'the rum asked for, accepted with quest.start or declined; Arr!; trade; the diary), at 10 (the rum held or not: '
    'the story, the rum taken for the key, setStage 20, the key dropped when the pack is full), at 20 (the key held, '
    'banked or lost: a new key), the diary (first time or not, the reward claimed, replaced, already claimed or not '
    "finished, the questions with and without a claimed level), PiratesTreasurePlugin's newInstance (two definition "
    "puts, two item puts and two dig registrations) and each handler: the locked chest, the message read (interface "
    "222, pirate-read saved), the casket opened (its rewards, a full pack), the dig at stage 20 (the gardener made "
    'and set on the player, or the finish once gardenerAttack is saved, or nothing once gardener-dug is set) and at '
    'other stages; unregistered quests, unknown buttons, Continues past the ends and failure sweeps. Not packet '
    'bytes, real interfaces or definitions, the gardener NPC class or a live session.'
)

if __name__ == '__main__':
    kit.main('redbeard-frank-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
