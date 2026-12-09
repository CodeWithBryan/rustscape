"""Cases for sbott-dialogue: what the original does, recorded by oracle/sbott-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`; the containers `inventory` as
id -> amount, read by ContentAPI inInventory) and its `actions`. Actions: `register`, `openId` (key, npc),
`handle` (c, b: the Continue packet; the plugin sees b - 1, so the first option is b=2), `close`. `sweep` is the
index of an action whose recorded calls each fail once in turn, or None.

SbottDialogue's hide check (stage 1) is EllisDialogue's and TannerDialogue's: `TanningProduct.values()` in order
(the kit's TanningProduct stand-in has the original table), `inInventory` of each hide until the first held.
"""

CLASS = 'content.region.morytania.canifis.dialogue.SbottDialogue'
NPC = 1041

# Recorded call names the corpus must reach (the generator fails without them): the hide check and the trade.
NEEDED_EVENTS = ['ContentAPI.inInventory', 'TanningProduct.open']

COWHIDE, SNAKE2, BLACK = 1739, 7801, 1747
REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}


def H(b):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    out.setdefault('inventory', {})
    return out, sweep


def cases():
    start = [REGISTER, TALK]
    # The greeting (0), the prices (1); the next Continue runs the hide check.
    check = start + [H(1), H(1)]
    hides = {'inventory': {str(COWHIDE): 1}}
    yield case('talk', start, 1)
    yield case('prices', start + [H(1)], 2)
    # No hides: "No thanks, I haven't any hides." and the end.
    yield case('no hides', check + [H(1)], len(check) - 1)
    yield case('cowhide', check, len(check) - 1, **hides)
    yield case('second snakeskin', check, len(check) - 1, inventory={str(SNAKE2): 3})
    yield case('black dragonhide', check, len(check) - 1, inventory={str(BLACK): 1})
    # Yes please: the player's line (12), then end() and TanningProduct.open(player, 1041).
    yield case('yes please', check + [H(1), H(2), H(1)], len(check) + 2, **hides)
    yield case('yes please then continue', check + [H(1), H(2), H(1), H(1)], None, **hides)
    yield case('no thanks', check + [H(1), H(3), H(1), H(1)], len(check) + 2, **hides)
    yield case('no thanks madam', check + [H(1), H(3), H(1), H(1)], len(check) + 2, male=False, **hides)
    # Lifecycle: not registered, opened without the npc, closed mid-way, a button no case handles, Continue on the
    # options.
    yield case('not registered', [TALK], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openId', 'key': NPC}, H(1)], 1)
    yield case('closed then continue', check + [{'op': 'close'}, H(1)], None)
    yield case('button out of range', check + [H(1), H(9), H(1), H(2)], None, **hides)
    yield case('options continue', check + [H(1), H(1)], None, **hides)
