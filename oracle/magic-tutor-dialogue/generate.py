"""Run the original MagicTutorDialogue (content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/magic-tutor-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('magic_tutor_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java',
    # The Claim option: open(id, npc, true), the two-argument open of the tutors.
    'content/region/misthalin/lumbridge/handlers/GameInstructorPlugin.java',
]
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). GameInstructorPlugin, compiled unchanged too, is registered by '
    'its newInstance and its Claim handle run directly (the InteractPlugin lookup is the harness). The cases cover '
    'Talk-to (the basics and runes back to the options, goodbye) and Claim (open with two arguments): the cooldown, '
    'the scan of 16x16 tiles for runes the player dropped (droppedBy for mind runes, getDropper for air runes; at '
    'the first and the last tile, of other players, without a dropper, outside the scan), fewer than two free slots, '
    'mind or air runes in the inventory or bank (worn runes are not checked), both, the 30 mind and 30 air runes '
    'with the claim time after each, refused adds, the option or the dialogue not registered, closed mid-way, '
    'opened without arguments and an unhandled button. The containers, adds, free slots, claim time, clock and '
    'ground items answer from the case (the kit stand-ins). A claim that scans every tile is swept over its last '
    'calls only (sweepLast). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('magic-tutor-dialogue', SOURCES, cases, SCOPE, __doc__)
