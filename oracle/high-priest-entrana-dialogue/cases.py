"""Cases for high-priest-entrana-dialogue: what the original HighPriestEntranaDialogue does, recorded by
oracle/high-priest-entrana-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, `inventory`, ...: see
oracle/dialogue-dsl/Harness.java `world`) and its `actions`: `register` (the dialogue), `openId` (Talk-to),
`openArgs`, `handle` (Continue). `sweep` is the index of an action whose recorded calls each fail once in turn.
"""

CLASS = 'content.region.misc.entrana.dialogue.HighPriestEntranaDialogue'
NPC = 216
POTS = [(4658, 4659), (4660, 4661), (4662, 4663), (4664, 4665), (4666, 4667)]
UNSTACKABLE = [i for pair in POTS for i in pair]

NEEDED_EVENTS = ['ContentAPI.inInventory', 'ContentAPI.removeItem', 'ContentAPI.addItemOrDrop']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
START = [REGISTER, TALK]


def C(n):
    return [{'op': 'handle', 'b': 1}] * n


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('unstackable', UNSTACKABLE)
    out.setdefault('stackable', [])
    return out, sweep


def cases():
    for n in range(8):
        yield case(f'welcome: {n} continues', START + C(n), len(START) + n - 1 if n in (0, 5, 6) else None)
    for silver, _ in POTS:
        for n in range(4):
            yield case(f'pot {silver}: {n} continues', START + C(n), len(START) + n - 1 if n in (0, 2) else None,
                       inventory={str(silver): 1})
    yield case('two pots', START + C(2), 3, inventory={'4662': 1, '4660': 1})
    yield case('pot 4658, a full inventory', START + C(3), 3,
               inventory={'4658': 1, **{str(1000 + i): 1 for i in range(27)}},
               unstackable=UNSTACKABLE + [1000 + i for i in range(27)])
    yield case('a blessed pot only', START + C(2), 2, inventory={'4659': 1})
    yield case('opened with nothing', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened without an npc', [REGISTER, {'op': 'openId', 'key': NPC}] + C(2), 2)
