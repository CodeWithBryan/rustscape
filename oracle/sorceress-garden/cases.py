"""Designed Sorceress's Garden corpus: the package's registrations, the garden's listeners and their pulses, the
gates, the apprentice's option and dialogue, the sq'irk juice and its dialogue, Osman at every quest stage, the
sorceress, Del Monty and the elementals (configure, canTeleport, tick and the teleport pulse)."""

THIEVING, FARMING, COOKING = 17, 19, 7
TREES = {"WINTER": 21769, "SPRING": 21767, "AUTUMN": 21768, "SUMMER": 21766}
FRUITS = {"WINTER": 10847, "SPRING": 10844, "AUTUMN": 10846, "SUMMER": 10845}
JUICES = {"WINTER": 10851, "SPRING": 10848, "AUTUMN": 10850, "SUMMER": 10849}
AMOUNTS = {"WINTER": 5, "SPRING": 4, "AUTUMN": 3, "SUMMER": 2}
GATES = {"WINTER": (21709, 1), "SPRING": (21753, 25), "AUTUMN": (21731, 45), "SUMMER": (21687, 65)}
HERBS = {"WINTER": 21671, "SPRING": 21668, "AUTUMN": 21670, "SUMMER": 21669}
FOUNTAIN, SHELVES, PESTLE, GLASS = 21764, 21794, 233, 1919
OSMAN, SORCERESS, APPRENTICE, DEL_MONTY, SQIRK_DIALOGUE = 924, 5531, 5532, 5563, 43382
CLASSES = ["GardenObjectsPlugin", "SorceressApprenticePlugin", "SorceressElementalNPC", "DelMontyDialogue",
           "SorcceresDialouge", "OsmanDialogue"]
ELEMENTALS = list(range(5533, 5559))


def player(**changes):
    base = dict(location=[2910, 5470, 0], static={}, inventory={}, freeSlots=20)
    base.update(changes)
    return base


def state(players=None, **changes):
    base = dict(players=players or [player()], draws=[])
    base.update(changes)
    return base


SETUP = dict(op="setup")


def interact(id, option, node, who=0, type="SCENERY"):
    return dict(op="interact", player=who, type=type, id=id, option=option, node=node)


def option(kind, id, option, node, who=0):
    op = dict(op="option", player=who, kind=kind, id=id, option=option, node=node)
    if kind == "npc":
        op["npc"] = True
    return op


def scenery(id, at=(2910, 5470, 0)):
    return [id] + list(at)


def open_(key, args, who=0):
    return dict(op="open", player=who, key=key, args=args)


def talk(npc, who=0):
    return open_(npc, [{"npc": npc}], who)


def dialogue(button=1, who=0):
    return dict(op="dialogue", player=who, button=button)


def pulses(n):
    return [dict(op="pulses")] * n


def set_player(who=0, **values):
    return dict(op="set", player=who, state=values)


def use(used, with_=PESTLE, who=0):
    return dict(op="use", player=who, used=used, **{"with": with_})


