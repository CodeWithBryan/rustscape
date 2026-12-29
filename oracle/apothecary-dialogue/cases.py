"""Cases for apothecary-dialogue: what the original ApothecaryDialogue and FatherLawrenceDialogue do, recorded by
oracle/apothecary-dialogue/generate.py.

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

NEEDED_EVENTS = ['finishTask']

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
    apo = SETUP + [APO]
    menu = C(1)
    ingredients = {'223': 1, '225': 1}
    yield from walk('strength: no ingredients', apo, menu + [O(1)] + C(6))
    yield from walk('strength: made', apo, menu + [O(1)] + C(3), inventory=dict(ingredients, **{'995': 5}))
    yield from walk('strength: no coins', apo, menu + [O(1)] + C(2), inventory=ingredients)
    yield case('strength: an ingredient gone', apo + menu + [O(1)] + C(3), None,
               inventory=dict(ingredients, **{'995': 5}))
    yield from walk('hair', apo, menu + [O(2)] + C(2))
    yield from walk('give away', apo, menu + [O(3)] + C(2))
    yield from walk('dead', apo, menu + [O(4)] + C(4))
    yield case('menu: button 9', apo + menu + [H(9)], None)
    yield from walk('stage 40', apo, C(7), stage=40)
    yield from walk('stage 50: no berries', apo, C(1), stage=50)
    yield from walk('stage 50: the berries', apo, C(4), stage=50, inventory={str(BERRIES): 1})
    yield from walk('stage 50: the berries, full', apo, C(4), stage=50, inventory={str(BERRIES): 1}, freeSlots=0)
    yield from walk('stage 60: no berries', apo, C(1), stage=60)
    yield from walk('stage 60: the berries', apo, C(4), stage=60, inventory={str(BERRIES): 1})
    yield from walk('stage 60: the potion held', apo, C(2), stage=60, inventory={str(POTION): 1})
    yield from walk('stage 60: the potion banked', apo, C(2), stage=60, bankItems={str(POTION): 1})
    yield from walk('stage 100', apo, C(1), stage=100)
    yield case('apothecary: unregistered', apo, 2, registered=False)
    yield case('apothecary: null npc', SETUP + [{'op': 'openArgs', 'key': 638, 'args': [None]}], 2)
