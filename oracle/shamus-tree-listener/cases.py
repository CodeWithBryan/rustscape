"""Cases for shamus-tree-listener: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, ...) plus the kit's `hatchet` (getHatchet's
answer), the listener kit's `scenery` ([id, x, y, z] per scenery node) and its `actions`: `define` (class) and
`interact` (type, id, option, node). `sweep` is the index of an action whose recorded calls each fail once in turn, or
None. The static Shamus's flags start each case as the class load made them (visible, not walking).
"""

CLASS = 'content.region.misthalin.lumbridge.quest.lostcity.ShamusTreeListener'
TREE = 2409
SCENERY = 1  # IntType.SCENERY.ordinal

NEEDED_EVENTS = ['listen.add', 'getHatchet', 'apiMessage', 'npcInit', 'npcSetWalks', 'npcSetInvisible',
                 'npcInvisible', 'spawnLocation', 'teleportLocation', 'submitPulse']

DEFINE = {'op': 'define', 'class': CLASS}
TREES = [[TREE, 3139, 3213, 0], [1276, 3140, 3214, 0]]


def chop(option='chop', node=None, tree=TREE):
    return {'op': 'interact', 'type': SCENERY, 'id': tree, 'option': option, 'node': node or ['scenery', 0]}


def case(name, actions, sweep=None, hatchet=True, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', TREES)
    out.setdefault('npcs', [494])
    if hatchet:
        out['hatchet'] = True
    return out, sweep


def cases():
    # The constructor's calls (Shamus's init, walks, invisible) are not swept: a failure there is the reflective
    # construction's InvocationTargetException, not the call's own error; only the registration is.
    yield case('registration', [DEFINE], 0, sweepLast=1)
    yield case('chop', [DEFINE, chop()], 1)
    yield case('chop without a hatchet', [DEFINE, chop()], 1, hatchet=False)
    yield case('chop twice', [DEFINE, chop(), chop()], 2)
    yield case('chop, then registered again, chop', [DEFINE, chop(), DEFINE, chop()], None)
    yield case("the option's case", [DEFINE, chop('Chop'), chop('CHOP')], None)
    yield case('other options', [DEFINE, chop('chop down'), chop('examine'), chop('cut')], None)
    yield case('another tree', [DEFINE, chop(tree=1276, node=['scenery', 1])], None)
    yield case('chop on an npc', [DEFINE, chop(node=['npc', 0])], None)
    yield case('chop on the player', [DEFINE, chop(node=['player'])], None)
    yield case('before registration', [chop()], None)
    yield case('registered twice', [DEFINE, DEFINE, chop()], None)
