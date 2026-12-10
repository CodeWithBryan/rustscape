"""Cases for cauldron-of-thunder-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (items, inventory, the bank's `remove` flag that answers
removeItem of an Item, ...) plus the listener kit's `scenery` ([id, x, y, z] per scenery node) and its `actions`:
`define` (class), `use` (type, usedId, withId, used, with: the use-with handler) and the dialogue kit's and
dialogue-dsl's actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.global.handlers.item.withobject.CauldronOfThunderListener'
CAULDRON = 2142
SCENERY = 1  # IntType.SCENERY.ordinal
RAW = {2132: 522, 2134: 523, 2136: 524, 2138: 525}

NEEDED_EVENTS = ['listen.addUses', 'removeItem', 'ContentAPI.animate', 'ContentAPI.addItem', 'apiMessage', 'itemName']

DEFINE = {'op': 'define', 'class': CLASS}


def dip(meat, with_id=CAULDRON, swapped=False):
    used, with_ = ['item', 0], ['scenery', 0]
    if swapped:
        used, with_ = with_, used
    return {'op': 'use', 'type': SCENERY, 'usedId': meat, 'withId': with_id, 'used': used, 'with': with_}


def case(name, actions, sweep=None, meat=2132, remove=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', [[CAULDRON, 2893, 9831, 0]])
    out.setdefault('items', [[meat, 1]])
    out.setdefault('unstackable', list(RAW) + list(RAW.values()))
    out['bank'] = {'remove': remove}
    out.setdefault('inventory', {str(meat): 1})
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    for raw in RAW:
        yield case(f'dip {raw}', [DEFINE, dip(raw)], 1, meat=raw)
    yield case('removal refused', [DEFINE, dip(2132)], 1, remove=False)
    yield case('a meat it does not know', [DEFINE, dip(2140)], None, meat=2140)
    yield case('another scenery', [DEFINE, dip(2132, 2143)], None, scenery=[[2143, 2889, 9830, 0]])
    yield case('dip twice', [DEFINE, dip(2132), dip(2132)], None)
    yield case('before registration', [dip(2132)], None)
