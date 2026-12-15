"""Designed corpus for Vinesweeper (Winkin's Farm)."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


BX, BY = 1616, 4688  # chunk (2, 2) of region 6473
FARM = [BX + 3, BY + 3, 0]
SPADE, FLAG, ROOT, COINS = 952, 12625, 12624, 995
HOLES = [29476, 29477, 29478]
NUMBERS = list(range(29447, 29456))
DEAD, FLAGGED = 29456, 29457
RABBITS, FARMERS = [7125, 7126, 7127], [7128, 7129, 7130]
WINKIN, BLINKIN = 7132, 7131
NAMES = {"5322": "Tomato seed", "5320": "Sweetcorn seed", "5295": "Ranarr seed", "12625": "Flag", "6470": "Compost potion(4)"}
STACKABLE = [COINS, FLAG, ROOT, 5322, 5320, 5295, 5317]


def k(x, y, z=0):
    return f"{x},{y},{z}"


def player(loc=None, inv=(), attrs=None, farming=1, **kw):
    slots = [None] * 28
    for i, item in enumerate(inv):
        slots[i] = list(item) if item else None
    p = dict(loc=list(loc or FARM), inv=slots, attrs=dict(attrs or {}), static={"19": farming})
    p.update(kw)
    return p


def npc(id, loc, **kw):
    n = dict(id=id, loc=list(loc), spawn=list(loc))
    n.update(kw)
    return n


def holes(w, h, x0=BX, y0=BY, id=HOLES[0]):
    """A w x h block of holes (the map's own objects too)."""
    field = {k(x0 + dx, y0 + dy): id for dx in range(w) for dy in range(h)}
    return field


def state(players=None, npcs=None, field=None, statics=None, seeds=(), draws=(), local=None, ticks=100, seed=7):
    field = dict(field or {})
    return dict(players=players or {"a": player()}, npcs=npcs or {}, field=field,
                statics=dict(statics if statics is not None else field), seeds=[list(s) for s in seeds],
                draws=list(draws), local=local or {}, ticks=ticks, shuffleSeed=seed, names=NAMES, stackable=STACKABLE)


def o(op, **kw):
    return dict(op=op, **kw)


INIT = o("init")


def at(dx, dy):
    return [BX + dx, BY + dy, 0]


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("init", [INIT])

    # The area.
    for pts in (None, 0, 250):
        attrs = {} if pts is None else {"vinesweeper:points": pts}
        case(f"enter-{pts}", [INIT, o("enter")], players={"a": player(attrs=attrs)})
    for inv in ((), ((FLAG, 4),), ((ROOT, 3),), ((FLAG, 10), (ROOT, 2), (COINS, 5))):
        for logout in (False, True):
            case(f"leave-{len(inv)}-{logout}", [INIT, o("leave", logout=logout)], players={"a": player(inv=inv)})

    # The portal home: the default tile, Entrana with and without arms.
    case("portal-default", [INIT, o("handle", type="SCENERY", id=29534, option="enter", at=at(0, 0))])
    for armed in (False, True):
        case(f"portal-entrana-{armed}", [INIT, o("handle", type="SCENERY", id=29534, option="enter", at=at(0, 0))],
             players={"a": player(attrs={"vinesweeper:return-tele:x": 2834, "vinesweeper:return-tele:y": 3335}, armed=armed)})
    case("portal-lumbridge", [INIT, o("handle", type="SCENERY", id=29534, option="enter", at=at(0, 0))],
         players={"a": player(attrs={"vinesweeper:return-tele:x": 3227, "vinesweeper:return-tele:y": 3218})})

    for sign in (29461, 29462, 29463, 29464):
        case(f"sign-{sign}", [INIT, o("handle", type="SCENERY", id=sign, option="read", at=at(1, 1))])

    # Digging: no spade; a seed (points floored at 0); counts; the flood.
    field = holes(5, 5)
    case("dig-no-spade", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(2, 2))], field=field)
    for pts in (5, 25):
        case(f"dig-seed-{pts}", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(2, 2))],
             field=field, seeds=[at(2, 2)], players={"a": player(inv=((SPADE, 1),), attrs={"vinesweeper:points": pts})},
             npcs={"f1": npc(7128, at(6, 6)), "r1": npc(7125, at(0, 6))}, local={"npcs": ["f1", "r1"]})
    for n in (1, 2, 3, 8):
        seeds = [at(2 + dx, 2 + dy) for dx, dy in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)][:n]]
        case(f"dig-count-{n}", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(2, 2))],
             field=field, seeds=seeds, players={"a": player(inv=((SPADE, 1),))})
    case("dig-flood", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(0, 0))],
         field=field, seeds=[at(4, 4)], players={"a": player(inv=((SPADE, 1),))})
    mixed = dict(field)
    mixed[k(BX + 1, BY + 1)] = HOLES[1]
    mixed[k(BX + 2, BY + 1)] = HOLES[2]
    mixed[k(BX + 1, BY + 2)] = FLAGGED
    case("dig-flood-mixed", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(0, 0))],
         field=mixed, seeds=[at(3, 3)], players={"a": player(inv=((SPADE, 1),))})
    case("spade-on-hole", [INIT, o("use", used=SPADE, id=HOLES[0], at=at(2, 2))], field=field, seeds=[at(2, 3)])
    case("spade-on-sign", [INIT, o("use", used=SPADE, id=29461, at=at(2, 2))])

    # Flags.
    local = {"npcs": ["f1", "f2", "r1", "w1"]}
    npcs = {"f1": npc(7128, at(6, 6)), "f2": npc(7130, at(0, 7)), "r1": npc(7126, at(7, 0)), "w1": npc(7128, at(7, 7), plain=True)}
    case("flag-none", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="flag", at=at(2, 2))], field=field)
    case("flag-plant", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="flag", at=at(2, 2)), o("pulse", index=0),
                        o("pulse", index=0)],
         field=field, players={"a": player(loc=at(2, 3), inv=((FLAG, 3),))}, npcs=npcs, local=local)
    case("flag-standing", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="flag", at=at(2, 2)),
                           o("pulse", index=0), o("pulse", index=0), o("pulse", index=1)],
         field=field, players={"a": player(loc=at(2, 2), inv=((FLAG, 1),))}, npcs=npcs, local=local)
    case("flag-standing-none", [INIT, o("handle", type="SCENERY", id=HOLES[0], option="flag", at=at(2, 2)),
                                o("pulse", index=0), o("pulse", index=0)], field=field, players={"a": player(loc=at(2, 2))})
    case("flag-use", [INIT, o("use", used=FLAG, id=HOLES[1], at=at(2, 2)), o("pulse", index=0)],
         field=holes(5, 5, id=HOLES[1]), players={"a": player(inv=((FLAG, 1),))}, npcs=npcs, local=local)
    case("flag-twice", [INIT, o("use", used=FLAG, id=HOLES[0], at=at(2, 2)), o("pulse", index=0),
                        o("use", used=FLAG, id=HOLES[0], at=at(2, 2)), o("pulse", index=1)],
         field=field, players={"a": player(inv=((FLAG, 2),))}, npcs=npcs, local=local)

    # Inspect: every draw, on a seed and not.
    for d in range(8):
        for seed in (False, True):
            case(f"inspect-{d}-{seed}", [INIT, o("handle", type="SCENERY", id=HOLES[2], option="inspect", at=at(1, 1)),
                                         o("pulse", index=0)],
                 field=holes(3, 3, id=HOLES[2]), seeds=[at(1, 1)] if seed else [], draws=[d])

    # The farmers and the rabbits.
    case("winkin-talk", [INIT, o("handle", type="NPC", npc="w", option="talk-to")], npcs={"w": npc(WINKIN, at(0, 0))})
    case("winkin-trade", [INIT, o("handle", type="NPC", npc="w", option="trade")], npcs={"w": npc(WINKIN, at(0, 0))})
    case("winkin-flags", [INIT, o("handle", type="NPC", npc="w", option="buy flags")], npcs={"w": npc(WINKIN, at(0, 0))})
    for opt in ("talk-to", "buy-flags", "buy-roots"):
        case(f"blinkin-{opt}", [INIT, o("handle", type="NPC", npc="b", option=opt)], npcs={"b": npc(BLINKIN, at(0, 0))})
    rabbit = {"r": npc(7127, at(4, 4))}
    case("feed", [INIT, o("handle", type="NPC", npc="r", option="feed"), o("pulse", index=0)],
         npcs=rabbit, players={"a": player(inv=((ROOT, 2),))})
    case("feed-no-root", [INIT, o("handle", type="NPC", npc="r", option="feed")], npcs=rabbit)
    case("feed-invisible", [INIT, o("handle", type="NPC", npc="r", option="feed")],
         npcs={"r": npc(7127, at(4, 4), invisible=True)}, players={"a": player(inv=((ROOT, 2),))})
    case("feed-dead", [INIT, o("handle", type="NPC", npc="r", option="feed")],
         npcs={"r": npc(7127, at(4, 4), dead=True)}, players={"a": player(inv=((ROOT, 2),))})
    for until in (100, 101):
        case(f"feed-respawning-{until}", [INIT, o("handle", type="NPC", npc="r", option="feed")],
             npcs={"r": npc(7127, at(4, 4), attrs={"dead": until})}, players={"a": player(inv=((ROOT, 2),))})
    case("root-on-rabbit", [INIT, o("use", used=ROOT, npc="r"), o("pulse", index=0)],
         npcs={"r": npc(7125, at(4, 4))}, players={"a": player(inv=((ROOT, 1),))})

    # The reward shop.
    def shop(name, ops, pts=1000, farming=1, inv=()):
        case(name, [INIT] + ops, players={"a": player(attrs={"vinesweeper:points": pts}, farming=farming, inv=inv)})
    shop("shop-xp-open", [o("iface", opcode=155, button=53)])
    for lvl in (1, 20, 39, 40, 99):
        shop(f"shop-xp-{lvl}", [o("iface", opcode=155, button=72)], pts=777, farming=lvl)
    shop("shop-xp-none", [o("iface", opcode=155, button=72)], pts=0)
    shop("shop-xp-deny", [o("iface", opcode=155, button=73)])
    for b in (18, 24, 46, 47, 0):
        shop(f"shop-value-{b}", [o("iface", opcode=155, button=b)])
    for op_, n in ((196, 1), (124, 5), (199, 10)):
        for pts in (49, 50, 51, 1000):
            shop(f"shop-buy{n}-{pts}", [o("iface", opcode=op_, button=18)], pts=pts * n // 5 if n > 1 else pts // 5 + 1)
    shop("shop-buy-equal", [o("iface", opcode=196, button=18)], pts=10)
    shop("shop-buy-flag", [o("iface", opcode=124, button=46)], pts=1000)
    shop("shop-buy-full", [o("iface", opcode=196, button=24)], pts=5000, inv=[(1, 1)] * 28)
    shop("shop-buy-unknown", [o("iface", opcode=196, button=99)])
    shop("shop-buyx", [o("iface", opcode=234, button=19), o("input", value=3)])
    shop("shop-buyx-zero", [o("iface", opcode=234, button=19), o("input", value=0)])
    shop("shop-buyx-negative", [o("iface", opcode=234, button=19), o("input", value=-2)])
    shop("shop-other-opcode", [o("iface", opcode=9, button=18)])

    # populateSeeds over larger fields (the shuffle seeded per case).
    big = holes(8, 8)
    big.update(holes(8, 8, x0=BX + 8))
    for seed in (1, 2, 3):
        case(f"populate-{seed}", [INIT, o("populate")], field=big, seed=seed)
    case("populate-enough", [INIT], field=big, seeds=[at(i % 8, i // 8) for i in range(20)])
    case("populate-some", [INIT], field=big, seeds=[at(0, 0), at(1, 1), at(9, 9)])
    barren = {k(BX + 24 + x, BY + y): NUMBERS[0] for x in range(3) for y in range(2)}
    barren.update(big)
    statics = dict(big)
    statics.update({k(BX + 24 + x, BY + y): HOLES[x % 3] for x in range(3) for y in range(2)})
    case("populate-barren", [INIT], field=barren, statics=statics)
    partly = dict(barren)
    partly[k(BX + 26, BY + 1)] = HOLES[0]
    case("populate-not-barren", [INIT], field=partly, statics=statics)
    case("populate-small", [INIT], field=holes(2, 3))

    # VinesweeperNPC: destinations and ticks.
    d3 = {"a": player(inv=((FLAG, 3),), farming=10), "b": player(farming=50)}
    hole_field = holes(5, 5)
    flagged = dict(hole_field)
    flagged[k(BX + 2, BY + 2)] = FLAGGED
    farmer = {"f1": npc(7129, at(2, 2)), "f2": npc(7128, at(4, 4)), "r1": npc(7125, at(0, 4))}
    plant = [o("use", used=FLAG, id=HOLES[0], at=at(2, 2)), o("pulse", index=0)]
    case("dest-sort", [INIT, o("use", used=FLAG, id=HOLES[0], at=at(4, 0)), o("pulse", index=0),
                       o("use", used=FLAG, id=HOLES[0], at=at(1, 1)), o("pulse", index=1),
                       o("dest", npc="f2"), o("dest", npc="r1"), o("dest", npc="f1")],
         field=hole_field, players=d3, npcs=farmer, local={"npcs": ["f1", "f2", "r1"]})
    case("dest-none", [INIT, o("dest", npc="f1")], npcs=farmer)
    for seeded in (False, True):
        case(f"farmer-flag-{seeded}",
             [INIT] + plant + [o("npcTick", npc="f1")] + [o("pulse", index=1)] * 6,
             field=hole_field, statics=hole_field, players=d3, npcs=farmer, seeds=[at(2, 2)] if seeded else [],
             local={"npcs": ["f1", "f2", "r1"], "region": ["f1", "f2", "r1"], "players": ["a", "b"]}, draws=[17, 3])
    case("farmer-dead-plant",
         [INIT, o("handle", type="SCENERY", id=HOLES[0], option="dig", at=at(2, 2)), o("npcTick", npc="f1")]
         + [o("pulse", index=0)] * 5,
         field=hole_field, players={"a": player(inv=((SPADE, 1),))}, npcs=farmer, seeds=[at(2, 2), at(3, 3)],
         local={"npcs": ["f1", "f2"], "region": ["f1", "f2"]})
    for seeded in (False, True):
        case(f"rabbit-{seeded}", [INIT] + plant + [o("set", npc="r1", key="loc", value=at(2, 2)), o("npcTick", npc="r1"),
                                                   o("dest", npc="f2")],
             field=hole_field, players=d3, npcs=farmer, seeds=[at(2, 2)] if seeded else [],
             local={"npcs": ["f1", "f2", "r1"], "region": ["f1", "f2", "r1"]})
    case("tick-locked", [INIT] + plant + [o("set", npc="f1", key="movementLocked", value=True), o("npcTick", npc="f1")],
         field=hole_field, players=d3, npcs=farmer, local={"npcs": ["f1"], "region": ["f1"]})
    case("tick-interaction-locked", [INIT] + plant + [o("set", npc="f1", key="interactionLocked", value=True),
                                                      o("npcTick", npc="f1")],
         field=hole_field, players=d3, npcs=farmer, local={"npcs": ["f1"], "region": ["f1"]})
    case("tick-elsewhere", [INIT] + plant + [o("npcTick", npc="f2")],
         field=hole_field, players=d3, npcs=farmer, local={"npcs": ["f1", "f2"], "region": ["f1", "f2"]})
    case("tick-no-scenery", [INIT] + plant + [o("set", key="field", value={}), o("npcTick", npc="f1")],
         field=hole_field, players=d3, npcs=farmer, local={"npcs": ["f1"], "region": ["f1"]})
    case("tick-idle", [INIT, o("npcTick", npc="f1")], npcs=farmer)

    # The leprechaun's teleport.
    lep = {"l": npc(3021, [3052, 3304, 0])}
    case("teleport", [INIT, o("teleport", npc="l")] + [o("pulse", index=0)] * 5, npcs=lep)
    case("teleport-blocked", [INIT, o("teleport", npc="l")], npcs=lep, players={"a": player(timers=["teleblock"])})

    # The dialogues.
    def talk(name, opener, buttons, inv=(), attrs=None, npcs=None):
        ops = [INIT, opener] + [o("dialogue", button=b) for b in buttons]
        case(name, ops, players={"a": player(inv=inv, attrs=attrs)}, npcs=npcs or {"w": npc(WINKIN, at(0, 0)), "b": npc(BLINKIN, at(0, 0))})
    W_ = o("handle", type="NPC", npc="w", option="talk-to")
    B_ = o("handle", type="NPC", npc="b", option="talk-to")
    talk("winkin-where", W_, [0, 0, 1, 0, 0, 0, 0, 0, 5, 0, 0])
    talk("winkin-spade", W_, [0, 0, 3, 0, 0, 1, 0], inv=((COINS, 10),))
    talk("winkin-spade-poor", W_, [0, 0, 3, 0, 0, 1, 0], inv=((COINS, 4),))
    talk("winkin-spade-full", W_, [0, 0, 3, 0, 0, 1, 0], inv=[(COINS, 5)] + [(1, 1)] * 27)
    talk("winkin-spade-no", W_, [0, 0, 3, 0, 0, 2, 0])
    talk("winkin-trade", W_, [0, 0, 4, 0, 0])
    talk("winkin-flags-stored", W_, [0, 0, 2, 0, 0, 0, 0])
    talk("winkin-flags-stored-full", W_, [0, 0, 2, 0, 0], inv=[(1, 1)] * 28)
    for flags, coins, choice in ((0, 5000, 1), (4, 3000, 1), (4, 2999, 1), (4, 3000, 2), (10, 0, 1), (12, 0, 1)):
        inv = [(FLAG, flags)] if flags else []
        if coins:
            inv.append((COINS, coins))
        talk(f"winkin-flags-{flags}-{coins}-{choice}", W_, [0, 0, 2, 0, 0, 0, choice, 0, 0],
             inv=inv, attrs={"vinesweeper:stored-flags": 0})
    talk("blinkin-place", B_, [0, 0, 1] + [0] * 10)
    talk("blinkin-winkin", B_, [0, 0, 3] + [0] * 8)
    talk("blinkin-flags", B_, [0, 0, 2, 0, 0, 0, 1, 0], inv=[(COINS, 5000)], attrs={"vinesweeper:stored-flags": 0})
    talk("blinkin-flags-2", B_, [0, 0, 2, 0, 0, 0, 1, 0], inv=[(COINS, 5000)], attrs={"vinesweeper:stored-flags": 2})
    for value, coins in ((5, 100), (10, 100), (11, 100), (0, 100), (-1, 100), (3, 30)):
        case(f"blinkin-roots-{value}-{coins}",
             [INIT, o("handle", type="NPC", npc="b", option="buy-roots"), o("dialogue"), o("dialogue"), o("dialogue"),
              o("input", value=value), o("dialogue")],
             players={"a": player(inv=[(COINS, coins)])}, npcs={"b": npc(BLINKIN, at(0, 0))})
    case("blinkin-roots-full",
         [INIT, o("handle", type="NPC", npc="b", option="buy-roots"), o("dialogue"), o("dialogue"), o("dialogue"),
          o("input", value=2)],
         players={"a": player(inv=[(COINS, 100)] + [(1, 1)] * 27)}, npcs={"b": npc(BLINKIN, at(0, 0))})

    return cases
