"""Run the original CaveMonk (content/region/misc/entrana/dialogue/CaveMonk.java) on JDK 11
over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins),
and record what it does. Lost City (docs/lost-city.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/cave-monk-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('cave_monk_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misc/entrana/dialogue/CaveMonk.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'CaveMonk, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: the original '
    "QuestRepository; Skills.getLevel, getPrayerPoints and decrementPrayerPoints and Properties.setTeleportLocation "
    'recorded and answered from the case). Lost City is registered by its constructor values (questDefinitions: '
    "Quest(LOST_CITY, 83, 82, 3, 147, 0, 1, 6) with the base members): the dialogue reads getStage only, which LostCity "
    "does not override. Registration is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). "
    'The cases cover the monk at stages 0 and 10 (none of your business) and past them (the warning, the options, '
    'turning back, and taking the risk with the Prayer level and points above, at and below 2), the options screen\'s '
    'other buttons, continuing past the end and the quest unregistered (getQuest null: the NullPointerException), with '
    'failure sweeps. Not packet bytes, the prayer drain\'s skill update, the teleport, or a live session.'
)

if __name__ == '__main__':
    kit.main('cave-monk', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
