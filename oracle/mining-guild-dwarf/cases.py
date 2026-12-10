"""Cases for mining-guild-dwarf: what the original does, recorded by oracle/mining-guild-dwarf/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`: null for no settings, `serverName`)
and its `actions`. Actions: `register` (class: the scanned name), `openId` (key, npc: an index into npcs),
`openArgs` (key, args: open(id, args...); true/false, ints, strings, null, {"npc": i}, {"item": [id, n]}),
`handle` (c: interface, b: button, the Continue packet), `close`, `input` (v), `closeEvent` and the other
dialogue-dsl actions. `sweep` is the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.falador.dialogue.MiningGuildDwarf'
NPC = 382

# Recorded call names the corpus must reach (the generator fails without them): the dwarf's one call out of the
# dialogue library.
NEEDED_EVENTS = ['staticLevel']

REGISTER = {'op': 'register', 'class': CLASS}
TALK = {'op': 'openId', 'key': NPC, 'npc': 0}
# MiningGuildPlugin's door and ladder: open(382, NPC.create(382, ...), 1).
DOOR = {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 1]}
CLOSE = {'op': 'close'}


def H(b, c=None):
    action = {'op': 'handle', 'b': b}
    if c is not None:
        action['c'] = c
    return action


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


LOW, HIGH = {'levels': {'14': 59}}, {'levels': {'14': 60}}
START = [REGISTER, TALK]
# "What have you got in the Guild?": the options, the player's line, the NPC's page, the player's question; the next
# Continue is stage 12, the level check.
GUILD = START + [H(1), H(2), H(1), H(1)]
# "What do you dwarves do with the ore you mine?": the options, the player's line and four more pages.
ORE = START + [H(1), H(3), H(1), H(1), H(1), H(1), H(1)]


def cases():
    yield case('talk', START, 1)
    yield case('talk to the options', START + [H(1)], 2)
    for name, world in [('low', LOW), ('high', HIGH), ('99', {'levels': {'14': 99}}), ('default', {})]:
        yield case('guild ' + name, GUILD + [H(1), H(1), H(1)], len(GUILD), **world)
        # From the door: two arguments read the static level first.
        yield case('door ' + name, [REGISTER, DOOR, H(1), H(1), H(1)], 1, **world)
    yield case('ore', ORE + [H(1)], 3)
    yield case('ore pages', ORE, len(ORE) - 1)
    yield case('no thanks', START + [H(1), H(4), H(1), H(1)], 3)
    # Lifecycle: not registered, opened without arguments, three arguments (not the door's two), a null NPC, closed
    # mid-way, a button no case handles, Continue on the options' title.
    yield case('not registered', [TALK], 0)
    yield case('registered only', [REGISTER], 0)
    yield case('opened without npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': []}, H(1)], 1)
    yield case('three arguments', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [{'npc': 0}, 1, 2]}, H(1)], 1, **LOW)
    yield case('null npc at the door', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': [None, 1]}, H(1)], 1, **LOW)
    yield case('a string npc', [REGISTER, {'op': 'openArgs', 'key': NPC, 'args': ['dwarf']}, H(1)], 1)
    yield case('closed then continue', START + [H(1), CLOSE, H(2)], None)
    yield case('button out of range', START + [H(1), H(9), H(1), H(2)], 2)
    yield case('door high closed', [REGISTER, DOOR, CLOSE, H(1)], None, **HIGH)
