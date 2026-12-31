"""The quest kit's overlay (oracle/quest-kit/stand-ins) with this folder's stand-ins on top, as the Scorpion Catcher
dialogue ports build it (peksa-dialogue, thormac-dialogue, seer-dialogue): ScorpionCatcher's journal reads the Kotlin
`skills.staticLevels`, which the quest kit's Skills lacks, so stand-ins/'s Skills (the quest kit's plus getStaticLevels)
replaces it in these builds only, recorded in each port's provenance at its own path. Other stand-ins here add classes
no other build has. Modelled on oracle/kandarin-quests-kit.

`patch(kit)` patches the dialogue kit module's Kit class; the port's generate.py then calls the kit's `main` with the
quest kit's overlay.
"""
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
QUEST_OVERLAY = ROOT / 'oracle/quest-kit/stand-ins'
OWN = HERE / 'stand-ins'


def patch(kit, extra=None):
    """Add OWN's stand-ins (and `extra`, a port's own folder, when given) to `kit.Kit`."""
    base = kit.Kit

    class Kit(base):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, **kwargs)
            for folder in [OWN] + ([extra] if extra else []):
                own, deps = self.read_stand_ins(folder)
                for name, text in own.items():
                    if name in self.overlay:
                        # Replacing the overlay's file: recorded at its own path in place of the overlay's.
                        del kit.c.SOURCES[kit.rel(QUEST_OVERLAY / name)]
                        self.overlay[name] = text
                        kit.c.SOURCES[kit.rel(folder / name)] = self.files[kit.rel(folder / name)]
                        kit.c.SOURCES.update(deps[name])
                    else:
                        # A class no other build has: a kit stand-in, recorded (at its own path) when initialised.
                        self.stand_ins[name], self.deps[name] = text, deps[name]
                        added[name] = kit.rel(folder / name)

    added = {}  # an added class's name (relative to stand-ins/) -> its own path
    used_kit = kit.used_kit

    def used(kit_files, rows, loaded):
        # The dialogue kit records an initialised stand-in at oracle/content-kit/stand-ins/<name>: an added class is
        # recorded at its own path instead.
        for name, path in added.items():
            kit_files.files[f'oracle/content-kit/stand-ins/{name}'] = kit_files.files[path]
        used_kit(kit_files, rows, loaded)
        for name, path in added.items():
            alias = f'oracle/content-kit/stand-ins/{name}'
            kit_files.files.pop(alias, None)
            if kit.c.SOURCES.pop(alias, None) is not None:
                kit.c.SOURCES[path] = kit_files.files[path]

    kit.Kit = Kit
    kit.used_kit = used
    return kit
