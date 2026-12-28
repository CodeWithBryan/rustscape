"""Run the original WydinDialogue (content/region/asgarnia/portsarim/dialogue/WydinDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/wydin-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('wydin_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/portsarim/dialogue/WydinDialogue.java',
    'content/region/asgarnia/portsarim/handlers/WydinDoorPlugin.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WydinDialogue and WydinDoorPlugin with Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on '
    'JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s overlay '
    "(oracle/wydin-dialogue/stand-ins: the quest kit's overlay copied, GlobalData's wydinEmployee recorded, and "
    "ContentAPI's handleAutowalkDoor recorded with the door). Registration of the dialogue is ClassScanner's "
    "DIALOGUE branch; talking is DialogueInterpreter.open(id, npc); the door's lines are open(557, true, true). The "
    'cases walk the shopper (the shop, the banana recommendation, the job with the white apron held, worn, banked '
    'or missing: wydinEmployee set), the employee (the four options, the shop), the door lines for both, the '
    'argument lists open reads (args.length == 2 and the (boolean) args[1] cast), WydinDoorPlugin.newInstance (the '
    "door's definition put) and its handle (the apron not worn at x 3011..3018: the door lines; otherwise "
    "handleAutowalkDoor); unknown buttons, Continues past the ends and failure sweeps. Not getDestination (the "
    "door's side, DoorActionHandler.getDestination, left to the live world's door code), packet bytes, real "
    'interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('wydin-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
