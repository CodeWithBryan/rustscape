"""Designed Pyramid Plunder corpus: the minigame's registrations, every handler, its pulses, the tick and logout
listeners, join, PlunderData's initialiser, GuardianMummyDialogue and TarikDialogue (which sets the "tarik-spoken-to"
attribute the entrances check)."""
import copy

THIEVING, STRENGTH = 17, 2
CHECK = 3572
SEALED = [16501, 16502, 16503]
OPEN = [16505, 16506, 16507]
SNAKE = [16509, 16510, 16511]
CHARMED = [16513, 16514, 16515]
ENTRANCES = [16484, 16487, 16490, 16493]
SARCOPHAGUS, CHEST, TOMB_DOOR, LEAVE, EXIT, SPEAR = 16495, 16473, 16475, 16458, 16459, 16517
MUMMY = 4476
TARIK = 4478
DOOR_VARBITS = [2366, 2367, 2368, 2369]
ENTRANCE_VARBITS = [2371, 2372, 2373, 2374]
# The rooms' entrances and spear directions (PlunderData.rooms).
ROOMS = {1: ([1927, 4477, 0], "S"), 2: ([1954, 4477, 0], "S"), 3: ([1977, 4471, 0], "S"), 4: ([1927, 4453, 0], "E"),
         5: ([1965, 4444, 0], "W"), 6: ([1927, 4424, 0], "N"), 7: ([1943, 4421, 0], "N"), 8: ([1974, 4420, 0], "N")}
# Scenery varbits as declared inputs (the cache's definitions answer them live).
VARBITS = {16501: 2346, 16502: 2347, 16503: 2348, 16505: 2346, 16509: 2346, 16510: 2347, 16511: 2348,
           16513: 2346, 16514: 2347, 16515: 2348, 16495: 2362, 16473: 2363, 16475: 2366,
           16484: 2371, 16487: 2372, 16490: 2373, 16493: 2374}


def player(**changes):
    base = dict(hash=1001, location=[1930, 4470, 0], username="plunderer", static={"17": 99}, dynamic={"17": 99, "2": 99},
                inventory={}, attributes={})
    base.update(changes)
    return base


def state(players=None, **changes):
    base = dict(players=players or [player()], durations={str(CHECK): 2}, varbits={str(k): v for k, v in VARBITS.items()},
                draws=[], tlrSeed=7, plunder=dict(doors=[2366] * 8, entrance=2371, switchDue=False))
    base.update(changes)
    return base


def interact(id, option, node=None, who=0, type="SCENERY"):
    op = dict(op="interact", player=who, type=type, id=id, option=option)
    if node is not None:
        op["node"] = node
    return op


def scenery(id, at):
    return [id] + list(at)


def place(room, time=500, who=0):
    return dict(op="place", player=who, room=room, time=time)


def set_player(who=0, **values):
    return dict(op="set", player=who, state=values)


def dialogue(button, who=0):
    return dict(op="dialogue", player=who, button=button)


PULSES = dict(op="pulses")
TICK = dict(op="tick")
DATA = dict(op="data")


