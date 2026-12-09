"""Cases for crafting-guild-listeners: what the original does, recorded by its generate.py.

`cases()` yields (case, sweep). A case is the dialogue-dsl world (npcs, attrs, items, ...) plus the kit's (`levels`:
skill -> static level; `equipSlots`: id -> slot and `worn`: slot -> [id, amount], read by ContentAPI inEquipment) and
the listener kit's (`scenery`: [id, x, y, z] per scenery node) and its `actions`: `define` (class), `interact` (type,
id, option, node), `at` (the player's location, [x, y, z]) and the dialogue kit's and dialogue-dsl's actions (`handle`:
the Continue packet). A node is ["npc", i], ["scenery", i] or ["player"]. `sweep` is the index of an action whose
recorded calls each fail once in turn, or None.
"""

CLASS = 'content.region.asgarnia.handlers.CraftingGuildListeners'
DOOR, TANNER = 2647, 804
SCENERY, NPC = 1, 2  # IntType ordinals
APRON, CAPE, CAPET = 1757, 9780, 9781
CRAFTING = '12'
OUTSIDE = [2933, 3289, 0]

# The registrations, the location, the level and equipment checks, the door dialogue's NPC and the trade.
NEEDED_EVENTS = ['listen.add', 'location', 'staticLevel', 'ContentAPI.inEquipment', 'handleAutowalkDoor',
                 'TanningProduct.open']

DEFINE = {'op': 'define', 'class': CLASS}


def door(option='open', node=None):
    return {'op': 'interact', 'type': SCENERY, 'id': DOOR, 'option': option, 'node': node or ['scenery', 0]}


def trade(option='trade', node=None):
    return {'op': 'interact', 'type': NPC, 'id': TANNER, 'option': option, 'node': node or ['npc', 0]}


def at(location):
    return {'op': 'at', 'at': location}


def H(b=1):
    return {'op': 'handle', 'b': b}


def case(name, actions, sweep=None, **world):
    out = dict(name=name, actions=actions)
    out.update(world)
    out.setdefault('scenery', [[DOOR, 2933, 3288, 0]])
    out.setdefault('npcs', [TANNER])
    out.setdefault('levels', {CRAFTING: 40})
    out.setdefault('equipSlots', {str(APRON): 4, str(CAPE): 1, str(CAPET): 1})
    out.setdefault('worn', {'4': [APRON, 1]})
    return out, sweep


def cases():
    outside = [DEFINE, at(OUTSIDE)]
    yield case('registration', [DEFINE], 0)
    # From outside, level 40 with the apron: "Welcome to the Guild of Master Craftsmen." and the door.
    yield case('enter with the apron', outside + [door()], 2)
    yield case('enter then continue', outside + [door(), H(), H()], 3)
    yield case('enter with the cape', outside + [door(), H()], 2, worn={'1': [CAPE, 1]})
    yield case('enter with the trimmed cape', outside + [door(), H()], 2, worn={'1': [CAPET, 1]})
    yield case('enter level 99', outside + [door()], 2, levels={CRAFTING: 99})
    # No apron: the two pages, no door.
    yield case('no apron', outside + [door(), H(), H(), H()], 2, worn={})
    yield case('no apron each page', outside + [door(), H()], 3, worn={})
    # Below level 40: the one page, no door (the equipment is not read).
    yield case('level 39', outside + [door(), H(), H()], 2, levels={CRAFTING: 39})
    yield case('level 39 no apron', outside + [door()], 2, levels={CRAFTING: 39}, worn={})
    # Anywhere else (inside the guild, or next to the tile): the door alone.
    yield case('from inside', [DEFINE, at([2933, 3288, 0]), door()], 2)
    yield case('a tile away', [DEFINE, at([2934, 3289, 0]), door()], 2, levels={CRAFTING: 1}, worn={})
    yield case('another plane', [DEFINE, at([2933, 3289, 1]), door()], 2)
    yield case('default location', [DEFINE, door()], 1)
    # The tanner's trade: TanningProduct.open(player, node.id).
    yield case('trade', [DEFINE, trade()], 1)
    # Options in the client's case, an option nobody registered, before registration, a node of another kind, twice.
    yield case('options in the client\'s case', outside + [door('Open'), trade('Trade')], None)
    yield case('unregistered option', outside + [door('close'), trade('talk-to')], None)
    yield case('before registration', [at(OUTSIDE), door(), trade()], None)
    yield case('door on an npc', outside + [door(node=['npc', 0])], None)
    yield case('door on the player', [DEFINE, door(node=['player'])], None)
    yield case('registered twice', [DEFINE, DEFINE, at(OUTSIDE), door(), trade()], None)
