"""Cases for father-lawrence-dialogue: what the original FatherLawrenceDialogue does (with ApothecaryDialogue registered), recorded by
oracle/father-lawrence-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, inventory, bankItems, freeSlots) plus the
quest kit's `questClasses` (RomeoJuliet) and `questStages`. Actions: `register`, `openId`, `openArgs` and `handle`
(Continue; an option is its button). `sweep` is the index of an action whose recorded calls each fail once in turn,
or None.
"""

APOTHECARY = 'content.region.misthalin.varrock.dialogue.ApothecaryDialogue'
LAWRENCE = 'content.region.misthalin.varrock.dialogue.FatherLawrenceDialogue'
QUEST = 'content.region.misthalin.varrock.quest.romeo.RomeoJuliet'
INDEX = 26
BERRIES, POTION = 753, 756

NEEDED_EVENTS = []

SETUP = [{'op': 'register', 'class': APOTHECARY}, {'op': 'register', 'class': LAWRENCE}]
APO = {'op': 'openId', 'key': 638, 'npc': 0}
FATHER = {'op': 'openId', 'key': 640, 'npc': 1}


def H(b=1):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def C(n):
    return [H(1)] * n


def case(name, actions, sweep=None, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [638, 640])
    out.setdefault('unstackable', [BERRIES, POTION, 223, 225, 115, 195])
    out.setdefault('stackable', [995])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, prefix, steps, **kw):
    for n in range(len(steps) + 1):
        actions = prefix + steps[:n]
        yield case(f'{name} {n}', actions, len(actions) - 1, **kw)
    yield case(f'{name}: past the end', prefix + steps + [H()], None, **kw)


def cases():
    father = SETUP + [FATHER]
    for stage in (0, 10, 20):
        yield from walk(f'father: stage {stage}', father, C(3), stage=stage)
    yield from walk('father: stage 30', father, C(15), stage=30)
    yield from walk('father: stage 40', father, C(1), stage=40)
    for stage in (50, 60, 70):
        yield from walk(f'father: stage {stage}', father, C(6), stage=stage)
    yield from walk('father: stage 100', father, C(3), stage=100)
    yield case('father: stage 80', father + C(1), None, stage=80)
    yield case('father: unregistered', father, 2, registered=False)
    yield case('father: null npc', SETUP + [{'op': 'openArgs', 'key': 640, 'args': [None]}], 2)
