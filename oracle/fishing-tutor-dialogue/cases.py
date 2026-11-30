"""Cases for fishing-tutor-dialogue: what the original does, recorded by oracle/fishing-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
The plugin's handle receives the packet's button minus one: option N of an options interface is button N + 1.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.FishingTutorDialogue'
NPC = 4901

# Recorded call names the corpus must reach (the generator fails without them): the item messages' item (newItem)
# and its definition, the options and the end's chatbox close.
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
    # The menu, then each topic. Basics: the player's question, five lines, the menu again (stage 15), then goodbye
    # and a stale Continue after the end.
    yield case('menu', start, 1)
    yield case('basics', start + [H(2)] + [H(1)] * 6 + [H(5), H(1), H(1)], 3)
    yield case('basics question', start + [H(2)], 2)
    yield case('basics follow-up', start + [H(2), H(1), H(1)], 4)
    # Different fish: the fish menu (stage 20), each kind, back to the fish menu after it, then "Tell me about..."
    # back to the main menu.
    yield case('fish menu', start + [H(3), H(1)], 3)
    yield case('small net', start + [H(3), H(1), H(2), H(1), H(1), H(5)], 4)
    yield case('small net shrimps', start + [H(3), H(1), H(2), H(1)], 5)
    yield case('big net', start + [H(3), H(1), H(3), H(1), H(1), H(1)], 6)
    yield case('rod and fly', start + [H(3), H(1), H(4), H(1), H(1), H(1), H(1)], 5)
    yield case('rod fly fishing', start + [H(3), H(1), H(4), H(1), H(1)], 6)
    yield case('fish back to menu', start + [H(3), H(1), H(5), H(2)], 4)
    # Where to fish, then the menu again; goodbye.
    yield case('where to fish', start + [H(4), H(1), H(1), H(4)], 3)
    yield case('where menu', start + [H(4), H(1), H(1)], 4)
    yield case('goodbye', start + [H(5), H(1), H(1)], 3)
    yield case('goodbye line', start + [H(5)], 2)
    # Buttons outside a menu's range leave the stage as it is.
    yield case('button out of range', start + [H(9), H(2)], 2)
    yield case('fish button out of range', start + [H(3), H(1), H(9), H(2)], 4)
    # Lifecycle around the plugin: not registered, opened without an NPC (args[0] fails), closed mid-way.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(2)], None)
    yield case('registered only', [REGISTER], 0)
