"""Run the original GuildmasterDialogue (content/region/misthalin/varrock/quest/dragonslayer/GuildmasterDialogue.java) on JDK 11 with the original
DragonSlayer quest class over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. Dragon Slayer's start (docs/dragon-slayer.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/guildmaster-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('guildmaster_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/dragonslayer/GuildmasterDialogue.java',
    'content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'GuildmasterDialogue, DragonSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering DragonSlayer through "
    "ClassScanner's QUEST branch, its newInstance recording each definePlugin of its eighteen plugins (kit stand-ins); "
    'the case\'s quest points; recorded setVarp, jingle, hook and unhook, the containers, GroundItemManager.create). '
    "Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    'The cases cover the Guildmaster below 32 quest points (no dialogue), and at stages 0 (what is this place, the '
    'quest offered: start), 10 (the reminder; the description\'s stage-10 branch), 15 (Oziach\'s quest told: setStage 20 '
    'with its two hooks), 20 (each topic: the route and the three map pieces, Melzar\'s maze key given, held in the '
    'inventory or the bank, or dropped when the inventory is full; the ship, the shield, the dragon), 30 and 40 (the '
    'greeting then the end), 100 (the description, another maze key given, held, or dropped), an unregistered quest and '
    'failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('guildmaster-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
