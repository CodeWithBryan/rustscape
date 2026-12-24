"""Run the original OziachDialogue (content/region/misthalin/varrock/quest/dragonslayer/OziachDialogue.java) on JDK 11 with the original
DragonSlayer quest class over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. Dragon Slayer's quest giver and the rune platebody (docs/dragon-slayer.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/oziach-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('oziach_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/dragonslayer/OziachDialogue.java',
    'content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'OziachDialogue, DragonSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering DragonSlayer through "
    "ClassScanner's QUEST branch; recorded setVarp, jingle, hook and unhook, debug, the containers, the reward "
    "screen, the experience, NPC.openShop). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    "DialogueInterpreter.open(747, npc), the Trade option's DragonSlayerPlugin call open(747, npc, true). "
    'The cases cover Oziach before the quest (the two options), at stage 10 (the quest given: setStage 15; the '
    "coward; the trade's question first), 15 to 40 by trade (not selling), 15 (not yet), 20 and 30 (the question "
    'then the end), 40 (no head; the heads taken and the quest finished: the reward screen and both unhooks), 100 '
    "(the shop, the topics, the maze key's answer, the draconic visage: the dragonfire shield forged, or refused for "
    'the shield, the coins or the visage), an unregistered quest and failure sweeps. '
    'Not packet bytes, real interfaces, shops or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('oziach-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
