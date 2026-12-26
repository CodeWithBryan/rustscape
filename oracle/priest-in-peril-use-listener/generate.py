"""Run the original PriestInPerilUseListener (content/region/misthalin/quest/priestinperil/PriestInPerilUseListener.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/priest-in-peril-use-listener-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('priest_in_peril_use_listener_cases', HERE / 'cases.py')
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
    'content/region/misthalin/quest/priestinperil/PriestInPerilUseListener.kt',
    'content/region/misthalin/quest/priestinperil/PriestInPeril.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'PriestInPerilUseListener, PriestInPeril, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged on JDK 11 '
    'with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit with the quest kit overlay (oracle/quest-kit/stand-ins: '
    "a Player whose QuestRepository is the original, registering PriestInPeril through ClassScanner's QUEST branch; "
    'NPC.create and setName recorded; sendNPCDialogue as original text over the recording interpreter; the listener '
    "kit's InterfaceManager.open patch not applied, the overlay already has one). "
    'The cases cover the registration (twice, and a use before it), each of the six tool swaps (done, already done, the '
    'removal refused, twice), the golden key (never taken, lost at stage 14, 15 and 16, held, banked, in the inactive '
    'bank, refused, the quest unregistered), the well, the cell door (stage 15, Drezel created and his thanks sent; '
    'refused; past the stage; the quest unregistered: setQuestStage fails), the coffin (stage 16; refused; past it) and '
    'an unregistered item and scenery, with failure sweeps. Not packet bytes, the live inventory or a live session.'
)

if __name__ == '__main__':
    kit.main('priest-in-peril-use-listener', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
