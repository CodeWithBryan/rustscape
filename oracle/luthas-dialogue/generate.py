"""Run the original LuthasDialogue (content/region/karamja/dialogue/LuthasDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/luthas-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('luthas_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/karamja/dialogue/LuthasDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/karamja/dialogue/LuthasDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    "talking is DialogueInterpreter.open(id, npc). This port's overlay (oracle/luthas-dialogue/stand-ins: the quest kit's "
    "overlay copied, for its GroundItem(item, location, player) and GroundItemManager.create, with Quests, Quest, "
    "QuestRepository and Requirement.kt compiled unchanged) records GlobalData's luthasTask and karamjaBananas. The cases walk the greeting without "
    'the task (the job: the task given; the customs officer), the task with the crate short of ten bananas (the '
    'reminder that goes on to the customs officer lines), and with ten or more (the 30 coins, the fields reset, '
    'stashed-rum turned into /save:wydin-rum, the coins dropped when the pack is full); unknown buttons, Continues '
    'past the ends, a null or missing NPC argument and failure sweeps. Not packet bytes, real interfaces or '
    'definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('luthas-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
