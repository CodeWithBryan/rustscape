"""Run the original KaqemeexDialogue (content/region/asgarnia/taverley/dialogue/KaqemeexDialogue.java) on JDK 11 with the original DruidicRitual quest class over the
dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and
record what it does. Druidic Ritual, the quest that unlocks Herblore (docs/druidic-ritual.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/kaqemeex-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('kaqemeex_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/taverley/dialogue/KaqemeexDialogue.java',
    'content/region/asgarnia/taverley/quest/DruidicRitual.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'KaqemeexDialogue, DruidicRitual, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering DruidicRitual through "
    "ClassScanner's QUEST branch; recorded setVarp, jingle, openComponent, closeChatbox, the container calls with "
    'containItems, remove(item, false), remove(items...) and update, Skillcape.isMaster and purchase, addExperience). '
    'The jingle Quest.finish draws from an unseeded `new Random()` is recorded without its id (oracle/quests pins it). '
    "Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    "The cases cover Kaqemeex at every stage band of the quest (0: the greeting, the three topics, the quest offered, declined or accepted: start, stage 10; 10: the reminder; started: the topics, the skillcape offered to a master; 99: the word from Sanfew, end() then finish with the reward screen, the experience and the chatbox closed; 100: the greeting, the topics, the skillcape bought, refused or declined), the quest's close event dialogue (opened with the NPC and a second argument: the Herblore lesson), the quest unregistered (getQuest null) and a null NPC, with failure sweeps. The close event itself (queueScript) is the quests corpus's. "
    "Not packet bytes, the reward screen's close event, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('kaqemeex-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
