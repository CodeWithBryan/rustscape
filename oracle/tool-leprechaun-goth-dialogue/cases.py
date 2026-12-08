"""Cases for tool-leprechaun-goth-dialogue: what the original does, recorded by oracle/tool-leprechaun-goth-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...: see oracle/dialogue-dsl/Harness.java
`world`) plus the kit's and its `actions`. Actions: `register` (class), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`. The plugin does not override open:
DialoguePlugin.open runs handle(0, 0). Topics are buttons 2 and up in their order; a skipPlayer topic re-runs
handle at its stage.
"""

CLASS = 'content.global.skill.farming.ToolLeprechaunGothDialogue'
NPC = 8000

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['ContentAPI.openInterface', 'vinesweeperTeleport', 'closeChatbox']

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
    # "Yes, please.": the player's line, then end() and the tool store.
    yield case('store', topics + [H(2), H(1)], 4)
    yield case('store line', topics + [H(2)], 3)
    yield case('store then continue', topics + [H(2), H(1), H(1)], None)
    # "What tools can you store?" (skipPlayer): the four answers, the second topics, the shed, back to the first.
    tools = topics + [H(3)] + [H(1)] * 4
    yield case('what tools', topics + [H(3)], 3)
    yield case('what tools answers', tools, 7)
    yield case('second topics', tools + [H(1)], 8)
    yield case('second store', tools + [H(1), H(2), H(1)], 10)
    yield case('the shed', tools + [H(1), H(3), H(1), H(1)], 10)
    yield case('back to topics', tools + [H(1), H(3), H(1), H(1), H(1)], 11)
    yield case('second no', tools + [H(1), H(4), H(1), H(1)], 10)
    yield case('second farm', tools + [H(1), H(5), H(1)], 9)
    # "No thanks": the player's line, the leprechaun's answer, the end.
    yield case('no thanks', topics + [H(4), H(1)], 4)
    yield case('no thanks end', topics + [H(4), H(1), H(1)], 5)
    # The trip to the farm: the player's line, then end() and the teleport.
    yield case('farm', topics + [H(5), H(1)], 4)
    yield case('farm then continue', topics + [H(5), H(1), H(1)], None)
    yield case('topic out of range', topics + [H(9)], 3)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('farm without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1), H(5), H(1)], 4)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
