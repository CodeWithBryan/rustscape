"""Run the original KatrineDialogue (content/region/misthalin/varrock/quest/shieldofarrav/KatrineDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/katrine-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('katrine_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/KatrineDialogue.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/region/asgarnia/burthorpe/quest/heroesquest/KatrineDialogueFile.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "KatrineDialogue with ShieldofArrav (its statics and items; the class is not registered), Quests, Quest, "
    "QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the "
    "dialogue content kit with Reldo's overlay (oracle/reldo-dialogue/stand-ins: the quest kit's with the five-argument "
    "item zoom ShieldofArrav.finish calls; the kit's compile-only stand-ins for the plugins ShieldofArrav.newInstance "
    "names). Shield of Arrav and Heroes' Quest are base-only quests by their "
    "constructor values (questDefinitions). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is "
    "DialogueInterpreter.open(id, npc). The cases cover Katrine before Charlie's lead (the two topics), at 50 and 60 "
    "without the mission (every path of the gang's business, the mission given: setStage 60 and blackarm-mission), at "
    "60 with the mission (no crossbows, one, both: taken, setStage 70 and black-arm-gang; not removed), at 70 to 100 "
    "(a member, a Phoenix member, neither), at 100 with Heroes' Quest not started or done, unknown buttons, Continues "
    "past the ends, the quests unregistered and a null NPC, with failure sweeps. At 100 with Heroes' Quest under way, Heroes' Quest's KatrineDialogueFile (compiled unchanged) at stages 1 to 6 and 99: every clause, the candlestick traded and a null NPC. "
    "Not packet bytes, real interfaces or definitions, or a live "
    "session."
)

if __name__ == '__main__':
    kit.main('katrine-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
