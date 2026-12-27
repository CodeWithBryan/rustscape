"""Run the original GertrudesCatDialogue (content/region/misthalin/varrock/dialogue/GertrudesCatDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) with the quest kit's overlay (oracle/quest-kit/stand-ins), and record what it does.
Gertrude's Cat (docs/gertrudes-cat.md).

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/gertrudes-cat-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('gertrudes_cat_dialogue_cases', HERE / 'cases.py')

# The port's own class first, then the framework sources replacing the dialogue-dsl stand-ins (as gertrude-dialogue).
SOURCES = [
    'content/region/misthalin/varrock/dialogue/GertrudesCatDialogue.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'GertrudesCatDialogue, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin '
    '1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins: '
    "a Player whose QuestRepository is the original, with GERTRUDES_CAT registered from its constructor values as a "
    "base-only quest; the content kit's PulseManager recording run(pulse) as pulseRun and keeping the pulse, and the "
    "overlay's Pulser recording submit as submitPulse and keeping it; the kit's pulse action runs one pulse() of a "
    "kept pulse). Registration is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The "
    'cases cover Fluffs (2997) at stages 10 to 100: Talk-with (the miaow before 60, the line after), Pick-up and '
    'Stroke with their pulses run tick by tick to their end at each stage (and past it), the 7-tick end pulse of '
    "Stroke, the 545 stage's end, the quest unregistered and a non-NPC argument, with failure sweeps. Not the pulses' "
    "own scheduling (the Pulser's ticks, a player's other pulses), packet bytes, real interfaces or definitions, or a "
    'live session.'
)

if __name__ == '__main__':
    kit.main('gertrudes-cat-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
