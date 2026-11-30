"""Cases for burthorpe-busy-soldier-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the listener kit's
(`scenery`) and its `actions`: `define` (class), `interact` (type, id, option, node), `use`, `equip`, `dest` and the
dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java). `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.burthorpe.dialogue.BurthorpeBusySoldierListener'
NPC = 2  # IntType.NPC.ordinal

# The registrations and the message each handler sends.
NEEDED_EVENTS = ['listen.addIds', 'apiMessage']

# Every NPC the class registers, with the group it belongs to.
SERGEANTS = [1061, 1062]
TRAINING = [1063, 1064]
EATING = [1066, 1067, 1068]
ARCHERS = [1073, 1074]
GUARDS = [1076, 1077]
ALL = SERGEANTS + TRAINING + EATING + ARCHERS + GUARDS

DEFINE = {'op': 'define', 'class': CLASS}


def talk(npc, option='talk-to', index=0):
    return {'op': 'interact', 'type': NPC, 'id': npc, 'option': option, 'node': ['npc', index]}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0, npcs=[1061])
    for npc in ALL:
        yield case(f'talk-to {npc}', [DEFINE, talk(npc)], 1, npcs=[npc])
    yield case('talk-to twice', [DEFINE, talk(1061), talk(1061)], None, npcs=[1061])
    yield case('option case', [DEFINE, talk(1066, 'Talk-to')], None, npcs=[1066])
    yield case('option upper case', [DEFINE, talk(1076, 'TALK-TO')], None, npcs=[1076])
    yield case('another option', [DEFINE, talk(1061, 'attack')], None, npcs=[1061])
    yield case('unregistered npc', [DEFINE, talk(1065)], None, npcs=[1065])
    yield case('before registration', [talk(1061)], None, npcs=[1061])
    yield case('every group in turn', [DEFINE] + [talk(n, index=i) for i, n in enumerate([1062, 1064, 1068, 1074, 1077])], None,
               npcs=[1062, 1064, 1068, 1074, 1077])
    yield case('registered twice', [DEFINE, DEFINE, talk(1063)], 1, npcs=[1063])
