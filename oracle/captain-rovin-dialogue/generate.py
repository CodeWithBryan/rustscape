"""Run the original DemonSlayer.CaptainRovinDialogue (an inner class of
content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java) on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) and record what it does.

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins and this port's overlay
(oracle/captain-rovin-dialogue/stand-ins: Traiborn's overlay copied unchanged). Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/captain-rovin-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('captain_rovin_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest classes and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "DemonSlayer with its inner CaptainRovinDialogue (registered; the kit's compile-only stand-ins for the other "
    "plugins its newInstance defines), Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 "
    "with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port's overlay "
    "(oracle/captain-rovin-dialogue/stand-ins: Traiborn's overlay copied unchanged). Registration of the dialogue is "
    "the registerInner action (the inner class built on a new DemonSlayer, then init(), as DemonSlayer.newInstance's "
    "definePlugins registers it); talking is DialogueInterpreter.open(id, npc). The cases cover every branch at stages "
    "0, 10, 20 (the demon, the key given, no room, the add refused, the key already in the inventory or the bank), 30 "
    "and 100, unknown buttons and the quest unregistered, with failure sweeps. Not packet bytes, real interfaces or "
    "definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('captain-rovin-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
