"""Cases for grand-exchange-tutor: what the original does, recorded by oracle/grand-exchange-tutor/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.dialogue.GrandExchangeTutor'
NPC = 6521

# Recorded call names the corpus must reach (the generator fails without them): step 4's read of the server's
# name (content's own read, "GrandExchangeTutor" calling GameWorld.getSettings()) and the end's chatbox close.
NEEDED_EVENTS = ['GameWorld.settings', 'closeChatbox']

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
    menu = start + [H(1)]
    yield case('how can I help', start, 1)
    yield case('options', menu, 2)
    # "Can you teach me about the Grand Exchange?": the player's line, then the NPC's lines one by one (stages
    # 10 to 19), the end, and a Continue after it.
    teach = menu + [H(2)]
    for n in range(1, 11):
        yield case('teach %d' % n, teach + [H(1)] * n, len(teach) + n - 1)
    yield case('teach player line', teach, 3)
    yield case('teach end', teach + [H(1)] * 11, len(teach) + 10)
    yield case('teach after the end', teach + [H(1)] * 12, None)
    # Step 4 reads the server's name: another name. With no settings at all the dialogue core fails first, in
    # the open (its @servername substitution), so step 4's own NullPointerException is reached only by the
    # failure sweep of its GameWorld.settings read.
    step4 = teach + [H(1)] * 8
    yield case('step 4 another name', step4, len(step4) - 1, serverName='Gielinor')
    yield case('no settings', start + [H(1)], None, settings=None)
    # "Where can I find more info?": Brugsen, then the end.
    info = menu + [H(3)]
    yield case('info', info, 3)
    yield case('info brugsen', info + [H(1)], 4)
    yield case('info end', info + [H(1), H(1)], 5)
    yield case('info after the end', info + [H(1), H(1), H(1)], None)
    # "I'm okay thanks.": "Fair enough." and the end.
    okay = menu + [H(4)]
    yield case('okay', okay, 3)
    yield case('okay fair enough', okay + [H(1)], 4)
    yield case('okay end', okay + [H(1), H(1)], 5)
    # Buttons the options do not have, then a valid one.
    yield case('button out of range', menu + [H(9), H(4)], 4)
    yield case('button one', menu + [H(1), H(3)], 4)
    # npc = (NPC) args[0].
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}], 1)
    yield case('opened with no args', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}], 1)
    yield case('opened with null', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None]}, H(1)], 1)
    yield case('opened with a string', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': ['npc']}], 1)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('closed mid-way', teach + [H(1), H(1), CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
