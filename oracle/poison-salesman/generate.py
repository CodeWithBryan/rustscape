"""Run the original PoisonSalesman (content/region/fremennik/rellekka/quest/thefremenniktrials/PoisonSalesman.kt) on
JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. The poison salesman in Seers' Village, the low-alcohol keg of Manni's trial in The Fremennik Trials (docs/fremennik-trials.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/poison-salesman-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('poison_salesman_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the framework sources the
# quest overlay's Player needs, replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/fremennik/rellekka/quest/thefremenniktrials/PoisonSalesman.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'PoisonSalesman (PoisonSalesman.kt), with Quests, Quest, QuestRepository and Requirement.kt, compiled unchanged '
    'on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, with The Fremennik Trials registered '
    'by its constructor values as a base-only quest). Registration is ClassScanner\'s DIALOGUE branch; talking is '
    'DialogueInterpreter.open(id, npc). MurderMystery\'s companion constant is a compile-only kit stand-in (oracle/content-kit/stand-ins/content/region/kandarin/quest/murdermystery). Murder Mystery is registered by its constructor values as a base-only quest too. The cases cover both topics at each stage band of each quest, the whole sales pitch, the keg with and without the coins, the Murder Mystery topics with and without the pungent pot, the poison clue, closing mid-way and failure sweeps. Not packet bytes, real interfaces or definitions, or a live '
    'session.'
)

if __name__ == '__main__':
    kit.main('poison-salesman', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
