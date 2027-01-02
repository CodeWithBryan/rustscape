"""Run the original AvanDialogue (content/region/misthalin/varrock/quest/familycrest/AvanDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins and Reldo's overlay of the quest kit (oracle/reldo-dialogue/stand-ins: its Container with containItems and remove(Item...)). Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/avan-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('avan_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/varrock/quest/familycrest/AvanDialogue.kt',
    'content/region/misthalin/varrock/quest/familycrest/SwapGauntletsHelper.kt',
    'content/region/misthalin/varrock/quest/familycrest/FamilyCrest.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "content/region/misthalin/varrock/quest/familycrest/AvanDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the original FamilyCrest, SwapGauntletsHelper, Quest and QuestRepository under Reldo's overlay of the quest kit (oracle/reldo-dialogue/stand-ins: the quest kit with its Container's containItems and remove(Item...)): the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is DialogueInterpreter.open(id, npc). The cases walk every clause: busy before stage 13, the perfect gold asked for at 13 (stage 14), its progress at 14, the jewellery at 15 (held: his piece, stage 16; or not), Johnathon's whereabouts (16), the crest pieces asked after (17 to 19: held in the inventory or the bank, or lost and given again), the completed quest's gauntlets (each SwapGauntletsHelper answer), the quest unregistered, with every recorded call of chosen actions failing once in turn. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('avan-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/reldo-dialogue/stand-ins')
