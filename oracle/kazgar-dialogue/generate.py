"""Run the original KazgarDialogue (content/region/misthalin/dorgeshuun/quest/thelosttribe/KazgarDialogue.kt) on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) and record what it does.

The sources are compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins (GoblinFollower records its calls). Java/Kotlin
are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/kazgar-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('kazgar_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/dorgeshuun/quest/thelosttribe/KazgarDialogue.kt']
SCOPE = (
    'KazgarDialogue compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit '
    '(GoblinFollower recorded, never run): the dialogue-dsl build with the kit stand-ins. Registration is '
    "ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc) (the NPC's getShownNPC read). The "
    'cases walk both options to their ends (the way to the mine: end(), then GoblinFollower.sendToMines), an '
    'unlisted button, Continues past the ends, a null NPC and failure sweeps. Not packet bytes, real interfaces or '
    'definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('kazgar-dialogue', SOURCES, cases, SCOPE, __doc__)
