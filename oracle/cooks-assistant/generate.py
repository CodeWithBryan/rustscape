"""Run the original Cook's Assistant (its Quest class and the Lumbridge cook's dialogue) on JDK 11 over the dialogue
content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and record
what it does. The first quest port of the quest-content kit (docs/quest-kit.md).

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins. The original Quest,
QuestRepository, Quests and Requirement.kt are listed among them, so they replace the dialogue-dsl stand-ins of the
same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/cooks-assistant-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('cooks_assistant_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/lumbridge/quest/cooksassistant/LumbridgeCookDialogue.kt',
    'content/region/misthalin/lumbridge/quest/cooksassistant/CooksAssistant.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'Quests, Quest, QuestRepository, Requirement.kt, CooksAssistant and LumbridgeCookDialogue compiled unchanged on '
    'JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering the case\'s quest '
    'classes through ClassScanner\'s QUEST branch and the other quests the cook reads by their constructor values; '
    'recorded setVarp, setVarbit, jingle, openComponent, addExperience and removeAttribute; the ContentAPI quest '
    'functions as original text). The jingle Quest.finish draws from an unseeded `new Random()` is recorded '
    'without its id (oracle/quests pins it). Registration of the dialogue is ClassScanner\'s DIALOGUE branch; '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the cook at every stage band (before the quest, '
    'during it with no, some and all ingredients handed in, after it), the start, each hand-in, the finish with '
    'its reward screen, the after-quest options and The Lost Tribe\'s branch, with failure sweeps. Not packet '
    'bytes, the reward screen\'s close event, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('cooks-assistant', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
