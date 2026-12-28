"""Run the original RestlessGhostDialogue (content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhostDialogue.java) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/restless-ghost-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('restless_ghost_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhostDialogue.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhostPlugin.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhostSkull.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/SkullDropPlugin.java',
    'content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhost.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'RestlessGhostDialogue, RestlessGhostPlugin (with its RestlessGhostNPC), RestlessGhostSkull and SkullDropPlugin with RestlessGhost, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port\'s overlay (oracle/restless-ghost-dialogue/stand-ins: the quest kit\'s overlay copied, with GameAttributes.getAttributes().containsKey recorded, Morgan\'s NPC members (setRespawn, setAttribute), an AbstractNPC content makes (recorded "abstractNpc") with its init, CombatPulse.setStyle recorded, Scenery.transform, and RestlessGhostNPC\'s overridden members compile-only). Registration of the dialogue is ClassScanner\'s DIALOGUE branch; talking is DialogueInterpreter.open(id, npc); the handlers are registered by newInstance (registerOption) and run by sceneryOption, useWith (the first handler at the scenery that allows the item, its handle called directly) and itemOption; RestlessGhostPlugin\'s static GHOST is cleared before each of its cases (resetStatic) and the ghost\'s hiding pulse is run by the pulse action. The cases cover the dialogue without the amulet worn (the three answers) and with it at stage 20 (the skull\'s story, stage 30), 30 (with and without the skull), 40 and any other stage; the coffins\' open, close and search (the ghost made once, shown unless the quest is complete or it is already shown, the pulse hiding it), the altar at stage 30 (the skull added or dropped, varp 728, stage 40, the skeleton made, set and attacking) and at other stages, the spare skull\'s altar (complete or not, held, banked or neither), the skull on each coffin (closed: the hint; removed or not: the finish), the skull\'s drop, unknown options and buttons, a null NPC, with failure sweeps. Not packet bytes, real interfaces or definitions, RestlessGhostNPC\'s own tick, isAttackable, finalizeDeath and isHidden (the npc-classes corpus), or a live session.'
)

if __name__ == '__main__':
    kit.main('restless-ghost-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
