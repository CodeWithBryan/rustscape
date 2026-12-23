"""Cases for priest-in-peril-use-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (items, inventory, attrs, the bank's `remove` flag that
answers removeItem of an Item, ...) plus the quest kit's `questClasses` (PriestInPeril, registered through
ClassScanner's QUEST branch) and `questStages`, the listener kit's `scenery` ([id, x, y, z] per scenery node) and its
`actions`: `define` (class) and `use` (type, usedId, withId, used, with: the use-with handler). `sweep` is the index of
an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.quest.priestinperil.PriestInPerilUseListener'
QUEST = 'content.region.misthalin.quest.priestinperil.PriestInPeril'
INDEX = 99            # PriestInPeril's index
SCENERY = 1           # IntType.SCENERY.ordinal

# The seven monument swaps: (used item, monument, attribute, golden item).
SWAPS = [
    (590, 3493, 'priest_in_peril:tinderbox', 2946),
    (36, 3494, 'priest_in_peril:candle', 2947),
    (1931, 3495, 'priest_in_peril:pot', 2948),
    (2347, 3496, 'priest_in_peril:hammer', 2949),
    (314, 3497, 'priest_in_peril:feather', 2950),
    (1733, 3498, 'priest_in_peril:needle', 2951),
]
GOLDEN_KEY, IRON_KEY, KEY_MONUMENT = 2944, 2945, 3499
BUCKET, WELL, MURKY = 1925, 3485, 2953
CELL_DOOR, BLESSED, COFFIN = 3463, 2954, 30728
ITEMS = [i for s in SWAPS for i in (s[0], s[3])] + [GOLDEN_KEY, IRON_KEY, BUCKET, MURKY, BLESSED]

NEEDED_EVENTS = ['listen.addUse', 'ContentAPI.getAttribute', 'removeItem', 'ContentAPI.addItem', 'apiMessage', 'ContentAPI.setAttribute',
                 'ContentAPI.hasAnItem', 'npcCreate', 'npcSetName', 'npcId', 'newItem', 'setVarp']

DEFINE = {'op': 'define', 'class': CLASS}


def use(item, scenery):
    return {'op': 'use', 'type': SCENERY, 'usedId': item, 'withId': scenery, 'used': ['item', 0], 'with': ['scenery', 0]}


def case(name, actions, sweep=None, item=590, scenery=3493, remove=True, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', [[scenery, 3423, 9890, 0]])
    out.setdefault('items', [[item, 1]])
    out.setdefault('unstackable', ITEMS)
    out['bank'] = {'remove': remove}
    out.setdefault('inventory', {str(item): 1})
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE], None)
    yield case('before registration', [use(590, 3493)], None)
    # The monument swaps: the attribute unset (the swap), set (nothing), the removal refused.
    for used, monument, key, golden in SWAPS:
        yield case(f'swap {used}', [DEFINE, use(used, monument)], 1, item=used, scenery=monument)
        yield case(f'swap {used}: already', [DEFINE, use(used, monument)], 1, item=used, scenery=monument, attrs={key: True})
        yield case(f'swap {used}: refused', [DEFINE, use(used, monument)], None, item=used, scenery=monument, remove=False)
        yield case(f'swap {used}: twice', [DEFINE, use(used, monument), use(used, monument)], None, item=used, scenery=monument)
    # The golden key: never swapped before, or swapped before with the iron key lost (at stage 15 or less), held, or
    # past the stage; the iron key in the bank or the inactive bank.
    key = lambda **w: case(w.pop('name'), [DEFINE, use(GOLDEN_KEY, KEY_MONUMENT)], w.pop('sweep', None), item=GOLDEN_KEY,
                           scenery=KEY_MONUMENT, **w)
    yield key(name='key: first', sweep=1, stage=14)
    yield key(name='key: first, unregistered', sweep=1, stage=14, registered=False)
    yield key(name='key: lost at 14', sweep=1, stage=14, attrs={'priest_in_peril:key': True})
    yield key(name='key: lost at 15', stage=15, attrs={'priest_in_peril:key': True})
    yield key(name='key: lost at 16', sweep=1, stage=16, attrs={'priest_in_peril:key': True})
    yield key(name='key: held', sweep=1, stage=14, attrs={'priest_in_peril:key': True},
              inventory={str(GOLDEN_KEY): 1, str(IRON_KEY): 1})
    yield key(name='key: banked', stage=14, attrs={'priest_in_peril:key': True}, bankItems={str(IRON_KEY): 1})
    yield key(name='key: inactive bank', stage=14, attrs={'priest_in_peril:key': True}, bankSecondary={str(IRON_KEY): 1})
    yield key(name='key: refused', stage=14, remove=False)
    # The well, the cell door and the coffin.
    yield case('well', [DEFINE, use(BUCKET, WELL)], 1, item=BUCKET, scenery=WELL)
    yield case('well: refused', [DEFINE, use(BUCKET, WELL)], None, item=BUCKET, scenery=WELL, remove=False)
    yield case('cell door', [DEFINE, use(IRON_KEY, CELL_DOOR)], 1, item=IRON_KEY, scenery=CELL_DOOR, stage=14,
               location=[3418, 3489, 2])
    yield case('cell door: refused', [DEFINE, use(IRON_KEY, CELL_DOOR)], None, item=IRON_KEY, scenery=CELL_DOOR, stage=14,
               remove=False)
    yield case('cell door: unregistered', [DEFINE, use(IRON_KEY, CELL_DOOR)], None, item=IRON_KEY, scenery=CELL_DOOR,
               registered=False)
    yield case('cell door: stage 16', [DEFINE, use(IRON_KEY, CELL_DOOR)], None, item=IRON_KEY, scenery=CELL_DOOR, stage=16)
    yield case('coffin', [DEFINE, use(BLESSED, COFFIN)], 1, item=BLESSED, scenery=COFFIN, stage=15)
    yield case('coffin: refused', [DEFINE, use(BLESSED, COFFIN)], None, item=BLESSED, scenery=COFFIN, stage=15, remove=False)
    yield case('coffin: at 17', [DEFINE, use(BLESSED, COFFIN)], None, item=BLESSED, scenery=COFFIN, stage=17)
    # Not registered: another item on a monument, an item on another scenery.
    yield case('another item', [DEFINE, use(BUCKET, 3493)], None, item=BUCKET)
    yield case('another scenery', [DEFINE, use(590, 3500)], None, scenery=3500)
