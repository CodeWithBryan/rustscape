"""Cases for fred-chest-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, ...) plus the listener kit's `scenery`
([id, x, y, z] per scenery node) and its `actions`: `define` (class), `interact` (type, id, option, node) and the
dialogue kit's and dialogue-dsl's actions (oracle/content-kit/ListenerOps.java). `sweep` is the index of an action
whose recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.misthalin.lumbridge.handlers.FredChestListener'
SHUT, OPEN = 37009, 37010
SCENERY = 1  # IntType.SCENERY.ordinal

# The registrations, the scenery reads and replacements and the search message.
NEEDED_EVENTS = ['listen.add', 'sceneryLocation', 'replaceScenery', 'apiMessage']

DEFINE = {'op': 'define', 'class': CLASS}
# Fred's chests: one closed and one open, at made-up places of the case world (the scenery's location is what the
# handler reads, not where it is in the map).
CHESTS = [[SHUT, 3189, 3275, 0], [OPEN, 3190, 3276, 1]]


def act(option, chest, node=None):
    return {'op': 'interact', 'type': SCENERY, 'id': chest, 'option': option,
            'node': node or ['scenery', 0 if chest == SHUT else 1]}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', CHESTS)
    return out, sweep


def cases():
    yield case('registration', [DEFINE], 0)
    yield case('open', [DEFINE, act('open', SHUT)], 1)
    yield case('shut', [DEFINE, act('shut', OPEN)], 1)
    yield case('search', [DEFINE, act('search', OPEN)], 1)
    yield case('open, search, shut', [DEFINE, act('open', SHUT), act('search', OPEN), act('shut', OPEN)], None)
    yield case('options in the client\'s case', [DEFINE, act('Open', SHUT), act('Search', OPEN), act('SHUT', OPEN)], None)
    yield case('search the closed chest', [DEFINE, act('search', SHUT)], None)
    yield case('open the open chest', [DEFINE, act('open', OPEN)], None)
    yield case('shut the closed chest', [DEFINE, act('shut', SHUT)], None)
    yield case('open on an npc', [DEFINE, act('open', SHUT, ['npc', 0])], None, npcs=[494])
    yield case('shut on the player', [DEFINE, act('shut', OPEN, ['player'])], None)
    yield case('search on an npc', [DEFINE, act('search', OPEN, ['npc', 0])], None, npcs=[494])
    yield case('before registration', [act('open', SHUT), act('search', OPEN)], None)
    yield case('registered twice', [DEFINE, DEFINE, act('open', SHUT)], None)
