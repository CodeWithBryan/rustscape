"""Cases for smithing-apparentice-dialogue: what the original does, recorded by oracle/smithing-apparentice-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
The plugin's handle receives the packet's button minus one; this class never reads it.

getIds is {7959, 4904}: the Varrock Smithing apprentice and the Lumbridge Smelting tutor share the class, so
every path is run for both keys.
"""

CLASS = 'content.region.misthalin.varrock.dialogue.SmithingApparenticeDialogue'
APPRENTICE = 7959  # NPCs.SMITHING_APPRENTICE_7959, Varrock
SMELTING_TUTOR = 4904  # NPCs.SMELTING_TUTOR_4904, Lumbridge
NPC = SMELTING_TUTOR

# Recorded call names the corpus must reach (the generator fails without them): the stage-1 end().
NEEDED_EVENTS = ['closeChatbox']

REGISTER = {'op': 'register', 'class': CLASS}
CLOSE = {'op': 'close'}


def H(b=1, c=None):
    """The Continue packet: interp.handle(c, b)."""
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def talk(key):
    return {'op': 'openId', 'key': key, 'npc': 0}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    for key, label in ((SMELTING_TUTOR, 'tutor'), (APPRENTICE, 'apprentice')):
        start = [REGISTER, talk(key)]
        # open: the player's question at stage 0; Continue: the NPC's answer (stage 1); Continue: end().
        yield case(f'{label} question', start, 1, npcs=[key])
        yield case(f'{label} answer', start + [H()], 2, npcs=[key])
        yield case(f'{label} end', start + [H(), H()], 3, npcs=[key])
        # After end() the interpreter holds no dialogue: a further Continue reaches nothing.
        yield case(f'{label} continue after end', start + [H(), H(), H()], None, npcs=[key])
        # The button is never read: any button advances.
        yield case(f'{label} other button', start + [H(9), H(4)], None, npcs=[key])
    # The other id's NPC under a key: the chathead is the opened NPC (the plugin's npc field), not the key.
    yield case('tutor key apprentice npc', [REGISTER, talk(SMELTING_TUTOR), H()], None, npcs=[APPRENTICE])
    # Lifecycle around the plugin.
    yield case('not registered', [talk(NPC)], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H()], 1)
    yield case('closed then continue', [REGISTER, talk(NPC), CLOSE, H()], None)
    yield case('closed after answer', [REGISTER, talk(NPC), H(), CLOSE, H()], None)
    yield case('registered only', [REGISTER], 0)
