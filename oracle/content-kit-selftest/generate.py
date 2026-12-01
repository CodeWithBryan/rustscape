"""The content kit's own corpus (docs/content-porting.md, "The kit's self-test"): what no port's corpus exercises yet,
recorded from the original and replayed natively by `suite::content_dialogues::kit_selftest`.

The ported MagicTutorDialogue (content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java, whose `open`
reads `args[0]` as the NPC and branches on `args.length == 2`) compiled unchanged on JDK 11 over the dialogue
content kit, with:

- `openArgs` (DialogueInterpreter.open(id, args...)) over every argument kind;
- an overlay (`stand-ins/` here) replacing the kit's System stand-in;
- a pinned source replacing a kit stand-in of its path: the original content/data/Quests.kt in place of the kit's.

Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/content-kit-selftest-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('content_kit_selftest_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java',
    # Replaces the kit's Quests stand-in (oracle/content-kit/stand-ins/content/data/Quests.kt).
    'content/data/Quests.kt',
]
SCOPE = (
    'The content kit itself, over content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java compiled '
    'unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28: openArgs (DialogueInterpreter.open(id, args...)) with '
    'an NPC and a boolean (the claim branch), an Item, null, an int and a string, booleans where the NPC is read, no '
    'arguments, an NPC index out of range alone and after an Item, with failure sweeps; an overlay stand-in replacing '
    'the kit System stand-in; and the pinned content/data/Quests.kt replacing the kit Quests stand-in. Not a port of '
    'any content beyond the magic tutor already ported, packet bytes or a live session.'
)

if __name__ == '__main__':
    kit.main('content-kit-selftest', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
