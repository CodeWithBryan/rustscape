"""Run the original BoyDialoguePlugin (content/region/asgarnia/taverley/quest/witchshouse/BoyDialoguePlugin.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/boy-dialogue-plugin-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('boy_dialogue_plugin_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/taverley/quest/witchshouse/BoyDialoguePlugin.java',
    'content/region/asgarnia/taverley/quest/witchshouse/WitchsHouse.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'BoyDialoguePlugin with WitchsHouse, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering WitchsHouse through "
    "ClassScanner's QUEST branch). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases cover the greeting before the quest (both answers to the sob, the '
    'ball asked for and refused or accepted with the quest started), the question at stage 10 without the ball, the '
    'ball given back (removed, or the removal failing) and the quest finished with its reward screen, the boy too busy '
    'after the quest or at stage 100, the quest unregistered, with failure sweeps. Not packet bytes, real interfaces '
    'or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('boy-dialogue-plugin', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
