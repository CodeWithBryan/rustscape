"""Run the original WizardTowerPlugin.WizardMizgogDialogue (content/region/misthalin/wiztower/handlers/
WizardTowerPlugin.java) with ImpCatcher on JDK 11 over the dialogue content kit (oracle/content-kit/dialogue.py) and
record what it does.

The sources are compiled unchanged on top of the dialogue-dsl build with the kit's stand-ins and this port's overlay
(oracle/wizard-mizgog-dialogue/stand-ins: the quest kit's overlay copied, with a Scenery that has transform(id) and a
SceneryBuilder with the three-argument replace ImpCatcher.finish calls). Java/Kotlin are test oracles only; --check
never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/wizard-mizgog-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('wizard_mizgog_dialogue_cases', HERE / 'cases.py')

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest classes and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java',
    'content/region/misthalin/wiztower/quest/ImpCatcher.java',
    'content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'WizardTowerPlugin (its WizardMizgogDialogue registered), ImpCatcher, RuneMysteries, Quests, Quest, '
    'QuestRepository and Requirement.kt compiled unchanged on JDK 11 with Kotlin 1.8.20 and ConstLib 1.4.28 over the '
    "dialogue content kit with this port's overlay (oracle/wizard-mizgog-dialogue/stand-ins: the quest kit's overlay "
    "copied, a Player whose QuestRepository is the original, registering ImpCatcher through ClassScanner's QUEST "
    "branch; a Scenery with transform(id) and SceneryBuilder's three-argument replace, recorded). Registration of the "
    "dialogue is ClassScanner's DIALOGUE branch; talking is DialogueInterpreter.open(id, npc). The cases cover "
    'Mizgog before the quest (the three demands and their answers; "I\'ll try": quest.start and syncronizeTab; '
    'declined), during it (no bead, some, all four: the beads handed over, the lock, the face and animation, the '
    "pulse submitted and run: ImpCatcher.finish with its reward screen, the table read and replaced or kept, the "
    'amulet added or dropped, and the tab), after it (the two questions), other stages and the quest unregistered, '
    'with failure sweeps. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('wizard-mizgog-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=HERE / 'stand-ins')
