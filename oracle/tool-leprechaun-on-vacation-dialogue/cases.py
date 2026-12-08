"""Cases for tool-leprechaun-on-vacation-dialogue: what the original does, recorded by
oracle/tool-leprechaun-on-vacation-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the kit's (`shop`: what
NPC.openShop answers, true when absent) and its `actions` (`register`, `openId`, `handle`, `close`). The plugin does
not override open: DialoguePlugin.open runs handle(0, 0). Topics are buttons 2 and up in their order.
"""

CLASS = 'content.global.skill.farming.ToolLeprechaunOnVacationDialogue'
NPC = 4965

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['ContentAPI.openInterface', 'openShop', 'closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
CLOSE = {'op': 'close'}


def H(b, c=None):
    """The Continue packet: interp.handle(c, b)."""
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
    topics = start + [H(1)]
    yield case('greeting', start, 1)
    yield case('topics', topics, 2)
    yield case('store', topics + [H(2), H(1)], 4)
    yield case('store line', topics + [H(2)], 3)
    # Why up a mountain: five lines, then the second topics.
    why = topics + [H(3)] + [H(1)] * 5
    yield case('why', topics + [H(3)], 3)
    yield case('why answers', topics + [H(3), H(1), H(1)], 5)
    yield case('why lines', why, 7)
    yield case('second topics', why + [H(1)], 8)
    yield case('second store', why + [H(1), H(2), H(1)], 10)
    yield case('second no', why + [H(1), H(3), H(1), H(1)], 10)
    yield case('second out of range', why + [H(1), H(5)], 9)
    yield case('no thanks', topics + [H(4), H(1)], 4)
    yield case('no thanks end', topics + [H(4), H(1), H(1)], 5)
    # Trade: "Sure, have a look.", then end() and the shop (answered true or false).
    yield case('trade', topics + [H(5), H(1)], 4)
    yield case('trade shop', topics + [H(5), H(1), H(1)], 5)
    yield case('trade no shop', topics + [H(5), H(1), H(1)], None, shop=False)
    yield case('trade then continue', topics + [H(5), H(1), H(1), H(1)], None)
    yield case('topic out of range', topics + [H(9)], 3)
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('shop without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1), H(5), H(1), H(1)], 5)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
