"""Run the original BananaCrateDialogue (content/region/karamja/handlers/BananaCrateDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/banana-crate-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('banana_crate_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/karamja/handlers/BananaCrateDialogue.java',
    'content/region/asgarnia/portsarim/handlers/PortSarimPlugin.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'BananaCrateDialogue and PortSarimPlugin with Quests, Quest, QuestRepository and Requirement.kt compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s '
    "overlay (oracle/banana-crate-dialogue/stand-ins: the quest kit's overlay copied, its Player starting at the "
    "case's location). The dialogue is registered through ClassScanner's DIALOGUE branch and opened by its key. The "
    "cases walk the dialogue (a banana taken, the pack full, No), PortSarimPlugin.newInstance (its eleven "
    'definition puts) and each option: the crate search (the full pack, the message and lock, the pulse: the rum '
    'found with wydin-rum, the pack full by then, or the dialogue), the sleeping guard (each mumble, the pulse\'s '
    'line), the jail doors (open, pick-lock by side), the icy cavern (enter: the teleport; exit: a dialogue no case '
    "registers), the monks' take-boat (their own dialogue, not registered here) and Wormbrain's attack with Dragon "
    "Slayer unregistered (getQuest null: the NullPointerException), the casts the other node kind fails and "
    'failure sweeps. Not the attack at stage 20 (Dragon Slayer\'s class is not compiled here), isWalk, packet '
    'bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('banana-crate-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
