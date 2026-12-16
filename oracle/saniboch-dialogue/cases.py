"""Cases for saniboch-dialogue: what the original does, recorded by oracle/saniboch-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.karamja.brimhaven.dialogue.SanibochDialogue'
NPC = 1595

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['contains', 'remove', 'newItem']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
COINS = {'995': 875}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def pay(npc):
    return {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0} if npc else None, 35]}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('stackable', [995])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    menu = start + [H(1)]
    yield case('greeting', start, 1)
    yield case('menu', menu, 2)
    # Option 1: the door. Paid, unpaid without coins, unpaid with coins (the fee menu and each of its answers).
    door = menu + [H(2)]
    yield case('door paid', door + [H(1), H(1)], 3, attrs={'saniboch:paid': True})
    yield case('door poor', door + [H(1), H(1), H(1)], 4)
    yield case('door fee menu', door + [H(1), H(1)], 4, inventory=COINS)
    yield case('door pay', door + [H(1), H(1), H(2), H(1), H(1), H(1)], 7, inventory=COINS)
    yield case('door pay not enough', door + [H(1), H(1), H(2), H(1)], 7, inventory={'995': 874})
    yield case('door never mind', door + [H(1), H(1), H(3), H(1)], 6, inventory=COINS)
    yield case('door worth it', door + [H(1), H(1), H(4), H(1), H(1), H(1)], 6, inventory=COINS)
    # Options 2 to 4.
    yield case('entrance', menu + [H(3), H(1), H(1), H(1)], 3)
    yield case('good day', menu + [H(4), H(1)], 3)
    yield case('tree', menu + [H(5), H(1), H(1)], 3)
    yield case('menu out of range', menu + [H(9), H(2)], 3)
    # The plugin's and listener's open at stage 35.
    yield case('pay paid', [REGISTER, pay(True), H(1)], 1, attrs={'saniboch:paid': True})
    yield case('pay poor', [REGISTER, pay(True), H(1), H(1), H(1), H(1)], 1)
    yield case('pay null npc', [REGISTER, pay(False), H(1), H(1)], 1, inventory=COINS)
    yield case('pay coins', [REGISTER, pay(True), H(1), H(1), H(1)], 1, inventory=COINS)
    yield case('paid attribute not a boolean', menu + [H(2), H(1)], None, attrs={'saniboch:paid': 3})
    yield case('not registered', [TALK], None)
