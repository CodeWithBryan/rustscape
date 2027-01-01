"""Run the original DenulthDialogue (content/region/asgarnia/burthorpe/dialogue/DenulthDialogue.kt) and DenulthDialogueFile on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/denulth-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('denulth_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/burthorpe/dialogue/DenulthDialogue.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DenulthDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/trollstronghold/DenulthDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/region/asgarnia/burthorpe/quest/trollstronghold/TrollStronghold.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/asgarnia/burthorpe/dialogue/DenulthDialogue.kt and burthorpe/quest/deathplateau/DenulthDialogueFile.kt and Troll Stronghold\'s DenulthDialogueFile '
    '(with DeathPlateau.kt, TrollStronghold.kt, Quest.java and QuestRepository.java) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins and the quest kit\'s overlay (oracle/quest-kit/stand-ins). Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the quest offered (stages 0 to 4: stage 5), the reminder topics (5 to 21), the certificate (22: stage 23; 23: held or lost), the map and the combination (24 to 26: each missing, both handed over and finishQuest), the completed quest\'s Godric topics (Troll Stronghold\'s setQuestStage failing, as no Troll Stronghold class is registered), Troll Stronghold registered (started at stage 1, its file at stages 1 to 7 with the climbing boots owned or not, 8 to 10, 11 and 12, its completed topics), an unregistered quest and a null NPC, with every recorded call of chosen actions failing once in turn. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('denulth-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
