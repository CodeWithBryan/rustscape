"""Cases for crafting-tutor-dialogue: what the original does, recorded by oracle/crafting-tutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.CraftingTutorDialogue'
NPC = 4900

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['npcOn', 'playerOn', 'closeChatbox']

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
    # The player's question, three lines, the end and a stale Continue after it. Any button continues.
    yield case('question', start, 1)
    yield case('whole', start + [H(1)] * 5, 2)
    yield case('second line', start + [H(1), H(1)], 3)
    yield case('third line', start + [H(1), H(1), H(1)], 4)
    yield case('end', start + [H(1)] * 4, 5)
    yield case('any button', start + [H(7), H(3)], 3)
    yield case('female player', start + [H(1), H(1)], None, male=False)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(1)], None)
    yield case('registered only', [REGISTER], 0)
