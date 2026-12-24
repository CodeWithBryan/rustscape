"""Run the original ShamusDialogue (content/region/misthalin/lumbridge/quest/lostcity/ShamusDialogue.kt) on JDK 11
over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins),
and record what it does. Lost City (docs/lost-city.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/shamus-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('shamus_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/lumbridge/quest/lostcity/ShamusDialogue.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ShamusDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 '
    'and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: the '
    'original QuestRepository and ContentAPI getQuestStage and setQuestStage). Lost City is registered by its '
    'constructor values (questDefinitions: Quest(LOST_CITY, 83, 82, 3, 147, 0, 1, 6) with the base members): '
    "ContentAPI setQuestStage writes the repository and syncs the tab, reaching no member LostCity overrides; the class "
    "itself is the quests corpus's. ShamusTreeListener.disappearShamus() is the kit's recording stand-in "
    '("disappearShamus"; the listener and its NPC are the shamus-tree-listener port\'s). Registration of the dialogue is '
    "ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the greeting, every "
    'stage band read on each Continue (0: not sure; 10: the way to Zanaris, the disappearance, the message and stage 20; '
    'the others: the pronoun for a male and a female player), the stage changing mid-conversation, continuing past the '
    'end and the quest unregistered, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live '
    'session.'
)

if __name__ == '__main__':
    kit.main('shamus-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
