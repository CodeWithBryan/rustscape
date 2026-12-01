"""Cases for sawmill-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`shop`) and
the listener kit's (`scenery`) and its `actions`: `define` (class), `interact` (type, id, option, node), `dest` (type,
id, option, node) and the dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java). `sweep` is
the index of an action whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.varrock.handlers.SawmillListener'
OPERATOR = 4250
NPC = 2  # IntType.NPC.ordinal

# The registrations, the dialogue open, the interface open and the shop.
NEEDED_EVENTS = ['listen.add', 'listen.destIds', 'interpreter', 'manager', 'openInterface', 'openShop']

DEFINE = {'op': 'define', 'class': CLASS}


def act(option, npc=OPERATOR, index=0):
    return {'op': 'interact', 'type': NPC, 'id': npc, 'option': option, 'node': ['npc', index]}


def dest(option, npc=OPERATOR):
    return {'op': 'dest', 'type': NPC, 'id': npc, 'option': option, 'node': ['npc', 0]}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('npcs', [OPERATOR])
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('talk-to', [DEFINE, act('talk-to')], 1)
    yield case('talk-to twice', [DEFINE, act('talk-to'), act('talk-to')], 2)
    yield case('buy-plank', [DEFINE, act('buy-plank')], 1)
    yield case('buy-plank twice', [DEFINE, act('buy-plank'), act('buy-plank')], None)
    yield case('trade', [DEFINE, act('trade')], 1)
    yield case('trade without a shop', [DEFINE, act('trade')], None, shop=False)
    yield case('options in the client\'s case', [DEFINE, act('Talk-to'), act('Buy-plank'), act('Trade')], None)
    yield case('another option', [DEFINE, act('attack')], None)
    yield case('another npc', [DEFINE, act('talk-to', npc=4251)], None, npcs=[4251])
    yield case('before registration', [act('talk-to'), act('trade'), dest('talk-to')], None)
    for option in ['talk-to', 'buy-plank', 'trade', 'Talk-to']:
        yield case(f'destination {option}', [DEFINE, dest(option)], None)
    yield case('destination of another option', [DEFINE, dest('attack')], None)
    yield case('every option in turn', [DEFINE, dest('talk-to'), act('talk-to'), act('buy-plank'), act('trade')], None)
