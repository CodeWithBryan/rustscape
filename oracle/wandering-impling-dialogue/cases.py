"""Cases for wandering-impling-dialogue: what the original does, recorded by oracle/wandering-impling-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.puropuro.WanderingImplingDialogue'
NPC = 6073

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
    yield case('talk', start, 1)
    # Every page in turn (stages 0-8), the end at 9, and Continue after the end.
    for n in range(1, 10):
        yield case(f'page {n}', start + [H()] * n, 1 + n)
    yield case('to the end and after', start + [H()] * 11, None)
    # Another button is a Continue too (the stages ignore it).
    yield case('other button', start + [H(3), H(2)], None)
    # Lifecycle: not registered, opened without an NPC argument (open reads none), closed mid-way.
    yield case('not registered', [talk], 0)
    yield case('opened without npc', [register, {'op': 'openId', 'key': NPC}, H(), H()], 1)
    yield case('closed then continue', start + [H(), {'op': 'close'}, H()], None)
