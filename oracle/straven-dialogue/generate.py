"""Run the original StravenDialogue (content/region/misthalin/varrock/quest/shieldofarrav/StravenDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/straven-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('straven_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/StravenDialogue.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/region/asgarnia/burthorpe/quest/heroesquest/StravenDialogueFile.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "StravenDialogue with ShieldofArrav (its statics and items; the class is not registered), Quests, Quest, "
    "QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the "
    "dialogue content kit with Reldo's overlay (oracle/reldo-dialogue/stand-ins: the quest kit's with the five-argument item zoom ShieldofArrav.finish calls; the kit's compile-only stand-ins "
    "for the plugins ShieldofArrav.newInstance names). Shield "
    "of Arrav and Heroes' Quest are base-only quests by their constructor values (questDefinitions). Registration of "
    "the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover "
    "Straven before the Phoenix lead (the brush-off), at 40, 50 and 60 (the menu's three topics, the mission given: "
    "setStage 60 and phoenix-mission), at 60 with the mission (the report missing; handed over for the key, the key "
    "added or dropped, setStage 70 and phoenix-gang; the report not removed) and without it (the door, then nothing), "
    "at 70 and 100 (not a member; the key lost and replaced, held or banked; the three topics), at 100 with Heroes' "
    "Quest not started or done, unknown buttons, Continues past the ends, the quests unregistered and a null NPC, with "
    "failure sweeps. At 100 with Heroes' Quest under way, Heroes' Quest's StravenDialogueFile (compiled unchanged, the DialogueBuilderFile) at stages 1 to 6 and 99: every clause, the candlestick traded (removed or not, the armband added or dropped, setStage 6) and a null NPC. Not packet "
    "bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('straven-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
