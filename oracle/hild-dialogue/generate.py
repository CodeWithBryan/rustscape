"""Run the original HildDialogue (content/region/asgarnia/burthorpe/dialogue/HildDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/hild-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('hild_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/burthorpe/dialogue/HildDialogue.kt',
    'content/region/asgarnia/burthorpe/dialogue/CeolburgDialogue.kt',
    'core/api/ApiExtensions.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'HildDialogue.kt (with CeolburgDialogue.kt, which its newInstance builds) '
    '(content/region/asgarnia/burthorpe/dialogue, with core/api/ApiExtensions.kt, DeathPlateau.kt, Quest.java and QuestRepository.java) '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build with the kit stand-ins (IntArray.random() recorded as kotlinRandom and answered from the case\'s kdraws: '
    'oracle/content-kit/stand-ins/content/region/asgarnia/burthorpe/dialogue/KotlinRandom.kt) and the quest kit\'s overlay. '
    'Registration is ClassScanner\'s DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the villager '
    'before and after Death Plateau is complete, every line drawn, an unregistered quest and a null '
    'NPC, with every recorded call of chosen actions failing once in turn. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('hild-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
