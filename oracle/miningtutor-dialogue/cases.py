"""Cases for miningtutor-dialogue: what the original does, recorded by oracle/miningtutor-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
The plugin's handle receives the packet's button minus one: option N of an options interface is button N + 1.
"""

CLASS = 'content.region.misthalin.lumbridge.dialogue.MiningtutorDialogue'
NPC = 4902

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
    # The menu; the basics (four lines, then the menu again at stage 14); the quests answer (Doric) and the menu
    # again; goodbye and a stale Continue after the end.
    yield case('menu', start, 1)
    yield case('basics', start + [H(2)] + [H(1)] * 5 + [H(4), H(1), H(1)], 3)
    yield case('basics question', start + [H(2)], 2)
    yield case('basics menu again', start + [H(2)] + [H(1)] * 5, 7)
    yield case('quests', start + [H(3), H(1), H(1), H(4)], 3)
    yield case('quests question', start + [H(3)], 2)
    yield case('quests menu again', start + [H(3), H(1), H(1)], 4)
    yield case('goodbye', start + [H(4), H(1), H(1)], 3)
    yield case('goodbye line', start + [H(4)], 2)
    yield case('button out of range', start + [H(9), H(2)], 2)
    # Lifecycle around the plugin.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', start + [CLOSE, H(2)], None)
    yield case('registered only', [REGISTER], 0)
