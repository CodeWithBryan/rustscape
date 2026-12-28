"""Run the original EblisCollectionsListeners (in content/region/desert/quest/deserttreasure/EblisDialogue.kt) on JDK 11 over the listener kit
(oracle/content-kit/listener.py, which builds on the dialogue kit) with the quest kit overlay, and record what it does.
Laid out by tools/listener_scaffold.py.

The source is compiled unchanged with DesertTreasure and the quest framework sources. Java/Kotlin are test oracles
only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/eblis-collections-listeners-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('eblis_collections_listeners_cases', HERE / 'cases.py')
# The quest kit's overlay InterfaceManager already has open(Component) (recorded "openComponent"): the listener kit's
# patch adding one (recorded "openInterface") is not applied to this build.
kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
# The quest kit's ContentAPI has anyInEquipment (Peer the Seer's), which the listener kit's ContentAPIDoors.kt also
# has: this build drops the quest kit's copy, so the member is defined once (the listener kit's).
_kit_patch = kit.patch


def _patch(name, text):
    text = _kit_patch(name, text)
    if name == 'core/api/ContentAPI.kt':
        # the original text the marker inserted: the member up to its closing brace
        at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
        if at >= 0:
            text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
    return text


kit.patch = _patch

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/desert/quest/deserttreasure/EblisDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/EblisDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and '
    'ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins: a Player whose '
    "QuestRepository is the original, registering DesertTreasure through ClassScanner's QUEST branch; the listener "
    "kit's InterfaceManager.open patch not applied, the overlay already has one): EblisCollectionsListeners' "
    'registration and its seven use-with handlers on Eblis: the logs, bars and glass handed over in their loops (one '
    'held, several, more than the loop takes, the count already at or near its limit, every removal refused), the '
    "bones, ashes, charcoal and blood rune once each (given, already given, refused) with Eblis's thanks, an item no "
    'handler names, another NPC, before registration and a second definition, with failure sweeps. Not packet bytes, '
    'the live inventory or a live session.'
)

if __name__ == '__main__':
    kit.main('eblis-collections-listeners', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
