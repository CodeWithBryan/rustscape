"""Run the original EdmondDialogue (content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt) on JDK 11 with the original PlagueCity quest class over the
dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/edmond-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('edmond_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt',
    'content/region/kandarin/ardougne/quest/plaguecity/PlagueCity.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering PlagueCity through "
    "ClassScanner's QUEST branch): "
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases walk the quest offer at stage 0 through both option menus (and unlisted buttons), the dwellberries at 1, the gas mask carried, worn or missing at 2, the soil at 3 (dug, 0 to 4 buckets, the attributes of the wrong type), 4 to 98, the finish at 99 (with room and without), and at 100 the spare scroll (taught, held, given, with no room), for Edmond and the tunnel Edmond, Continues past the end and failure sweeps. UndergroundCutscene is the kit stand-in (start() recorded, never run). The overlay Player and the kit ContentAPI getAttribute read a /save: key as given (the original GameAttributes strips the prefix), so the cases store the attributes under the prefixed keys. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('edmond-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
