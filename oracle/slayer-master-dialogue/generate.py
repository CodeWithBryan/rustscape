"""Run the original SlayerMasterDialogue (content/global/skill/slayer/SlayerMasterDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with its own overlay (oracle/slayer-master-dialogue/stand-ins) and record what it
does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/slayer-master-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('slayer_master_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/global/skill/slayer/SlayerMasterDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'SlayerMasterDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin '
    '1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s overlay '
    '(oracle/slayer-master-dialogue/stand-ins: the quest kit\'s overlay copied, plus Player.hasItem, '
    'Container.remove(Item...), the original Skillcape.isMaster, DiaryType.VARROCK and three AchievementDiary statics, '
    'recorded) and the kit\'s recording stand-ins for Master, SlayerManager and Tasks and the original '
    'SlayerUtils.pluralise. Animal Magnetism is registered by its constructor values with base configs that give its '
    'getConfig override\'s values at the stages used. Registration is ClassScanner\'s DIALOGUE branch; talking is '
    'DialogueInterpreter.open(id, npc) or open(id, args...). The cases cover every master\'s greeting (Duradel\'s '
    'skillcape branch, Chaeldar\'s expression, Vannaka\'s diary branch with its claim, replacement and questions), '
    'the first task with and without room, the requirements, another assignment, the re-roll and the still-hunting '
    'answer, the tips, trade, Animal Magnetism\'s two quest stages with the blessed axe, opening by id and bad '
    'arguments, with failure sweeps. Not the SlayerManager, Master or Tasks bodies (world::slayer\'s own corpus), '
    'packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('slayer-master-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
