"""The listener kit (oracle/content-kit/listener.py) over the quest kit's overlay (oracle/quest-kit/stand-ins), as
the Kandarin quest ports of members-batch-1 build it (Waterfall Quest, Tree Gnome Village, Monk's Friend, Clock
Tower): the port's quest class registered through ClassScanner's QUEST branch, and this folder's stand-ins
(stand-ins/) added on top. Each own stand-in replaces the overlay file of its path, or adds a file no other build has,
in these builds only (recorded in each port's provenance at its own path). Modelled on
oracle/horror-from-the-deep-kit.

`load()` returns the listener kit module with the class patched; the port's generate.py calls its `main`.
`quest_sources(path)` is the quest class and the framework sources replacing the dialogue-dsl stand-ins.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'

FRAMEWORK = [
    'content/data/Quests.kt',
    'core/game/node/entity/player/link/quest/Quest.java',
    'core/game/node/entity/player/link/quest/QuestRepository.java',
    'core/game/requirement/Requirement.kt',
]

WATERFALL = 'content/region/kandarin/quest/waterfall/WaterfallQuest.kt'
TREE_GNOME_VILLAGE = 'content/region/kandarin/quest/tree/TreeGnomeVillage.kt'
MONKS_FRIEND = 'content/region/kandarin/ardougne/quest/monksfriend/MonksFriend.kt'
CLOCK_TOWER = 'content/region/kandarin/ardougne/quest/clocktower/ClockTower.kt'


def quest_sources(quest):
    return [quest] + FRAMEWORK


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load():
    kit = _load('content_kit_listener', ROOT / 'oracle/content-kit/listener.py')
    # The quest kit's overlay InterfaceManager already has open(Component) (recorded "openComponent"): the listener
    # kit's patch adding one is not applied (as death-plateau-interaction-listener).
    kit.PATCHES = [p for p in kit.PATCHES if p[0] != 'core/game/node/entity/player/link/InterfaceManager.java']
    # The quest kit's ContentAPI has anyInEquipment, which the listener kit's ContentAPIDoors.kt also has: this
    # build drops the quest kit's copy, so the member is defined once (the listener kit's).
    kit_patch = kit.patch

    def patch(name, text):
        text = kit_patch(name, text)
        if name == 'core/api/ContentAPI.kt':
            at = text.find('\nfun anyInEquipment(player: Player, vararg ids: Int): Boolean {\n')
            if at >= 0:
                text = text[:at + 1] + text[text.index('\n}\n', at) + 3:]
        return text

    kit.patch = patch
    base = kit.ListenerKit

    class Kit(base):
        def __init__(self, unchanged=(), overlay=None):
            super().__init__(unchanged, overlay)
            own, deps = self.read_stand_ins(OWN)
            for name, text in own.items():
                if name in self.overlay:
                    # Replacing the overlay's file: recorded at its own path in place of the overlay's.
                    del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
                    self.overlay[name] = text
                    kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
                    kit.c.SOURCES.update(deps[name])
                else:
                    # A class no other build has: a kit stand-in, recorded (at its own path) when initialised.
                    self.stand_ins[name], self.deps[name] = text, deps[name]
                    self.paths[name] = kit.rel(OWN / name)

    kit.ListenerKit = Kit
    return kit
