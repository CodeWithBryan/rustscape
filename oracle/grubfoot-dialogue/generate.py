"""Run the original GrubfootDialogue (content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubfootDialogue.java)
on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins) and record what it does.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths; Goblin Diplomacy is registered base-only by its constructor values. Java/Kotlin
are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/grubfoot-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('grubfoot_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubfootDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'GrubfootDialogue (GrubfootDialogue.java), with Quests, Quest, QuestRepository and Requirement.kt, compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit\'s '
    'overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, with Goblin Diplomacy '
    'registered base-only by its constructor values). Registration is ClassScanner\'s DIALOGUE branch; talking is '
    'DialogueInterpreter.open(id, npc) for each of the four ids. The cases cover every stage branch (0, 10, 20, 30, '
    '100 and others), each walked to its end and past it, the quest unregistered, a null NPC and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('grubfoot-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
