"""Cases for barfy-bill: what the original does, recorded by oracle/barfy-bill/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.BarfyBill'
NPC = 3331

# Recorded call names the corpus must reach (the generator fails without them): the end's chatbox close.
NEEDED_EVENTS = ['closeChatbox']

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


def cases():
    start = [REGISTER, TALK]
    # The player's "Hello there." (open), Bill's answer (stage 0), then the first options (stage 1).
    yield case('greeting', start, 1)
    yield case('hello answer', start + [H(1)], 2)
    menu = start + [H(1), H(1)]
    yield case('options', menu, 3)
    # "Can you teach me about Canoeing?": the canoe lesson (24, 26) and the end (27).
    canoe = menu + [H(3)]
    yield case('canoeing', canoe, 4)
    yield case('canoeing axe', canoe + [H(1)], 5)
    yield case('canoeing tree', canoe + [H(1), H(1)], 6)
    yield case('canoeing end', canoe + [H(1)] * 3, 7)
    yield case('canoeing after the end', canoe + [H(1)] * 4, 8)
    # "Who are you?": the sea captain's story (1000 to 1009, 69), then the second options (6000).
    who = menu + [H(2)]
    yield case('who are you', who, 4)
    yield case('who are you name', who + [H(1)], 5)
    yield case('who are you story', who + [H(1)] * 6, 10)
    yield case('who are you river sick', who + [H(1)] * 10, 14)
    yield case('would you like to know', who + [H(1)] * 11, 15)
    second = who + [H(1)] * 12
    yield case('second options', second, 16)
    # "Yes": the canoe question (560) leads back into the lesson (24, 26, 27).
    yield case('yes', second + [H(2)], 17)
    yield case('yes lesson', second + [H(2), H(1)], 18)
    yield case('yes end', second + [H(2)] + [H(1)] * 4, 21)
    yield case('yes after the end', second + [H(2)] + [H(1)] * 5, 22)
    # "No": the end straight from the options.
    yield case('no', second + [H(3)], 17)
    yield case('no after the end', second + [H(3), H(1)], 18)
    # Buttons the options do not have (the stage stays), then a valid one.
    yield case('button out of range', menu + [H(9), H(3)], 3)
    yield case('button one', menu + [H(1), H(2)], 3)
    yield case('second button out of range', second + [H(9), H(3)], 16)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
