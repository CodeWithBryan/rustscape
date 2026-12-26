"""Run the original ArchaeologistDialogue, ArchaeologistDialogueFile (content/region/desert/quest/deserttreasure/ArchaeologistDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/archaeologist-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('archaeologist_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/desert/quest/deserttreasure/ArchaeologistDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/ArchaeologistDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit '
    'with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, '
    "registering DesertTreasure through ClassScanner's QUEST branch and the six quests its requirement check reads as "
    'base-only definitions): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and '
    "recording stand-ins) with the kit stand-ins. Registration is ClassScanner's DIALOGUE branch (the no-argument "
    'constructor, init()); talking is DialogueInterpreter.open(id, npc). The cases walk every clause of the builder '
    'file: stage 0 with each requirement short alone and none met, and with all of them every option (the etchings '
    'given), stages 1 to 8 (the translation held and missing, the book read and not, the partnership '
    "taken and refused twice, a female player's line), stages no clause names, the quest unregistered, opening with "
    'an id or nothing, Continues past the end, unlisted buttons and failure sweeps. BookInterface.openBook is the kit '
    'stand-in (recorded, never run: the book is its own port); TranslationBook is compile-only. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('archaeologist-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
