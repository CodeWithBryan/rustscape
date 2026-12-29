"""Run the original FaladorSquireDialogue (content/region/asgarnia/falador/dialogue/FaladorSquireDialogue.java) and
FaladorNodePlugin (content/region/asgarnia/falador/handlers/FaladorNodePlugin.java) with TheKnightsSword on JDK 11 over
the dialogue content kit (oracle/content-kit/dialogue.py) with The Knight's Sword's overlay
(oracle/the-knights-sword/stand-ins, shared by the quest's corpora), and record what they do.

The original Quest, QuestRepository, Quests and Requirement.kt are listed among the sources, so they replace the
dialogue-dsl stand-ins of the same paths. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/falador-squire-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('falador_squire_dialogue_cases', HERE / 'cases.py')

SOURCES = [
    'content/region/asgarnia/falador/dialogue/FaladorSquireDialogue.java',
    'content/region/asgarnia/falador/handlers/FaladorNodePlugin.java',
    'content/region/asgarnia/falador/quest/TheKnightsSword.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "FaladorSquireDialogue and FaladorNodePlugin with TheKnightsSword, Quests, Quest, QuestRepository and "
    "Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit "
    "with The Knight's Sword's overlay (oracle/the-knights-sword/stand-ins: Black Knights' Fortress's overlay with "
    "Redbeard Frank's AchievementDiary statics, answered from the case's flags, and DiaryType.FALADOR; the kit's "
    "compile-only ForceMovement). The dialogue is registered by ClassScanner's DIALOGUE branch, the plugin by its "
    "newInstance (registerOption); talking is DialogueInterpreter.open(id, npc), the scenery options the "
    "sceneryOption action and the park NPC's talk-to the option action. The cases cover the squire's chat at stages "
    "0 (every topic: the quest started with setStage(10) and the tab, or declined), 10, 20, 30, 40 (stage 50), 50 "
    "(the portrait held or not), 60 (the sword held: removed and the quest finished; or not) and 100, the diary "
    "branch (the replacement, the reward claimed, already claimed or not finished, every question with and without "
    "a claimed level), the cupboard's open, shut and search (the portrait held, taken, a full inventory: dropped), "
    "the mine cart, the crevice under Agility 42, the estate door and the park NPC, unknown buttons, Continues past "
    "the ends, the quest unregistered and a null NPC, with failure sweeps. The crevice at Agility 42 or more "
    "(ForceMovement) is not replayed: the native port refuses it by name. Not packet bytes, real interfaces, scenery "
    "or definitions, or a live session."
)

if __name__ == '__main__':
    kit.main('falador-squire-dialogue', SOURCES, cases, SCOPE, __doc__,
             overlay=ROOT / 'oracle/the-knights-sword/stand-ins')
