"""Run the original DrezelMonumentDialogue (content/region/misthalin/quest/priestinperil/DrezelMonumentDialogue.java)
on JDK 11 with the original PriestInPeril quest class over the dialogue content kit (oracle/content-kit/dialogue.py)
with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it does. Priest in Peril
(docs/priest-in-peril.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/drezel-monument-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('drezel_monument_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the framework sources replacing the
# dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/quest/priestinperil/DrezelMonumentDialogue.java',
    'content/region/misthalin/quest/priestinperil/PriestInPeril.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'DrezelMonumentDialogue, PriestInPeril, Quests, Quest, QuestRepository and Requirement.kt '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest '
    "kit overlay (oracle/quest-kit/stand-ins: the original QuestRepository registering PriestInPeril through "
    "ClassScanner's QUEST branch and Nature Spirit by its constructor values; recorded the game attributes, the "
    'saved talkedDrezel flag, the container calls and the whole of Quest.finish with PriestInPeril.finish). '
    "Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    'The cases cover Drezel at the monument at every stage band (17: the damage explained, stage 18; 18: the essence '
    'counted for each amount of pure and plain essence against the stored count, and the quest finished with a full '
    'and a full inventory; 100: the warning about Morytania (talkedDrezel) or, once warned, the Nature Spirit bands '
    'at or below 5 (the greeting and the first option) and at 100), the quest unregistered and a null NPC, with '
    "failure sweeps. Not NSDrezelDialogue (the content kit's compile-only stand-in, "
    "whose construction fails: Nature Spirit's stages 6 to 99 and the second greeting option's end open it), packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('drezel-monument-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
