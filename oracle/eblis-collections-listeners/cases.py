"""Cases for eblis-collections-listeners: what the original EblisCollectionsListeners does, recorded by its
generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, items, inventory, attrs, ...) plus the quest
kit's `questClasses` (DesertTreasure) and `questStages`, and its `actions`: `define` (class) and `use` (type, usedId,
withId, used, with: the use-with handler). `sweep` is the index of an action whose recorded calls each fail once in
turn, or None.
"""

CLASS = 'content.region.desert.quest.deserttreasure.EblisCollectionsListeners'
QUEST = 'content.region.desert.quest.deserttreasure.DesertTreasure'
INDEX = 45
NPC = 2               # IntType.NPC.ordinal
EBLIS = 1923
P = '/save:quest:deserttreasure-'
# (used ids, attribute, limit): the looped ingredients, then the single ones.
LOOPED = [((1513, 1514), 'countmagiclogs', 12), ((2353, 2354), 'countsteelbars', 6),
          ((1775, 1776), 'countmoltenglass', 6)]
SINGLE = [((526, 527), 'countbones'), ((592, 593), 'countashes'), ((973, 974), 'countcharocal'),
          ((565,), 'countbloodrune')]
ITEMS = [i for ids, *_ in LOOPED + SINGLE for i in ids]

NEEDED_EVENTS = ['ContentAPI.inInventory', 'ContentAPI.getAttribute', 'ContentAPI.removeItem',
                 'ContentAPI.setAttribute', 'apiMessage']

DEFINE = {'op': 'define', 'class': CLASS}


def use(item, npc=EBLIS):
    return {'op': 'use', 'type': NPC, 'usedId': item, 'withId': npc, 'used': ['item', 0], 'with': ['npc', 0]}


def case(name, actions, sweep=None, item=1513, held=1, npc=EBLIS, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [npc])
    out.setdefault('items', [[item, 1]])
    out.setdefault('unstackable', [i for i in ITEMS if i != 565])
    out.setdefault('stackable', [565])
    out.setdefault('inventory', {str(item): held})
    out.setdefault('equipSlots', {'4657': 12})
    out.setdefault('worn', {})
    out['questClasses'] = [QUEST]
    out['questStages'] = {str(INDEX): 7}
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE], None)
    yield case('before registration', [use(1513)], None)
    for ids, key, limit in LOOPED:
        for item in ids:
            yield case(f'{item}: one held', [DEFINE, use(item)], 1, item=item)
            yield case(f'{item}: none held', [DEFINE, use(item)], 1, item=item, held=0)
        item = ids[0]
        yield case(f'{item}: three held', [DEFINE, use(item)], 1, item=item, held=3)
        yield case(f'{item}: more than the limit', [DEFINE, use(item)], None, item=item, held=limit + 5)
        yield case(f'{item}: the count at the limit', [DEFINE, use(item)], 1, item=item, held=2,
                   attrs={P + key: limit})
        yield case(f'{item}: the count one short', [DEFINE, use(item)], None, item=item, held=4,
                   attrs={P + key: limit - 1})
        yield case(f'{item}: twice', [DEFINE, use(item), use(item)], 2, item=item, held=limit + 2,
                   attrs={P + key: 2})
    for ids, key in SINGLE:
        for item in ids:
            yield case(f'{item}: given', [DEFINE, use(item)], 1, item=item)
        item = ids[0]
        yield case(f'{item}: already given', [DEFINE, use(item)], 1, item=item, attrs={P + key: 1})
        yield case(f'{item}: not held', [DEFINE, use(item)], None, item=item, held=0)
        yield case(f'{item}: twice', [DEFINE, use(item), use(item)], None, item=item, held=2)
    yield case('a stored non-integer', [DEFINE, use(526)], 1, item=526, attrs={P + 'countbones': True})
    yield case('another item', [DEFINE, use(1515)], None, item=1515)
    yield case('another NPC', [DEFINE, use(1513, 1924)], None, npc=1924)
