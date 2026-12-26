"""Run the original ReldoDialogue (content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java) on JDK 11
with the original ShieldofArrav and LostTribe over the dialogue content kit (oracle/content-kit/dialogue.py) with this
port's overlay (oracle/reldo-dialogue/stand-ins), and record what it does. The Lost Tribe's brooch (docs/lost-tribe.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/reldo-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('reldo_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest classes and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ReldoDialogue, ShieldofArrav (its BOOK; the class is not registered), LostTribe, Quests, Quest, QuestRepository '
    'and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content '
    "kit with this port's overlay (oracle/reldo-dialogue/stand-ins: the quest kit's overlay copied, plus "
    "AchievementDiary's four statics Reldo calls recorded and answered from the case's flags, DiaryType.VARROCK, and "
    "inert stand-ins for the other plugins ShieldofArrav.newInstance names). The Knight's Sword and Shield of Arrav "
    "are base-only quests by their constructor values (questDefinitions); LostTribe is registered through "
    "ClassScanner's QUEST branch. Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    'DialogueInterpreter.open(id, npc), the bookcase\'s open(id, npc, "book"). The cases walk the greeting menu (with '
    'and without the brooch at Lost Tribe stage 40 and others), the brooch to stage 42, the diary (claim, replace, '
    "the three topics, see you later), Shield of Arrav at 0 (the quest started; trade; librarian), 10 (the book's "
    'whereabouts; the book taken or dropped when full), 20 (Baraeck, setStage 30), 30 and later (small talk), The '
    "Knight's Sword at 10 (the Imcando dwarves, setStage 20; the other topics), an argument of the wrong type, "
    'unregistered quests, unlisted buttons, Continues past the ends and failure sweeps. Not packet bytes, real '
    'interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('reldo-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
