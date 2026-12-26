"""Run the original ArchaeologicalExpertDialogue, ArchaeologicalExpertDialogueFile (content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/archaeological-expert-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('archaeological_expert_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertDialogue.kt compiled unchanged '
    'on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit '
    'overlay (oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering '
    "DesertTreasure through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue "
    'core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration '
    "is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every clause: stage 1 (the etchings taken, the '
    'quest to 2, the stage moved), stage 2 (the translation given, the quest to 3), stage 3 with the '
    'translation held and lost (replaced), stages 4 to 15 and 100, and the fallback (every menu entry) at '
    'stage 0 and stages no clause names, the quest unregistered, Continues past the end, unlisted buttons '
    'and failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('archaeological-expert-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
