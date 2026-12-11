"""Cases for progress-hat-dialogue: what the original does, recorded by oracle/progress-hat-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`, the containers `inventory`,
`bankItems`, `equipment`, `stackable`/`unstackable`, `room`) and the overlay's (oracle/mta-dialogues/stand-ins)
`startedMta` and `pizazz`, and its `actions`. Actions: `register` (class), `openId` (key, npc), `openArgs` (key,
args), `handle` (c, b: the Continue packet; option N is button N + 1), `close`. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.ProgressHatDialogue'
KEY = 3096

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['getPizazzPoints', 'containsItem', 'remove']


def H(b=1):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [])
    out.setdefault('unstackable', [6885])
    return out, sweep


def cases():
    register = {'op': 'register', 'class': CLASS}
    talk = [register, {'op': 'openArgs', 'key': KEY, 'args': []}]
    destroy = [register, {'op': 'openArgs', 'key': KEY, 'args': [{'item': [6885, 1]}, True, True]}]
    yield case('talk', talk, 1)
    for n in range(1, 5):
        yield case(f'talk page {n}', talk + [H()] * n, 1 + n, pizazz=[12, 0, 345, 6789])
    yield case('no points', talk + [H()] * 3, 4)
    yield case('to the end', talk + [H()] * 6, None, pizazz=[1, 2, 3, 4])
    # Destroy: the prompt, the options, yes (held, not held), no, a null hat, and a button the menu does not list.
    yield case('destroy', destroy, 1)
    yield case('destroy options', destroy + [H()], 2)
    yield case('destroy yes', destroy + [H(), H(2), H()], 3, inventory={'6885': 1})
    yield case('destroy yes not held', destroy + [H(), H(2), H()], 3)
    yield case('destroy no', destroy + [H(), H(3), H()], 3)
    yield case('destroy out of range', destroy + [H(), H(9), H()], None)
    nulled = [register, {'op': 'openArgs', 'key': KEY, 'args': [None, True]}]
    yield case('destroy null hat', nulled + [H(), H(2)], 3)
    yield case('destroy not an item', [register, {'op': 'openArgs', 'key': KEY, 'args': [1, True]}], 1)
    # Lifecycle.
    yield case('not registered', talk[1:], 0)
    yield case('closed then continue', talk + [H(), {'op': 'close'}, H()], None)
