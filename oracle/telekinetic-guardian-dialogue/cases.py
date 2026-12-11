"""Cases for telekinetic-guardian-dialogue: what the original does, recorded by oracle/telekinetic-guardian-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`handle` (c: interface, b: button, the Continue packet), `close` and the other dialogue-dsl actions. `sweep` is
the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.TelekineticGuardianDialogue'
NPC = 3098

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []  # it calls nothing outside the dialogue library

# Pages after each option of the menu before the menu comes back (the last, "Thanks, bye!", ends).
PAGES = [4, 2, 3, 0]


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
    menu = start + [H()]  # the greeting, then the options (stage 1)
    yield case('talk', start, 1)
    yield case('to the menu', menu, len(menu) - 1)
    for i, pages in enumerate(PAGES):
        pick = menu + [H(i + 2)]
        # Every page to the menu again, then its first option once more; the last option ends.
        yield case(f'option {i + 1}', pick + [H()] * (pages + 1) + [H(2), H()], len(menu))
        for n in range(1, pages + 1):
            yield case(f'option {i + 1} page {n}', pick + [H()] * n, len(pick) + n - 1)
    # A button the menu does not list keeps the stage; Continue on the options.
    yield case('button out of range', menu + [H(9), H(2), H()], None)
    yield case('options continue', menu + [H(1), H(1)], None)
    # After the end: Continue does nothing more.
    yield case('after the end', menu + [H(5), H(), H(), H()], None)
    # Lifecycle: not registered, opened without an NPC argument (open reads none), closed mid-way.
    yield case('not registered', [talk], 0)
    yield case('opened without npc', [register, {'op': 'openId', 'key': NPC}, H(), H()], 1)
    yield case('closed then continue', menu + [H(2), {'op': 'close'}, H()], None)
