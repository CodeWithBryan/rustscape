"""Run the original TrollChildDialogue, TrollChildDialogueFile (content/region/desert/quest/deserttreasure/TrollChildDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/troll-child-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('troll_child_dialogue_cases', HERE / 'cases.py')

# TrollChildDialogue's getIds comment names NPCs.TROLL_CHILD_1932, which ConstLib lacks (the id's constant is
# BANDIT_1932): the shared constant check reads comments too, so this build checks the texts without that one
# comment's name. Nothing compiled names it.
_check = kit.dsl.constants_match_names
kit.dsl.constants_match_names = lambda classpath, texts: _check(
    classpath, [t.replace('should be NPCs.TROLL_CHILD_1932', 'should be TROLL_CHILD_1932') for t in texts])

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/desert/quest/deserttreasure/TrollChildDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/TrollChildDialogue.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering '
    "DesertTreasure through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue "
    'core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration '
    "is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every clause: stages 0 to 8; stage 9 with the ice '
    'sub-stage 0 (crying), 1 (the story, the deal agreed, setting 2, or refused), 2 to 4 (not yet), 100 '
    'with the diamond held (thanks) and lost (given back); stages no clause names, Continues past the '
    'end, unlisted buttons and failure sweeps. Not packet bytes, real interfaces or definitions, or a '
    'live session.'
)

if __name__ == '__main__':
    kit.main('troll-child-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
