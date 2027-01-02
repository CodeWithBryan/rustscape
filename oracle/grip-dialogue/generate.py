"""Run the original GripDialogue, GripDialogueFile (content/region/asgarnia/burthorpe/quest/heroesquest/GripDialogue.kt) on JDK 11 over the
dialogue content kit (oracle/content-kit/dialogue.py) and record what it does.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/grip-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('grip_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class (with
# ShieldofArrav, whose gang functions it calls) and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/burthorpe/quest/heroesquest/GripDialogue.kt',
    'content/region/asgarnia/burthorpe/quest/heroesquest/HeroesQuest.kt',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/asgarnia/burthorpe/quest/heroesquest/GripDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the dialogue content kit with Reldo\'s overlay of the quest kit '
    '(oracle/reldo-dialogue/stand-ins: a Player whose QuestRepository is the original, registering HeroesQuest '
    "through ClassScanner's QUEST branch; ShieldofArrav, Lost City, Merlin's Crystal and Dragon Slayer base-only by "
    "their constructor values). Registration is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every path: the papers not yet taken (held: removed, griptookpapers; not removed; not held), then the topics with and without gripsaidduties (the treasure room, the duties: gripsaidduties, the room, the key given or already held), the join after a topic. Continues past the end, unlisted buttons and failure sweeps. Not '
    'packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('grip-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
