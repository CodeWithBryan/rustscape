"""Cases for tanner-dialogue: what the original does, recorded by oracle/tanner-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`; the containers `inventory` as
id -> amount, read by ContentAPI inInventory) and its `actions`. Actions: `register`, `openId` (key, npc),
`handle` (c, b: the Continue packet; the plugin sees b - 1, so the first option is b=2), `close`. `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.

TannerDialogue, EllisDialogue (oracle/ellis-dialogue) and the first half of SbottDialogue share their hide check:
`TanningProduct.values()` in order (the kit's TanningProduct stand-in has the original table), `inInventory` of each
hide until the first held. Their cases are built by `tanner_cases` here (the same as ellis-dialogue's).
"""

CLASS = 'content.region.asgarnia.dialogue.TannerDialogue'
NPC = 804

# Recorded call names the corpus must reach (the generator fails without them): the hide check and the trade.
NEEDED_EVENTS = ['ContentAPI.inInventory', 'TanningProduct.open']

COWHIDE, SNAKE2, BLACK = 1739, 7801, 1747


def tanner_cases(cls, npc):
    register = {'op': 'register', 'class': cls}
    talk = {'op': 'openId', 'key': npc, 'npc': 0}

    def H(b):
        return {'op': 'handle', 'b': b}

    def case(name, actions, sweep=None, **world):
        out = dict(name=name, actions=actions)
        out.update(world)
        out.setdefault('npcs', [npc])
        out.setdefault('inventory', {})
        return out, sweep

    start = [register, talk]
    # The greeting (0); its Continue runs the hide check.
    check = start + [H(1)]
    hides = {'inventory': {str(COWHIDE): 1}}
    yield case('talk', start, 1)
    # No hides: "Can I buy some leather?" / "Leather is rather weak stuff." (20).
    yield case('no hides', check, len(check) - 1)
    yield case('buy leather', check + [H(2), H(1), H(1)], len(check))
    yield case('weak stuff', check + [H(3), H(1), H(1), H(1), H(1), H(1)], len(check))
    yield case('weak stuff each page', check + [H(3), H(1), H(1), H(1)], len(check) + 3)
    # Hides: the first held ends the check (cowhide is the first; the second snakeskin and the black dragonhide are
    # found after every hide before them).
    yield case('cowhide', check, len(check) - 1, **hides)
    yield case('second snakeskin', check, len(check) - 1, inventory={str(SNAKE2): 3})
    yield case('black dragonhide', check, len(check) - 1, inventory={str(BLACK): 1})
    yield case('two cowhides', check, len(check) - 1, inventory={str(COWHIDE): 2})
    # Yes please: the player's line (12), then end() and TanningProduct.open(player, npc).
    yield case('yes please', check + [H(1), H(2), H(1)], len(check) + 2, **hides)
    yield case('yes please then continue', check + [H(1), H(2), H(1), H(1)], None, **hides)
    # No thanks: "Very well, sir/madam" (13), for a man and a woman.
    yield case('no thanks', check + [H(1), H(3), H(1), H(1)], len(check) + 2, **hides)
    yield case('no thanks madam', check + [H(1), H(3), H(1), H(1)], len(check) + 2, male=False, **hides)
    # Lifecycle: not registered, opened without the npc (open reads args[0]), closed mid-way, a button no case
    # handles, Continue on the options.
    yield case('not registered', [talk], 0)
    yield case('opened without npc', [register, {'op': 'openId', 'key': npc}, H(1)], 1)
    yield case('closed then continue', check + [{'op': 'close'}, H(1)], None)
    yield case('button out of range', check + [H(9), H(1), H(2)], None)
    yield case('options continue', check + [H(1), H(1)], None, **hides)


def cases():
    yield from tanner_cases(CLASS, NPC)
