"""Run the original AzzanadraDialogue, AzzanadraDialogueFile (content/region/desert/quest/deserttreasure/AzzanadraDialogue.kt) on JDK 11 over the dialogue content kit
(oracle/content-kit/dialogue.py) and record what it does. Laid out by tools/content_scaffold.py.

The source is compiled unchanged on top of the dialogue-dsl build (its unchanged classes, inserted original text and
recording stand-ins) with the kit's stand-ins. Java/Kotlin are test oracles only; --check never rewrites a fixture.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = 'runs/azzanadra-dialogue-oracle'  # where the kit builds (tools/run_oracles.py reads this name)


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kit = load('content_kit_dialogue', ROOT / 'oracle/content-kit/dialogue.py')
cases = load('azzanadra_dialogue_cases', HERE / 'cases.py')

# This port's own stand-ins (stand-ins/: the overlay Player plus getSpellBookManager, and the content kit's
# SpellBookManager plus setSpellBook and update) on top of the quest kit's overlay: each replaces the overlay file of its
# path, or the kit stand-in of its path, in this build only, recorded in this port's provenance at its own path, so no
# other corpus is affected.
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'


class Kit(kit.Kit):
    def __init__(self, overlay=None, unchanged=()):
        super().__init__(overlay, unchanged)
        own, deps = self.read_stand_ins(OWN)
        for name, text in own.items():
            if name in self.overlay:
                del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
            self.overlay[name] = text
            self.replaced.add(name.rsplit('.', 1)[0])
            kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
            kit.c.SOURCES.update(deps[name])


kit.Kit = Kit

# The port's own class first (tools/test_content_scaffold.py reads its area from it), then the quest class and the
# framework sources replacing the dialogue-dsl stand-ins.
SOURCES = [
    'content/region/desert/quest/deserttreasure/AzzanadraDialogue.kt',
    'content/region/desert/quest/deserttreasure/DesertTreasure.kt',
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]
SCOPE = (
    'content/region/desert/quest/deserttreasure/AzzanadraDialogue.kt compiled unchanged on JDK 11 with '
    'Kotlin 1.8.20 and ConstLib 1.4.28 over the dialogue content kit with the quest kit overlay '
    '(oracle/quest-kit/stand-ins: a Player whose QuestRepository is the original, registering '
    "DesertTreasure through ClassScanner's QUEST branch): the dialogue-dsl build (its unchanged dialogue "
    'core and DSLs, inserted original text and recording stand-ins) with the kit stand-ins. Registration '
    "is ClassScanner's DIALOGUE branch (the no-argument constructor, init()); talking is "
    'DialogueInterpreter.open(id, npc). The cases walk the stage-10 speech to its end (the message, '
    'finishQuest with its reward screen, the spellbook set to ANCIENT and updated), the end with the '
    'stage moved, both ids, stages no clause names, the quest unregistered, Continues past the end and '
    "failure sweeps. The player's SpellBookManager is the port's stand-in (stand-ins/: setSpellBook and "
    "update recorded, not run; the tab and varbit are the spells port's), the overlay Player plus "
    'getSpellBookManager. Not packet bytes, real interfaces or definitions, or a live session.'
)

if __name__ == '__main__':
    kit.main('azzanadra-dialogue', SOURCES, cases, SCOPE, __doc__, overlay=ROOT / 'oracle/quest-kit/stand-ins')
