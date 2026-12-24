"""Run the original KlarenseDialogue (content/region/asgarnia/portsarim/dialogue/KlarenseDialogue.java) on JDK 11 with the original
DragonSlayer quest class over the dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay
(oracle/quest-kit/stand-ins), and record what it does. Klarense selling the Lady Lumbridge (docs/dragon-slayer.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/klarense-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('klarense_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/asgarnia/portsarim/dialogue/KlarenseDialogue.java',
    'content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'KlarenseDialogue, DragonSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (the saved '
    "quest data's Dragon Slayer attributes recorded). Registration of the dialogue is ClassScanner's DIALOGUE "
    'branch; talking is DialogueInterpreter.open(744, npc), and the two-argument open (PortsObjectPlugin\'s gangplank '
    'refusal). The cases cover the ship sold at stage 20 (bought, too few coins), the ship already bought, the three '
    'topics before the quest, the ship disowned at 100, an unregistered quest and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('klarense-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
