"""Run the original HaroldDialogue (content/region/asgarnia/burthorpe/dialogue/HaroldDialogue.kt) and HaroldDialogueFile on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/harold-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('harold_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/burthorpe/dialogue/HaroldDialogue.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/HaroldDialogueFile.kt',
    'content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/asgarnia/burthorpe/dialogue/HaroldDialogue.kt and quest/deathplateau/HaroldDialogueFile.kt '
    '(with DeathPlateau.kt, Quest.java and QuestRepository.java) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins and the quest kit\'s overlay (oracle/quest-kit/stand-ins). Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the plugin\'s own talk (the ale given or not) before and during the quest (the file opened without a return), the file at stages 10 (stage 11), 11, 12 (the ale: stage 12 and Harold\'s money), 13 and 14 (the topics, the Blurberry Special given or not), 15 and 16 to 29 (the IOU or the combination written again, the ale), the jump stage, an unregistered quest and a null NPC, with every recorded call of chosen actions failing once in turn. The drinks run on: each task runTask kept (the burp, "Arrh. That hit the spot!", the Blurberry Special\'s four: Wow!, the glow at Harold\'s location, the drunk line, walking again) is run by the case\'s runTask action as its pulse would, once or twice. The wager covers the input dialogue\'s callback (nothing, a negative, too much, no coins, too few, refused, taken) at stages 13 and 14, the warning, the dice game opened (interface 99 and the player\'s name; DiceGameInterfaceListener has its own corpus) and its stored close callback invoked by the attrCall action (or none stored), then the outcome: lost, won, won all, Harold out of money and his IOU (stage 15), and at stage 14 each of the four drunk lines ((1..4).random() from the case\'s draws) with a win, too little money or none left. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('harold-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
