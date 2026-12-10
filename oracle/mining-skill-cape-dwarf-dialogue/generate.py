"""Run the original MiningSkillCapeDwarfDialogue (content/region/asgarnia/dwarfmine/dialogue/MiningSkillCapeDwarfDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/mining-skill-cape-dwarf-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('mining_skill_cape_dwarf_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/asgarnia/dwarfmine/dialogue/MiningSkillCapeDwarfDialogue.java']
SCOPE = (
    'content/region/asgarnia/dwarfmine/dialogue/MiningSkillCapeDwarfDialogue.java compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit: '
    'the dialogue-dsl build (its unchanged dialogue core and DSLs, inserted original text and recording stand-ins) '
    'with the kit stand-ins and the overlay of this port (stand-ins/: the Container of the kit plus add(Item...)). Registration is ClassScanner\'s DIALOGUE branch (the no-argument constructor, init()); '
    'talking is DialogueInterpreter.open(id, npc). The cases cover the greeting, the four-way menu with each branch (the guild, the ore pages, the skillcape below and at 99, no thanks), the offer and its price, the purchase with the coins and slots each way, the trimmed cape, a refused add of the cape or the hood, options out of range, a close mid-way, an unregistered key and an open without an NPC, with failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('mining-skill-cape-dwarf-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
