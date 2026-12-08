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

NEEDED_EVENTS = ['teleportLocation', 'openComponent', 'playAudio', 'setVarp', 'musicUnlock', 'submit', 'message', 'unseat',
                 'animate', 'logoutListener', 'removeLogoutListener', 'removeAll', 'log', 'lock', 'debug', 'closeInterface']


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
    return out


def groups(cases):
    return {c['name']: len(c['ops']) for c in cases}
