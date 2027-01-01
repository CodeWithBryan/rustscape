"""Run the original GemTraderDialogue (content/region/desert/alkharid/dialogue/GemTraderDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins and Reldo's overlay of the quest kit (oracle/reldo-dialogue/stand-ins: its Container with containItems and remove(Item...)). Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/gem-trader-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('gem_trader_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/desert/alkharid/dialogue/GemTraderDialogue.kt',
    'content/region/misthalin/varrock/quest/familycrest/FamilyCrest.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "content/region/desert/alkharid/dialogue/GemTraderDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the original FamilyCrest, Quest and QuestRepository under Reldo's overlay of the quest kit (oracle/reldo-dialogue/stand-ins: the quest kit with its Container's containItems and remove(Item...)): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc). The cases walk every clause: the greeting at each stage, the shop (NPC.openShop, the kit's recording stand-in; refused once) or the refusal; at stage 12 the third topic, Avan's whereabouts (stage 13); the quest unregistered, with every recorded call of chosen actions failing once in turn. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('gem-trader-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
