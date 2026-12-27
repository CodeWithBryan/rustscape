"""Run the original WiloughDialogue (content/region/misthalin/varrock/dialogue/WiloughDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it does.
Gertrude's Cat (docs/gertrudes-cat.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/wilough-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('wilough_dialogue_cases', HERE / 'cases.py')

# The port's own class first, then the framework sources replacing the dialogue-dsl stand-ins (as gertrude-dialogue).
SOURCES = [
    'content/region/misthalin/varrock/dialogue/WiloughDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WiloughDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 '
    'and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player '
    'whose QuestRepository is the original, with GERTRUDES_CAT registered from its constructor values as a base-only '
    'quest). Registration is ClassScanner\'s DIALOGUE branch; talking is DialogueInterpreter.open(id, npc) or '
    'open(id, args...). The cases cover the stage 0 brag, stage 10 to the price (declined, without the coins, paid: '
    'the coins removed, the item message and setStage(20)), stages 20 to 50, a stage without a branch, the quest '
    'unregistered, and the id field from the NPC, the brother NPC, an Integer, null or no argument, with failure '
    'sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('wilough-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
