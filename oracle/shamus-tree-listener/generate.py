"""Run the original ShamusTreeListener (content/region/misthalin/quest/priestinperil/ShamusTreeListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/shamus-tree-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('shamus_tree_listener_cases', HERE / 'cases.py')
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
    'content/region/misthalin/lumbridge/quest/lostcity/ShamusTreeListener.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ShamusTreeListener (with Quests, Quest, QuestRepository and Requirement.kt, which the overlay needs) compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with '
    "the quest kit overlay (oracle/quest-kit/stand-ins: its NPC's static-NPC members, the static Shamus made once at "
    'class load and its flags kept per case; sendNPCDialogue as original text over the recording interpreter; '
    "GameWorld.Pulser.submit recorded with the pulse's delay, the pulse not run; the listener kit's "
    "InterfaceManager.open patch not applied) and the kit's SkillingTool stand-in (getHatchet answered from the case). "
    "Registration is ClassScanner's InteractionListener branch: the constructor's init block (Shamus initialised, "
    'walking, invisible), then defineListeners(). The cases cover the registration (twice, and a chop before it), '
    'Chop on the tree with and without a usable hatchet (the message), Shamus shown (made visible and sent to his '
    "spawn) or already shown, the shout and its pulse, the option's case, other options and a node that is not the "
    "tree, with failure sweeps (not of the constructor's calls: a failure there is the reflective construction's "
    "InvocationTargetException). Not the pulse's body (Shamus hidden once nobody talks to him: the native port's own "
    "tests), the dialogue (shamus-dialogue), packet bytes or a live session."
)

if __name__ == '__main__':
    kit.main('shamus-tree-listener', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
