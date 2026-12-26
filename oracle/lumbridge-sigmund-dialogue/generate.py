"""Run the original SigmundDialogue (content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java) on JDK 11 with the original LostTribe quest class over the dialogue content kit
(oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/lumbridge-sigmund-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('lumbridge_sigmund_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java',
    'content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering LostTribe through "
    "ClassScanner's QUEST branch and Goblin Diplomacy and Rune Mysteries by their constructor values): "
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases walk the greeting, both topics to their ends, the start of The Lost Tribe (stage 10 and the tlt-witness attribute) with both quests complete, each requirement missing, the quest under way, complete and unregistered, an unlisted button, another of its NPC ids and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('lumbridge-sigmund-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
