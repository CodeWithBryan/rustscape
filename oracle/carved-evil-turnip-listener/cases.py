"""Cases for carved-evil-turnip-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (items, inventory, the bank's `remove` flag that answers
removeItem of an Item, ...) plus the listener kit's `actions`: `define` (class), `use` (type, usedId, withId, used,
with: the use-with handler) and the dialogue kit's and dialogue-dsl's actions. `sweep` is the index of an action whose
recorded calls each fail once in turn, or None.
"""

CLASS = 'CarvedEvilTurnipListener'
ITEM = 0  # IntType.ITEM.ordinal
TURNIP, KNIFE, CARVED = 12134, 946, 12153

NEEDED_EVENTS = ['listen.addUse', 'removeItem', 'apiMessage', 'ContentAPI.addItem']

DEFINE = {'op': 'define', 'class': CLASS}


def carve(used_id=TURNIP, with_id=KNIFE, swapped=False):
    used, with_ = ['item', 0], ['item', 1]
    if swapped:
        used, with_ = with_, used
    return {'op': 'use', 'type': ITEM, 'usedId': used_id, 'withId': with_id, 'used': used, 'with': with_}


def case(name, actions, sweep=None, remove=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('items', [[TURNIP, 1], [KNIFE, 1]])
    out.setdefault('unstackable', [TURNIP, KNIFE, CARVED])
    out['bank'] = {'remove': remove}
    out.setdefault('inventory', {str(TURNIP): 1, str(KNIFE): 1})
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('carve', [DEFINE, carve()], 1)
    yield case('knife on turnip', [DEFINE, carve(KNIFE, TURNIP, swapped=True)], None)
    yield case('removal refused', [DEFINE, carve()], 1, remove=False)
    yield case('a full inventory', [DEFINE, carve()], None, room=0)
    yield case('carve twice', [DEFINE, carve(), carve()], None)
    yield case('another item', [DEFINE, carve(12135, KNIFE)], None, items=[[12135, 1], [KNIFE, 1]],
               inventory={'12135': 1, str(KNIFE): 1})
    yield case('before registration', [carve()], None)
