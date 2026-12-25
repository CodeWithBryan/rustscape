"""Run the original SigliTheHuntsman (content/region/fremennik/rellekka/quest/thefremenniktrials/SigliTheHuntsman.kt) on
JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. Sigli the Huntsman, a councillor of The Fremennik Trials, his trial and his trade-chain link (docs/fremennik-trials.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sigli-the-huntsman-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sigli_the_huntsman_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the framework sources the
# quest overlay's Player needs, replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/fremennik/rellekka/quest/thefremenniktrials/SigliTheHuntsman.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'SigliTheHuntsman (SigliTheHuntsman.kt), with Quests, Quest, QuestRepository and Requirement.kt, compiled unchanged '
    'on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, with The Fremennik Trials registered '
    'by its constructor values as a base-only quest). Registration is ClassScanner\'s DIALOGUE branch; talking is '
    'DialogueInterpreter.open(id, npc). The cases cover each open branch in its order (the bowstring, the map, sigmundreturning, sigmund-steps 6 and 5, the vote given, the draugen killed, complete, started, not started), the trial with each choice and the talisman, the vote with and without the charged talisman, the trade-chain lines and exchange with and without the bowstring, mistyped attributes, closing mid-way and failure sweeps. Not packet bytes, real interfaces or definitions, or a live '
    'session.'
)

if __name__ == '__main__':
    kit.main('sigli-the-huntsman', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
