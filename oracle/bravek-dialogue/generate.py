"""Run the original BravekDialogue (content/region/kandarin/ardougne/quest/plaguecity/dialogue/BravekDialogue.kt) on JDK 11 with the original PlagueCity quest class over the
dialogue content kit (oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/bravek-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('bravek_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/kandarin/ardougne/quest/plaguecity/dialogue/BravekDialogue.kt',
    'content/region/kandarin/ardougne/quest/plaguecity/PlagueCity.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/kandarin/ardougne/quest/plaguecity/dialogue/BravekDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering PlagueCity through "
    "ClassScanner's QUEST branch): "
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases walk every topic menu before stage 14 (the recipe with and without space, a failing add), the hangover cure at 14 (held, banked, missing, with no local Bravek and with two), the warrant from 15 (with and without room), the cured branch (the warrant held, stages 99 and 100), opening with an NPC id, null or a string, Continues past the end and failure sweeps. findLocalNPC is the kit stand-in ContentAPIFindLocalNPC.kt: every NPC of the case is local (no regions). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('bravek-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
