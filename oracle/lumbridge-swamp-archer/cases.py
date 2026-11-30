"""Cases for lumbridge-swamp-archer: what the original does, recorded by oracle/lumbridge-swamp-archer/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
The plugin's handle receives the packet's button minus one; this class never reads it.

open: the player's question (stage 0); Continue: the archer's "(ahem)...'Guys'?" (stage 1); Continue: the player's two-line apology (stage 2); Continue: the archer's answer (stage 3); Continue: end().
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.LumbridgeSwampArcher'
NPC = 649  # getIds
OTHER = 650  # another of the swamp group by the Lost City entrance, for an NPC whose id is not the key
ENDS = 4  # the Continue that reaches end()

# Recorded call names the corpus must reach (the generator fails without them): the end() of the last stage.
NEEDED_EVENTS = ['closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
CLOSE = {'op': 'close'}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def talk(key=NPC):
    return {'op': 'openId', 'key': key, 'npc': 0}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    start = [REGISTER, talk()]
    # The open and every Continue up to end(), each swept.
    yield case('open', start, 1)
    for n in range(1, ENDS + 1):
        yield case(f'continue {n}', start + [H()] * n, 1 + n)
    # After end() the interpreter holds no dialogue: a further Continue reaches nothing.
    yield case('continue after end', start + [H()] * (ENDS + 1), None)
    # The button is never read: any button advances (and the chatbox interface is not checked).
    yield case('other buttons', start + [H(9 + n, c=228 + n) for n in range(ENDS)], None)
    # Another NPC under this key: the chathead is the opened NPC (the plugin's npc field), not the key.
    yield case('other npc', start + [H()] * ENDS, None, npcs=[OTHER])
    # A woman: nothing of this class reads the player's gender.
    yield case('female', start + [H()] * ENDS, None, male=False)
    # Closing mid-way, then a Continue.
    for n in range(ENDS):
        yield case(f'closed after {n}', start + [H()] * n + [CLOSE, H()], None)
    # Lifecycle around the plugin.
    yield case('not registered', [talk()], 0)
    yield case('other key', [REGISTER, talk(OTHER)], 1)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H()], 1)
    yield case('registered only', [REGISTER], 0)
