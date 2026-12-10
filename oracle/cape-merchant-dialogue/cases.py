"""Cases for cape-merchant-dialogue: what the original does, recorded by oracle/cape-merchant-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the kit's (`shop`: what
NPC.openShop answers, true when absent) and its `actions` (`register`, `openId`, `openArgs`, `handle`, `close`).
"""

CLASS = 'content.region.wilderness.dialogue.CapeMerchantDialogue'
NPCS = [1778, 1779, 1780, 1781, 1782, 1783, 1784, 1785, 1786, 1787]
NPC = 1783

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['openShop', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    options = start + [H(1)]
    yield case('greeting', start, 1)
    for n in NPCS:
        yield case(f'greeting {n}', [REGISTER, {'op': 'openId', 'key': n, 'npc': 0}], None, npcs=[n])
    yield case('options', options, 2)
    special = options + [H(2)]
    yield case('special', special, 3)
    yield case('special page one', special + [H(1)], 4)
    yield case('special page two', special + [H(1), H(1)], 5)
    yield case('special end', special + [H(1), H(1), H(1)], 6)
    yield case('special after end', special + [H(1), H(1), H(1), H(1)], None)
    yes = options + [H(3)]
    yield case('yes', yes, 3)
    yield case('yes shop', yes + [H(1)], 4)
    yield case('yes no shop', yes + [H(1)], None, shop=False)
    yield case('yes after shop', yes + [H(1), H(1)], None)
    no = options + [H(4)]
    yield case('no', no, 3)
    yield case('no end', no + [H(1)], 4)
    yield case('option out of range', options + [H(7)], 3)
    yield case('option out of range then', options + [H(7), H(2)], None)
    yield case('closed mid-way', special + [CLOSE, H(1)], 4)
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1), H(3), H(1)], 1)
    yield case('opened with no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened with null', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H(1), H(3), H(1)], None)
    yield case('opened with an int', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [3]}], None)
