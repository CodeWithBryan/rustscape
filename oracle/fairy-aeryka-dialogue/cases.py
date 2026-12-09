"""Cases for fairy-aeryka-dialogue: what the original does, recorded by oracle/fairy-aeryka-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.puropuro.FairyAerykaDialogue'
NPC = 6072

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []  # it calls nothing outside the dialogue library


def cases():
    register = {'op': 'register', 'class': CLASS}
    talk = {'op': 'openId', 'key': NPC, 'npc': 0}

    def H(b=1):
        return {'op': 'handle', 'b': b}

    def case(name, actions, sweep=None, **world):
        out = dict(name=name, actions=actions)
        out.update(world)
        out.setdefault('npcs', [NPC])
        return out, sweep

    start = [register, talk]
    menu = start + [H()] * 5  # Pardon? .. Brilliant!, then the options (stage 6)
    yield case('talk', start, 1)
    yield case('to the menu', menu, len(menu) - 1)
    # What's in Puro-Puro?: "Implings...and wheat." (99), then end.
    yield case('whats in puro', menu + [H(2), H(), H(), H()], len(menu))
    # The implings: four pages (20-23), then end at 24.
    yield case('implings', menu + [H(3)] + [H()] * 6, len(menu) + 2)
    # Dragon equipment (30), end at 31.
    yield case('dragon', menu + [H(4), H(), H(), H()], len(menu) + 1)
    # No, bye!: "See you around!" (40, then 99).
    yield case('bye', menu + [H(5), H(), H(), H()], len(menu) + 2)
    # A button the menu does not list keeps the stage; Continue on the options.
    yield case('button out of range', menu + [H(9), H(2), H()], None)
    yield case('options continue', menu + [H(1), H(1)], None)
    # Every page Continue in turn.
    for n in range(1, 5):
        yield case(f'page {n}', start + [H()] * n, 1 + n)
    # Lifecycle: not registered, opened without an NPC argument (open reads none), closed mid-way.
    yield case('not registered', [talk], 0)
    yield case('opened without npc', [register, {'op': 'openId', 'key': NPC}, H(), H()], 1)
    yield case('closed then continue', start + [H(), {'op': 'close'}, H()], None)