def requests():
    cases = []

    def case(ops, players=None, **world):
        cases.append(dict(state=state(players=players, **world), ops=ops))

    case([dict(op="init"), dict(op="registrations"), DATA])
    # Unregistered options and ids.
    for id, option in [(SPEAR, "search"), (SEALED[0], "open"), (OPEN[0], "check for snakes"), (MUMMY, "talk-to"), (1, "search")]:
        case([interact(id, option, scenery(id, [1930, 4466, 0]))])
    case([interact(MUMMY, "start-minigame", [MUMMY, 1968, 4428, 2], type="SCENERY")])

    # --- The spear trap. ---
    spear_at = {1: [1929, 4466, 0], 4: [1932, 4453, 0], 5: [1958, 4444, 0], 6: [1927, 4430, 0]}
    case([interact(SPEAR, "pass", scenery(SPEAR, spear_at[1]))])  # not in the minigame: getRoom!!
    for room, level in [(1, 20), (1, 21), (2, 30), (8, 90), (8, 91)]:
        case([place(room), interact(SPEAR, "pass", scenery(SPEAR, spear_at[1]))], [player(static={"17": level})])
    # Past the spears in each direction, and on the trap's line.
    for room, at in spear_at.items():
        x, y, z = at
        for offset in [(0, 1), (0, -1), (1, 0), (-1, 0), (0, 0)]:
            where = [x + offset[0], y + offset[1], z]
            case([place(room), interact(SPEAR, "pass", scenery(SPEAR, at)), PULSES, PULSES, PULSES],
                 [player(location=where)], draws=[1, 0, 0])
    # The pulse: success on the first or a later roll, the trap's hit, and rolls that go on.
    for draws, rounds in [([1], 2), ([0, 1], 2), ([0, 0, 1], 4), ([2, 1, 0], 2), ([4, 1, 4], 2), ([0, 0, 0, 0, 1], 6),
                          ([3, 1, 3], 2), ([0, 1, 1], 2)]:
        for duration in [1, 2, 4]:
            case([place(1), interact(SPEAR, "pass", scenery(SPEAR, spear_at[1]))] + [PULSES] * (rounds * duration + 1),
                 [player(location=[1929, 4468, 0])], draws=draws, durations={str(CHECK): duration})
    for room in [4, 5, 6]:
        x, y, z = spear_at[room]
        before = {4: [x - 1, y, z], 5: [x + 1, y, z], 6: [x, y - 1, z]}[room]
        case([place(room), interact(SPEAR, "pass", scenery(SPEAR, spear_at[room])), PULSES, PULSES, PULSES],
             [player(location=before)], draws=[1])
    # No duration in the animation's definition.
    case([place(1), interact(SPEAR, "pass", scenery(SPEAR, spear_at[1]))], durations={})
    # A second action replaces the pulse (the player's pulse manager runs one STANDARD pulse).
    case([place(1), interact(SPEAR, "pass", scenery(SPEAR, spear_at[1])), PULSES,
          interact(SPEAR, "pass", scenery(SPEAR, spear_at[1])), PULSES, PULSES, PULSES],
         [player(location=[1929, 4468, 0])], draws=[0, 0, 1])

    # --- Urns. ---
    urn_at = [1925, 4462, 0]
    for urn in SEALED + SNAKE:
        case([place(3), interact(urn, "search", scenery(urn, urn_at)), PULSES, PULSES, DATA],
             draws=[50, 0.5], tlrSeed=11)
    for urn in CHARMED:
        case([place(3), interact(urn, "search", scenery(urn, urn_at)), PULSES, PULSES],
             draws=[50, 0.5], tlrSeed=12)
    # Not in the minigame: the roll reads the level, then fails without a room.
    case([interact(SEALED[0], "search", scenery(SEALED[0], urn_at)), PULSES, PULSES])
    case([interact(CHARMED[0], "search", scenery(CHARMED[0], urn_at)), PULSES, PULSES])
    # The roll against the room: level 0 (no draw), around room * 4 and room * 2.
    for room in [1, 4, 8]:
        for charmed in [False, True]:
            limit = room * (2 if charmed else 4)
            urn = CHARMED[1] if charmed else SEALED[1]
            for roll in sorted({0, max(0, limit - 1), limit, limit + 1, 98}):
                case([place(room), interact(urn, "search", scenery(urn, urn_at)), PULSES, PULSES],
                     [player(dynamic={"17": 99})], draws=[roll, 3, 0.01], tlrSeed=room * 31 + roll)
            case([place(room), interact(urn, "search", scenery(urn, urn_at)), PULSES, PULSES],
                 [player(dynamic={"17": 0})], draws=[], tlrSeed=5)
    # The artefact roll: each tier's gold and stone rates in each room, and the random pick.
    for room in range(1, 9):
        divisor = room * 2 * 35
        for roll in sorted({0.0, divisor / 650.0 - 0.001, min(0.999, divisor / 650.0), divisor / 250.0 - 0.001,
                            min(0.999, divisor / 250.0), 0.999}):
            if roll < 0:
                continue
            for seed in [1, 2, 3]:
                case([place(room), interact(SEALED[2], "search", scenery(SEALED[2], urn_at)), PULSES, PULSES],
                     draws=[98, roll], tlrSeed=seed * 1000 + room)
    for urn in SEALED:
        case([place(2), interact(urn, "check for snakes", scenery(urn, urn_at)), PULSES, PULSES])
    case([interact(SEALED[0], "check for snakes", scenery(SEALED[0], urn_at)), PULSES])
    for urn in SNAKE:
        for charm in [0, 1]:
            case([place(2), interact(urn, "charm snake", scenery(urn, urn_at)), PULSES, PULSES],
                 [player(inventory={"4605": charm})])
    for urn in OPEN:
        case([interact(urn, "search", scenery(urn, urn_at))])
    # An urn without a varbit in its definition (-1).
    case([place(1), interact(SEALED[0], "search", scenery(SEALED[0], urn_at)), PULSES, PULSES],
         draws=[50, 0.5], varbits={})

    # --- The sarcophagus. ---
    sarc_at = [1931, 4460, 0]
    case([interact(SARCOPHAGUS, "open", scenery(SARCOPHAGUS, sarc_at)), DATA])
    for room in [1, 5, 8]:
        for strength in [1, 60, 99]:
            # The lid: a roll above the strength goes on; then the reward task three rounds later.
            for draws in [[strength, 2, 1], [strength, 2, 0, 0.5], [124, strength, 2, 0, 0.5], [0, 1],
                          [strength, 1], [strength, 2, 1, 0], [strength, 2, 0, 0.9]]:
                case([place(room), interact(SARCOPHAGUS, "open", scenery(SARCOPHAGUS, sarc_at))] + [PULSES] * 12 + [DATA],
                     [player(dynamic={"17": 99, "2": strength})], draws=draws, tlrSeed=room + strength)
    # The sceptre: expelled, then the sceptre two rounds later with the news.
    for room in [1, 2, 3, 4, 5]:
        case([place(room), interact(SARCOPHAGUS, "open", scenery(SARCOPHAGUS, sarc_at))] + [PULSES] * 12 + [DATA],
             [player(dynamic={"17": 99, "2": 99})], draws=[5, 3, 1], tlrSeed=3)
    # Expelled (time up) while pushing: the lid finishes without a room.
    case([place(1, time=0), interact(SARCOPHAGUS, "open", scenery(SARCOPHAGUS, sarc_at)), TICK] + [PULSES] * 8 + [DATA],
         [player(dynamic={"17": 99, "2": 99})], draws=[5, 3, 1, 0.5])
    # Expelled after the lid but before the reward: the task reads the room.
    case([place(1, time=0), interact(SARCOPHAGUS, "open", scenery(SARCOPHAGUS, sarc_at)), PULSES, PULSES, TICK]
         + [PULSES] * 6 + [DATA], [player(dynamic={"17": 99, "2": 99})], draws=[5, 3, 2, 0.5])

    # --- The grand gold chest. ---
    chest_at = [1933, 4462, 0]
    case([interact(CHEST, "search", scenery(CHEST, chest_at)), DATA])
    for room in range(1, 9):
        for draws in [[1, 3], [0, 3, 0.5], [0, 2, 0.01], [0, 1], [5, 0, 0.99]]:
            case([place(room), interact(CHEST, "search", scenery(CHEST, chest_at)), PULSES, PULSES, PULSES, DATA],
                 draws=draws, tlrSeed=room * 7)
    # Expelled between the search and the task.
    case([place(2, time=0), interact(CHEST, "search", scenery(CHEST, chest_at)), TICK, PULSES, PULSES, DATA],
         draws=[0, 3, 0.5])

    # --- The tomb doors. ---
    door_at = [1938, 4466, 0]
    case([interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at))])
    case([place(8), interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at))])
    for room in [1, 4, 7]:
        for lockpick in [0, 1]:
            for door_varbit, exit_varbit in [(2366, 2366), (2367, 2366), (2369, 2369)]:
                for roll in [1, 0]:
                    doors = [exit_varbit] * 8
                    case([place(room), interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at)), PULSES, PULSES,
                          PULSES, DATA], [player(inventory={"1523": lockpick})], draws=[roll],
                         varbits=dict(state()["varbits"], **{str(TOMB_DOOR): door_varbit}),
                         plunder=dict(doors=doors, entrance=2371, switchDue=False), tlrSeed=room * 13 + lockpick)
    # The next room held by another player: no reshuffle of its exit.
    case([place(1), place(2, who=1), interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at)), PULSES, PULSES,
          PULSES, DATA], [player(), player(hash=1002, username="other")], draws=[1],
         plunder=dict(doors=[2366, 2368] + [2366] * 6, entrance=2371, switchDue=False))
    # Left the game (logout) before the lock gives: getDoor is -1, the player is expelled.
    case([place(1), interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at)), dict(op="logout", player=0),
          PULSES, PULSES, PULSES, DATA], draws=[1])
    # The animation without a definition.
    case([place(1), interact(TOMB_DOOR, "pick-lock", scenery(TOMB_DOOR, door_at))], durations={})

    # --- Leaving. ---
    leave_at = [1927, 4479, 0]
    for button in [1, 2, 3]:
        case([place(3), interact(LEAVE, "leave tomb", scenery(LEAVE, leave_at)), dialogue(button), dialogue(1), DATA])
    case([interact(LEAVE, "leave tomb", scenery(LEAVE, leave_at)), dialogue(1), DATA])
    for attribute in [None, [3300, 2790, 0]]:
        attributes = {} if attribute is None else {"pyramid-entrance": attribute}
        case([interact(EXIT, "leave tomb", scenery(EXIT, [1968, 4418, 2]))], [player(attributes=attributes)])

    # --- The pyramid's entrances. ---
    for door, varbit in zip(ENTRANCES, ENTRANCE_VARBITS):
        for current in [2371, 2374]:
            for tarik in [False, True]:
                attributes = {"tarik-spoken-to": True} if tarik else {}
                case([interact(door, "search", scenery(door, [3289, 2801, 0])), PULSES, PULSES, PULSES, PULSES],
                     [player(location=[3288, 2802, 0], attributes=attributes)], draws=[1],
                     plunder=dict(doors=[2366] * 8, entrance=current, switchDue=False))
    for draws in [[0, 1], [2, 2, 1], [0, 0, 0, 1]]:
        case([interact(ENTRANCES[0], "search", scenery(ENTRANCES[0], [3289, 2801, 0]))] + [PULSES] * 10,
             [player(location=[3288, 2802, 0], attributes={"tarik-spoken-to": True})], draws=draws)

    # --- The guardian mummy, join and the dialogue. ---
    mummy = [MUMMY, 1968, 4428, 2]
    case([interact(MUMMY, "start-minigame", mummy, type="NPC")])
    case([interact(MUMMY, "start-minigame", mummy, type="NPC"), DATA],
         [player(attributes={"pp:mummy-spoken-to": True})], tlrSeed=99)
    case([dict(op="join", player=0), dict(op="join", player=0), DATA], tlrSeed=98)
    case([place(1, who=1), dict(op="join", player=0), DATA], [player(), player(hash=77, username="b")])
    for seed in range(4):
        case([dict(op="join", player=0), DATA], tlrSeed=seed * 977)
    talk = [dict(op="open", player=0, key=MUMMY)]
    case(talk + [dialogue(1)] * 5 + [dialogue(2), dialogue(1)])
    case(talk + [dialogue(1)] * 5 + [dialogue(3), dialogue(1), dialogue(1), DATA])
    to_questions = talk + [dialogue(1)] * 5 + [dialogue(1)] + [dialogue(1)] * 5 + [dialogue(1)]
    case(to_questions + [dialogue(2), dialogue(1), dialogue(1), dialogue(1), dialogue(3)] + [dialogue(1)] * 6
         + [dialogue(1), dialogue(1), dialogue(1), dialogue(4), dialogue(1), dialogue(1), dialogue(1), DATA])
    case(to_questions + [dialogue(5), dialogue(1), dialogue(1)])
    case(talk + [dialogue(1)] * 5 + [dialogue(4), dialogue(1)])
    case([dict(op="open", player=0, key=1)])

    # --- Tarik: each first answer to the end (the attribute at "Tumeken?"), a press after the end, an unknown
    # button at the menu, and the entrance searched afterwards (talked to in full, or stopped before "Tumeken?").
    tarik = [dict(op="open", player=0, key=TARIK)] + [dialogue(1)] * 3
    search = [interact(ENTRANCES[0], "search", scenery(ENTRANCES[0], [3289, 2801, 0])), PULSES, PULSES, PULSES, PULSES]
    outside = [player(location=[3288, 2802, 0])]
    for button, presses in [(1, 35), (2, 27), (3, 26)]:
        case(tarik + [dialogue(button)] + [dialogue(1)] * presses + [dialogue(1)] + search, outside, draws=[1])
    case(tarik + [dialogue(3)] + [dialogue(1)] * 17 + search, outside, draws=[1])
    case(tarik + [dialogue(3)] + [dialogue(1)] * 18 + search, outside, draws=[1])
    case(tarik + [dialogue(4), dialogue(0), dialogue(2), dialogue(1)])
    case([dict(op="open", player=0, key=TARIK), dict(op="open", player=0, key=TARIK), dialogue(1)])

    # --- The tick: time running out, the overlay, expulsion order and the entrance switch. ---
    for time in [0, 1, 2, 500]:
        case([place(2, time=time), TICK, TICK, DATA])
    case([TICK, DATA], plunder=dict(doors=[2366] * 8, entrance=2371, switchDue=True), tlrSeed=4)
    case([TICK, TICK, DATA], plunder=dict(doors=[2366] * 8, entrance=2372, switchDue=True), tlrSeed=5)
    for hashes in [(1, 2, 3), (3, 2, 1), (17, 1, 33), (16, 0, 32), (65536, 1, 2)]:
        players = [player(hash=h, username=f"p{h}") for h in hashes]
        case([place(1, time=0, who=0), place(4, time=1, who=1), place(8, time=0, who=2), DATA, TICK, DATA, TICK, DATA],
             players)
    # --- Logout. ---
    case([dict(op="logout", player=0), DATA])
    case([place(5), dict(op="logout", player=0), DATA, TICK])
    for number, c in enumerate(cases):
        c["id"] = number
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
