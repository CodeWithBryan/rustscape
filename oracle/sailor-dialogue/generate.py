"""Run the original SailorDialogue (content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikSailorDialogue.kt)
on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. The Fremennik Trials' sailor, Sigmund's trade chain
(docs/fremennik-trials.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sailor-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sailor_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the framework sources the
# quest overlay's Player needs, replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikSailorDialogue.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'SailorDialogue (FremennikSailorDialogue.kt), with Quests, Quest, QuestRepository and Requirement.kt, compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit '
    'overlay (oracle/quest-kit/stand-ins: its Player, whose incrementAttribute is the original body; ContentAPI '
    'addItem and removeItem as original text). The dialogue reads no quest. Registration is ClassScanner\'s '
    'DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover each open branch in its order '
    '(the love ballad 3699 exchanged for the flower 3698, the flower held, sigmundreturning, sigmund-steps 2, '
    'sigmund-started with its incrementAttribute, and nothing), the ballad with no room, the trade item\'s line '
    'shown again on each Continue, closing mid-way and failure sweeps. Not packet bytes, real interfaces or '
    'definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('sailor-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
