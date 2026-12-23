"""Cases for grand-exchange-clerk: what the original does, recorded by oracle/grand-exchange-clerk/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.dialogue.GrandExchangeClerk'
NPC = 6528
IDS = [6528, 6529, 6530, 6531]

# Recorded call names the corpus must reach (the generator fails without them): the four Grand Exchange
# calls (the kit's stand-ins: oracle/content-kit/stand-ins/core/game/ge and content/global/handlers/iface/ge)
# and the end's chatbox close.
NEEDED_EVENTS = [
    'StockMarket.openFor',
    'GrandExchangeRecords.getInstance',
    'GrandExchangeRecords.openCollectionBox',
    'GrandExchangeRecords.openHistoryLog',
    'ExchangeItemSets.openFor',
    'closeChatbox',
]

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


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
    return out, sweep


# The five options: (name, the button that picks it, the NPC's answer and the end).
OPTIONS = [
    ('exchange', 2),
    ('collect', 3),
    ('history', 4),
    ('sets', 5),
    ('fine', 6),
]


def cases():
    start = [REGISTER, TALK]
    greet = start + [H(1)]
    menu = greet + [H(1)]
    # "Hi there." (open), the salutation, then the five options.
    yield case('hi there', start, 1)
    yield case('good day sir', greet, 2)
    yield case('good day madam', greet, 2, male=False)
    yield case('options', menu, 3)
    for name, button in OPTIONS:
        picked = menu + [H(button)]
        answered = picked + [H(1)]
        ended = answered + [H(1)]
        yield case(name, picked, 4)
        yield case(name + ' answer', answered, 5)
        yield case(name + ' end', ended, 6)
        yield case(name + ' after the end', ended + [H(1)], None)
    # The salutation for a female player on every answer that has one, and the Grand Exchange calls for her.
    for name, button in OPTIONS:
        yield case(name + ' madam', menu + [H(button), H(1), H(1)], None, male=False)
    # Each id of getIds.
    for npc in IDS[1:]:
        yield case('talk to %d' % npc, [REGISTER, {'op': 'openId', 'key': npc, 'npc': 0}, H(1), H(1), H(2)], None, npcs=[npc])
    # open(Object... args): args[0] is the NPC only when it is one.
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1), H(1)], 1)
    yield case('opened with no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}, H(1), H(1), H(6), H(1), H(1)], 1)
    yield case('opened with a string', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': ['npc']}, H(1)], None)
    yield case('opened with null', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H(1)], None)
    yield case('opened with the npc and more', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 5]}, H(1), H(1), H(2), H(1), H(1)], None)
    yield case('opened with another npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 1}]}, H(1)], None, npcs=[NPC, 2237])
    # Buttons the options do not have, then a valid one.
    yield case('button out of range', menu + [H(9), H(2)], 5)
    yield case('button one', menu + [H(1), H(3)], 5)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('closed at the options', menu + [CLOSE, H(2)], None)
    yield case('registered only', [REGISTER], 0)
