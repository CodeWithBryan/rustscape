"""Run the original RewardsGuardianDialogue (content/minigame/mta/RewardsGuardianDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/rewards-guardian-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('rewards_guardian_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/minigame/mta/RewardsGuardianDialogue.java']
SCOPE = (
    'content/minigame/mta/RewardsGuardianDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc) or open(id, args...). With the Mage Training Arena dialogues\' overlay (oracle/mta-dialogues/stand-ins: ActivityData, SavedData, Player.hasItem, Container.add(item, player), GroundItemManager.create(item, player), NPC.clear()) and the kit\'s MageTrainingArenaPlugin, MTAShop and TelekineticZone stand-ins. The cases cover Talk-to and the trade option\'s open (more than one argument) for a new and a started player, every page, who he is, the trade of points (the shop opened after the end), bye, a button the menu does not list, an unregistered key, an open without an NPC argument and a close mid-way. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('rewards-guardian-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/mta-dialogues/stand-ins')
