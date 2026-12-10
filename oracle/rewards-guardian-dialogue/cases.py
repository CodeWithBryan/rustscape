"""Cases for rewards-guardian-dialogue: what the original does, recorded by oracle/rewards-guardian-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`, the containers `inventory`,
`bankItems`, `equipment`, `stackable`/`unstackable`, `room`) and the overlay's (oracle/mta-dialogues/stand-ins)
`startedMta` and `pizazz`, and its `actions`. Actions: `register` (class), `openId` (key, npc), `openArgs` (key,
args), `handle` (c, b: the Continue packet; option N is button N + 1), `close`. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.RewardsGuardianDialogue'
NPC = 3103

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['isStartedMta', 'mtaShopOpen']


def H(b=1):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    register = {'op': 'register', 'class': CLASS}
    start = [register, {'op': 'openId', 'key': NPC, 'npc': 0}]
    # The trade option before the arena is started: open(3103, plugin, true, true).
    trade = [register, {'op': 'openArgs', 'key': NPC, 'args': [None, True, True]}]
    yield case('talk', start, 1)
    yield case('not started', start + [H()] * 4, 2)
    for n in range(1, 4):
        yield case(f'not started page {n}', start + [H()] * n, 1 + n)
    yield case('trade not started', trade, 1)
    yield case('trade not started to the end', trade + [H()] * 4, 2)
    yield case('trade started', trade + [H()] * 2, 2, startedMta=True)
    # Started: the menu, who he is (back to the menu), the trade (the shop) and bye.
    menu = start + [H(), H()]
    yield case('started menu', menu, 3, startedMta=True)
    yield case('who', menu + [H(2), H(), H(), H()], 4, startedMta=True)
    yield case('trade points', menu + [H(3), H(), H()], 4, startedMta=True)
    yield case('trade points shop', menu + [H(3), H(), H()], 6, startedMta=True)
    yield case('trade points after', menu + [H(3), H(), H(), H()], None, startedMta=True)
    yield case('bye', menu + [H(4), H()], 4, startedMta=True)
    yield case('out of range', menu + [H(9), H()], None, startedMta=True)
    # Lifecycle.
    yield case('not registered', start[1:], 0)
    yield case('opened without npc', [register, {'op': 'openId', 'key': NPC}, H()], 2)
    yield case('closed then continue', menu + [{'op': 'close'}, H()], None, startedMta=True)
