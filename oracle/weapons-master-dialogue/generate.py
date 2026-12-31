"""Run the original WeaponsMasterDialogue, ShieldArravPlugin and CertificatePlugin
(content/region/misthalin/varrock/quest/shieldofarrav/) on JDK 11 with the original ShieldofArrav over the dialogue
content kit (oracle/content-kit/dialogue.py) with this port's overlay (oracle/weapons-master-dialogue/stand-ins), and
record what they do. Shield of Arrav's scope is docs/shield-of-arrav.md.

The sources are compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/weapons-master-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('weapons_master_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the classes it is
# checked with and the framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/varrock/quest/shieldofarrav/WeaponsMasterDialogue.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldArravPlugin.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/CertificatePlugin.java',
    'content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    "WeaponsMasterDialogue, ShieldArravPlugin and CertificatePlugin with ShieldofArrav (its statics and items; the "
    "class is not registered), Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 with "
    "Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with this port's overlay "
    "(oracle/weapons-master-dialogue/stand-ins: Black Knights' Fortress's overlay copied, with RegionManager's "
    "getLocalNPCs, the climbs, the autowalk door, SceneryBuilder and NPC visibility recorded, plus the five-argument "
    "item zoom ShieldofArrav.finish calls; the kit's compile-only stand-ins for the other plugins "
    "ShieldofArrav.newInstance names and PickupHandler). Shield of Arrav is a base-only quest by its constructor "
    "values (questDefinitions). Registration of the dialogue is ClassScanner's DIALOGUE branch, the two handlers' "
    "their newInstance (registerOption); talking is DialogueInterpreter.open(id, npc), the thief's open(id, npc, "
    "true); the scenery options are the sceneryOption action, the items' the itemOption action and the certificate "
    "halves the useItem action. The cases cover the weapons master (a stranger attacked, a Phoenix's two topics, the "
    "thief stopped and attacked), the bookcase at stage 10 (ReldoDialogue's \"book\" opened, not registered here: "
    "oracle/reldo-dialogue has it) and other stages, the three doors by gang, mission, key and stage, the chest and "
    "the cupboard opened, shut and searched (the shield halves at stage 70: taken, held, banked or dropped when "
    "full), the hideout ladder, the certificates' and the report's read, the crossbow's take (no weapons master, a "
    "stranger stopped; a Phoenix's take casts the kit's Item to a GroundItem and fails, the live take is refused by "
    "name) and the certificate halves joined, with failure sweeps. Not packet bytes, real interfaces, scenery or "
    "definitions, the walks themselves, or a live session."
)

if __name__ == '__main__':
    kit.main('weapons-master-dialogue', SOURCES, cases, SCOPE, __doc__,
             overlay=ROOT / 'oracle/weapons-master-dialogue/stand-ins')
