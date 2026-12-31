"""Run the original SeerDialogue (content/region/kandarin/seers/dialogue/SeerDialogue.kt) and the Scorpion
Catcher file it opens (SCSeerDialogue) with the original ScorpionCatcher quest class on JDK 11 over the dialogue content
kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins) and Scorpion Catcher's stand-ins (oracle/scorpion-catcher-kit; an inert SeerDiaryDialogue in stand-ins/), and record what it does.
Scorpion Catcher (docs/scorpion-catcher.md). Modelled on oracle/fred-the-farmer-dialogue.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/seer-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
load('scorpion_catcher_kit', ROOT / 'oracle/scorpion-catcher-kit/kit.py').patch(kit, HERE / 'stand-ins')
cases = load('seer_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then its file, the quest class and
# the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/kandarin/seers/dialogue/SeerDialogue.kt',
    'content/region/kandarin/quest/scorpioncatcher/SCSeerDialogue.kt',
    'content/region/kandarin/quest/scorpioncatcher/ScorpionCatcher.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = cases.SCOPE

if __name__ == '__main__':
    kit.main('seer-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
