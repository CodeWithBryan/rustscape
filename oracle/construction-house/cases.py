"""The construction house corpus: houses built from their rooms, entered, left and toggled.

Each case names its players (each with a fresh HouseManager) and a list of operations (Support.java `act`);
the oracle records the result, the houses, every DynamicRegion (chunk layout and objects, clipping, zones,
links), the reserved areas, the players and the events after each one.
"""

RIMMINGTON_EXIT = [2953, 3224, 0]
# RoomProperties ordinals.
PARLOUR, GARDEN, KITCHEN, DINING, WORKSHOP, BEDROOM, SKILL_HALL, GAMES, COMBAT, QUEST_HALL = range(10)
STUDY, COSTUME, CHAPEL, PORTAL_CHAMBER, FORMAL_GARDEN, THRONE = range(10, 16)
OUBLIETTE, CORRIDOR, JUNCTION, DUNGEON_STAIRS, PIT, TREASURE = range(16, 22)
ROOF2, ROOF3, ROOF4, SKILL_HALL_2, QUEST_HALL_2 = range(22, 27)
THRONE = 15

NEEDED_EVENTS = ['teleportLocation', 'openComponent', 'playAudio', 'setVarp', 'musicUnlock', 'submit', 'message', 'resetAnimator',
                 'animate', 'logoutListener', 'removeLogoutListener', 'removeAll', 'log', 'lock', 'debug', 'closeInterface',
                 # The servants.
                 'npcInit', 'npcWalkRadius', 'npcClear', 'bankRemove', 'dialogues', 'openDialogueId', 'setInvisible',
                 'lockMovement', 'unlockMovement', 'runPulse',
                 # The chapel.
                 'positionedGraphics', 'randomBetween', 'dialogue',
                 # The study.
                 'onOpen', 'diary',
                 # The portal chamber.
                 'closeSingleTab', 'questComplete', 'options', 'openDialogueId', 'dialogueEnd', 'remove',
                 # The workshop.
                 'forceMove', 'registerTimer', 'removeTimerOf', 'findLocalNPCs', 'queueScript', 'addItemOrDrop', 'removeAttribute',
                 # The staircases.
                 'addAction', 'plainMessage',
                 # The seats and the fireplaces.
                 'forceMovement', 'lockInteractions', 'unlockInteraction', 'experience',
                 # The bedroom.
                 'itemMessage',
                 # The kitchen.
                 'openFile', 'fileClose', 'closeChatbox',
                 # The costume room and the bookcases.
                 'interfaceConfig',
                 # The town portals.
                 'input', 'setAttribute',
                 # The quest and skill halls.
                 'zoneTeleport', 'visualize', 'globalAudio', 'jewelleryFile', 'jewelleryUse', 'npcDialogue']


def owner(location=RIMMINGTON_EXIT):
    return {'name': 'owner', 'location': location}


def case(name, ops, players=None, answers=None):
    c = {'name': name, 'players': players or [owner()], 'ops': ops}
    if answers:
        c['answers'] = answers
    return c


def room(z, x, y, properties, rotation=0, spots=()):
    return {'op': 'room', 'z': z, 'x': x, 'y': y, 'properties': properties, 'rotation': rotation, 'spots': [list(s) for s in spots]}


STARTER = [{'op': 'createAt', 'location': 1}]


def cases():
    out = []
    # The starter house: before and after it is built, entered, left.
    out.append(case('starter house built and queried', STARTER + [
        {'op': 'enterLocation'}, {'op': 'isLoaded'},
        {'op': 'construct'}, {'op': 'enterLocation'}, {'op': 'isLoaded'}, {'op': 'isInHouse'},
        {'op': 'roomAt', 'location': [2953, 3224, 0]},
    ]))
    out.append(case('starter house entered and left', STARTER + [
        {'op': 'leave'},
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'isInHouse'}, {'op': 'zoneEnter'},
        {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1},
        {'op': 'leave'}, {'op': 'arrive'}, {'op': 'isInHouse'}, {'op': 'zoneLeave', 'logout': False},
        {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1}, {'op': 'isLoaded'},
    ]))
    out.append(case('starter house toggled into and out of building mode', STARTER + [
        {'op': 'toggle', 'enable': True},
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'zoneEnter'}, {'op': 'tick', 'count': 2},
        {'op': 'toggle', 'enable': False},
        {'op': 'toggle', 'enable': True}, {'op': 'arrive'}, {'op': 'tick', 'count': 2},
        {'op': 'toggle', 'enable': True},
        {'op': 'toggle', 'enable': False}, {'op': 'arrive'},
        {'op': 'leave'}, {'op': 'arrive'}, {'op': 'zoneLeave', 'logout': False}, {'op': 'tick', 'count': 2},
    ]))
    out.append(case('starter house entered in building mode, logged out', STARTER + [
        {'op': 'enter', 'build': True}, {'op': 'arrive'}, {'op': 'zoneEnter'},
        {'op': 'logout', 'key': 'houselogout'}, {'op': 'zoneLeave', 'logout': True}, {'op': 'tick', 'count': 2},
    ]))
    out.append(case('pre and post enter alone', STARTER + [
        {'op': 'preEnter', 'build': False}, {'op': 'preEnter', 'build': False}, {'op': 'preEnter', 'build': True},
        {'op': 'postEnter', 'build': True}, {'op': 'postEnter', 'build': False}, {'op': 'reload', 'build': False},
    ]))
    # Rooms on the ground plane: decorations, rotations, doors between chambers and gardens, edges.
    garden_built = [(0, 0), (1, 2), (2, 3), (3, 1), (4, 0), (5, 4), (6, 2)]
    for rotation in range(4):
        out.append(case(f'garden and parlours turned {rotation}', STARTER + [
            room(0, 4, 3, GARDEN, rotation, garden_built),
            room(0, 5, 3, PARLOUR, rotation, [(0, 1), (1, 0), (9, 2)]),
            room(0, 4, 4, PARLOUR, (rotation + 1) % 4),
            room(0, 3, 3, KITCHEN, (rotation + 2) % 4),
            room(0, 0, 0, DINING, rotation), room(0, 7, 7, WORKSHOP, rotation),
            room(0, 6, 3, FORMAL_GARDEN, rotation),
            {'op': 'construct'}, {'op': 'enterLocation'},
            {'op': 'hasExit', 'z': 0, 'x': 5, 'y': 3, 'direction': 0}, {'op': 'hasExit', 'z': 0, 'x': 5, 'y': 3, 'direction': 1},
            {'op': 'hasExit', 'z': 0, 'x': 5, 'y': 3, 'direction': 2}, {'op': 'hasExit', 'z': 0, 'x': 5, 'y': 3, 'direction': 3},
            {'op': 'hasExit', 'z': 0, 'x': 1, 'y': 1, 'direction': 0},
            {'op': 'enter', 'build': True}, {'op': 'arrive'},
            {'op': 'enter', 'build': False}, {'op': 'arrive'},
        ]))
    # Every room once, with the upper planes and roofs, in both modes.
    every = []
    for i, props in enumerate([PARLOUR, KITCHEN, DINING, WORKSHOP, BEDROOM, SKILL_HALL, GAMES, COMBAT, QUEST_HALL, STUDY,
                               COSTUME, CHAPEL, PORTAL_CHAMBER, THRONE]):
        every.append(room(0, i % 7, 5 + i // 7, props, i % 4))
    every += [room(0, 1, 2, FORMAL_GARDEN, 1, [(0, 0), (1, 1)]), room(1, 0, 5, SKILL_HALL_2, 0), room(1, 1, 5, QUEST_HALL_2, 2),
              room(1, 2, 5, BEDROOM, 3), room(2, 2, 5, ROOF2, 1), room(2, 0, 5, ROOF3, 0), room(1, 3, 5, ROOF4, 2)]
    out.append(case('every room', STARTER + every + [
        {'op': 'construct'}, {'op': 'enter', 'build': True}, {'op': 'arrive'}, {'op': 'enter', 'build': False}, {'op': 'arrive'},
        {'op': 'roomAt', 'location': None}, {'op': 'hasExit', 'z': 1, 'x': 0, 'y': 5, 'direction': 2},
    ]))
    # Crests on the combat room's wall decorations, the chapel windows.
    for crest in [16, 0, 1, 15]:
        out.append(case(f'combat room crest {crest}', STARTER + [
            {'op': 'crest', 'crest': crest},
            room(0, 4, 4, COMBAT, 0, [(1, 0), (2, 1)]), room(0, 3, 4, COMBAT, 2, [(1, 2), (2, 0)]),
            room(0, 5, 4, CHAPEL, 1),
            {'op': 'construct'}, {'op': 'enter', 'build': True}, {'op': 'arrive'},
        ]))
    # Every style (two template regions).
    for style in range(1, 6):
        out.append(case(f'style {style}', STARTER + [
            {'op': 'redecorate', 'style': style},
            room(0, 5, 3, PARLOUR, 1, [(0, 2)]), room(0, 4, 4, KITCHEN, 3), room(0, 4, 2, CHAPEL, 0),
            {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'toggle', 'enable': True}, {'op': 'arrive'},
        ]))
    # The dungeon: built, linked, entered.
    dungeon = [room(3, 4, 3, DUNGEON_STAIRS, 0), room(3, 5, 3, CORRIDOR, 1), room(3, 4, 4, JUNCTION, 2),
               room(3, 3, 3, PIT, 3), room(3, 4, 2, TREASURE, 0), room(3, 6, 3, OUBLIETTE, 0),
               room(0, 4, 4, SKILL_HALL, 0)]
    out.append(case('dungeon', STARTER + dungeon + [
        {'op': 'construct'},
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'zoneEnter'}, {'op': 'enterDungeon'}, {'op': 'arrive'},
        {'op': 'isInHouse'}, {'op': 'roomAt', 'location': [0, 0, 0]},
        {'op': 'reload', 'build': True}, {'op': 'arrive'},
        {'op': 'zoneLeave', 'logout': False}, {'op': 'leave'}, {'op': 'arrive'}, {'op': 'zoneLeave', 'logout': False},
        {'op': 'tick', 'count': 2},
    ]))
    # Guests: expelled, leaving the house they entered, zone events.
    out.append(case('guests', STARTER + [
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'zoneEnter'},
        {'op': 'createAt', 'house': 'guest', 'player': 'guest', 'location': 2},
        {'op': 'enter', 'player': 'guest', 'build': False}, {'op': 'arrive', 'player': 'guest'}, {'op': 'zoneEnter', 'player': 'guest'},
        {'op': 'isInHouse', 'player': 'guest'}, {'op': 'isInHouse', 'player': 'guest', 'house': 'guest'},
        {'op': 'expel'}, {'op': 'arrive', 'player': 'guest'},
        {'op': 'enter', 'player': 'guest', 'build': False}, {'op': 'arrive', 'player': 'guest'},
        {'op': 'toggle', 'enable': True}, {'op': 'arrive', 'player': 'guest'}, {'op': 'arrive'},
        {'op': 'zoneLeave', 'player': 'guest', 'logout': False},
        {'op': 'zoneDeath', 'player': 'guest'}, {'op': 'zoneDeath'},
        {'op': 'attr', 'key': 'con:stay-seated:seated', 'value': True},
        {'op': 'zoneMove', 'from': [0, 0, 0], 'to': [1, 0, 0]},
        {'op': 'attr', 'key': 'con:stay-seated:standing', 'value': True},
        {'op': 'zoneMove', 'from': [0, 0, 0], 'to': [1, 0, 0]},
        {'op': 'attr', 'key': 'con:stay-seated:seated', 'value': None},
        {'op': 'zoneMove', 'from': [0, 0, 0], 'to': [1, 0, 0]},
        {'op': 'attr', 'key': 'kidnapped-by-random', 'value': True},
        {'op': 'zoneLeave', 'logout': False}, {'op': 'tick', 'count': 2},
    ], players=[owner(), {'name': 'guest', 'location': [2893, 3465, 0]}]))
    # Hotspot lookups in a built house.
    lookups = []
    for x in range(8):
        lookups.append({'op': 'hotspotAt', 'location': ['BASE', 5 * 8 + x, 3 * 8 + 1], 'id': 15416})
    out.append(case('hotspot lookups', STARTER + [
        room(0, 5, 3, PARLOUR, 0), room(0, 5, 4, PARLOUR, 1), room(0, 5, 2, PARLOUR, 2), room(0, 6, 3, PARLOUR, 3),
        {'op': 'construct'},
    ] + [{'op': 'hotspotAt', 'location': ['BASE', cx * 8 + ox, cy * 8 + oy], 'id': i}
         for (cx, cy) in [(5, 3), (5, 4), (5, 2), (6, 3), (4, 3)] for (ox, oy) in [(0, 0), (7, 7), (3, 0), (0, 3), (7, 3), (3, 7), (1, 6)]
         for i in [15416, 15367, 15364, 15410]] + [
        {'op': 'roomAt', 'location': ['BASE', 5 * 8 + 3, 4 * 8 + 3]},
    ]))
    # Failures and refusals.
    out.append(case('refusals', [
        {'op': 'leave'}, {'op': 'enterLocation'}, {'op': 'toggle', 'enable': True}, {'op': 'isInHouse'},
        {'op': 'hasExit', 'z': 0, 'x': 8, 'y': 0, 'direction': 0}, {'op': 'hasExit', 'z': 0, 'x': 4, 'y': 3, 'direction': 0},
        {'op': 'construct'}, {'op': 'enterLocation'}, {'op': 'enter', 'build': False},
    ] + STARTER + [
        {'op': 'attr', 'key': 'poh_entry', 'value': {'house': 'owner'}},
        {'op': 'expel'}, {'op': 'construct'}, {'op': 'enterDungeon'},
    ]))
    out += furnishing()
    out += rooms()
    out += servants()
    out += chapel()
    out += doors()
    out += study()
    out += portal()
    out += staircases()
    out += seats()
    out += bedroom()
    out += kitchen()
    out += storage()
    out += halls()
    out += benches()
    out += town()
    out += guide()
    out += workshop()
    return out


