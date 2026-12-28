"""Run the original EblisMirrorsDialogue, EblisMirrorsDialogueFile (content/region/desert/quest/deserttreasure/EblisMirrorsDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/eblis-mirrors-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('eblis_mirrors_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/desert/quest/deserttreasure/EblisMirrorsDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/EblisMirrorsDialogue.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering '
    "DesertTreasure through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue "
    'core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration '
    "is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every clause: stage 8 (the mirrors explained, the '
    "quest to 9, the stage moved), stages 9 and 10 with all four diamonds' sub-stages at 100 and with "
    'each one short, stage 100 with the ancient staff held, and without it (the 80,000-coin staff bought, '
    'a refused removal, too few coins, declined), both Eblis ids, stages no clause names, Continues past '
    'the end, unlisted buttons and failure sweeps. Not packet bytes, real interfaces or definitions, or a '
    'live session.'
)

if __name__ == '__main__':
    kit.main('eblis-mirrors-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
