"""Run the original WarriorDialogue (content/region/misthalin/lumbridge/quest/lostcity/WarriorDialogue.kt) on JDK 11
over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins),
and record what it does. Lost City (docs/lost-city.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/warrior-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('warrior_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/lumbridge/quest/lostcity/WarriorDialogue.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WarriorDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 '
    'and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: the '
    'original QuestRepository and ContentAPI getQuestStage and startQuest). Lost City is registered by its constructor '
    "values (questDefinitions: Quest(LOST_CITY, 83, 82, 3, 147, 0, 1, 6) with the base members): the members the "
    'dialogue reaches (getStage, hasRequirements, start) are ones LostCity does not override; the class itself is the '
    "quests corpus's. Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover the warrior at every stage band (0 and the other stages: the '
    'greeting and every topic path to the quest start; 10: the leprechaun line; 20 and 21: still searching; 100: '
    'the thanks), the start (Quest.hasRequirements is the base body, true: no level is read; the tab synced), the options '
    "screen's two buttons, continuing past the end and the quest unregistered, with failure sweeps. Not packet bytes, "
    'real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('warrior-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
