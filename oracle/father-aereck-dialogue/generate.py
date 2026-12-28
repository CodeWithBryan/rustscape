"""Run the original FatherAereckDialogue (content/region/misthalin/lumbridge/quest/therestlessghost/FatherAereckDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/father-aereck-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('father_aereck_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/quest/therestlessghost/FatherAereckDialogue.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhost.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "FatherAereckDialogue with RestlessGhost, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port's overlay (oracle/father-aereck-dialogue/stand-ins: the quest kit's overlay copied, with GameAttributes.getAttributes().containsKey recorded). Registration of the dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover the welcome before the quest (the four-option menu: the gravestone's interface 652 and the Lumbridge diary task, Saradomin's two menus, the church, the quest declined or accepted: quest.start and syncronizeTab) and after it (the three-option menu), each stage's opening (10 with and without restless-ghost:urhney, 20, 30, 40), unknown buttons, Continues past the ends, the quest unregistered and a null NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('father-aereck-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
