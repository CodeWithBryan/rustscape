"""Cases for maze-guardian-dialogue: what the original does, recorded by oracle/maze-guardian-dialogue/generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, male, ...: see
oracle/dialogue-dsl/Harness.java `world`) plus the kit's (`settings`, `serverName`, the containers `inventory`,
`bankItems`, `equipment`, `stackable`/`unstackable`, `room`) and the overlay's (oracle/mta-dialogues/stand-ins)
`startedMta` and `pizazz`, and its `actions`. Actions: `register` (class), `openId` (key, npc), `openArgs` (key,
args), `handle` (c, b: the Continue packet; option N is button N + 1), `close`. `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.minigame.mta.MazeGuardianDialogue'
NPC = 3102

# Recorded call names the corpus must reach (the generator fails without them).
NEEDED_EVENTS = ['npcClear', 'telekineticZone', 'telekineticSetUp']


def H(b=1):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [NPC])
    return out, sweep


def cases():
    register = {'op': 'register', 'class': CLASS}
    start = [register, {'op': 'openId', 'key': NPC, 'npc': 0}]
    yield case('talk', start, 1)
    menu = start + [H(), H()]
    yield case('menu', menu, 3)
    yield case('yes', menu + [H(2), H(), H()], 5)
    yield case('yes after', menu + [H(2), H(), H(), H()], None)
    yield case('no', menu + [H(3), H(), H()], 4)
    yield case('no to the end', menu + [H(3), H(), H(), H()], 5)
    yield case('out of range', menu + [H(9), H()], None)
    # No NPC argument fails args[0]; a null NPC fails only at npc.clear().
    yield case('opened without npc', [register, {'op': 'openId', 'key': NPC}, H()], 1)
    nulled = [register, {'op': 'openArgs', 'key': NPC, 'args': [None]}]
    yield case('null npc', nulled + [H(), H(), H(2), H(), H()], 6)
    yield case('not registered', start[1:], 0)
    yield case('closed then continue', menu + [{'op': 'close'}, H()], None)
