"""Run the original RasoloDialogue, RasoloDialogueFile, RasoloTradeListeners (content/region/desert/quest/deserttreasure/RasoloDialogue.kt) on JDK 11 over the listener kit
(oracle/content-kit/listener.py, which builds on the dialogue kit; the file also declares RasoloTradeListeners) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/rasolo-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('rasolo_dialogue_cases', HERE / 'cases.py')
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
    'content/region/desert/quest/deserttreasure/RasoloDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/RasoloDialogue.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the listener content kit (the file also declares RasoloTradeListeners) with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering '
    "DesertTreasure through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue "
    'core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration '
    "is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk every clause: stages 0 to 8 (the shop, or not); '
    'stage 9 with the shadow sub-stage 0 (the shop, not, or the bargain agreed, setting 1, or refused), 1 '
    'and 2 (each reminder; the cross held at 2 traded for the ring, 3; the removal refused), 3 with the '
    'ring held or lost (another given), 4 and stage 10 (the shop, not, the lost ring offered only when it '
    'is not held); stages no clause names, Continues past the end, unlisted buttons and failure sweeps. '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('rasolo-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
