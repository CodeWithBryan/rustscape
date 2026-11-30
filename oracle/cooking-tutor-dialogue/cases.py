"""Cases for cooking-tutor-dialogue: what the original does, recorded by oracle/cooking-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
The plugin's handle receives the packet's button minus one: option N of an options interface is button N + 1.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.CookingTutorDialogue'
NPC = 4899

# Recorded call names the corpus must reach (the generator fails without them): the double item messages' items
# and their definitions.
NEEDED_EVENTS = ['newItem', 'itemDef', 'closeChatbox']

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
    foods = start + [H(3), H(1)]
    # The menu; the basics (four lines, then the menu at stage 14); goodbye after it.
    yield case('menu', start, 1)
    yield case('basics', start + [H(2)] + [H(1)] * 5 + [H(4), H(1), H(1)], 3)
    yield case('basics question', start + [H(2)], 2)
    yield case('basics menu again', start + [H(2)] + [H(1)] * 5, 7)
    # Different food: the food menu (stage 20), each food, back to the food menu, and "Go back to teaching".
    yield case('food menu', foods, 3)
    yield case('fish and meat', foods + [H(2), H(1)], 4)
    yield case('fish and meat menu again', foods + [H(2), H(1)], 5)
    yield case('brewing', foods + [H(3), H(1), H(1), H(1)], 4)
    yield case('brewing ferment', foods + [H(3), H(1)], 5)
    yield case('brewing tap', foods + [H(3), H(1), H(1)], 6)
    yield case('vegetables', foods + [H(4), H(1), H(1)], 4)
    yield case('vegetables churn', foods + [H(4), H(1)], 5)
    yield case('pie', foods + [H(5), H(1), H(1), H(1), H(1)], 4)
    yield case('pie dish', foods + [H(5), H(1)], 5)
    yield case('pie range', foods + [H(5), H(1), H(1)], 6)
    yield case('pie pizza', foods + [H(5), H(1), H(1), H(1)], 7)
    yield case('back to teaching', foods + [H(6), H(4)], 4)
    yield case('goodbye', start + [H(4), H(1), H(1)], 3)
    yield case('goodbye line', start + [H(4)], 2)
    yield case('button out of range', start + [H(9), H(2)], 2)
    yield case('food button out of range', foods + [H(9), H(2)], 4)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(2)], None)
    yield case('registered only', [REGISTER], 0)
