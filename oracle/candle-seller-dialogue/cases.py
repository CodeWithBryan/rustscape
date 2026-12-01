"""Cases for candle-seller-dialogue: what the original does, recorded by oracle/candle-seller-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.CandleSellerDialogue'
NPC = 1834

# Recorded call names the corpus must reach (the generator fails without them): the inventory checks and changes,
# the new candle, the no-room message and the end's chatbox close.
NEEDED_EVENTS = ['freeSlots', 'contains', 'remove', 'add', 'newItem', 'dmessage', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}
COINS = {'inventory': {'995': 1000}}
POOR = {'inventory': {'995': 999}}
FULL = {'inventory': {'995': 1000}, 'freeSlots': 0}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b). Option N of an options interface is button N + 1."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    # The items' stackability, as the item definitions give it (coins stack; a lit candle does not): the kit's Container
    # stand-in reads it from the case for a size check (oracle/content-kit/stand-ins/core/game/container/Container.java).
    out.setdefault('stackable', [995])
    out.setdefault('unstackable', [33])
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    menu = start + [H(1)]
    yield case('offer', start, 1)
    yield case('options', menu, 2)
    # "Yes please.": the first purchase (stage 800).
    yes = menu + [H(2)]
    yield case('yes please', yes, 3)
    yield case('yes please bought', yes + [H(1)], 4, **COINS)
    yield case('yes please warning', yes + [H(1), H(1)], 5, **COINS)
    yield case('yes please end', yes + [H(1)] * 4, 7, **COINS)
    yield case('yes please after the end', yes + [H(1)] * 5, 8, **COINS)
    yield case('yes please no coins', yes + [H(1)], 4, **POOR)
    yield case('yes please no coins end', yes + [H(1), H(1)], 5, **POOR)
    yield case('yes please no room', yes + [H(1)], 4, **FULL)
    yield case('yes please no room continue', yes + [H(1), H(1)], 5, **FULL)
    # "One thousand gold?!": three lines, the second menu (stage 240).
    haggle = menu + [H(3)] + [H(1)] * 4
    yield case('thousand gold', menu + [H(3)], 3)
    yield case('thousand gold lines', menu + [H(3), H(1), H(1), H(1)], 6)
    yield case('second menu', haggle, 7)
    yield case('all right', haggle + [H(2)], 8)
    yield case('all right bought', haggle + [H(2), H(1)], 9, **COINS)
    yield case('all right end', haggle + [H(2)] + [H(1)] * 4, 12, **COINS)
    yield case('all right no coins', haggle + [H(2), H(1)], 9, **POOR)
    yield case('all right no room', haggle + [H(2), H(1)], 9, **FULL)
    yield case('no way', haggle + [H(3), H(1)], 9)
    # The lantern lecture (stages 230 to 237), then the last menu (stage 290).
    lecture = haggle + [H(4)] + [H(1)] * 8
    yield case('lanterns', haggle + [H(4)], 8)
    yield case('lanterns lecture', haggle + [H(4)] + [H(1)] * 7, 15)
    yield case('last menu', lecture, 16)
    yield case('last menu bought', lecture + [H(2)], 17, **COINS)
    yield case('last menu bought end', lecture + [H(2)] + [H(1)] * 3, 20, **COINS)
    yield case('last menu no coins', lecture + [H(2)], 17, **POOR)
    yield case('last menu no room', lecture + [H(2)], 17, **FULL)
    yield case('last menu no thanks', lecture + [H(3), H(1)], 18)
    # "No thanks, I'd rather curse the darkness." at the first menu.
    yield case('curse the darkness', menu + [H(4), H(1)], 4)
    # Buttons the options do not have, then a valid one.
    yield case('button out of range', menu + [H(9), H(3)], 3)
    yield case('second menu out of range', haggle + [H(7), H(3)], 8)
    yield case('last menu out of range', lecture + [H(5), H(3)], 17)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
