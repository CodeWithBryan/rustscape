"""Run the original WitchsPotionListener (content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotionListeners.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/witchs-potion-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('witchs_potion_listener_cases', HERE / 'cases.py')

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

SOURCES = [
    'content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotionListeners.kt',
    'content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotion.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WitchsPotionListener (with WitchsPotion, Quests, Quest, QuestRepository and Requirement.kt) compiled unchanged on '
    'JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay '
    "(oracle/quest-kit/stand-ins, WitchsPotion registered through ClassScanner's QUEST branch; the listener kit's "
    'InterfaceManager.open patch not applied) and the kit\'s ContentAPI sendItemZoomOnInterface (original text over the '
    "recording PacketDispatch). Registration is ClassScanner's InteractionListener branch (defineListeners()). The "
    'cases cover the registration (twice, and a drink before it), Drink-from on the cauldron at stage 40 (the message '
    'and finishQuest: the reward screen, the eye of newt, the Magic experience, stage 100 and the point), at stages 0, '
    '20, 39, 41 and 100, the quest unregistered, the option\'s case, other options and another node, with failure '
    'sweeps. Not the dialogue (hetty-dialogue), packet bytes or a live session.'
)

if __name__ == '__main__':
    kit.main('witchs-potion-listener', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
