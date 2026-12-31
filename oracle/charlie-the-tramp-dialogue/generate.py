"""Run the original CharlieTheTrampDialogue (content/region/misthalin/varrock/quest/shieldofarrav/CharlieTheTrampDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/charlie-the-tramp-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('charlie_the_tramp_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/CharlieTheTrampDialogue.kt',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "CharlieTheTrampDialogue with ShieldofArrav (its statics; the class is not registered), Quests, Quest, "
    "QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the "
    "dialogue content kit with Reldo's overlay (oracle/reldo-dialogue/stand-ins). Shield of Arrav is a base-only quest "
    "by its constructor values (questDefinitions). Registration of the dialogue is ClassScanner's DIALOGUE branch; "
    "talking is DialogueInterpreter.open(id, npc). The cases cover the five topics (the name, none, a job, a coin: "
    "taken and the dialogue ended, or none held), the alley (thanks; joining: neither gang at stages 0 to 100, the "
    "quest started and set to 50 or set to 50, a Black Arm member, a Phoenix member), unknown buttons, Continues past "
    "the ends, the quest unregistered and a null NPC, with failure sweeps. Stages 201 to 221 and 291 to 320 are "
    "reached by no transition. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('charlie-the-tramp-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
