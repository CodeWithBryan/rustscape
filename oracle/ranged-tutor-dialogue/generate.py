"""Run the original RangedTutorDialogue (content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/ranged-tutor-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('ranged_tutor_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java',
    # The Claim option: open(id, npc, true), the two-argument open of the tutors.
    'content/region/misthalin/lumbridge/handlers/GameInstructorPlugin.java',
]
SCOPE = (
    'content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins. Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). GameInstructorPlugin, compiled unchanged too, is registered by '
    'its newInstance and its Claim handle run directly (the InteractPlugin lookup is the harness). The cases cover '
    'Talk-to (the basics, fletching back to the options, goodbye), and Claim (open with two arguments): the '
    'cooldown before, at and after the claim time, the bow or the arrows in each container, fewer than two free '
    'slots, the bow and then 25 arrows with the claim time written after each, either add refused, the option or '
    'the dialogue not registered, another option name, closed mid-way, opened without arguments and an unhandled '
    'button. The containers, adds, free slots, claim time and clock answer from the case (the kit stand-ins), not '
    'from real containers or a real clock. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('ranged-tutor-dialogue', SOURCES, cases, SCOPE, __doc__)
