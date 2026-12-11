"""Cases for charmed-warrior-dialogue: what the original does, recorded by oracle/charmed-warrior-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args), `handle` (c: interface, b: button, the Continue packet), `close` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.CharmedWarriorDialogue'

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = []  # it calls nothing outside the dialogue library

# Each warrior and the Continues to its end.
WARRIORS = {3104: 2, 3105: 3, 3106: 4, 3107: 3}


def cases():
    register = {'op': 'register', 'class': CLASS}

    def H(b=1):
        return {'op': 'handle', 'b': b}

    def case(name, actions, sweep=None, **world):
        out = dict(name=name, actions=actions)
        out.update(world)
        return out, sweep

    for npc, pages in WARRIORS.items():
        start = [register, {'op': 'openId', 'key': npc, 'npc': 0}]
        yield case(f'{npc} talk', start, 1, npcs=[npc])
        yield case(f'{npc} to the end', start + [H()] * (pages + 1), len(start), npcs=[npc])
        for n in range(1, pages + 1):
            yield case(f'{npc} page {n}', start + [H()] * n, len(start) + n - 1, npcs=[npc])
        yield case(f'{npc} closed then continue', start + [H(), {'op': 'close'}, H()], None, npcs=[npc])
    # The dialogue opened for another warrior's id, on an NPC of yet another id: the greeting's default, no pages.
    yield case('other npc', [register, {'op': 'openId', 'key': 3106, 'npc': 0}, H(), H()], 1, npcs=[3100])
    # The key opens it with the NPC whose id each switch reads.
    yield case('key and npc differ', [register, {'op': 'openId', 'key': 3107, 'npc': 0}, H(), H()], 2, npcs=[3105])
    # No NPC argument: args[0] fails; a null NPC: npc.getId() fails.
    yield case('opened without npc', [register, {'op': 'openId', 'key': 3104}, H()], 1, npcs=[3104])
    yield case('null npc', [register, {'op': 'openArgs', 'key': 3104, 'args': [None]}, H()], 1, npcs=[3104])
    yield case('not registered', [{'op': 'openId', 'key': 3104, 'npc': 0}], 0, npcs=[3104])