def requests():
    cases = []

    def case(name, ops, st=None):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=st or state(), ops=ops))

    # The class scan's registrations, class by class.
    for c in CLASSES:
        case(f"define-{c}", [dict(op="define", **{"class": c})])
    case("define-all", [dict(op="define", **{"class": c}) for c in CLASSES])

    # The sq'irk trees: pick-fruit and its pulse, every season; an unregistered option.
    for season, tree in TREES.items():
        case(f"pick-{season}", [SETUP, interact(tree, "pick-fruit", scenery(tree))] + pulses(11))
        case(f"pick-logout-{season}", [SETUP, interact(tree, "pick-fruit", scenery(tree))] + pulses(2)
             + [dict(op="logout", player=0)] + pulses(9))
    case("pick-unregistered", [SETUP, interact(21770, "pick-fruit", scenery(21770)), interact(21769, "search", scenery(21769))])
    case("pick-inactive", [SETUP, interact(21769, "pick-fruit", scenery(21769)), set_player(active=False)] + pulses(3))
    case("pick-full", [SETUP, interact(21766, "pick-fruit", scenery(21766))] + pulses(10), state([player(full=True)]))
    case("pick-twice", [SETUP, interact(21766, "pick-fruit", scenery(21766)), interact(21769, "pick-fruit", scenery(21769))] + pulses(12))

    # The fountain.
    case("fountain", [SETUP, interact(FOUNTAIN, "drink-from", scenery(FOUNTAIN))] + pulses(14))
    case("fountain-inactive", [SETUP, interact(FOUNTAIN, "drink-from", scenery(FOUNTAIN))] + pulses(4)
         + [set_player(active=False)] + pulses(2))

    # The shelves.
    for slots in (0, 1, 5):
        case(f"shelves-{slots}", [SETUP, interact(SHELVES, "search", scenery(SHELVES))], state([player(freeSlots=slots)]))
    case("shelves-full", [SETUP, interact(SHELVES, "search", scenery(SHELVES))], state([player(full=True)]))

    # The herbs: two random herbs each (draws), the pulse, every season.
    draws = [[0, 17], [13, 5], [16, 2], [11, 12]]
    for (season, herb), d in zip(HERBS.items(), draws):
        case(f"herb-{season}", [SETUP, interact(herb, "pick", scenery(herb))] + pulses(10), state(draws=d))
        case(f"herb-logout-{season}", [SETUP, interact(herb, "pick", scenery(herb))] + pulses(1)
             + [dict(op="logout", player=0)] + pulses(9), state(draws=d))
    case("herb-no-draws", [SETUP, interact(21671, "pick", scenery(21671))] + pulses(4))

    # The gates: SorceressGardenObject's "open", below, at and above the level.
    for season, (gate, level) in GATES.items():
        for have in sorted({max(1, level - 1), level, 99}):
            case(f"gate-{season}-{have}", [SETUP, option("scenery", gate, "open", scenery(gate, (2900, 5460, 0)))],
                 state([player(static={str(THIEVING): have})]))
    case("gate-unregistered", [SETUP, option("scenery", 21710, "open", scenery(21710))])

    # The apprentice's "teleport" and the ladder's "climb-up".
    for spoken in (False, True):
        for req in (False, True):
            case(f"apprentice-teleport-{spoken}-{req}",
                 [SETUP, option("npc", APPRENTICE, "teleport", [APPRENTICE, 3320, 3138, 0])] + pulses(5),
                 state([player(apprentice=spoken, requirement=req)]))
    case("apprentice-inactive", [SETUP, option("npc", APPRENTICE, "teleport", [APPRENTICE, 3320, 3138, 0]),
                                 set_player(active=False)] + pulses(4), state([player(apprentice=True, requirement=True)]))
    case("ladder-climb-up", [SETUP, option("scenery", 21781, "climb-up", scenery(21781, (3322, 3139, 0)))])

    # The apprentice's dialogue, every path.
    def apprentice(name, buttons, spoken=False, req=True, extra=0):
        ops = [SETUP, talk(APPRENTICE)] + [dialogue(b) for b in buttons] + pulses(extra)
        case(f"apprentice-{name}", ops, state([player(apprentice=spoken, requirement=req)]))
    apprentice("spoken", [1, 1, 1], spoken=True, extra=5)
    apprentice("spoken-no-req", [1, 1], spoken=True, req=False)
    apprentice("blast", [1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1])
    apprentice("upsides-shouldnt", [1, 1, 1, 1, 3, 1, 1, 1, 1, 2, 1])
    apprentice("garden-nice", [1, 1, 1, 1, 3, 1, 1, 1, 1, 3] + [1] * 13 + [3, 1, 1])
    apprentice("garden-cast", [1, 1, 1, 1, 3, 1, 1, 1, 1, 3] + [1] * 13 + [2] + [1] * 5, extra=5)
    apprentice("garden-cast-no-req", [1, 1, 1, 1, 3, 1, 1, 1, 1, 3] + [1] * 13 + [2] + [1] * 5, req=False)
    apprentice("key-open", [])
    case("apprentice-key", [SETUP, open_(APPRENTICE, []), dialogue(1)])

    # Sq'irk juice: the pestle with each fruit, without a glass, without enough fruit, with enough.
    for season, fruit in FRUITS.items():
        n = AMOUNTS[season]
        case(f"juice-no-glass-{season}", [SETUP, use(fruit), dialogue(), dialogue()],
             state([player(inventory={str(fruit): n})]))
        case(f"juice-few-{season}", [SETUP, use(fruit), dialogue(), dialogue(), dialogue()],
             state([player(inventory={str(fruit): n - 1, str(GLASS): 1})]))
        case(f"juice-{season}", [SETUP, use(fruit), dialogue()],
             state([player(inventory={str(fruit): n + 1, str(GLASS): 2})]))
    case("juice-other-item", [SETUP, use(1925)], state([player(inventory={"1925": 1, str(GLASS): 1})]))
    case("juice-unregistered", [use(10844)], state([player(inventory={"10844": 5, str(GLASS): 1})]))
    # SqirkMakingDialogue by key.
    case("sqirk-dialogue-0", [SETUP, open_(SQIRK_DIALOGUE, [0]), dialogue(), dialogue()])
    case("sqirk-dialogue-1", [SETUP, open_(SQIRK_DIALOGUE, [1, 10846]), dialogue(), dialogue(), dialogue()])
    case("sqirk-dialogue-1-unknown", [SETUP, open_(SQIRK_DIALOGUE, [1, 995]), dialogue(), dialogue()])
    case("sqirk-dialogue-key", [SETUP, open_(SQIRK_DIALOGUE, []), dialogue()])
    case("sqirk-dialogue-cast", [SETUP, open_(SQIRK_DIALOGUE, ["x"])])
    case("sqirk-dialogue-short", [SETUP, open_(SQIRK_DIALOGUE, [1])])

    # Osman: the sq'irk talk at stages 0 and 100.
    def osman(name, buttons, stage=0, **p):
        case(f"osman-{name}", [SETUP, talk(OSMAN)] + [dialogue(b) for b in buttons],
             state([player(questStage=stage, **p)]))
    for stage in (0, 100):
        osman(f"where-{stage}", [1, 2] + [1] * 9 + [2, 1, 1], stage)
        osman(f"why-{stage}", [1, 3, 1, 3, 1, 1], stage)
        osman(f"squeeze-{stage}", [1, 4, 1, 3, 2, 1, 1], stage)
        osman(f"reward-{stage}", [1, 5, 1, 1, 1, 1, 1, 3, 2, 1, 1], stage)
        osman(f"good-{stage}", [1, 6, 1, 1, 1, 1, 1, 3, 2, 1, 1], stage)
    osman("fruit-how", [1, 1, 1, 1, 2, 1, 1, 3, 2, 1], 0, inventory={"10844": 3})
    osman("fruit-yourself", [1, 1, 1, 1, 3, 1, 1, 3, 1, 1], 100, inventory={"10845": 1})
    osman("juice", [1, 1, 1, 1, 1], 0, inventory={"10848": 2, "10851": 1, "10849": 3, "10850": 1, "10844": 2})
    osman("juice-one", [1, 1, 1, 1], 100, inventory={"10851": 1})
    osman("closed", [1, 1, 1, 1, 1, 1, 1], 100, inventory={"10849": 1})
    case("osman-key", [SETUP, open_(OSMAN, []), dialogue()], state([player()]))
    case("osman-5282", [SETUP, talk(5282), dialogue(), dialogue(2), dialogue()], state([player(questStage=100)]))
    # Osman at the quest's stages.
    osman("stage10-first", [1, 1, 2] + [1] * 7 + [2, 1, 1, 1, 1, 4, 1, 1], 10)
    osman("stage10-second", [1, 1, 3, 1, 1, 1, 1, 2, 1, 1], 10)
    osman("stage10-second-first", [1, 1, 3, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4, 1, 1], 10)
    osman("stage10-explain-again", [1, 1, 2] + [1] * 7 + [2, 1, 1, 1, 1, 4, 1, 1], 10)
    osman("stage10-explain-first", [1, 1, 2] + [1] * 7 + [2, 2] + [1] * 8 + [4, 1, 1], 10)
    osman("stage10-explain-done", [1, 1, 2] + [1] * 7 + [2, 4, 1, 1, 1], 10)
    osman("stage10-explain-second", [1, 1, 2] + [1] * 7 + [2, 3, 1, 1, 1, 2, 3, 1, 1], 10)
    osman("stage10-second-done", [1, 1, 3, 1, 1, 1, 1, 4, 1, 1, 1], 10)
    osman("stage20-nothing", [1, 1, 1, 1, 1], 20)
    osman("stage20-print", [1, 1, 1, 1], 20, inventory={"2423": 1})
    osman("stage20-both", [1, 1, 1, 1, 1], 20, inventory={"2423": 1, "2349": 1})
    osman("stage20-bar", [1, 1, 1, 1], 20, inventory={"2349": 1})
    osman("stage30-none", [1] * 8, 30)
    osman("stage30-all", [1] * 9, 30, inventory={"2419": 1, "1013": 1, "2424": 1, "954": 1})
    osman("stage30-some", [1] * 8, 30, inventory={"2419": 1, "2424": 1})
    for stage in (40, 50, 60, 5):
        osman(f"stage{stage}", [1, 1], stage)
    case("osman-stage-changes", [SETUP, talk(OSMAN), dialogue(), set_player(questStage=100), dialogue(), dialogue()],
         state([player(questStage=60)]))

    # The sorceress.
    def sorceress(name, buttons, extra=0, **p):
        case(f"sorceress-{name}", [SETUP, talk(SORCERESS)] + [dialogue(b) for b in buttons] + pulses(extra),
             state([player(**p)]))
    sorceress("business", [1, 2, 1, 1, 1], 3)
    sorceress("kill", [1, 3, 1, 1], 3)
    sorceress("sqirks", [1, 4, 1, 1, 1, 1, 1, 1])
    sorceress("passing", [1, 5, 1, 1])
    case("sorceress-inactive", [SETUP, talk(SORCERESS), dialogue(), dialogue(3), dialogue(), dialogue(),
                                set_player(active=False)] + pulses(3))

    # Del Monty.
    case("del-monty", [SETUP, talk(DEL_MONTY), dialogue(), dialogue(), dialogue()])
    case("del-monty-key", [SETUP, open_(DEL_MONTY, []), dialogue()])

    # The elementals: construction, configure and the respawn of every id, and one outside the table.
    for npc in ELEMENTALS + [5559]:
        case(f"elemental-{npc}", [dict(op="elemental", id=npc, at=[2905, 5460, 0]), dict(op="respawn")])
    case("elemental-no-location", [dict(op="elemental", id=5533, at=None), dict(op="respawn")])

    # canTeleport: each direction, the player ahead (0 to 4 tiles), behind, beside.
    at = [2910, 5460, 0]
    offsets = {"EAST": (1, 0), "WEST": (-1, 0), "NORTH": (0, 1), "SOUTH": (0, -1)}
    ops = [dict(op="elemental", id=5537, at=at)]
    for direction in ["EAST", "WEST", "NORTH", "SOUTH", "NORTH_EAST", None]:
        ops.append(dict(op="place", at=at, direction=direction))
        for dx, dy in [(0, 0), (1, 0), (3, 0), (4, 0), (-1, 0), (0, 1), (0, 3), (0, 4), (0, -1), (-3, 0), (0, -3),
                       (1, 1), (2, -1)]:
            ops.append(set_player(location=[at[0] + dx, at[1] + dy, 0]))
            ops.append(dict(op="canTeleport", player=0))
    case("can-teleport", ops)

    # The tick: the local players, each filter, then the teleport pulse.
    def tick(name, players, extra=8, direction="EAST", local=None):
        ops = [dict(op="elemental", id=5537, at=at), dict(op="place", at=at, direction=direction), dict(op="tick")]
        ops += pulses(extra)
        case(f"tick-{name}", ops, state(players, local=list(range(len(players))) if local is None else local))
    ahead = [at[0] + 2, at[1], 0]
    tick("spotted", [player(location=ahead)])
    tick("inactive", [player(location=ahead, active=False)], 0)
    tick("locked", [player(location=ahead, locked=True)], 0)
    tick("dead", [player(location=ahead, dead=True)], 0)
    tick("behind", [player(location=[at[0] - 2, at[1], 0])], 0)
    tick("clipped", [player(location=ahead, clipped=False)], 0)
    tick("none", [], 0)
    tick("two", [player(location=ahead), player(location=[at[0] + 3, at[1], 0])])
    tick("mixed", [player(location=ahead, locked=True), player(location=[at[0] + 1, at[1], 0])])
    tick("not-local", [player(location=ahead)], 0, local=[])
    tick("north", [player(location=[at[0], at[1] + 3, 0])], 8, "NORTH")
    tick("logged-out", [player(location=ahead)], 0)
    cases[-1]["ops"] += [set_player(active=False)] + pulses(2)
    ops = [dict(op="elemental", id=5550, at=at), dict(op="place", at=at, direction="WEST"), dict(op="tick"),
           dict(op="tick")] + pulses(3) + [set_player(locked=True), dict(op="tick")] + pulses(5)
    case("tick-repeat", ops, state([player(location=[at[0] - 1, at[1], 0])], local=[0]))
    for npc, spot in [(5540, [2916, 5473, 0]), (5549, [2910, 5476, 0]), (5555, [2907, 5470, 0])]:
        ops = [dict(op="elemental", id=npc, at=at), dict(op="place", at=at, direction="SOUTH"), dict(op="tick")] + pulses(8)
        case(f"tick-respawn-{npc}", ops, state([player(location=[at[0], at[1] - 1, 0])], local=[0]))
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
