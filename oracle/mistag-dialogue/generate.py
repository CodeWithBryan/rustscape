"""Run the original MistagDialogue (content/region/misthalin/dorgeshuun/dialogue/MistagDialogue.kt) and the Lost Tribe
file it loads (MistagLTDialogue) on JDK 11 with the original LostTribe quest class over the dialogue content kit
(oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins) and record what it does.

The sources are compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins (GoblinFollower and LostTribeCutscene record their calls). Java/Kotlin
are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/mistag-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('mistag_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class
# and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/dorgeshuun/dialogue/MistagDialogue.kt',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/MistagLTDialogue.kt',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'MistagDialogue and MistagLTDialogue compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the '
    'dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is '
    "the original, registering LostTribe through ClassScanner's QUEST branch; GoblinFollower and LostTribeCutscene "
    'recorded, never run): the dialogue-dsl build with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE '
    'branch; talking is DialogueInterpreter.open(id, npc), the goblin bow\'s greeting open(id, npc, "greeting"). The '
    'cases walk the frightened greeting (not greeted), the bow\'s greeting file to stage 46 at each stage band, the '
    'stage 45 story, the peace treaty at 50 to the cutscene, both topics after (the mine, the way out), the '
    'attribute of the wrong type, an unlisted button, Continues past the ends and failure sweeps. Not packet bytes, '
    'real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('mistag-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
