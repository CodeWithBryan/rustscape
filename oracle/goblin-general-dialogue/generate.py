"""Run the original GDiplomacyCutscene.GoblinGeneralDialogue with the original LostTribe quest class on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) with this port's overlay
(oracle/goblin-general-dialogue/stand-ins), and record what it does. The Lost Tribe's stage 43 (docs/lost-tribe.md).

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins. The original Quest,
QuestRepository, Quests and Requirement.kt are listed among them, so they replace the dialogue-dsl stand-ins of the
same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/goblin-general-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('goblin_general_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GDiplomacyCutscene.java',
    'content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubFoot.java',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'GDiplomacyCutscene (its GoblinGeneralDialogue registered), GrubFoot, LostTribe, Quests, Quest, QuestRepository and '
    'Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit '
    "with this port's overlay (oracle/goblin-general-dialogue/stand-ins: the quest kit's overlay copied, plus "
    "Player.getEmoteManager and NPC's compile-only setDirection and transform; the kit's recording Repository.findNPC "
    'and EmoteManager.unlock, and compile-only stand-ins for the activity, camera, region and path classes the '
    "cutscene names). Goblin Diplomacy is base-only by its constructor values (questDefinitions); LostTribe is "
    "registered through ClassScanner's QUEST branch. Registration of the dialogue is ClassScanner's DIALOGUE branch; "
    'talking is DialogueInterpreter.open(id, npc). The cases walk The Lost Tribe at 43 with either general (the '
    "legend, the three answers and their loops back, the story to the emotes, the attribute, varbit 532 and stage "
    "44, the goodbyes), one general only (the other null), Goblin Diplomacy at 30 or unregistered at 43, GrubFoot's "
    'varp, and Goblin Diplomacy complete at other Lost Tribe stages (the boredom), with failure sweeps. Not '
    "Goblin Diplomacy's own branches (its stages 0 to 30 without the Lost Tribe at 43: the arguments, the armour, "
    'the cutscene), packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('goblin-general-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
