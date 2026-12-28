"""Cases for archaeological-expert-listener: what the original ArchaeologicalExpertListener (and the
ArchaeologicalExpertListenerDialogueFile it opens) does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (items: [id, amount] per item node, npcs, inventory,
attrs, ...) plus the quest kit's `questClasses` (TheDigSite, registered through ClassScanner's QUEST branch) and
`questStages`, and its `actions`: `define` (class), `use` (type, usedId, withId, used, with: the use-with handler) and
the dialogue kit's `handle` (Continue). `sweep` is the index of an action whose recorded calls each fail once in turn,
or None.
"""

CLASS = 'content.region.misthalin.digsite.quest.thedigsite.ArchaeologicalExpertListener'
QUEST = 'content.region.misthalin.digsite.quest.thedigsite.TheDigSite'
INDEX = 47            # TheDigSite's index
NPC_TYPE = 2          # IntType.NPC.ordinal
EXPERT = 619

LIQUID, NITRO, POWDER, AMMONIUM = 702, 703, 700, 701
TALISMAN, LETTER, TABLET, GOLD = 681, 696, 699, 2357
ITEMS = [LIQUID, NITRO, POWDER, AMMONIUM, TALISMAN, LETTER, TABLET, GOLD, 1925]

NEEDED_EVENTS = ['listen.addUseAny', 'ContentAPI.amountInInventory', 'getSlot', 'ContentAPI.replaceSlot',
                 'ContentAPI.addItemOrDrop', 'ContentAPI.removeItem', 'setVarp', 'model']

DEFINE = {'op': 'define', 'class': CLASS}


def H(b):
    return {'op': 'handle', 'b': b}


def C(n):
    return [H(1)] * n


def use(item):
    return {'op': 'use', 'type': NPC_TYPE, 'usedId': item, 'withId': EXPERT, 'used': ['item', 0], 'with': ['npc', 0]}


def case(name, actions, sweep=None, item=LIQUID, stage=0, registered=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [EXPERT])
    out.setdefault('items', [[item, 1]])
    out.setdefault('unstackable', ITEMS)
    out.setdefault('stackable', [])
    out.setdefault('inventory', {str(item): 1})
    out.setdefault('questRandom', [0])
    out['questClasses'] = [QUEST] if registered else []
    out['questStages'] = {str(INDEX): stage}
    return out, sweep


def walk(name, item, depth, swept=(), **kw):
    """The item used on the expert, then Continue up to `depth` times: one case per prefix."""
    start = [DEFINE, use(item)]
    for n in range(depth + 1):
        path = start + C(n)
        yield case(f'{name}: {n} continues', path, len(path) - 1 if n in swept else None, item=item, **kw)


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('defined twice', [DEFINE, DEFINE], None)
    yield case('before registration', [use(LIQUID)], None)
    yield from walk('the liquid', LIQUID, 5, (1, 4, 5), stage=8)
    yield from walk('two liquids', LIQUID, 5, (4,), stage=8, inventory={str(LIQUID): 2})
    yield case('the liquid with the powder held', [DEFINE, use(LIQUID)] + C(4), 3, stage=8,
               inventory={str(LIQUID): 1, str(POWDER): 1, str(NITRO): 1})
    yield case('the liquid, none held', [DEFINE, use(LIQUID)] + C(4), 3, stage=8, inventory={})
    yield from walk('nitroglycerin', NITRO, 4, (1, 3, 4), stage=9)
    yield from walk('the powder', POWDER, 3, (1, 2, 3), stage=9)
    yield case('two powders', [DEFINE, use(POWDER)] + C(2), 3, stage=9, inventory={str(POWDER): 2})
    yield from walk('the talisman at stage 6', TALISMAN, 10, (1, 9, 10), stage=6)
    for s in (5, 7):
        yield case(f'the talisman at stage {s}', [DEFINE, use(TALISMAN)] + C(9), 10, item=TALISMAN, stage=s)
    yield case('the talisman, not held', [DEFINE, use(TALISMAN)] + C(9), 10, item=TALISMAN, stage=6, inventory={})
    yield case('the talisman, unregistered', [DEFINE, use(TALISMAN)] + C(9), None, item=TALISMAN, stage=6,
               registered=False)
    yield from walk('the tablet at stage 11', TABLET, 8, (1, 7, 8), stage=11)
    yield case('the tablet at stage 10', [DEFINE, use(TABLET)] + C(7), 8, item=TABLET, stage=10)
    yield case('the tablet, not held', [DEFINE, use(TABLET)] + C(7), 8, item=TABLET, stage=11, inventory={})
    yield case('the tablet at stage 100', [DEFINE, use(TABLET)] + C(7), None, item=TABLET, stage=100)
    yield from walk('ammonium nitrate', AMMONIUM, 2, (1, 2), stage=9)
    yield from walk('a bucket', 1925, 2, (1,))
    yield case('a bucket on another NPC', [DEFINE, {'op': 'use', 'type': NPC_TYPE, 'usedId': 1925, 'withId': 618,
                                                    'used': ['item', 0], 'with': ['npc', 0]}], None, item=1925,
               npcs=[618])
