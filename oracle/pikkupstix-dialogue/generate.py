"""Run the original PikkupstixDialogue with the original WolfWhistle quest class on JDK 11 over the dialogue content
kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it
does. Wolf Whistle, the quest that unlocks Summoning (docs/wolf-whistle.md).

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins. The original Quest,
QuestRepository, Quests and Requirement.kt are listed among them, so they replace the dialogue-dsl stand-ins of the
same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/pikkupstix-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('pikkupstix_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/taverley/dialogue/PikkupstixDialogue.java',
    'content/region/asgarnia/taverley/quest/WolfWhistle.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'PikkupstixDialogue, WolfWhistle, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering WolfWhistle through "
    "ClassScanner's QUEST branch; recorded setVarp, setVarbit, getVarp, jingle, openComponent, openInfoBars, the "
    'container calls with add(item, player) and its GroundItemManager.create(item, player), and add(items...), the '
    'Summoning levels, the mastered skills, attributes and NPC.openShop). The jingle Quest.finish draws from an '
    'unseeded `new Random()` is recorded without its id (oracle/quests pins it). Registration of the dialogue is '
    "ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover Pikkupstix at every "
    'stage of the quest (0: the start; 10: the reminder; 20: the wolpertinger explained and stage 30; 30: without and '
    'with the wolf bones, the items given or dropped and stage 40, the obelisk explained; 40: the trapdoor key given '
    'or not (inventory, bank, the has-key attribute), the pouch and scroll handed over and stage 50; 50: the '
    'supplies given again or not; 60: drained or refreshed, the finish with its reward screen, experience, charms, '
    'varbit and info bars; 100: the options, the topics, the shop, the skillcapes and the cape purchase), with '
    'failure sweeps. The cutscenes that move stages 10 to 20 and 50 to 60 are SummoningTrainingRoom\'s, not here. '
    "Not packet bytes, the reward screen's close event, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('pikkupstix-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
