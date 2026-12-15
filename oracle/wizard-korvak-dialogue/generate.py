"""Run the original WizardKorvakDialogue (content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt) on JDK 11 over the listener kit (oracle/content-kit/listener.py) and
record what it does. Laid out by tools/listener_scaffold.py.

The source is compiled unchanged on top of the dialogue kit build with the unchanged InteractionListener interface and
the listener kit's recording InteractionListeners. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/wizard-korvak-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
cases = load('wizard_korvak_dialogue_cases', HERE / 'cases.py')

SOURCES = ['content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt']
SCOPE = (
    'content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the listener kit: '
    'WizardKorvakDialogue\'s registration (ClassScanner\'s InteractionListener branch) and its talk-to handler, '
    'DialogueLabeller.open of WizardKorvakDialogueFile on the NPC, then the whole conversation through the Continue packet: '
    'both option lists (with and without the omni-talisman), the free medium pouch (never owned, owned in each container '
    'hasAnItem searches, obtained or not, no room), buying a large or giant pouch (owned in a bank, exact coins with no '
    'free slot, enough coins with and without room, too few, the coin removal failing), the repair pages and both repairs '
    '(paid or not, a pouch repaired or not, too few coins, the other pouch), the omni-tiara and omni-staff (male or not, '
    'missing items, no room), Why so jumpy, Never mind, closing mid-way and continuing after the end; the client\'s case, '
    'an unregistered option, before registration, the player as the node, a second definition; each designed case with '
    'its recorded calls failing in turn. hasAnItem is the kit\'s ContentAPIHasAnItem.kt (the case\'s containers, '
    '"pohStorage"); player.pouchManager is the port\'s overlay of the kit\'s Player with the kit\'s PouchManager '
    '(repair(id) answers the case\'s "pouchRepair"; the real PouchManager.repair is pinned by the runecrafting corpus). '
    'Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('wizard-korvak-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
