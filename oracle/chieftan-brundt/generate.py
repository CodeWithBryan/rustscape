"""Run the original ChieftanBrundt (content/region/fremennik/rellekka/quest/thefremenniktrials/ChieftanBrundtDialogue.kt) on JDK 11 with The Fremennik
Trials registered as a base-only quest over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. The Fremennik Trials' start and finish (docs/fremennik-trials.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/chieftan-brundt-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('chieftan_brundt_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/fremennik/rellekka/quest/thefremenniktrials/ChieftanBrundtDialogue.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ChieftanBrundt (ChieftanBrundtDialogue.kt with GenerateFremennikName and cleanupAttributes), '
    'Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib '
    '1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose '
    'QuestRepository is the original, with The Fremennik Trials registered by its constructor values as a base-only '
    'quest (FremennikTrials.kt declares a package its folder does not name, which the kit\'s provenance cannot map: '
    'its own journal and finish are the quests corpus\'s); its '
    'incrementAttribute and hasItem as the original bodies; ContentAPI sendItemDialogue and the quest functions, '
    'hasRequirement among them, as original text; the kit\'s Random.Default recorded as kotlinRandomRange and '
    'answered from the case\'s kdraws). Registration of the dialogue is ClassScanner\'s DIALOGUE branch; talking is '
    'DialogueInterpreter.open(id, npc). The cases cover the greeting and the four topics before the quest, the offer '
    'declined and accepted (start), the Sigmund trade chain (the hunting map exchanged for the report, the report, '
    'the trade item, sigmund-steps 5 and 4 with its incrementAttribute), the vote counts (0, 1, 3 and 6, 7: the '
    'welcome, the Fremennik name drawn, the attributes cleaned up and finish; 2 and unset, where nothing is said), '
    'the five topics after the quest by the saved name (Koschei, the north, the outerlanders), the seal of passage '
    'refused (Lunar Diplomacy\'s requirements unmet, or the seal held or worn) and given, male and female forms, an '
    'unregistered quest, closing mid-way and failure sweeps. Not packet bytes, real interfaces or definitions, or a '
    'live session.'
)

if __name__ == '__main__':
    kit.main('chieftan-brundt', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