# ------------------------------------------------------------------ furnishing (BuildingUtils, BuildOptionPlugin, ConstructionInterface)
HAMMER, SAW, CAN8, PLANK, OAK_PLANK, STEEL_NAILS, BRONZE_NAILS, CLOTH, STEEL_BAR = 2347, 8794, 5340, 960, 8778, 1539, 4819, 8790, 2353


def at(cx, cy, ox, oy, z=None):
    return ['BASE', cx * 8 + ox, cy * 8 + oy] + ([z] if z is not None else [])


def build(location, hid):
    return {'op': 'option', 'location': location, 'id': hid, 'option': 'build'}


def remove(location, oid):
    return {'op': 'option', 'location': location, 'id': oid, 'option': 'remove'}


def button(slot, b=132):
    return {'op': 'button', 'button': b, 'slot': slot}


def ticks(n):
    return [{'op': 'tick', 'count': 1} for _ in range(n)]


def furnisher(level, inventory, **extra):
    p = {'name': 'owner', 'location': RIMMINGTON_EXIT, 'level': level, 'inventory': [list(i) for i in inventory]}
    p.update(extra)
    return p


def fcase(name, ops, player, random=None, players=None):
    c = {'name': name, 'players': players or [player], 'ops': ops, 'furnish': True}
    if random is not None:
        c['random'] = random
    return c


def furnishing():
    out = []
    tools = [(HAMMER, 1), (SAW, 1)]
    enter = [{'op': 'enter', 'build': True}, {'op': 'arrive'}]
    # The garden: plants with the watering can, a tree, the portal kept, refusals.
    leaf = at(4, 3, 4, 5)
    tree = at(4, 3, 1, 5)
    out.append(fcase('garden furnished', STARTER + [
        build(leaf, 15367),
    ] + enter + [
        build(leaf, 15367), button(0), {'op': 'objectAt', 'location': leaf},
    ] + ticks(3) + [
        {'op': 'objectAt', 'location': leaf}, {'op': 'decorationOf', 'location': leaf},
        remove(leaf, 13434), {'op': 'dialogue', 'button': 1},
        build(leaf, 15367), button(2),
        build(tree, 15362), button(0),
    ] + ticks(3) + [
        build(tree, 15362), button(2),
        remove(tree, 13418), remove(tree, 13411), {'op': 'dialogue', 'button': 2}, remove(tree, 13411), {'op': 'dialogue', 'button': 1},
        remove(at(4, 3, 3, 3), 13405), {'op': 'dialogue', 'button': 1},
        build(at(4, 3, 3, 1), 15366), button(0),
        {'op': 'give', 'id': 8431, 'amount': 1}, build(at(4, 3, 3, 1), 15366), button(0),
    ] + ticks(3) + [
        {'op': 'decorationOf', 'location': at(4, 3, 3, 1)},
        build(at(4, 3, 0, 0), 15365), button(4), button(1), button(5), button(7), button(0, 5),
    ], furnisher(6, tools + [(CAN8, 1), (8431, 2), (8417, 1)])))
    # A parlour (turned east): chairs with nails, the linked rug, the recursive bookcase and curtains.
    for rotation in [0, 1]:
        room_ops = STARTER + [room(0, 5, 3, PARLOUR, rotation)] + enter
        if rotation == 0:
            chair, rug_end, rug_corner, bookcase, curtain = at(5, 3, 2, 4), at(5, 3, 2, 3), at(5, 3, 2, 2), at(5, 3, 0, 1), at(5, 3, 2, 0)
        else:
            chair, rug_end, rug_corner, bookcase, curtain = at(5, 3, 4, 5), at(5, 3, 3, 5), at(5, 3, 2, 5), at(5, 3, 1, 7), at(5, 3, 0, 5)
        out.append(fcase(f'parlour turned {rotation} furnished', room_ops + [
            {'op': 'objectAt', 'location': chair, 'id': 15410},
            build(chair, 15410), button(0),
        ] + ticks(9) + [
            {'op': 'decorationOf', 'location': chair},
            build(rug_end, 15414), button(0),
        ] + ticks(3) + [
            remove(rug_end, 13588), remove(rug_corner, 13588), {'op': 'dialogue', 'button': 1},
            build(bookcase, 15416), button(0),
        ] + ticks(15) + [
            build(curtain, 15419), button(0),
        ] + ticks(12) + [
            remove(bookcase, 13597), {'op': 'dialogue', 'button': 1},
            {'op': 'toggle', 'enable': False}, {'op': 'arrive'}, {'op': 'toggle', 'enable': True}, {'op': 'arrive'},
            remove(curtain, 13603), {'op': 'dialogue', 'button': 1},
        ], furnisher(10, tools + [(PLANK, 20), (STEEL_NAILS, 30), (CLOTH, 10)]), random=[0, 3, 0, 1, 2, 5, 0, 4]))
    # Nails: none, too few, bronze bent until they run out; an administrator builds for free.
    out.append(fcase('nails and rights', STARTER + [room(0, 5, 3, PARLOUR, 0)] + enter + [
        build(at(5, 3, 2, 4), 15410), button(0),
        {'op': 'give', 'id': BRONZE_NAILS, 'amount': 3}, build(at(5, 3, 2, 4), 15410), button(0),
    ] + ticks(9) + [
        {'op': 'give', 'id': BRONZE_NAILS, 'amount': 2}, build(at(5, 3, 4, 3), 15412), button(0),
    ] + ticks(9) + [
        {'op': 'decorationOf', 'location': at(5, 3, 4, 3)},
    ], furnisher(5, tools + [(PLANK, 6)]), random=[0, 0, 1, 0, 0, 0]))
    out.append(fcase('an administrator builds', STARTER + [room(0, 5, 3, PARLOUR, 0)] + enter + [
        build(at(5, 3, 2, 4), 15410), button(4), button(2),
        build(at(5, 3, 3, 7), 15418), button(4), button(2),
    ] + ticks(3) + [
        {'op': 'decorationOf', 'location': at(5, 3, 3, 7), 'id': 13609},
        {'op': 'give', 'id': STEEL_NAILS, 'amount': 5}, build(at(5, 3, 2, 4), 15410), button(4),
    ] + ticks(9) + [
        {'op': 'decorationOf', 'location': at(5, 3, 2, 4), 'id': 13583},
    ], furnisher(1, [], admin=True, staff=True), random=[1, 1, 1]))
    # Staircases between skill halls, rugs under them, the upper hall's properties.
    hall = [room(0, 4, 4, SKILL_HALL, 0), room(1, 4, 4, SKILL_HALL, 0)]
    stairs = at(4, 4, 3, 3)
    out.append(fcase('skill hall staircase', STARTER + hall + enter + [
        build(at(4, 4, 2, 2), 15377), button(0),
    ] + ticks(3) + [
        build(stairs, 15380),
        remove(at(4, 4, 2, 2), 13590), {'op': 'dialogue', 'button': 1},
        build(stairs, 15380), button(0),
    ] + ticks(3) + [
        {'op': 'decorationOf', 'location': stairs},
        {'op': 'objectAt', 'location': at(4, 4, 3, 3, 1)},
        build(at(4, 4, 2, 2), 15377),
        remove(stairs, 13497), {'op': 'dialogue', 'button': 1},
        {'op': 'objectAt', 'location': at(4, 4, 3, 3, 1)},
    ], furnisher(30, tools + [(OAK_PLANK, 20), (STEEL_BAR, 8), (CLOTH, 6)])))
    # The throne room's crest decorations, the workshop's upgrade-only bench, door hotspots, misses.
    out.append(fcase('crests, upgrades, doors and misses', STARTER + [
        room(0, 5, 3, THRONE, 0), room(0, 3, 3, WORKSHOP, 0)] + enter + [
        build(at(5, 3, 3, 7), 15434), button(6),
    ] + ticks(3) + [
        build(at(5, 3, 3, 7), 15434), button(0),
    ] + ticks(3) + [
        {'op': 'objectAt', 'location': at(5, 3, 3, 7), 'id': 13606}, {'op': 'objectAt', 'location': at(5, 3, 4, 7), 'id': 13606},
        {'op': 'decorationOf', 'location': at(5, 3, 4, 7), 'id': 13606},
        remove(at(5, 3, 4, 7), 13606), {'op': 'dialogue', 'button': 1},
        {'op': 'objectAt', 'location': at(5, 3, 3, 7), 'id': 15434},
        {'op': 'crest', 'crest': 2},
        build(at(5, 3, 4, 7), 15434), button(0),
    ] + ticks(3) + [
        {'op': 'objectAt', 'location': at(5, 3, 3, 7), 'id': 13800}, {'op': 'decorationOf', 'location': at(5, 3, 3, 7), 'id': 13800},
        remove(at(5, 3, 3, 7), 13800), {'op': 'dialogue', 'button': 1},
        {'op': 'objectAt', 'location': at(5, 3, 4, 7), 'id': 15434},
        build(at(3, 3, 3, 4), 15439), button(1), button(6), button(11), button(2),
        build(at(3, 3, 4, 4), 15439),
        {'op': 'place', 'location': at(4, 3, 3, 3)},
        build(at(4, 3, 3, 0), 15313), build(at(4, 3, 7, 3), 15313), build(at(5, 3, 3, 0), 15313),
        {'op': 'place', 'location': at(5, 3, 3, 3)}, build(at(5, 3, 3, 0), 15313), build(at(4, 3, 7, 3), 15313),
        build(at(4, 3, 3, 3), 13405), remove(at(5, 3, 3, 3), 15434), button(0), {'op': 'dialogue', 'button': 1},
        {'op': 'toggle', 'enable': False}, {'op': 'arrive'}, build(at(5, 3, 4, 7), 15434), remove(at(5, 3, 4, 7), 13800),
    ], furnisher(70, tools + [(OAK_PLANK, 20), (8780, 4)])))
    return out


# ------------------------------------------------------------------ rooms (ConstructionInterface on(402), BuildRoomDialogue, RemovalDialogue)
COINS = 995


def rbutton(button):
    return {'op': 'button', 'interface': 402, 'button': button}


def answer(b):
    return {'op': 'dialogue', 'button': b}


