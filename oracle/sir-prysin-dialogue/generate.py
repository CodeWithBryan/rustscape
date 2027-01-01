"""Run the original SirPyrsinDialogue, DemonSlayerPlugin and DSlayerDrainPlugin
(content/region/misthalin/varrock/quest/demonslayer/) with DemonSlayer on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what they do.

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins and this port's overlay
(oracle/sir-prysin-dialogue/stand-ins: Traiborn's overlay copied, with the NPC's lock, unlock and transform recorded
and QuestData.getDemonSlayer). Java/Kotlin are test oracles only; --check never
rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/sir-prysin-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('sir_prysin_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest classes and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/demonslayer/SirPyrsinDialogue.java',
    'content/region/misthalin/varrock/quest/demonslayer/DemonSlayerPlugin.java',
    'content/region/misthalin/varrock/quest/demonslayer/DSlayerDrainPlugin.java',
    'content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "SirPyrsinDialogue, DemonSlayerPlugin and DSlayerDrainPlugin with DemonSlayer (registered; its statics, its "
    "nested CaptainRovinDialogue and the kit's compile-only stand-ins for the other plugins its newInstance defines), "
    "Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib "
    "1.4.28 over the dialogue content kit with this port's overlay (oracle/sir-prysin-dialogue/stand-ins: Traiborn's "
    "overlay copied, with the NPC's lock, unlock and transform recorded and QuestData.getDemonSlayer). Registration "
    "of the dialogue is ClassScanner's DIALOGUE branch, the two handlers' their newInstance (registerOption); talking "
    "is DialogueInterpreter.open(id, npc), the drain's line open(883, 883, \"key\"); the drain's and the sewer key's "
    "options are the sceneryOption action, Delrith's the NPC option action, the bucket on the drain the useWith "
    "action and the Silverlight pulse the pulse action. The cases cover Sir Prysin at stage 0 and after the quest "
    "(another Silverlight: held anywhere, bought, too poor), stage 10 (every branch of the story to key hunting), "
    "stage 20 (the keys missing and every reminder, the keys held: no room, the pulse run to its end with Prysin on "
    "his tile or not, the keys gone early; the drain's line), stage 30 (Silverlight held anywhere or lost), the "
    "drain's search, the sewer key's take (room or not), Delrith's attack (Silverlight wielded or not), the weakened "
    "Delrith's banish, the bucket poured (each branch of the key's washing) and the quest unregistered, with failure "
    "sweeps. Not packet bytes, real interfaces, scenery or definitions, combat, or a live session."
)

if __name__ == '__main__':
    kit.main('sir-prysin-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
