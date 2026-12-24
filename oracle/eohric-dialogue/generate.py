"""Run the original EohricDialogue (content/region/asgarnia/burthorpe/dialogue/EohricDialogue.kt) and EohricDialogueFile on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/eohric-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('eohric_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/burthorpe/dialogue/EohricDialogue.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/EohricDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/HaroldDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/asgarnia/burthorpe/dialogue/EohricDialogue.kt and quest/deathplateau/EohricDialogueFile.kt '
    '(with HaroldDialogueFile.kt for resetNpc, DeathPlateau.kt, Quest.java and QuestRepository.java) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins and the quest kit\'s overlay (oracle/quest-kit/stand-ins). Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the castle talk before stage 5, the file at stages 5 to 12 (Harold named: stage 10 and '
    'resetNpc; the drink hint: stage 12), stages past 12, an unregistered quest and a null NPC, with every recorded '
    'call of chosen actions failing once in turn. HaroldDialogueFile itself is not exercised here. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('eohric-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