def rcase(name, ops, player, players=None):
    c = fcase(name, ops, player, players=players)
    c['rooms'] = True
    # getStaticLevel answers the player's level (the room checks read it).
    c['answers'] = {'staticLevel': player['level']}
    return c


def rooms():
    out = []
    enter = [{'op': 'enter', 'build': True}, {'op': 'arrive'}]
    rich = lambda level, coins=200000, **extra: furnisher(level, [(COINS, coins)], **extra)
    garden_east, garden_south = at(4, 3, 7, 3), at(4, 3, 3, 0)
    # A parlour east of the garden: turned both ways, built, then removed again.
    out.append(rcase('a parlour added and removed', STARTER + enter + [
        build(garden_east, 15313), rbutton(160 + PARLOUR),
        {'op': 'objectAt', 'location': at(5, 3, 0, 3)}, {'op': 'objectAt', 'location': at(5, 3, 3, 7)},
        answer(1), {'op': 'objectAt', 'location': at(5, 3, 0, 3)},
        answer(1), answer(2), answer(2),
        answer(3), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(5, 3, 3, 3)}, {'op': 'objectAt', 'location': at(5, 3, 0, 3)},
        build(garden_east, 15313), answer(2),
        build(garden_east, 15313), answer(1), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(5, 3, 3, 3)},
    ], rich(10)))
    # Refusals: level, coins, the dungeon, cancelling, the room list's range.
    out.append(rcase('rooms refused', STARTER + enter + [
        build(garden_east, 15313), rbutton(160 + KITCHEN), answer(1),
        rbutton(160 + OUBLIETTE), answer(1),
        rbutton(160 + DINING), answer(1),
        rbutton(159), rbutton(160 + 27),
        rbutton(160 + GARDEN), answer(4),
        {'op': 'objectAt', 'location': at(5, 3, 0, 3)},
        rbutton(160 + PARLOUR), {'op': 'attr', 'key': 'con:hsobject', 'value': None}, answer(3),
    ], furnisher(5, [(COINS, 4000)])))
    out.append(rcase('no door, no coins at the purchase', STARTER + enter + [
        rbutton(160 + PARLOUR),
        build(garden_south, 15313), rbutton(160 + PARLOUR), {'op': 'take', 'id': COINS, 'amount': 1},
        answer(3), {'op': 'roomAt', 'location': at(4, 2, 3, 3)}, answer(1),
    ], furnisher(1, [(COINS, 1000)])))
    # A kitchen beyond the parlour; the house no wider than the level allows;
    # the garden with the only portal stays; a supporting room stays.
    house = STARTER + [room(0, 5, 3, PARLOUR, 0), room(0, 3, 3, PARLOUR, 0), room(1, 5, 3, PARLOUR, 0)] + enter
    out.append(rcase('a kitchen beyond the parlour', house + [
        {'op': 'place', 'location': at(5, 3, 3, 3)},
        build(at(5, 3, 7, 3), 15313), rbutton(160 + KITCHEN), answer(1), answer(2), answer(3), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(6, 3, 3, 3)}, {'op': 'roomAt', 'location': at(6, 3, 3, 3, 1)},
        {'op': 'roomAt', 'location': at(6, 3, 3, 3, 2)},
    ], rich(30)))
    out.append(rcase('the house too large, rooms kept', house + [
        {'op': 'place', 'location': at(5, 3, 3, 3)},
        build(at(5, 3, 7, 3), 15313), rbutton(160 + PARLOUR), answer(1),
        {'op': 'place', 'location': at(4, 3, 3, 3)},
        build(garden_east, 15313), answer(1), answer(1),
        {'op': 'place', 'location': at(3, 3, 3, 3)},
        build(at(3, 3, 7, 3), 15313), answer(1), answer(1),
        {'op': 'place', 'location': at(4, 3, 3, 3)},
        build(at(4, 3, 0, 3), 15314), answer(1), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(3, 3, 3, 3)},
    ], rich(10)))
    out.append(rcase('upstairs and the dungeon', house + [
        {'op': 'place', 'location': at(5, 3, 3, 3, 1)},
        build(at(5, 3, 7, 3, 1), 15313), rbutton(160 + PARLOUR), answer(1),
        build(at(5, 3, 0, 3, 1), 15314), rbutton(160 + PARLOUR), answer(1),
        {'op': 'place', 'location': at(5, 3, 3, 3)},
        build(at(5, 3, 7, 3), 15313), rbutton(160 + CORRIDOR), answer(1),
        rbutton(160 + PARLOUR), answer(3), {'op': 'arrive'},
        {'op': 'place', 'location': at(5, 3, 3, 3, 1)},
        build(at(5, 3, 7, 3, 1), 15313), rbutton(160 + GARDEN), answer(1),
        rbutton(160 + PARLOUR), answer(1), answer(3), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(6, 3, 3, 3, 1)}, {'op': 'roomAt', 'location': at(6, 3, 3, 3, 2)},
        {'op': 'place', 'location': at(5, 3, 3, 3)},
        build(at(5, 3, 7, 3), 15313), answer(1), answer(1),
        {'op': 'place', 'location': at(5, 3, 3, 3, 1)},
        build(at(5, 3, 7, 3, 1), 15313), answer(1), {'op': 'arrive'},
        {'op': 'roomAt', 'location': at(6, 3, 3, 3, 1)}, {'op': 'roomAt', 'location': at(6, 3, 3, 3, 2)},
    ], rich(80)))
    return out


# ------------------------------------------------------------------ servants (Servant, HouseServantDialogue, HouseServantPlugin)
RICK, MAID, COOK, BUTLER, DEMON = 1, 2, 3, 4, 5
GUILD = {RICK: 4235, MAID: 4237, COOK: 4239, BUTLER: 4241, DEMON: 4243}
LOGS, OAK_LOGS, TEAK_LOGS = 1511, 1521, 6333


def say(b=1):
    return {'op': 'dialogue', 'button': b}


def scase(name, ops, player, players=None):
    c = {'name': name, 'players': players or [player], 'ops': ops, 'servants': True}
    return c


def master(level=50, inventory=(), **extra):
    p = {'name': 'owner', 'location': RIMMINGTON_EXIT, 'level': level, 'inventory': [list(i) for i in inventory]}
    p.update(extra)
    return p


