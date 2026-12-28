"""Run the original ArchaeologicalExpertListener (content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out after oracle/priest-in-peril-use-listener.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/archaeological-expert-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('archaeological_expert_listener_cases', HERE / 'cases.py')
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
    'content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertListener.kt',
    'content/region/misthalin/digsite/quest/thedigsite/TheDigSite.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'ArchaeologicalExpertListener, TheDigSite, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on '
    'JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the Dig Site overlay '
    '(oracle/dig-site/stand-ins: the quest kit overlay, a Player whose QuestRepository is the original, registering '
    "TheDigSite through ClassScanner's QUEST branch; PacketDispatch's sendModelOnInterface; Container.getSlot and "
    'ContentAPI.replaceSlot as a model, one slot per held id in ascending id order; the listener kit\'s '
    'InterfaceManager.open patch not applied, the overlay already has one). The cases cover the registration (twice, '
    'and a use before it) and each item the file names used on the expert and walked through: the unidentified '
    'liquid (one, two, with the powder held), nitroglycerin, the chemical powder, the ancient talisman (stage 6, 5 and '
    '7; the talisman not held), the stone tablet (stage 11: the quest finished; 10; the tablet not held), ammonium '
    'nitrate and an unlisted item (the fallback), with failure sweeps. Not packet bytes, the live inventory or a '
    'live session.'
)


if __name__ == '__main__':
    kit.main('archaeological-expert-listener', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/dig-site/stand-ins')
