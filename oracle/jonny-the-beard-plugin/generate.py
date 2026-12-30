"""Run the original JonnytheBeardPlugin (content/region/misthalin/varrock/quest/shieldofarrav/JonnytheBeardPlugin.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/jonny-the-beard-plugin-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('jonny_the_beard_plugin_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/JonnytheBeardPlugin.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "JonnytheBeardPlugin with ShieldofArrav (its statics; the class is not registered), Quests, Quest, "
    "QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the "
    "dialogue content kit with Reldo's overlay (oracle/reldo-dialogue/stand-ins). Registration of the dialogue is "
    "ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the beer refused, "
    "the Phoenix mission's message (phoenix-mission true, false, of another type), Continues past the end and a null "
    "NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('jonny-the-beard-plugin', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
