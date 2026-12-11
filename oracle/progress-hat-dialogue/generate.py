"""Run the original ProgressHatDialogue (content/minigame/mta/ProgressHatDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/progress-hat-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('progress_hat_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/minigame/mta/ProgressHatDialogue.java']
SCOPE = (
    'content/minigame/mta/ProgressHatDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc) or open(id, args...). With the Mage Training Arena dialogues\' overlay (oracle/mta-dialogues/stand-ins: ActivityData, SavedData, Player.hasItem, Container.add(item, player), GroundItemManager.create(item, player), NPC.clear()) and the kit\'s MageTrainingArenaPlugin, MTAShop and TelekineticZone stand-ins. The cases cover talking to the hat (its four totals, none), the destroy prompt with yes (held, not held), no, a null hat, a first argument that is not an Item and a button the menu does not list, an unregistered key and a close mid-way. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('progress-hat-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/mta-dialogues/stand-ins')