def servants():
    out = []
    guild = lambda kind: {'op': 'npc', 'label': 'guild', 'id': GUILD[kind]}
    talk_guild = {'op': 'talk', 'npc': 'guild'}
    home = [{'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'tick', 'count': 1}]
    # Hiring at the guild: the offer, the two unanswered options, "You're hired!", the fee.
    out.append(scase('a butler hired', STARTER + [
        guild(BUTLER), talk_guild, say(), say(1), say(2), say(3), say(), say(), say(),
        {'op': 'talk', 'npc': 'guild'},
    ], master(40, [(COINS, 6000)])))
    out.append(scase('servants refused at the guild', STARTER + [
        guild(RICK), talk_guild, say(),
        guild(DEMON), talk_guild, say(), say(3), say(), say(), say(),
        {'op': 'servant', 'type': MAID}, guild(COOK), talk_guild, say(),
        guild(MAID), talk_guild,
    ], master(19, [(COINS, 400)], male=False)))
    out.append(scase('a maid hired by a lady without enough coins, then with', STARTER + [
        guild(MAID), talk_guild, say(), say(3), say(), say(), say(),
        {'op': 'give', 'id': COINS, 'amount': 1000},
        talk_guild, say(), say(3), say(), say(), say(),
    ], master(25, [(COINS, 999)], male=False)))
    out.append(scase('an ultimate ironman', STARTER + [guild(RICK), talk_guild, say()], master(40, [(COINS, 1000)], ironman='ULTIMATE')))
    out.append(scase('a hardcore ironman hires', STARTER + [guild(RICK), talk_guild, say(), say(3), say(), say()],
                     master(40, [(COINS, 1000)], ironman='HARDCORE')))
    guest = {'name': 'guest', 'location': RIMMINGTON_EXIT, 'level': 50}
    out.append(scase('a guest without a house', STARTER + [
        {'op': 'construct'}, {'op': 'enter', 'build': False, 'player': 'guest'}, {'op': 'arrive', 'player': 'guest'},
        guild(BUTLER), {'op': 'talk', 'npc': 'guild', 'player': 'guest'}, {'op': 'dialogue', 'button': 1, 'player': 'guest'},
    ], None, players=[master(50), guest]))
    # The servant spawned at postEnter, greeting or not; talking at home; misc tasks.
    out.append(scase('a demon butler at home', STARTER + [
        {'op': 'servant', 'type': DEMON, 'greet': True},
    ] + home + [
        {'op': 'talk'}, say(), say(2), say(1), say(), say(), say(2), say(2), say(1), say(),
        {'op': 'talk'}, say(), say(3), say(),
        {'op': 'talk'}, say(), say(2), say(2), say(2),
        {'op': 'leave'}, {'op': 'arrive'}, {'op': 'zoneLeave', 'logout': False}, {'op': 'tick', 'count': 2},
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'tick', 'count': 1},
        {'op': 'talk'}, say(), say(4), say(), say(),
        {'op': 'talk'}, {'op': 'tick', 'count': 1}, {'op': 'leave'}, {'op': 'arrive'}, {'op': 'enter', 'build': False}, {'op': 'tick', 'count': 1},
    ], master(50, [(COINS, 100)])))
    out.append(scase('a butler cooks', STARTER + [
        {'op': 'servant', 'type': BUTLER, 'uses': 6},
    ] + home + [
        {'op': 'talk'}, say(), say(2), say(2), say(1), say(),
        say(2), say(2), say(2), say(),
        say(2), say(2), say(3), say(),
        {'op': 'talk'}, say(), say(2), say(2), say(1),
    ], master(50, [(COINS + 1 + i, 1) for i in range(27)])))
    out.append(scase('a cook with a full inventory, a maid, rick', STARTER + [
        {'op': 'servant', 'type': COOK},
    ] + home + [
        {'op': 'talk'}, say(), say(2), say(2), say(1),
        {'op': 'servant', 'type': RICK}, {'op': 'talk'}, say(), say(2), say(2),
        {'op': 'servant', 'type': MAID}, {'op': 'talk'}, say(), say(2), say(2), say(1), say(), say(),
    ], master(50, [(COINS + 1 + i, 1) for i in range(28)])))
    # Fetching from the bank: nothing banked, planks fetched, the remainder kept, repeated, paid for.
    out.append(scase('planks fetched from the bank', STARTER + [
        {'op': 'servant', 'type': BUTLER},
    ] + home + [
        {'op': 'talk'}, say(), say(1), say(1), say(), say(1), say(2), say(2),
        {'op': 'talk'}, say(), say(1), say(2), say(1), {'op': 'tick', 'count': 19}, {'op': 'tick', 'count': 1},
        say(), {'op': 'talk'}, say(),
        {'op': 'talk'}, say(), say(1), say(1),
        {'op': 'give', 'id': COINS, 'amount': 5000},
        {'op': 'talk'}, say(), say(1), say(4),
        {'op': 'talk'}, say(), say(1), say(4), say(),
        {'op': 'talk'}, say(), say(1), say(4), say(),
        {'op': 'talk'}, say(), say(1), say(1), {'op': 'tick', 'count': 20},
        say(),
    ], master(50, [(OAK_PLANK + 10 + i, 1) for i in range(20)], bank={str(PLANK): 30, str(OAK_PLANK): 5})))
    out.append(scase('every bank fetch', STARTER + [
        {'op': 'servant', 'type': DEMON},
    ] + home + sum([[{'op': 'talk'}, say(), say(1), say(2)] + path + [{'op': 'tick', 'count': 11}] for path in [
        [say(3)], [say(4)], [say(5), say(1)], [say(5), say(2)], [say(5), say(3)], [say(5), say(4)],
        [say(5), say(5), say(1)], [say(5), say(5), say(2)], [say(5), say(5), say(3)],
    ]], []) + [{'op': 'talk'}, say()], master(60, [], bank={str(i): 1 for i in [8780, 8782, 1761, 3420, 2353, 8790, 4692, 8786, 8788]})))
    out.append(scase('a fetch returning to an empty house, unpaid servants leave', STARTER + [
        {'op': 'servant', 'type': DEMON, 'uses': 7},
    ] + home + [
        {'op': 'talk'}, say(), say(1), say(2), say(1),
        {'op': 'leave'}, {'op': 'arrive'}, {'op': 'tick', 'count': 12},
        {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'tick', 'count': 1},
        {'op': 'talk'}, say(), say(1), say(2), say(1),
        {'op': 'talk'}, say(), say(1), say(2), say(1),
    ], master(60, [], bank={str(PLANK): 50})))
    out.append(scase('a servant still holding items', STARTER + [
        {'op': 'servant', 'type': DEMON, 'item': [PLANK, 3]},
    ] + home + [
        {'op': 'talk'}, {'op': 'servant', 'type': DEMON, 'item': [PLANK, 3]}, {'op': 'tick', 'count': 1},
        {'op': 'leave'}, {'op': 'arrive'}, {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'tick', 'count': 1},
        {'op': 'talk'}, say(),
    ], master(60, [(COINS + 1 + i, 1) for i in range(28)])))
    # The sawmill: logs used on the servant, taken to the mill, the planks brought back; refusals.
    out.append(scase('logs taken to the sawmill', STARTER + [
        {'op': 'servant', 'type': COOK},
    ] + home + [
        {'op': 'useWith', 'item': LOGS}, say(), {'op': 'tick', 'count': 28}, say(),
        {'op': 'talk'}, say(), say(1), say(1), {'op': 'tick', 'count': 28}, say(),
        {'op': 'talk'}, say(), say(1), say(3), say(),
        {'op': 'useWith', 'item': OAK_LOGS}, say(),
        {'op': 'useWith', 'item': TEAK_LOGS}, say(),
        {'op': 'useWith'},
    ], master(50, [(COINS, 2600), (LOGS, 30), (TEAK_LOGS, 1)])))
    out.append(scase('rick and the maid at the sawmill', STARTER + [
        {'op': 'servant', 'type': RICK},
    ] + home + [
        {'op': 'useWith', 'item': LOGS}, say(),
        {'op': 'talk'}, say(), say(1), say(3), say(),
        {'op': 'servant', 'type': MAID}, {'op': 'useWith', 'item': LOGS}, say(),
    ], master(50, [(COINS, 2600), (LOGS, 30)])))
    out.append(scase('the servant used from outside the house', STARTER + [
        {'op': 'servant', 'type': COOK}, {'op': 'npc', 'label': 'guild', 'id': GUILD[COOK]},
        {'op': 'useWith', 'item': LOGS, 'npc': 'guild'}, say(),
    ], master(50, [(COINS, 2600), (LOGS, 30)])))
    return out


# ------------------------------------------------------------------ the chapel (BoneOfferPlugin, BurnerListener, ShieldBlessingPlugin)
BIG_BONES, DRAGON_BONES, BONES, TINDERBOX, MARRENTILL, ELIXIR, SPIRIT_SHIELD = 532, 536, 526, 590, 251, 13754, 13734
# The chapel's hotspot indexes: the altar and the two burners.
ALTAR_SPOT, LEFT_BURNER_SPOT, RIGHT_BURNER_SPOT = 0, 5, 6
CLOTH_ALTAR, MAHOGANY_ALTAR, GILDED_ALTAR = 2, 3, 6
STEEL_TORCHES, MARBLE_BURNERS = 0, 6


def ccase(name, ops, player, players=None, answers=None):
    c = {'name': name, 'players': players or [player], 'ops': ops, 'chapel': True}
    if answers:
        c['answers'] = answers
    return c


def chapel_room(rotation=0, altar=GILDED_ALTAR, burners=None):
    spots = [(ALTAR_SPOT, altar)] if altar is not None else []
    if burners is not None:
        spots += [(LEFT_BURNER_SPOT, burners), (RIGHT_BURNER_SPOT, burners)]
    return room(0, 5, 3, CHAPEL, rotation, spots)


def chapel():
    out = []
    home = [{'op': 'enter', 'build': False}, {'op': 'arrive'}]
    look = [{'op': 'objectAt', 'location': at(5, 3, x, y)} for x, y in [(3, 5), (4, 5), (1, 5), (6, 5), (5, 3), (3, 2), (5, 6), (5, 1)]]
    stand = {'op': 'place', 'location': at(5, 3, 3, 3)}
    altar = at(5, 3, 3, 5)
    offer = lambda item=BIG_BONES, where=altar: {'op': 'useOn', 'location': where, 'item': item}
    # Bones on a gilded altar, no burners: every fifth tick one, until none are left.
    out.append(ccase('bones offered on a gilded altar', STARTER + [chapel_room()] + home + look + [stand, offer()] + ticks(12) + [
        offer(BONES),
    ], master(40, [(BIG_BONES, 3)], direction=1)))
    out.append(ccase('burners lit, then bones on a cloth altar', STARTER + [chapel_room(altar=CLOTH_ALTAR, burners=MARBLE_BURNERS)] + home + look + [
        stand, {'op': 'interact', 'location': at(5, 3, 1, 5), 'option': 'light'},
        {'op': 'give', 'id': TINDERBOX}, {'op': 'interact', 'location': at(5, 3, 1, 5), 'option': 'light'},
        {'op': 'give', 'id': MARRENTILL, 'amount': 2},
        {'op': 'interact', 'location': at(5, 3, 1, 5), 'option': 'light'},
        {'op': 'objectAt', 'location': at(5, 3, 1, 5)},
        offer(DRAGON_BONES),
    ] + ticks(5) + [
        {'op': 'interact', 'location': at(5, 3, 6, 5), 'option': 'light'},
        offer(DRAGON_BONES), {'op': 'tick', 'count': 1}, {'op': 'place', 'location': at(5, 3, 3, 2)}, {'op': 'tick', 'count': 1},
    ] + ticks(4) + [{'op': 'objectAt', 'location': at(5, 3, 1, 5)}], master(40, [(DRAGON_BONES, 4)], direction=2),
        answers={'randomBetween': 100}))
    out.append(ccase('steel torches and a turned chapel', STARTER + [chapel_room(1, MAHOGANY_ALTAR, STEEL_TORCHES)] + home + look + [
        {'op': 'give', 'id': TINDERBOX}, {'op': 'give', 'id': MARRENTILL},
    ] + [{'op': 'interact', 'location': at(5, 3, x, y), 'option': 'light'} for x, y in [(5, 6), (5, 1)]] + [
        offer(BONES, at(5, 3, 5, 3)),
    ] + ticks(2), master(40, [(BONES, 2)], direction=0), answers={'randomBetween': 2}))
    out.append(ccase('an ironman guest at the altar', STARTER + [chapel_room(altar=CLOTH_ALTAR, burners=MARBLE_BURNERS)] + home + [
        {'op': 'createAt', 'house': 'guest', 'player': 'guest', 'location': 2},
        {'op': 'enter', 'player': 'guest', 'build': False}, {'op': 'arrive', 'player': 'guest'},
        {'op': 'place', 'player': 'guest', 'location': at(5, 3, 3, 3)},
        {'op': 'useOn', 'player': 'guest', 'location': altar, 'item': BONES},
        {'op': 'interact', 'player': 'guest', 'location': at(5, 3, 1, 5), 'option': 'light'},
        {'op': 'useOn', 'player': 'guest', 'location': altar, 'item': ELIXIR},
        stand, {'op': 'interact', 'location': at(5, 3, 1, 5), 'option': 'light'}, offer(BONES),
    ], None,
        players=[master(40, [(BONES, 1)], ironman='STANDARD', direction=3),
                 {'name': 'guest', 'location': RIMMINGTON_EXIT, 'level': 90, 'inventory': [[BONES, 1], [TINDERBOX, 1], [MARRENTILL, 1], [ELIXIR, 1]], 'ironman': 'HARDCORE', 'direction': 1}]))
    out.append(ccase('the spirit shield blessed', STARTER + [chapel_room(altar=CLOTH_ALTAR)] + home + [
        stand, {'op': 'useOn', 'location': altar, 'item': SPIRIT_SHIELD},
        {'op': 'level', 'level': 85}, {'op': 'useOn', 'location': altar, 'item': SPIRIT_SHIELD},
        {'op': 'useOn', 'location': altar, 'item': ELIXIR},
    ], master(84, [(ELIXIR, 2), (SPIRIT_SHIELD, 1)])))
    return out


# ------------------------------------------------------------------ the doors (ConstructionDoorPlugin)
def dcase(name, ops, players=None):
    return {'name': name, 'players': players or [master()], 'ops': ops, 'doors': True}


def doors():
    out = []
    home = [{'op': 'enter', 'build': False}, {'op': 'arrive'}]
    door = lambda location, option='open': {'op': 'door', 'location': location, 'option': option}
    # The parlour east of the garden: its west doors (13101 at y 27, 13100 at y 28), the east pair the other
    # way round, the open doors swung onto the tiles beside them; 500 ticks later they are closed again.
    west = [at(5, 3, x, y) for x in (0, 1) for y in (3, 4)] + [at(4, 3, 7, 3), at(4, 3, 7, 4)]
    east = [at(5, 3, x, y) for x in (6, 7) for y in (3, 4)] + [at(6, 3, 0, 3), at(6, 3, 0, 4)]
    look = lambda tiles: [{'op': 'objectAt', 'location': t} for t in tiles]
    out.append(dcase('the parlour doors opened and closed again', STARTER + [room(0, 5, 3, PARLOUR, 0)] + home + look(west) + [
        door(at(5, 3, 0, 3)),
    ] + look(west) + [
        door(at(5, 3, 0, 4)), door(at(5, 3, 0, 3), 'close'), door(at(5, 3, 1, 3)),
        door(at(5, 3, 7, 4)),
    ] + look(east) + [{'op': 'tick', 'count': 499}] + look(west) + [{'op': 'tick', 'count': 1}] + look(west) + look(east) + [
        door(at(5, 3, 0, 4)), door(at(5, 3, 3, 7)),
    ] + look([at(5, 3, x, y) for x in (3, 4) for y in (6, 7)])))
    # Every style's pair: the replacement table (whitewashed stone's two doors both open to 13008).
    for style in range(1, 6):
        out.append(dcase(f'style {style} doors opened', STARTER + [room(0, 5, 3, PARLOUR, 1), {'op': 'redecorate', 'style': style}] + home + [
            door(at(5, 3, 0, 4)),
        ] + look(west) + [door(at(5, 3, 4, 0))] + look([at(5, 3, x, y) for x in (3, 4) for y in (0, 1)])))
    # The dungeon corridor's oak doors: pick-lock and force answer false, open swings both (+6), and a door
    # with no second door beside it throws before anything changes.
    dungeon = lambda spots: STARTER + [room(0, 5, 3, PARLOUR, 0), room(3, 4, 3, DUNGEON_STAIRS, 0), room(3, 5, 3, CORRIDOR, 1, spots)] + home + [
        {'op': 'enterDungeon'}, {'op': 'arrive'}]
    cell = [['DBASE', x, y] for x in (40, 41, 42) for y in (27, 28)]
    out.append(dcase('the dungeon doors', dungeon([(0, 0), (1, 0)]) + look(cell) + [
        door(cell[2], 'pick-lock'), door(cell[3], 'force'), door(cell[2]),
    ] + look(cell) + [{'op': 'tick', 'count': 500}] + look(cell)))
    out.append(dcase('a dungeon door alone', dungeon([(1, 2)]) + look(cell) + [door(cell[2]), door(cell[2], 'force')] + look(cell)))
    return out


# ------------------------------------------------------------------ the study (LecternPlugin, TelescopePlugin)
def stcase(name, ops, player, answers=None):
    c = {'name': name, 'players': [player], 'ops': ops, 'study': True}
    if answers:
        c['answers'] = answers
    return c


def study():
    out = []
    home = [{'op': 'enter', 'build': False}, {'op': 'arrive'}]
    LECTERN_SPOT, TELESCOPE_SPOT = 1, 9
    CLAY, LAW, FIRE, AIR, EARTH, WATER, COSMIC, NATURE = 1761, 563, 554, 556, 557, 555, 564, 561
    room_with = lambda lectern, telescope=0: room(0, 5, 3, STUDY, 0, [(LECTERN_SPOT, lectern), (TELESCOPE_SPOT, telescope)])
    lectern = lambda oid: {'op': 'door', 'location': at(5, 3, 2, 2), 'id': oid, 'option': 'study'}
    tab = lambda b: {'op': 'button', 'interface': 400, 'button': b}
    # A mahogany eagle lectern: studied (the animation and lock, then 400 with its varps), Varrock tablets made
    # with a fire staff worn (two, then the clay runs out), the diary task, refusals by quest, MTA and button.
    out.append(stcase('tablets made on a mahogany eagle lectern', STARTER + [room_with(5)] + home + [
        lectern(13647), {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1},
        tab(15),
    ] + ticks(14) + [
        tab(2), tab(4), tab(99), {'op': 'give', 'id': CLAY}, tab(14),
    ] + ticks(3) + [{'op': 'place', 'location': at(5, 3, 3, 3)}] + ticks(4),
        master(70, [(CLAY, 2), (LAW, 3), (AIR, 7), (EARTH, 1)], equipment=[1387])))
    # An oak lectern: a button before studying, the level on the modern spellbook only, the wrong lectern,
    # missing materials, a demon lectern's enchantment with a water staff.
    out.append(stcase('an oak lectern and a demon lectern', STARTER + [room_with(0)] + home + [
        tab(11), lectern(13642), {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1},
        tab(15), {'op': 'level', 'level': 30}, tab(15), tab(12), tab(11),
        {'op': 'give', 'id': CLAY}, {'op': 'give', 'id': COSMIC}, tab(11),
    ] + ticks(4), master(20, [(LAW, 1)], equipment=[1383])))
    out.append(stcase('a lectern off the modern spellbook', STARTER + [room_with(6)] + home + [
        lectern(13648), {'op': 'tick', 'count': 2}, tab(9), tab(4), tab(7),
    ] + ticks(4), master(10, [(CLAY, 1), (COSMIC, 1), (EARTH, 15), (WATER, 15)], spellbook=193, peaches=True)))
    out.append(stcase('an Ardougne tablet unlocked', STARTER + [room_with(3)] + home + [
        lectern(13645), {'op': 'tick', 'count': 2}, tab(2),
    ] + ticks(4), master(60, [(CLAY, 1), (LAW, 2), (WATER, 2)], attributes={'/save:Ardougne:teleport': True})))
    # The telescopes: the star's time left, give or take each telescope's window.
    for index, oid in enumerate([13656, 13657, 13658]):
        out.append(stcase(f'telescope {oid} observed', STARTER + [room_with(0, index)] + home + [
            {'op': 'door', 'location': at(5, 3, 5, 7), 'id': oid, 'option': 'observe'},
            {'op': 'tick', 'count': 1}, {'op': 'tick', 'count': 1},
        ], master(50), answers={'starTicks': 1000 * (index + 1), 'randomBetween': index - 2}))
    return out


# ------------------------------------------------------------------ the portal chamber (PortalChamberPlugin, PortalChamberDialogue)
def pcase(name, ops, player, answers=None):
    c = {'name': name, 'players': [player], 'ops': ops, 'portal': True}
    if answers:
        c['answers'] = answers
    return c


def portal():
    out = []
    FIRE, WATER, AIR, EARTH, LAW, BLOOD = 554, 555, 556, 557, 563, 565
    FOCUS, PORTAL1, PORTAL2, PORTAL3 = 0, 1, 2, 3
    focus = lambda oid, option='direct-portal': {'op': 'door', 'location': at(5, 3, 3, 3), 'id': oid, 'option': option}
    say = lambda b: {'op': 'dialogue', 'button': b}
    inside = [{'op': 'place', 'location': at(5, 3, 2, 2)}]
    # Building mode: a teak frame directed to Varrock (the runes paid, the house reloaded), Ardougne refused without
    # the teleport, an unbuilt frame, missing runes, a mahogany frame directed to Kharyrll after Desert Treasure,
    # then the directed portals entered.
    out.append(pcase('portals directed in building mode', STARTER + [
        room(0, 5, 3, PORTAL_CHAMBER, 0, [(FOCUS, 0), (PORTAL1, 0), (PORTAL2, 1)]),
        {'op': 'enter', 'build': True}, {'op': 'arrive'}] + inside + [
        focus(13640), say(1), say(1), {'op': 'arrive'},
        focus(13640), say(1), say(4), say(2),
        focus(13640), say(3), say(2),
        focus(13640), say(2), say(1),
        focus(13640), say(2), say(4), say(4), {'op': 'arrive'},
        focus(13640), say(1), say(4), say(2), {'op': 'tick', 'count': 1},
    ], master(80, [(FIRE, 100), (AIR, 300), (LAW, 300), (BLOOD, 100), (WATER, 150)]),
        answers={'desertTreasure': True}))
    # The greater focus and a marble frame: Camelot and Yanille directed, Ardougne (unlocked) with the water runes
    # short, an answer outside the menu, Lumbridge with the air runes spent, then a closed dialogue answered.
    out.append(pcase('a marble frame redirected', STARTER + [
        room(0, 5, 3, PORTAL_CHAMBER, 0, [(FOCUS, 1), (PORTAL3, 2)]),
        {'op': 'enter', 'build': True}, {'op': 'arrive'}] + inside + [
        focus(13641), say(3), say(4), say(1), {'op': 'arrive'},
        focus(13641), say(3), say(4), say(3), {'op': 'arrive'},
        focus(13641), say(3), say(4), say(2),
        focus(13641), say(3), say(5), say(2), say(3),
    ], master(80, [(AIR, 500), (LAW, 500), (EARTH, 250), (WATER, 99)], attributes={'/save:Ardougne:teleport': True})))
    # Outside building mode: directing refused, the pool scried, every directed portal entered.
    for index, (frame, oid) in enumerate([(3, 13615), (4, 13622), (5, 13629), (9, 13617), (12, 13618), (15, 13619),
                                           (18, 13620), (23, 13635), (6, 13616)]):
        out.append(pcase(f'directed portal {oid} entered', STARTER + [
            room(0, 5, 3, PORTAL_CHAMBER, 0, [(FOCUS, 2), (PORTAL1, frame)]),
            {'op': 'enter', 'build': False}, {'op': 'arrive'}] + inside + [
            {'op': 'objectAt', 'location': at(5, 3, 0, 3), 'id': oid},
            {'op': 'door', 'location': at(5, 3, 0, 3), 'id': oid, 'option': 'enter'}, {'op': 'arrive'},
        ] + ([focus(13639), focus(13639, 'scry')] if index == 0 else []), master(50)))
    return out


# ------------------------------------------------------------------ the workshop (WorkbenchListeners, FlatpackListener, StaySeated)
def wcase(name, ops, player, answers=None):
    c = {'name': name, 'players': [player], 'ops': ops, 'furnish': True, 'workshop': True}
    if answers:
        c['answers'] = answers
    return c


def workshop():
    out = []
    PLANK, OAK_PLANK, STEEL_BAR, HAMMER, SAW = 960, 8778, 2353, 2347, 8794
    tools = [(HAMMER, 1), (SAW, 1)]
    bench = at(5, 3, 3, 4)
    # The workbench (hotspot 0, its duplicate 12) and its linked stool (19).
    def shop(index, build):
        return [room(0, 5, 3, WORKSHOP, 0, [(0, index), (12, index), (19, index)]),
                {'op': 'enter', 'build': build}, {'op': 'arrive'}, {"op": "place", "location": at(5, 3, 4, 3)}]
    work = lambda oid: {'op': 'interact', 'location': bench, 'id': oid, 'option': 'work-at'}
    upgrade = lambda oid: {'op': 'interact', 'location': bench, 'id': oid, 'option': 'upgrade'}
    button = lambda iface, b, slot=0: {'op': 'button', 'interface': iface, 'button': b, 'slot': slot}
    close = lambda iface: {'op': 'close', 'interface': iface}
    tick = {'op': 'tick', 'count': 1}
    durations = {'duration4109': 3, 'duration4110': 4, 'duration3676': 2}
    # An oak workbench worked at: the player sits, the interface opens, chairs are chosen and a crude chair made;
    # a mahogany armchair is beyond the bench, a rocking chair beyond the materials; the categories outside 111-126
    # answer false; closing 396 clears the attributes, after which the build button has no hotspot. Upgrading
    # outside building mode is refused.
    out.append(wcase('flatpacks made at an oak workbench', STARTER + shop(1, False) + [
        work(13705), tick, tick,
        button(397, 111), close(397), button(396, 132, 0), tick,
        button(397, 111), button(396, 132, 5), button(397, 111), button(396, 132, 4),
        button(397, 110), button(397, 127), button(397, 126), button(396, 132, 13), close(396),
        button(396, 132, 0), work(13705), close(397), upgrade(13705), tick,
    ], master(99, [(PLANK, 5)] + tools + [(8782, 2)]), answers=durations))
    # Overlapping refusals at an oak workbench: a mahogany armchair (beyond the bench) chosen at level 1 without
    # materials gives the level message, at level 99 the materials message, and only with the planks the bench's,
    # as ConstructionInterface checks the bench after the level, materials and tools.
    out.append(wcase('overlapping refusals at an oak workbench', STARTER + shop(1, False) + [
        work(13705), tick, tick,
        button(397, 111), button(396, 132, 5), {'op': 'level', 'level': 99},
        button(397, 111), button(396, 132, 5), {'op': 'give', 'id': 8782, 'amount': 2},
        button(397, 111), button(396, 132, 5),
    ], master(1, tools), answers=durations))
    # Admin and the steel framed bench (oak stool): a teak armchair made with no materials, a bench made beyond a
    # wooden bench's level.
    out.append(wcase('an admin at a steel framed workbench', STARTER + shop(2, False) + [
        work(13706), tick, tick, button(397, 112), button(396, 132, 1), button(397, 116), button(396, 132, 6),
    ], master(1, tools, admin=True), answers=durations))
    # Upgrades in building mode: the level, the materials, the tools, then a steel framed bench upgraded with a vice
    # (the build pulse and the replacement), then the vice upgraded to a lathe without a level.
    out.append(wcase('workbenches upgraded', STARTER + shop(2, True) + [
        upgrade(13706), {'op': 'level', 'level': 70}, upgrade(13706),
        {'op': 'give', 'id': OAK_PLANK, 'amount': 4}, {'op': 'give', 'id': STEEL_BAR, 'amount': 2}, upgrade(13706),
        {'op': 'give', 'id': HAMMER}, {'op': 'give', 'id': SAW}, upgrade(13706), tick, tick, tick, tick, tick,
        {'op': 'objectAt', 'location': bench}, upgrade(13707),
    ], master(50), answers=durations))
    # Flatpacks on a parlour's hotspots in building mode: a bookcase on a chair space refused, the tools missing,
    # then a crude chair built (no experience) and a second flatpack on the built chair (no hotspot: a
    # NullPointerException).
    parlour = [room(0, 5, 3, PARLOUR), {'op': 'enter', 'build': True}, {'op': 'arrive'}, {'op': 'place', 'location': at(5, 3, 2, 3)}]
    chair = at(5, 3, 2, 4)
    use = lambda item, oid=15410: {'op': 'use', 'location': chair, 'id': oid, 'item': item}
    out.append(wcase('flatpacks used on hotspots', STARTER + parlour + [
        use(8510), use(8496), {'op': 'give', 'id': HAMMER}, {'op': 'give', 'id': SAW}, use(8496), tick, tick, tick,
        {'op': 'objectAt', 'location': chair}, use(8498, 13581),
    ], master(1, [(8510, 1), (8496, 1), (8498, 1)])))
    # Seated players: one attacked stands up (the timer ends, the standing script and forceMove), one whose other
    # animation is still running is left alone, one leaving the house is unseated at once.
    out.append(wcase('a seated player attacked', STARTER + shop(0, False) + [work(13704), tick, tick, tick, tick, tick],
                     master(50), answers={'hostile': True}))
    out.append(wcase('a seated player animating', STARTER + shop(4, False) + [work(13708), tick, tick, tick, {'op': 'zoneMove', 'from': at(5, 3, 2, 4), 'to': at(5, 3, 2, 5)}, tick, tick, {'op': 'leave'}],
                     master(50), answers={'animation': 1234, 'animationFinished': False}))
    return out



# ------------------------------------------------------------------ the staircases (StaircasePlugin, ClimbPohLadder, BuildDialogue)
def stair_case(name, ops, player=None):
    return {'name': name, 'players': [player or master(50)], 'ops': ops, 'stairs': True}


def staircases():
    out = []
    obj = lambda location, oid, option: {'op': 'door', 'location': location, 'id': oid, 'option': option}
    say = lambda b: {'op': 'dialogue', 'button': b}
    action = lambda b: {'op': 'action', 'button': b}
    arrive, tick = {'op': 'arrive'}, {'op': 'tick', 'count': 1}
    hall, quest = at(4, 4, 3, 3), at(5, 4, 3, 3)
    upper, quest_upper = at(4, 4, 3, 3, 1), at(5, 4, 3, 3, 1)
    # Outside building mode: the climbing dialogue up and down, climb-up and climb-down, a staircase leading
    # nowhere (below and above), an unknown answer, remove-room refused, a player with no house entered.
    out.append(stair_case('staircases climbed between floors', STARTER + [
        room(0, 4, 4, SKILL_HALL, 0, [(0, 0)]), room(1, 4, 4, SKILL_HALL_2, 0, [(0, 0)]),
        room(0, 5, 4, QUEST_HALL, 1, [(0, 1)]),
        {'op': 'enter', 'build': False}, arrive, {'op': 'place', 'location': at(4, 4, 2, 3)},
        obj(hall, 13497, 'climb'), say(1), tick, arrive,
        obj(upper, 13498, 'climb'), arrive,
        obj(hall, 13497, 'climb-up'), arrive, obj(upper, 13498, 'climb-down'), arrive,
        obj(hall, 13497, 'climb'), say(3), say(2), tick, tick,
        {'op': 'place', 'location': at(5, 4, 2, 3)},
        obj(quest, 13499, 'climb-up'), obj(quest, 13499, 'remove-room'), obj(quest, 13499, 'climb-down'),
        {'op': 'attr', 'key': 'poh_entry', 'value': None}, obj(quest, 13499, 'climb'),
    ]))
    # Building mode: a skill hall built at the top of a staircase, climbed; a quest hall upstairs; the dungeon
    # stairs built below; the rooms above and below removed through "Remove which room?"; the dungeon's own
    # remove-room (the ground plane's room); No and Cancel.
    out.append(stair_case('rooms built from the staircases', STARTER + [
        room(0, 4, 4, SKILL_HALL, 0, [(0, 0)]), room(0, 5, 4, QUEST_HALL, 1, [(0, 1)]),
        {'op': 'enter', 'build': True}, arrive, {'op': 'place', 'location': at(4, 4, 2, 3)},
        obj(hall, 13497, 'climb-up'), say(1), say(2),
        obj(hall, 13497, 'climb-up'), say(1), say(1), say(1), arrive,
        {'op': 'roomAt', 'location': upper}, {'op': 'objectAt', 'location': upper},
        obj(hall, 13497, 'climb-up'), arrive, obj(upper, 13498, 'climb'), arrive,
        {'op': 'place', 'location': at(5, 4, 2, 3)},
        obj(quest, 13499, 'climb-up'), say(1), say(1), say(2), arrive,
        {'op': 'roomAt', 'location': quest_upper},
        obj(quest, 13499, 'climb'), say(2), tick, say(1), say(1), say(3), arrive,
        obj(quest, 13499, 'climb'), say(2), tick, arrive,
        {'op': 'roomAt', 'location': ['DBASE', 5 * 8 + 3, 4 * 8 + 3]}, {'op': 'objectAt', 'location': ['DBASE', 5 * 8 + 3, 4 * 8 + 3]},
        {'op': 'reload', 'build': True}, arrive, {'op': 'objectAt', 'location': ['DBASE', 5 * 8 + 3, 4 * 8 + 3]},
        obj(['DBASE', 5 * 8 + 3, 4 * 8 + 3], 13499, 'remove-room'), say(2),
        obj(['DBASE', 5 * 8 + 3, 4 * 8 + 3], 13499, 'climb'), arrive,
        obj(quest, 13499, 'remove-room'), action(4), action(4),
        obj(quest, 13499, 'remove-room'), action(3), say(2),
        obj(quest, 13499, 'remove-room'), action(2), say(1), arrive,
        {'op': 'roomAt', 'location': quest_upper},
        obj(quest, 13499, 'climb-up'), say(2),
    ], master(80)))
    # The throne room's trapdoor: opened, closed, opened and gone down (an oubliette built under it, the
    # trapdoor's material kept for the ladder), then down and up the oubliette's ladder; remove-room asks for
    # the dungeon's room.
    trapdoor = at(5, 3, 1, 6)
    ladder = ['DBASE', 5 * 8 + 1, 3 * 8 + 6]
    out.append(stair_case('the throne room trapdoor and the oubliette', STARTER + [
        room(0, 5, 3, THRONE, 0, [(15, 1)]),
        {'op': 'enter', 'build': True}, arrive, {'op': 'place', 'location': at(5, 3, 2, 6)},
        obj(trapdoor, 13676, 'open'), {'op': 'objectAt', 'location': trapdoor},
        obj(trapdoor, 13679, 'close'), {'op': 'objectAt', 'location': trapdoor},
        obj(trapdoor, 13676, 'open'), obj(trapdoor, 13679, 'go-down'), say(1), say(1), arrive,
        {'op': 'roomAt', 'location': ladder}, {'op': 'objectAt', 'location': trapdoor},
        obj(trapdoor, 13676, 'open'), obj(trapdoor, 13679, 'go-down'), arrive,
        {'op': 'objectAt', 'location': ladder}, {'op': 'reload', 'build': True}, arrive, {'op': 'objectAt', 'location': ladder},
        obj(ladder, 13329, 'climb'), arrive,
        obj(trapdoor, 13676, 'remove-room'), say(2),
    ], master(80)))
    # The oubliette's ladder with no throne room above: refused outside building mode, and in building mode
    # BuildDialogue's throne room reads the missing ground room's rotation (a NullPointerException).
    for build in [False, True]:
        out.append(stair_case(f'an oubliette ladder without a throne room ({build})', STARTER + [
            room(3, 5, 3, OUBLIETTE, 0, [(41, 0)]),
            {'op': 'enter', 'build': build}, arrive, {'op': 'enterDungeon'}, arrive,
            {'op': 'place', 'location': ['DBASE', 5 * 8 + 2, 3 * 8 + 6]},
            obj(['DBASE', 5 * 8 + 1, 3 * 8 + 6], 13328, 'climb'), say(1), say(1),
        ]))
    # The garden's dungeon entrance: entered, the dungeon stairs climbed back to a garden without stairs (the
    # centrepiece's stairs index is the obelisk's); then in building mode the stairs removed and a quest hall
    # built below with no staircase decoration to carry.
    entrance = at(5, 3, 3, 3)
    out.append(stair_case('the dungeon entrance', STARTER + [
        room(0, 5, 3, GARDEN, 0, [(0, 5)]), room(3, 5, 3, DUNGEON_STAIRS, 0, [(0, 0)]),
        {'op': 'enter', 'build': False}, arrive, {'op': 'place', 'location': at(5, 3, 2, 2)},
        obj(entrance, 13409, 'enter'), arrive,
        obj(['DBASE', 5 * 8 + 3, 3 * 8 + 3], 13497, 'climb'),
        {'op': 'leave'}, arrive,
        {'op': 'enter', 'build': True}, arrive, {'op': 'place', 'location': at(5, 3, 2, 2)},
        obj(entrance, 13409, 'remove-room'), say(1), arrive,
        obj(entrance, 13409, 'enter'), say(1), say(1), say(2), arrive,
        {'op': 'roomAt', 'location': ['DBASE', 5 * 8 + 3, 3 * 8 + 3]},
        obj(entrance, 13409, 'enter'),
    ], master(80)))
    return out


# ------------------------------------------------------------------ the seats and the fireplaces (ChairBenchPlugin, FireplacePlugin)
def seat_case(name, ops, player=None):
    return {'name': name, 'players': [player or master(50)], 'ops': ops, 'seats': True}


def seats():
    out = []
    obj = lambda location, oid, option: {'op': 'door', 'location': location, 'id': oid, 'option': option}
    tick = {'op': 'tick', 'count': 1}
    stop = {'op': 'stopPulses', 'class': 'content.global.skill.construction.decoration.ChairBenchPlugin$1'}
    LOGS, TINDERBOX = 1511, 590
    # A parlour (turned 0 and 3): a crude chair, a mahogany armchair and an oak chair sat on (the sitting pulse
    # animates every two ticks until stopped); the clay fireplace refused without logs, then lit (the lit form for
    # 1000 ticks, 80 Firemaking experience after two ticks); lit twice before the pulse runs (the second pulse finds
    # the fireplace gone); the lit fireplace has no handler.
    turn = {0: lambda x, y: (x, y), 3: lambda x, y: (7 - y, x)}
    for rotation in [0, 3]:
        t = lambda x, y: at(5, 3, *turn[rotation](x, y))
        fire = at(5, 3, 3, 7) if rotation == 0 else at(5, 3, 0, 3)
        out.append(seat_case(f'parlour seats and fireplace turned {rotation}', STARTER + [
            room(0, 5, 3, PARLOUR, rotation, [(33, 0), (35, 6), (36, 3), (34, 0)]),
            {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'place', 'location': t(3, 4)},
            {'op': 'objectAt', 'location': t(2, 4)},
            obj(t(2, 4), 13581, 'sit-on'), tick, tick, tick, stop,
            obj(t(4, 3), 13587, 'sit-on'), tick, tick, stop,
            obj(t(5, 4), 13584, 'sit-on'), stop,
            obj(fire, 13609, 'light'), {'op': 'give', 'id': LOGS}, obj(fire, 13609, 'light'),
            {'op': 'give', 'id': TINDERBOX}, obj(fire, 13609, 'light'), tick,
            {'op': 'objectAt', 'location': fire, 'id': 13609}, tick, {'op': 'objectAt', 'location': fire, 'id': 13609},
            {'op': 'objectAt', 'location': fire, 'id': 13610},
            obj(fire, 13610, 'light'),
        ], master(50, [(LOGS, 1)])))
    # A dining room's benches and marble fireplace, and a throne room's thrones: a gilded and a teak bench sat on,
    # the fireplace lit twice before the first pulse runs (the second pulse finds it replaced: one log taken), an
    # oak and a demonic throne sat on.
    out.append(seat_case('dining benches, a marble fireplace and thrones', STARTER + [
        room(0, 5, 3, DINING, 0, [(19, 6), (16, 3), (0, 2)]),
        room(0, 4, 3, THRONE, 0, [(8, 0), (9, 6)]),
        {'op': 'enter', 'build': True}, {'op': 'arrive'}, {'op': 'place', 'location': at(5, 3, 3, 3)},
        {'op': 'objectAt', 'location': at(5, 3, 2, 2)}, {'op': 'objectAt', 'location': at(5, 3, 3, 5)},
        obj(at(5, 3, 2, 2), 13306, 'sit-on'), tick, tick, stop,
        obj(at(5, 3, 3, 5), 13303, 'sit-on'), stop,
        obj(at(5, 3, 3, 7), 13613, 'light'), obj(at(5, 3, 3, 7), 13613, 'light'), tick, tick,
        {'op': 'objectAt', 'location': at(5, 3, 3, 7), 'id': 13613}, {'op': 'objectAt', 'location': at(5, 3, 3, 7), 'id': 13614},
        {'op': 'place', 'location': at(4, 3, 3, 5)},
        {'op': 'objectAt', 'location': at(4, 3, 3, 6)}, {'op': 'objectAt', 'location': at(4, 3, 4, 6)},
        obj(at(4, 3, 3, 6), 13665, 'sit-on'), stop, obj(at(4, 3, 4, 6), 13671, 'sit-on'), tick, tick, stop,
    ], master(80, [(1511, 1), (1511, 1), (590, 1)])))
    return out


# ------------------------------------------------------------------ the bedroom and the combat rings (ClockPlugin, ShavingStandHandler, WardrobeHandler, CombatRing)
def bedroom_case(name, ops, player=None):
    return {'name': name, 'players': [player or master(50)], 'ops': ops, 'bedroom': True}


def bedroom():
    out = []
    obj = lambda location, oid, option: {'op': 'door', 'location': location, 'id': oid, 'option': option}
    minute = lambda m: {'op': 'minute', 'value': m}
    # An oak clock read at every kind of minute (o'clock, a quarter past, past, half, a quarter till, till); a
    # shaving stand and a shoe box for a man, a gilded clock, dresser and wardrobe for a woman.
    for male, spots, ids in [(True, [(2, 0), (3, 0), (4, 0)], (13169, 13162, 13155)),
                             (False, [(2, 2), (3, 6), (4, 6)], (13171, 13168, 13161))]:
        ops = [room(0, 5, 3, BEDROOM, 0, spots), {'op': 'enter', 'build': False}, {'op': 'arrive'},
               {'op': 'place', 'location': at(5, 3, 4, 4)},
               {'op': 'objectAt', 'location': at(5, 3, 7, 0)}, {'op': 'objectAt', 'location': at(5, 3, 0, 7)},
               {'op': 'objectAt', 'location': at(5, 3, 6, 7)}]
        for m in ([0, 15, 7, 29, 30, 45, 59] if male else [1]):
            ops += [minute(m), obj(at(5, 3, 7, 0), ids[0], 'read')]
        ops += [obj(at(5, 3, 0, 7), ids[1], 'preen'), obj(at(5, 3, 6, 7), ids[2], 'change-clothes')]
        out.append(bedroom_case(f'bedroom furniture ({"male" if male else "female"})', STARTER + ops,
                                master(50, male=male)))
    # The combat room's boxing and combat rings: climb-over answers false.
    out.append(bedroom_case('combat rings climbed over', STARTER + [
        room(0, 5, 3, COMBAT, 0, [(15, 0), (16, 2)]), {'op': 'enter', 'build': False}, {'op': 'arrive'},
        {'op': 'place', 'location': at(5, 3, 3, 3)},
        {'op': 'objectAt', 'location': at(5, 3, 2, 1)}, {'op': 'objectAt', 'location': at(5, 3, 3, 1)},
        obj(at(5, 3, 2, 1), 13129, 'climb-over'), obj(at(5, 3, 3, 1), 13137, 'climb-over'),
    ]))
    return out


# ------------------------------------------------------------------ the kitchen (LarderListener, ShelfListener, AbstractContainer, BeerBarrelInteraction, StoveInteraction)
def kitchen_case(name, ops, player):
    return {'name': name, 'players': [player], 'ops': ops, 'furnish': True, 'kitchen': True}


# Twenty-eight distinct items that are none of the kitchen's.
JUNK = [(1000 + i, 1) for i in range(28)]


def kitchen():
    out = []
    search = lambda location, oid, option='Search': {'op': 'interact', 'location': location, 'id': oid, 'option': option}
    pick = lambda b: {'op': 'file', 'button': b}
    use = lambda location, oid, item: {'op': 'use', 'location': location, 'id': oid, 'item': item}
    tick = lambda n=1: {'op': 'tick', 'count': n}
    look = lambda location, oid: {'op': 'objectAt', 'location': location, 'id': oid}
    larder, shelf, shelf2, barrel, stove = at(5, 3, 6, 0), at(5, 3, 1, 7), at(5, 3, 6, 7), at(5, 3, 0, 6), at(5, 3, 3, 7)
    def shop(spots):
        return [room(0, 5, 3, KITCHEN, 0, spots), {'op': 'enter', 'build': False}, {'op': 'arrive'},
                {'op': 'place', 'location': at(5, 3, 4, 2)}]
    # The teak larder paged forwards and back and garlic taken; the teak shelves' third page (one item and "More")
    # and the chef's hat, the upgraded teapot; the wooden shelves' one page; a pick with nothing open.
    out.append(kitchen_case('larders and shelves searched', STARTER + shop([(12, 2), (14, 6), (15, 0)]) + [
        look(larder, 13567), look(shelf, 13551), look(shelf2, 13545),
        search(larder, 13567), pick(6), pick(6), pick(6), pick(3),
        search(shelf, 13551), pick(6), pick(6), pick(2),
        search(shelf, 13551), pick(3), search(shelf, 13551), pick(6), pick(6), pick(3), pick(2),
        search(shelf2, 13545), pick(4), pick(2),
    ], master(50)))
    # A full inventory: refused at the open and closed at the next continue; a last slot filled while the topics
    # show: refused at the pick.
    out.append(kitchen_case('containers searched with no room', STARTER + shop([(12, 0), (14, 1)]) + [
        search(larder, 13565), pick(2), pick(2),
        {'op': 'take', 'id': 1000}, search(shelf, 13546), {'op': 'give', 'id': 2000}, pick(5), pick(2),
    ], master(50, JUNK)))
    # Beer glasses filled at a cider barrel (the second glass missing); a kettle boiled on a small oven (the boiling
    # form, then the kettle form after sixteen ticks) and taken.
    out.append(kitchen_case('a glass filled and a kettle boiled in an oven', STARTER + shop([(9, 1), (11, 3)]) + [
        look(barrel, 13569), use(barrel, 13569, 7742), use(barrel, 13569, 7742),
        look(stove, 13533), search(stove, 13533, 'take-kettle'), use(stove, 13533, 7690),
        look(stove, 13534), search(stove, 13534, 'take-kettle'), tick(15),
        look(stove, 13534), tick(), look(stove, 13535),
        search(stove, 13535, 'take-kettle'), look(stove, 13533),
    ], master(50, [(7742, 1), (7690, 1)])))
    # A fire pit with a hook: the kettle not yet boiled, boiled (no replacement), taken; then no room for it, and
    # someone else's kettle.
    out.append(kitchen_case('a kettle boiled on a fire pit', STARTER + shop([(11, 1)]) + [
        use(stove, 13529, 7690), look(stove, 13530), search(stove, 13530, 'take-kettle'), tick(16),
        look(stove, 13530), search(stove, 13530, 'take-kettle'), look(stove, 13529),
        {'op': 'take', 'id': 7691}, {'op': 'give', 'id': 7690}, use(stove, 13529, 7690), tick(16),
        {'op': 'give', 'id': 2000}, {'op': 'give', 'id': 2001}, search(stove, 13530, 'take-kettle'), {'op': 'take', 'id': 2000}, {'op': 'attr', 'key': 'kettle_boiled', 'value': 0},
        search(stove, 13530, 'take-kettle'), {'op': 'attr', 'key': 'kettle_boiled', 'value': 2},
        search(stove, 13530, 'take-kettle'), look(stove, 13529),
    ], master(50, [(7690, 1)] + JUNK[:26])))
    return out


def storage_case(name, ops, player, answers=None):
    c = {'name': name, 'players': [player], 'ops': ops, 'furnish': True, 'storage': True}
    if answers:
        c['answers'] = answers
    return c


def storage():
    out = []
    door = lambda location, oid, option: {'op': 'door', 'location': location, 'id': oid, 'option': option}
    look = lambda location, oid: {'op': 'objectAt', 'location': location, 'id': oid}
    click = lambda b: {'op': 'button', 'interface': 467, 'button': b}
    action = lambda b: {'op': 'action', 'button': b}
    give = lambda i: {'op': 'give', 'id': i}
    stored = {'op': 'storage'}
    def shop(properties, spots):
        return [room(0, 5, 3, properties, 0, spots), {'op': 'enter', 'build': False}, {'op': 'arrive'},
                {'op': 'place', 'location': at(5, 3, 4, 2)}]
    chest, case_, wardrobe, rack, toys, costume = (at(5, 3, 0, 3), at(5, 3, 2, 7), at(5, 3, 3, 7), at(5, 3, 6, 6),
                                                   at(5, 3, 7, 3), at(5, 3, 3, 3))
    # A teak treasure chest opened and its choice made (no high-level rewards in it), a medium set missing, put in by
    # its pieces carried and taken out; an oak costume box of two sets (the third refused) opened and closed; a teak
    # cape rack (one skillcape: a second refused, a normal cape beside it) paged; an oak toy box paged forwards and
    # back.
    out.append(storage_case('costume room boxes searched', STARTER + shop(COSTUME, [(6, 1), (7, 0), (8, 1), (9, 1), (10, 0), (11, 0)]) + [
        look(chest, 18806), door(chest, 18806, 'search'), door(chest, 18806, 'open'), look(chest, 18807),
        door(chest, 18807, 'search'), action(4), door(chest, 18807, 'search'), action(3),
        click(56), give(2605), give(2599), click(165), stored, click(56), click(55), click(225), stored,
        look(costume, 18772), door(costume, 18772, 'search'), door(costume, 18772, 'open'), door(costume, 18773, 'search'),
        give(3057), give(3058), click(56), give(6184), click(58), give(6188), click(60), stored,
        door(costume, 18773, 'close'), look(costume, 18772), door(costume, 18772, 'close'),
        look(rack, 18767), door(rack, 18767, 'search'), give(9747), click(66), give(9753), click(68), give(1052), click(56),
        click(114), click(56), click(58), stored,
        look(toys, 18798), door(toys, 18798, 'open'), door(toys, 18799, 'search'), click(223), give(14076), click(74),
        click(76), door(toys, 18799, 'close'), look(toys, 18798),
        look(wardrobe, 18786), door(wardrobe, 18786, 'open'), door(wardrobe, 18787, 'search'), give(4089), click(56),
        door(wardrobe, 18787, 'close'), look(case_, 18778), door(case_, 18778, 'open'), door(case_, 18779, 'search'),
        give(8839), click(58), door(case_, 18779, 'close'), stored,
    ], master(99)))
    # A wooden bookcase: the game book put in on every search and shown; taken twice; books read by the bits shown once
    # their quest is complete (the high long's bit 70 too); no room to take one; the guide book put back.
    bookcase = at(5, 3, 0, 1)
    out.append(storage_case('a bookcase searched', STARTER + shop(PARLOUR, [(0, 0)]) + [
        look(bookcase, 13597), door(bookcase, 13597, 'search'), stored, click(56), stored,
        door(bookcase, 13597, 'search'), click(56), stored,
        {'op': 'attr', 'key': '/save:bookcase_bitfield_low', 'value': {'long': (1 << 34) | (1 << 2) | (1 << 41)}},
        {'op': 'attr', 'key': '/save:bookcase_bitfield_high', 'value': {'long': 1 << 6}},
        door(bookcase, 13597, 'search'), click(58), give(1856), click(58), stored,
    ] + [give(1000 + i) for i in range(26)] + [click(58), click(60), click(62), stored], master(1),
        answers={'questHORROR_FROM_THE_DEEP': True}))
    # A mahogany chest (high-level rewards) and an open-chest's choice closed; an unknown option, a capacity of one
    # wardrobe set.
    out.append(storage_case('a mahogany chest and a carved oak wardrobe', STARTER + shop(COSTUME, [(6, 2), (8, 0)]) + [
        door(chest, 18808, 'open'), door(chest, 18809, 'search'), action(4), click(56), give(2627), click(56),
        door(chest, 18809, 'search'), action(1), door(chest, 18809, 'search'), action(2), click(165),
        door(wardrobe, 18784, 'open'), door(wardrobe, 18785, 'search'), give(4089), click(56), give(4099), click(58),
        click(56), click(58), door(wardrobe, 18785, 'push'), stored,
    ], master(99)))
    return out


def halls_case(name, ops, players, answers=None):
    c = {'name': name, 'players': players, 'ops': ops, 'furnish': True, 'halls': True}
    if answers:
        c['answers'] = answers
    return c


def halls():
    out = []
    interact = lambda location, oid, option, player='owner': {'op': 'interact', 'location': location, 'id': oid, 'option': option, 'player': player}
    look = lambda location, oid: {'op': 'objectAt', 'location': location, 'id': oid}
    pick = lambda b, player='owner': {'op': 'file', 'button': b, 'player': player}
    tick = lambda n=1: {'op': 'tick', 'count': n}
    def shop(properties, spots, build=False):
        return [room(0, 5, 3, properties, 0, spots), {'op': 'enter', 'build': build}, {'op': 'arrive'},
                {'op': 'place', 'location': at(5, 3, 4, 2)}]
    glory, head = at(5, 3, 0, 6), at(5, 3, 6, 7)
    # The mounted glory: each place's teleport (the zone asked, the SOFT script's lock, graphics and sound, then the
    # teleport three ticks later); "Rub" (the jewellery's dialogue file over a charged glory, a place picked).
    out.append(halls_case('a mounted glory', STARTER + shop(QUEST_HALL, [(5, 1)]) + [
        look(glory, 13523), interact(glory, 13523, 'Edgeville'), tick(), tick(), tick(), tick(), tick(),
        interact(glory, 13523, 'Karamja'), tick(4), interact(glory, 13523, 'Draynor Village'), tick(4),
        interact(glory, 13523, 'Al Kharid'), tick(4),
        interact(glory, 13523, 'Rub'), pick(3), pick(2),
    ], [master(50)]))
    # A zone refusing the teleport; building mode's removal dialogue instead.
    out.append(halls_case('a mounted glory refused and in building mode', STARTER + shop(QUEST_HALL, [(5, 1)]) + [
        interact(glory, 13523, 'Edgeville'), tick(4),
        {'op': 'toggle', 'enable': True}, {'op': 'arrive'}, {'op': 'place', 'location': at(5, 3, 4, 2)},
        interact(glory, 13523, 'Karamja'), tick(4),
    ], [master(50)], answers={'teleport': False}))
    # The cockatrice head: the owner's three answers (and a button outside them), a guest's line with the owner's name
    # capitalised.
    owner_talk = [interact(head, 13482, 'talk-to'), pick(1), pick(1), pick(1)]
    out.append(halls_case('a mounted cockatrice head', STARTER + shop(SKILL_HALL, [(3, 1)]) + [
        look(head, 13482),
    ] + owner_talk + [pick(2), pick(1), pick(1), pick(1), pick(1), pick(1)]
      + owner_talk + [pick(5), pick(3), pick(1), pick(1), pick(1), pick(1)]
      + owner_talk + [pick(4)] + [pick(1)] * 10 + [
        {'op': 'enter', 'player': 'guest', 'build': False}, {'op': 'arrive', 'player': 'guest'},
        interact(head, 13482, 'talk-to', 'guest'), pick(1, 'guest'), pick(1, 'guest'), pick(1, 'guest'),
    ], [master(50), {'name': 'guest', 'location': RIMMINGTON_EXIT, 'level': 50}]))
    return out


def benches_case(name, ops, players, answers=None):
    c = {'name': name, 'players': players, 'ops': ops, 'furnish': True, 'benches': True}
    if answers:
        c['answers'] = answers
    return c


def benches():
    out = []
    door = lambda location, oid, option: {'op': 'door', 'location': location, 'id': oid, 'option': option}
    look = lambda location, oid: {'op': 'objectAt', 'location': location, 'id': oid}
    talk = lambda b: {'op': 'dialogue', 'button': b}
    act = lambda b: {'op': 'action', 'button': b}
    give = lambda i, n=1: {'op': 'give', 'id': i, 'amount': n}
    def shop(rooms):
        return [room(0, x, y, WORKSHOP, 0, spots) for (x, y, spots) in rooms] + [
            {'op': 'enter', 'build': False}, {'op': 'arrive'}, {'op': 'place', 'location': at(5, 3, 4, 2)}]
    # The five tool stores (TOOL1 to TOOL5 at their hotspots): each store's tools, the moulds' second page, a full
    # inventory's message and its confirmation.
    stores = [(15, 0, (1, 0), 13699), (14, 1, (6, 0), 13700), (16, 2, (0, 1), 13701), (13, 3, (7, 1), 13702),
              (17, 4, (0, 6), 13703)]
    s1, s2, s3, s4, s5 = [at(5, 3, *xy) for (_, _, xy, _) in stores]
    out.append(benches_case('the tool stores searched', STARTER + shop([(5, 3, [(i, c) for (i, c, _, _) in stores])]) + [
        look(s1, 13699), look(s5, 13703),
        door(s1, 13699, 'search'), talk(1), door(s2, 13700, 'search'), talk(4), door(s3, 13701, 'search'), talk(3),
        door(s4, 13702, 'search'), talk(5), talk(2), door(s4, 13702, 'search'), talk(4), talk(1),
        door(s5, 13703, 'search'), talk(5), door(s5, 13703, 'search'), talk(6), talk(2),
    ], [master(50)]))
    out.append(benches_case('a tool store with a full inventory', STARTER + shop([(5, 3, [(15, 0)])]) + [
        door(s1, 13699, 'search'), talk(2), talk(1), door(s1, 13699, 'search'), talk(3),
    ], [master(50, [(1000 + i, 1) for i in range(28)])]))
    # The clockmaker's benches: the fourth table's menus (made, a missing material, a level too low), the first
    # table's "Nevermind" and its third button (no menu sent, the stage moves on regardless).
    t4, t1 = at(5, 3, 0, 3), at(5, 2, 0, 3)
    out.append(benches_case('the clockmaker\'s benches', STARTER + shop([(5, 3, [(11, 3)]), (5, 2, [(11, 0)])]) + [
        look(t4, 13712), look(t1, 13709),
        door(t4, 13712, 'craft'), talk(1), talk(1),
        door(t4, 13712, 'craft'), talk(2), talk(1),
        door(t4, 13712, 'craft'), talk(3), talk(4), talk(1),
        door(t4, 13712, 'craft'), talk(3), talk(1), talk(1),
        door(t4, 13712, 'craft'), talk(4), talk(1),
        door(t4, 13712, 'craft'), talk(5), talk(1),
        door(t1, 13709, 'craft'), talk(2),
        door(t1, 13709, 'craft'), talk(3), talk(2), talk(1),
        {'op': 'level', 'level': 5}, door(t4, 13712, 'craft'), talk(1), talk(1),
    ], [master(50, [(960, 4), (2353, 3)])]))
    # The armour stand: a broken pickaxe with no coins (even the free repair needs one), then paid; a Barrows piece
    # at 50 and a broken one (refused, accepted); an item of no handler.
    stand = at(5, 3, 7, 3)
    use = lambda item: {'op': 'useOn', 'location': stand, 'id': 13715, 'item': item}
    out.append(benches_case('the armour stand', STARTER + shop([(5, 3, [(9, 2)])]) + [
        look(stand, 13715),
        use(468), talk(1), talk(1),
        give(995, 1), use(468), talk(1), talk(1),
        use(478), talk(1), talk(1), give(995, 2000), use(478), talk(1), talk(1),
        use(4882), talk(1), talk(2),
        use(4884), talk(1), talk(1),
        {'op': 'level', 'level': 99}, use(4882), talk(1), talk(3), talk(1),
        use(1265),
    ], [master(50, [(468, 1), (478, 1), (4882, 1), (4884, 1)])]))
    # The easels: no crest, then a crest; the materials, the Construction and Crafting levels; each product of the
    # banner easel; a button outside the products; the bolt of cloth used on it; the pluming stand's menu.
    banner, pluming = at(5, 3, 7, 6), at(5, 2, 7, 6)
    make = lambda location, oid, option='make-helmet': {'op': 'interact', 'location': location, 'id': oid, 'option': option}
    cloth = {'op': 'use', 'location': banner, 'id': 13718, 'item': 8790}
    out.append(benches_case('the easels', STARTER + shop([(5, 3, [(10, 2)]), (5, 2, [(10, 0)])]) + [
        look(banner, 13718), look(pluming, 13716),
        make(banner, 13718), act(2),
        {'op': 'attr', 'key': '/save:sir-renitee-assigned-crest', 'value': True}, make(banner, 13718), act(2),
        {'op': 'crest', 'crest': 3}, make(banner, 13718), act(2),
        give(1157), {'op': 'level', 'level': 10}, make(banner, 13718), act(2),
        {'op': 'level', 'level': 30}, make(banner, 13718), act(2),
        {'op': 'level', 'level': 50}, make(banner, 13718), act(2),
        give(1163), give(1193), give(1201), make(banner, 13718, 'use'), act(3), make(banner, 13718), act(4),
        make(banner, 13718), act(5), make(banner, 13718), act(1),
        cloth, give(8790), cloth, give(960), make(banner, 13718), act(6), give(8790), give(960), cloth,
        make(pluming, 13716), act(4), make(pluming, 13716, 'use'),
    ], [master(50)]))
    return out



def town_case(name, ops, players):
    return {'name': name, 'players': players, 'ops': ops, 'town': True}


def town():
    out = []
    portal = lambda oid, option='enter', player='owner': {'op': 'town', 'id': oid, 'option': option, 'location': RIMMINGTON_EXIT, 'player': player}
    talk = lambda b, player='owner': {'op': 'dialogue', 'button': b, 'player': player}
    answer = lambda value, player='guest': {'op': 'input', 'value': value, 'player': player}
    arrive = lambda player='owner': {'op': 'arrive', 'player': player}
    # PortalOptionPlugin: a town portal's dialogue (never mind, the wrong town, building mode and not), the house
    # portal's lock and unlock in the house and outside it, its "enter" leaving.
    out.append(town_case('the town portals', STARTER + [
        portal(15478), talk(4), portal(15477), talk(1), portal(15478), talk(2), arrive(),
        portal(13405, 'lock'), portal(13405, 'lock'), portal(13405), arrive(), portal(13405, 'lock'),
        portal(15478), talk(1), arrive(), {'op': 'isInHouse'}, portal(15478, 'lock'),
    ], [owner()]))
    # Without a house; an option past the four.
    out.append(town_case('a town portal without a house', [
        portal(15478), talk(1), portal(15478), talk(2), portal(15478), talk(5),
    ], [owner()]))
    # A friend's house: no such player, oneself, not at home, building mode, locked, then entered (the name's case and
    # spaces folded); an ironman refused; an answer with no prompt.
    friend = lambda value: [portal(15478, player='guest'), talk(3, 'guest'), answer(value)]
    out.append(town_case("a friend's house", STARTER + [answer('owner')] + friend('nobody') + friend('guest') + friend('owner') + [
        {'op': 'enter', 'build': True}, arrive(),
    ] + friend('Owner') + [
        {'op': 'toggle', 'enable': False}, arrive(), portal(13405, 'lock'),
    ] + friend('owner') + [
        portal(13405, 'lock'),
    ] + friend('OWNER') + [
        arrive('guest'), {'op': 'isInHouse', 'player': 'guest'}, {'op': 'zoneEnter', 'player': 'guest'},
        portal(15478, player='iron'), talk(3, 'iron'), answer('owner', 'iron'),
    ], [owner(), {'name': 'guest', 'location': RIMMINGTON_EXIT},
        {'name': 'iron', 'location': RIMMINGTON_EXIT, 'ironman': 'STANDARD'}]))
    return out


def guide():
    read = {'op': 'item', 'id': 8463, 'option': 'read'}
    out = []
    # ConstructionGuideBook's "read": the book stored in the bookcase the first time, then the message; a dev world
    # that is not beta adds nothing; another option has no listener.
    for name, answers in [('the construction guide read', {}), ('the construction guide on a dev world', {'devMode': True})]:
        c = {'name': name, 'players': [master(50)], 'ops': STARTER + [read, read, {'op': 'storage'},
             {'op': 'item', 'id': 8463, 'option': 'drop'}], 'guide': True}
        if answers:
            c['answers'] = answers
        out.append(c)
    return out


def groups(cases):
    return {c['name']: len(c['ops']) for c in cases}
