"""Run the original TraibornDialogue (content/region/misthalin/varrock/quest/demonslayer/TraibornDialogue.java) with
DemonSlayer on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) and record what it does.

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins and this port's overlay
(oracle/traiborn-dialogue/stand-ins: Shield of Arrav's weapons master's overlay copied, with Scenery's four-argument
constructor and SceneryBuilder.add recording the type and rotation). Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/traiborn-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('traiborn_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest classes and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/demonslayer/TraibornDialogue.java',
    'content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "TraibornDialogue, DemonSlayer (registered; its statics, its nested CaptainRovinDialogue and the kit's "
    "compile-only stand-ins for the other plugins its newInstance defines), Quests, Quest, QuestRepository and "
    "Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit "
    "with this port's overlay (oracle/traiborn-dialogue/stand-ins: Shield of Arrav's weapons master's overlay copied, "
    "with Scenery's four-argument constructor and SceneryBuilder.add recording the type and rotation). Registration "
    "of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover "
    "Traiborn at stage 0 (the thingummywut and the wizard, every option), at stage 20 (the key topic, the bones "
    "promised and the attribute saved, the bones held or not, the incantation: the closet added, faced, animated, the "
    "bones removed (either kind), the key added and the closet pulse run to its end: the face at 5, the closet "
    "removed at 7; the key already in the inventory and the bank), the stages whose greeting leads nowhere and the "
    "quest unregistered, with failure sweeps. Not packet bytes, real interfaces, scenery or definitions, or a live "
    "session."
)

if __name__ == '__main__':
    kit.main('traiborn-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
