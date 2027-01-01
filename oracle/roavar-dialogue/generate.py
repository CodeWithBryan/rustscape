"""Run the original RoavarDialogue (content/region/morytania/canifis/dialogue/RoavarDialogue.kt, with the RoavarDialogueFile
it opens and CreatureOfFenkenstrain under the quest kit overlay) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/roavar-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('roavar_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the file it opens, the quest
# class and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/morytania/canifis/dialogue/RoavarDialogue.kt',
    'content/region/morytania/quest/creatureoffenkenstrain/RoavarDialogueFile.kt',
    'content/region/morytania/quest/creatureoffenkenstrain/CreatureOfFenkenstrain.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = cases.SCOPE
if __name__ == '__main__':
    kit.main('roavar-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
