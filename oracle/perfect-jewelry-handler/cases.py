"""Cases for perfect-jewelry-handler: what the original PerfectJewelryHandler does, recorded by
oracle/perfect-jewelry-handler/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (`inventory`, `unstackable`) and its actions:
`register` (the dialogue), `openId` (its key, `DialogueInterpreter.getDialogueKey("perfect-jewelry")`), `handle`
(Continue; an option is its button).
"""

NEEDED_EVENTS = ['add', 'removeFire', 'update']

CLASS = 'content.region.misthalin.varrock.quest.familycrest.PerfectJewelryHandler'
KEY = -163332086  # 1 << 16 | "perfect-jewelry".hashCode()
BAR, RUBY, RING_MOULD, NECKLACE_MOULD = 2365, 1603, 1592, 1597
UNSTACKABLE = [BAR, RUBY, RING_MOULD, NECKLACE_MOULD, 773, 774]

REGISTER = {'op': 'register', 'class': CLASS}
OPEN = {'op': 'openId', 'key': KEY}
START = [REGISTER, OPEN]


def H(b):
    return {'op': 'handle', 'b': b}


def O(n):
    return H(n + 1)


def case(name, actions, sweep=None, inventory=None):
    return dict(name=name, actions=actions, inventory={str(k): v for k, v in (inventory or {}).items()},
                unstackable=UNSTACKABLE, stackable=[]), sweep


def cases():
    yield case('nothing held', START + [H(1)], 1)
    yield case('the bar only', START, 1, {BAR: 1})
    yield case('the ruby only', START, 1, {RUBY: 1})
    for name, inv in [('no moulds', {BAR: 1, RUBY: 1}), ('ring mould', {BAR: 1, RUBY: 1, RING_MOULD: 1}),
                      ('necklace mould', {BAR: 1, RUBY: 1, NECKLACE_MOULD: 1}),
                      ('both moulds', {BAR: 2, RUBY: 2, RING_MOULD: 1, NECKLACE_MOULD: 1})]:
        yield case(f'{name}: open', START, 1, inv)
        for n in (1, 2):
            yield case(f'{name}: option {n}', START + [O(n)], 2, inv)
            yield case(f'{name}: option {n}, end', START + [O(n), H(1)], 3, inv)
            yield case(f'{name}: option {n}, end, on', START + [O(n), H(1), H(1)], None, inv)
        yield case(f'{name}: unlisted', START + [H(9)], None, inv)
    yield case('both moulds: twice', START + [O(1), H(1), OPEN, O(2), H(1)], 4,
               {BAR: 2, RUBY: 2, RING_MOULD: 1, NECKLACE_MOULD: 1})
