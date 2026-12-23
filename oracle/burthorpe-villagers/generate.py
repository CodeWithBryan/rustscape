"""Run the original Burthorpe villagers (BreocaDialogue, CeolburgDialogue, HildDialogue, HygdDialogue, OcgaDialogue, PendaDialogue in content/region/asgarnia/burthorpe/dialogue) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/burthorpe-villagers-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('burthorpe_villagers_cases', HERE / 'cases.py')

DP = 'content/region/asgarnia/burthorpe/quest/deathplateau/'
BD = 'content/region/asgarnia/burthorpe/dialogue/'
SOURCES = [BD + n + 'Dialogue.kt' for n in ['Breoca', 'Ceolburg', 'Hild', 'Hygd', 'Ocga', 'Penda']] + [
           'core/api/ApiExtensions.kt', DP + 'DeathPlateau.kt', 'content/data/Quests.kt', 'core/game/node/entity/player/link/quest/Quest.java',
           'core/game/node/entity/player/link/quest/QuestRepository.java', 'core/game/requirement/Requirement.kt']
SCOPE = (
    'BreocaDialogue.kt, CeolburgDialogue.kt, HildDialogue.kt, HygdDialogue.kt, OcgaDialogue.kt and PendaDialogue.kt '
    '(content/region/asgarnia/burthorpe/dialogue, with core/api/ApiExtensions.kt, DeathPlateau.kt, Quest.java and QuestRepository.java) '
    'compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build with the kit stand-ins (IntArray.random() recorded as kotlinRandom and answered from the case\'s kdraws: '
    'oracle/content-kit/stand-ins/content/region/asgarnia/burthorpe/dialogue/KotlinRandom.kt) and the quest kit\'s overlay. '
    'Registration is ClassScanner\'s DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover each villager '
    'before and after Death Plateau is complete, every line drawn, Hild\'s CeolburgDialogue instance, an unregistered quest and a null '
    'NPC, with every recorded call of chosen actions failing once in turn. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('burthorpe-villagers', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
