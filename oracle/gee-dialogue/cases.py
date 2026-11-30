"""Cases for gee-dialogue: what the original does, recorded by oracle/gee-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.GeeDialogue'
NPC = 2237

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
    menu = start + [H(1)]
    # The greeting (open), then the options.
    yield case('greeting', start, 1)
    yield case('options', menu, 2)
    # "What's up?": the player's line, three more lines, the end, and a Continue after it.
    whats_up = menu + [H(2)] + [H(1)] * 4
    yield case("what's up", menu + [H(2)], 3)
    yield case("what's up sky", menu + [H(2), H(1)], 4)
    yield case("what's up end", whats_up, 7)
    yield case("what's up after the end", whats_up + [H(1)], 8)
    # The quests question: "Nope, sorry." and the end.
    yield case('quests', menu + [H(3)], 3)
    yield case('quests answer', menu + [H(3), H(1)], 4)
    yield case('quests end', menu + [H(3), H(1), H(1)], 5)
    # The stick: the FURIOUS two-line answer and the rest to the end.
    stick = menu + [H(4)] + [H(1)] * 7
    yield case('stick', menu + [H(4)], 3)
    yield case('stick furious', menu + [H(4), H(1)], 4)
    yield case('stick zaff', menu + [H(4)] + [H(1)] * 5, 8)
    yield case('stick end', stick, 10)
    # Buttons the options do not have, then a valid one.
    yield case('button out of range', menu + [H(9), H(2)], 3)
    yield case('button one', menu + [H(1), H(2)], 3)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
