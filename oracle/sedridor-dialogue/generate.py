"""Run the original WizardTowerPlugin.SedridorDialogue with the original RuneMysteries quest class on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins),
and record what it does. The middle and the end of Rune Mysteries (docs/rune-mysteries.md).

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins. The original Quest,
QuestRepository, Quests and Requirement.kt are listed among them, so they replace the dialogue-dsl stand-ins of the
same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sedridor-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sedridor_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java',
    'content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WizardTowerPlugin (its SedridorDialogue registered), RuneMysteries, Quests, Quest, QuestRepository and '
    'Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue '
    'content kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the '
    "original, registering RuneMysteries through ClassScanner's QUEST branch; recorded setVarp, jingle, "
    'openComponent, container calls, GroundItemManager.create (groundCreate), Skillcape.isMaster/purchase, '
    'EssenceTeleport.teleport, Player.lock and GameWorld.Pulser.submit). The jingle Quest.finish draws from an '
    'unseeded `new Random()` is recorded without its id (oracle/quests pins it). Registration of the dialogue '
    "is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover Sedridor "
    'at every stage band (not started and the stages without a branch: the two options and their chats; 10: '
    'the head wizard, the talisman handed over or missing, the story, the package given or dropped and stage '
    "30, or declined; 20: the story; 30: the reminder with the package held or banked, and the lost package's "
    'retrieval up to its submitted pulse; 50: the notes lost, the secret, the notes taken, the talisman '
    'returned or dropped and the finish with its reward screen; complete: looking around, and the essence '
    'teleport with its diary task), with failure sweeps. The retrieval pulse is recorded, not run, so stage '
    "807 is not reached. Not packet bytes, the reward screen's close event, real interfaces or definitions, or "
    'a live session.'
)

if __name__ == '__main__':
    kit.main('sedridor-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
