"""The Kandarin quest kit (oracle/kandarin-quests-kit: the listener kit over the quest kit's overlay) with this
folder's stand-ins on top, as the Jungle Potion ports build it (trufitus-handler): the listeners' `Node` casts
(`asItem`, `asScenery`), and compile-only members JunglePotionListeners needs (`Animation.getDuration`) or original
text it calls (`RandomFunction.roll`), none reached by a case. Each replaces the file of its path in these builds
only (recorded in each port's provenance at its own path), so no other corpus's provenance changes. Modelled on
oracle/kandarin-quests-kit.

`load()` returns the listener kit module; the port's generate.py calls its `main`.
"""
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'
JUNGLE_POTION = 'content/region/karamja/quest/junglepotion/JunglePotion.kt'


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


kq = _load('kandarin_quests_kit', ROOT / 'oracle/kandarin-quests-kit/kit.py')
quest_sources = kq.quest_sources


def load():
    kit = kq.load()
    base = kit.ListenerKit

    class Kit(base):
        def __init__(self, unchanged=(), overlay=None):
            super().__init__(unchanged, overlay)
            own, deps = self.read_stand_ins(OWN)
            for name, text in own.items():
                if name in self.overlay:
                    # Replacing the overlay's (or the Kandarin kit's) file: recorded at its own path instead.
                    for old in [kit.rel(QUEST_OVERLAY / name), kit.rel(kq.OWN / name)]:
                        kit.c.SOURCES.pop(old, None)
                    self.overlay[name] = text
                    kit.c.SOURCES[kit.rel(OWN / name)] = self.files[kit.rel(OWN / name)]
                    kit.c.SOURCES.update(deps[name])
                else:
                    # A kit stand-in replaced (or a class no other build has), recorded at its own path.
                    self.stand_ins[name], self.deps[name] = text, deps[name]
                    self.paths[name] = kit.rel(OWN / name)

    kit.ListenerKit = Kit
    return kit
