"""Run the original DrHarlowDialogue (content/region/misthalin/varrock/dialogue/DrHarlowDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/dr-harlow-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('dr_harlow_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class and
# the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/dialogue/DrHarlowDialogue.java',
    'content/region/misthalin/draynor/quest/vampire/VampireSlayer.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'DrHarlowDialogue with VampireSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK '
    '11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering VampireSlayer through "
    "ClassScanner's QUEST branch). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover the plea for a drink at every stage: at 10 the two options '
    '(enough; Morgan: to 20), at 20 and 30 the beer held or not (given: to 30, the advice, the stake added or dropped '
    'at the NPC with a full pack, the hammer and garlic advice) or its removal failing, at 30 the stake handed again '
    'when neither the pack nor the bank holds one, any other stage, the quest unregistered and a null NPC, with failure '
    'sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('dr-harlow-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
