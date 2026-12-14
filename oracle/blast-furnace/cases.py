"""Designed corpus for the Blast Furnace."""
import copy


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


SCENERY = {
    "1943,4967,0": 9101, "1943,4966,0": 9101, "1943,4965,0": 9101,
    "1944,4965,0": 9106, "1944,4967,0": 9102, "1945,4965,0": 9107, "1945,4967,0": 9104, "1945,4966,0": 9108,
    "1943,4961,0": 9116, "1947,4961,0": 9120, "1948,4963,0": 9085,
    "1950,4961,0": 9090, "1947,4966,0": 9097,
}

INSIDE = [1940, 4958, 0]
OUTSIDE = [2931, 10197, 0]


def player(uid=1, loc=None, static=None, levels=None, inv=(), equip=(), energy=100.0, max_lp=10, timer=False, varbits=None):
    slots = [None] * 28
    for i, item in enumerate(inv):
        slots[i] = list(item) if item else None
    return dict(uid=uid, loc=list(loc or INSIDE), static={str(k): v for k, v in (static or {13: 60}).items()},
                levels={str(k): v for k, v in (levels or {2: 30, 16: 31, 11: 30, 12: 30}).items()}, inv=slots,
                equip=list(equip), energy=energy, maxLp=max_lp, timer=timer,
                varbits={str(k): v for k, v in (varbits or {}).items()})


def state(players=None, random=(), ticks=0, scenery=None, stackable=(995, 453, 436, 438, 440, 442, 444, 447, 449, 451)):
    return dict(players=players or {"a": player()}, random=list(random), ticks=ticks,
                scenery=copy.deepcopy(scenery if scenery is not None else SCENERY), stackable=list(stackable))


def o(op, **kw):
    return dict(op=op, **kw)


INIT = o("init")
ORES = [436, 438, 440, 442, 444, 447, 449, 451, 453]
BARS = ["BRONZE", "BLURITE", "IRON", "SILVER", "STEEL", "GOLD", "MITHRIL", "ADAMANT", "RUNITE"]


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    # Registration and the pure helpers.
    case("init", [INIT])
    case("fees", [o("fee", charos=c, level=lv) for c in (False, True) for lv in (1, 59, 60, 99)])
    case("bar-for", [o("barFor", id=i, coal=coal, level=lv) for i in ORES + [668, 1, -1] for coal, lv in ((0, 99), (1, 29), (1, 30), (5, 99))])
    case("needed-coal", [o("neededCoal", bar=b) for b in BARS])
    case("npc-for", [o("npcFor", id=i) for i in ORES + [668, 0, -1]])

    # BFOreContainer.
    case("c-empty", [o("c.has"), o("c.total"), o("c.amounts"), o("c.json"), o("c.index", id=436), o("c.amount", id=453)]
         + [o("c.space", id=i, level=99) for i in ORES])
    case("c-coal", [o("c.addCoal", amount=100), o("c.addCoal", amount=200), o("c.addOre", id=453, amount=5), o("c.space", id=453, level=1),
                    o("c.amount", id=453), o("c.json")])
    for ore in ORES[:-1]:
        case(f"c-add-{ore}", [o("c.addOre", id=ore, amount=10), o("c.space", id=ore, level=99), o("c.addOre", id=ore, amount=30),
                              o("c.amount", id=ore), o("c.amounts"), o("c.has"), o("c.json")])
    case("c-add-zero", [o("c.addOre", id=440, amount=0), o("c.json")])
    case("c-add-unknown", [o("c.addOre", id=1, amount=2)])
    case("c-space-unknown", [o("c.space", id=668, level=99), o("c.space", id=1, level=99)])
    case("c-bronze-56", [o("c.addOre", id=436, amount=28), o("c.space", id=438, level=99), o("c.addOre", id=438, amount=28),
                         o("c.amount", id=438), o("c.index", id=438), o("c.json"), o("c.convert", level=99), o("c.json")])
    case("c-bronze-alone", [o("c.addOre", id=436, amount=3), o("c.convert", level=99), o("c.json"), o("c.addOre", id=438, amount=1),
                            o("c.convert", level=99), o("c.json")])
    case("c-tin-first", [o("c.addOre", id=438, amount=2), o("c.addOre", id=436, amount=3), o("c.convert", level=1), o("c.json")])
    case("c-steel", [o("c.addOre", id=440, amount=5), o("c.addCoal", amount=3), o("c.convert", level=30), o("c.json"),
                     o("c.convert", level=99), o("c.json")])
    case("c-steel-low", [o("c.addOre", id=440, amount=4), o("c.addCoal", amount=10), o("c.convert", level=29), o("c.json")])
    case("c-mixed", [o("c.addOre", id=447, amount=3), o("c.addOre", id=449, amount=2), o("c.addOre", id=451, amount=2), o("c.addOre", id=444, amount=2),
                     o("c.addOre", id=442, amount=1), o("c.addCoal", amount=9), o("c.convert", level=99), o("c.json"),
                     o("c.addCoal", amount=50), o("c.convert", level=99), o("c.json"), o("c.total")])
    case("c-bar-limit", [o("c.addOre", id=444, amount=28), o("c.convert", level=99), o("c.space", id=444, level=99), o("c.addOre", id=444, amount=5),
                         o("c.convert", level=99), o("c.json")])
    case("c-take", [o("c.addOre", id=442, amount=6), o("c.convert", level=99), o("c.take", bar="SILVER", amount=2), o("c.take", bar="SILVER", amount=10),
                    o("c.take", bar="SILVER", amount=1), o("c.take", bar="GOLD", amount=0), o("c.total")])
    case("c-from-json", [o("c.fromJson", data={"ores": ["440", "x", None] + ["-1"] * 53, "bars": ["1", "2", "", "4", "5", "6", "7", "8", "9"], "coal": "12"}),
                         o("c.space", id=440, level=99), o("c.amounts")])
    case("c-from-json-missing", [o("c.fromJson", data={"ores": ["440"] * 56}), o("c.fromJson", data={"bars": ["1"] * 9})])
    case("c-from-json-coal", [o("c.fromJson", data={"ores": ["436"] * 28, "bars": ["0"] * 9, "coal": "x"}),
                              o("c.fromJson", data={"ores": ["436"] * 28, "bars": ["0"] * 9})])
    case("c-from-json-short", [o("c.fromJson", data={"ores": ["436"] * 3, "bars": ["0"] * 9, "coal": "1"})])

    # BlastState.
    case("s-idle", [o("s.tick", pumping=False, pedaling=False) for _ in range(3)])
    case("s-coke", [o("s.coke", amount=4), o("s.coke", amount=20), o("s.coke", amount=1)]
         + [o("s.tick", pumping=False, pedaling=False) for _ in range(12)])
    case("s-pump", [o("s.set", key="disableBreaking", value=True), o("s.coke", amount=15)]
         + [o("s.tick", pumping=True, pedaling=False) for _ in range(4)]
         + [o("s.set", key="stoveTemp", value=32), o("s.tick", pumping=True, pedaling=False), o("s.set", key="stoveTemp", value=65),
            o("s.tick", pumping=True, pedaling=False), o("s.set", key="stoveTemp", value=99), o("s.tick", pumping=True, pedaling=False),
            o("s.set", key="furnaceTemp", value=99), o("s.tick", pumping=True, pedaling=False), o("s.set", key="beltBroken", value=True),
            o("s.tick", pumping=True, pedaling=False)])
    case("s-break-pump", [o("s.tick", pumping=True, pedaling=False), o("s.tick", pumping=True, pedaling=False),
                          o("s.tick", pumping=True, pedaling=False), o("s.tick", pumping=True, pedaling=False)],
         random=[0, 1, True, 1, False, 1, True])
    case("s-break-pedal", [o("s.tick", pumping=False, pedaling=True) for _ in range(4)], random=[0, 0, 1, 0, 1, 0, 1, 1])
    case("s-force", [o("s.set", key="forceBreaking", value=True), o("s.tick", pumping=True, pedaling=True),
                     o("s.tick", pumping=True, pedaling=True), o("s.tick", pumping=True, pedaling=True)],
         random=[0, True, 0, 0, False, 0, 1, 0])
    case("s-both-broken", [o("s.set", key="potPipeBroken", value=True), o("s.set", key="pumpPipeBroken", value=True),
                           o("s.set", key="beltBroken", value=True), o("s.set", key="cogBroken", value=True),
                           o("s.tick", pumping=True, pedaling=True)])

    ores = [(436, 5), (438, 5), (440, 3), (453, 10), (1, 1), None, (444, 2), (451, 1), (453, 4)]
    # placeAllOre and the belt.
    case("place-all", [INIT, o("placeAll", id=-1, account=True)], players={"a": player(inv=ores)})
    case("place-all-low", [INIT, o("placeAll", id=-1, account=True)], players={"a": player(static={13: 15}, inv=ores)})
    case("place-all-no-skill", [INIT, o("placeAll", id=-1, account=False)], players={"a": player(static={13: 1}, inv=ores)})
    case("place-one", [INIT, o("placeAll", id=440, account=True), o("placeAll", id=440, account=True), o("use", used=453, target=9100)],
         players={"a": player(inv=ores)})
    case("place-full", [INIT, o("placeAll", id=-1, account=True), o("placeAll", id=-1, account=True)],
         players={"a": player(inv=[(447, 30), (453, 300), (436, 40), (438, 10)])}, stackable=[447, 453, 436, 438])
    case("place-nonstack", [INIT, o("placeAll", id=-1, account=True)],
         players={"a": player(inv=[(440, 1)] * 5 + [(453, 1)] * 3)}, stackable=[])
    case("belt-ride", [INIT, o("placeAll", id=-1, account=True), o("pedaler", player="b"), o("tick", ticks=2),
                       o("enter"), o("pedaler", player="b"), o("tick", ticks=4), o("pedaler", player="b"), o("tick", ticks=5),
                       o("pedaler", player="b"), o("tick", ticks=6), o("pedaler", player="b"), o("tick", ticks=8),
                       o("pedaler", player="b"), o("tick", ticks=10), o("pedaler", player="b"), o("tick", ticks=12)],
         players={"a": player(inv=[(440, 2), (453, 4)]), "b": player(uid=2, energy=50.0)}, random=[0] * 30)
    case("belt-leave", [INIT, o("enter"), o("placeAll", id=-1, account=True), o("leave"), o("pedaler", player="b"), o("tick", ticks=2),
                        o("enter"), o("save"), o("leave", logout=True)],
         players={"a": player(inv=[(440, 2)]), "b": player(uid=2)}, random=[0] * 10)
    case("save-parse", [INIT, o("enter"), o("placeAll", id=-1, account=True), o("save"), o("parse", data={}), o("save"),
                        o("parse", data={"bf-state": {"bf-ore-cont": {"ores": ["440"] * 2 + ["-1"] * 54, "bars": ["0", "0", "3"] + ["0"] * 6, "coal": "7"},
                                                      "bf-belt-ores": [{"id": "453", "amount": "4", "location": "[1942, 4965, 0]"}], "barsHot": True}}),
                        o("save"), o("enter"), o("leave"), o("parse", data={"bf-state": {"barsHot": False}}), o("save")],
         players={"a": player(inv=[(447, 2)])})
    case("parse-bad", [INIT, o("parse", data={"bf-state": {"bf-belt-ores": [{"id": "x", "amount": "1", "location": "[1, 2, 3]"}]}}),
                       o("parse", data={"bf-state": {"bf-belt-ores": [{"id": "440", "amount": "1", "location": "[1, 2]"}]}}),
                       o("parse", data={"bf-state": {"bf-belt-ores": [{"id": "440", "amount": "1", "location": "1, 2, 3"}]}}), o("save")])

    # The tick: visuals, the pumper, bars.
    case("tick-empty", [INIT, o("tick", ticks=1), o("pumper", player="a"), o("tick", ticks=2)], random=[0] * 4)
    case("tick-visuals", [INIT, o("enter"), o("furnace.set", key="potPipeBroken", value=True), o("furnace.set", key="disableBreaking", value=True),
                          o("tick", ticks=1), o("furnace.set", key="potPipeBroken", value=False), o("furnace.set", key="cogBroken", value=True),
                          o("tick", ticks=2), o("furnace.set", key="cogBroken", value=False), o("furnace.set", key="beltBroken", value=True),
                          o("furnace.set", key="pumpPipeBroken", value=True), o("tick", ticks=3), o("furnace.set", key="beltBroken", value=False),
                          o("furnace.set", key="pumpPipeBroken", value=False), o("pedaler", player="a"), o("tick", ticks=4),
                          o("furnace.set", key="stoveTemp", value=40), o("tick", ticks=5), o("furnace.set", key="stoveTemp", value=80),
                          o("tick", ticks=6), o("furnace.set", key="stoveTemp", value=10), o("tick", ticks=7)])
    case("tick-no-scenery", [INIT, o("enter"), o("tick", ticks=1)],
         scenery={k: v for k, v in SCENERY.items() if k != "1944,4967,0"})
    case("tick-pumper", [INIT, o("enter"), o("furnace.set", key="disableBreaking", value=True), o("furnace.set", key="cokeInStove", value=5),
                         o("pumper", player="a"), o("tick", ticks=2), o("pumper", player="a"), o("tick", ticks=3),
                         o("furnace.set", key="furnaceTemp", value=99), o("furnace.set", key="stoveTemp", value=80),
                         o("pumper", player="a"), o("tick", ticks=4), o("pumper", player="a"), o("tick", ticks=6)],
         random=[0, 1])
    case("tick-pumper-cold", [INIT, o("enter"), o("furnace.set", key="disableBreaking", value=True), o("pumper", player="a"), o("tick", ticks=2)])
    case("tick-bars", [INIT, o("enter"), o("enter", player="b"), o("placeAll", id=-1, account=True),
                       o("furnace.set", key="disableBreaking", value=True)]
         + [x for t in range(2, 12, 2) for x in (o("pedaler", player="b"), o("tick", ticks=t))]
         + [o("furnace.set", key="furnaceTemp", value=60), o("furnace.set", key="stoveTemp", value=60), o("tick", ticks=13),
            o("tick", ticks=14), o("set", key="varbits", value={"936": 3}), o("tick", ticks=15), o("cool"), o("tick", ticks=16),
            o("check"), o("tick", ticks=17), o("claimVarbits")],
         players={"a": player(inv=[(440, 3), (453, 6), (444, 2)]), "b": player(uid=2)})
    case("process", [INIT, o("process"), o("addToBelt", id=440, amount=2), o("process"), o("set", key="varbits", value={"936": 0}),
                     o("cool"), o("check"), o("check")], players={"a": player()})
    case("claim", [INIT, o("parse", data={"bf-state": {"bf-ore-cont": {"ores": ["-1"] * 56, "bars": ["3", "0", "2", "1", "5", "0", "0", "0", "28"], "coal": "4"}, "barsHot": False}}),
                   o("claim", bar="BRONZE", amount=1), o("claim", bar="STEEL", amount=5), o("claim", bar="GOLD", amount=1),
                   o("claim", bar="RUNITE", amount=40), o("claimVarbits")],
         players={"a": player(inv=[(1, 1)] * 20)}, stackable=[])
    case("claim-hot", [INIT, o("parse", data={"bf-state": {"bf-ore-cont": {"ores": ["-1"] * 56, "bars": ["3"] + ["0"] * 8, "coal": "0"}, "barsHot": True}}),
                       o("claim", bar="BRONZE", amount=1)])
    case("claim-full", [INIT, o("parse", data={"bf-state": {"bf-ore-cont": {"ores": ["-1"] * 56, "bars": ["3"] + ["0"] * 8, "coal": "0"}}}),
                        o("claim", bar="BRONZE", amount=1)], players={"a": player(inv=[(1, 1)] * 28)}, stackable=[])

    # The entrance and the timer.
    case("enter-furnace", [INIT, o("enterFurnace", paid=False), o("enterFurnace", paid=True), o("set", key="timer", value=True),
                           o("enterFurnace", paid=True)])
    case("timer", [INIT, o("timer"), o("set", key="loc", value=OUTSIDE), o("timer"), o("set", key="loc", value=[1958, 4975, 1]), o("timer"),
                   o("inside"), o("set", key="loc", value=[1933, 4975, 0]), o("inside")])
    for name, static, equip, timer in (("climb-60", 60, (), False), ("climb-fee", 59, (), False), ("climb-charos", 1, (4202,), False),
                                       ("climb-charosa", 1, (6465,), False), ("climb-timer", 1, (), True)):
        case(name, [INIT, o("handle", type="SCENERY", id=9084, option="climb-down")],
             players={"a": player(static={13: static}, equip=equip, timer=timer, loc=OUTSIDE)})
    for name, coins, button in (("door-pay", 3000, 1), ("door-poor", 100, 1), ("door-no", 3000, 2), ("door-twenty", 3000, 20)):
        case(name, [INIT, o("handle", type="SCENERY", id=9084, option="climb-down"), o("dialogue", stage=0, button=1),
                    o("dialogue", stage=1, button=1), o("dialogue", stage=2, button=1), o("dialogue", stage=3, button=button),
                    o("dialogue", stage=7, button=1)],
             players={"a": player(static={13: 1}, inv=[(995, coins)], loc=OUTSIDE)})
    case("climb-up", [INIT, o("handle", type="SCENERY", id=9138, option="climb-up"), o("handle", type="SCENERY", id=9138, option="climb-down")])

    # The pump and the pedals.
    case("pump", [INIT, o("handle", type="SCENERY", id=9090, option="operate"), o("arrive", pulseKind="pump"), o("pulse", kind="pump"),
                  o("pulse", kind="pump"), o("handle", type="SCENERY", id=9090, option="operate"), o("stop", kind="pump"),
                  o("dest", id=9090), o("dest", id=9097)])
    case("pump-weak", [INIT, o("handle", type="SCENERY", id=9090, option="operate")], players={"a": player(levels={2: 29})})
    case("pump-busy", [INIT, o("pumper", player="b"), o("handle", type="SCENERY", id=9090, option="operate")],
         players={"a": player(levels={2: 1}), "b": player(uid=2)})
    case("pedal", [INIT, o("handle", type="SCENERY", id=9097, option="pedal"), o("arrive", pulseKind="pedal"), o("pulse", kind="pedal"),
                   o("set", key="energy", value=0.5), o("pulse", kind="pedal")])
    case("pedal-stop", [INIT, o("handle", type="SCENERY", id=9097, option="pedal"), o("arrive", pulseKind="pedal"), o("pulse", kind="pedal"),
                        o("handle", type="SCENERY", id=9097, option="pedal"), o("stop", kind="pedal")])
    case("pedal-weak", [INIT, o("handle", type="SCENERY", id=9097, option="pedal")], players={"a": player(levels={16: 30})})

    # Coke, the stove, the sink, the belt, the gauge and the dispenser.
    case("coke", [INIT, o("handle", type="SCENERY", id=9088, option="collect"), o("set", key="inv", value=[[952, 1]] + [None] * 27),
                  o("handle", type="SCENERY", id=9088, option="collect"), o("handle", type="ITEM", id=6448, option="empty", slot=0),
                  o("handle", type="ITEM", id=6448, option="empty", slot=0)], stackable=[])
    case("coke-full", [INIT, o("handle", type="SCENERY", id=9088, option="collect")],
         players={"a": player(inv=[(952, 1)] + [(1, 1)] * 27)}, stackable=[])
    for stove in (9085, 9086, 9087):
        case(f"refuel-{stove}", [INIT, o("handle", type="SCENERY", id=stove, option="refuel"), o("set", key="inv", value=[[6448, 1]] + [None] * 27),
                                 o("handle", type="SCENERY", id=stove, option="refuel", pulseKind="refuel"), o("pulse", kind="refuel"),
                                 o("pulse", kind="refuel")], stackable=[])
    case("refuel-full", [INIT, o("furnace.set", key="cokeInStove", value=15), o("handle", type="SCENERY", id=9085, option="refuel")],
         players={"a": player(inv=[(6448, 1)])}, stackable=[])
    case("refuel-fm", [INIT, o("handle", type="SCENERY", id=9085, option="refuel")],
         players={"a": player(inv=[(6448, 1)], levels={11: 29})}, stackable=[])
    case("sink", [INIT, o("handle", type="SCENERY", id=9143, option="fill-bucket", pulseKind="sink"), o("pulse", kind="sink"),
                  o("set", key="inv", value=[[1925, 1]] + [None] * 27), o("handle", type="SCENERY", id=9143, option="fill-bucket", pulseKind="sink"),
                  o("pulse", kind="sink")], stackable=[])
    case("belt-dialogue", [INIT, o("handle", type="SCENERY", id=9100, option="put-ore-on"), o("dialogue", stage=0, button=1),
                           o("dialogue", stage=1, button=1), o("dialogue", stage=100, button=1), o("dialogue", stage=5, button=1)],
         players={"a": player(inv=[(440, 3)])})
    case("use-ores", [INIT] + [o("use", used=i, target=9100) for i in ORES] + [o("use", used=1, target=9100)],
         players={"a": player(inv=[(i, 2) for i in ORES])})
    case("gauge", [INIT, o("handle", type="SCENERY", id=9089, option="read"), o("iface.open", id=30, pulseKind="gauge"),
                   o("furnace.set", key="furnaceTemp", value=55), o("pulse", kind="gauge"), o("iface.close", id=30)])
    case("dispenser", [INIT] + [o("handle", type="SCENERY", id=d, option=opt) for d in (9093, 9094, 9095, 9096) for opt in ("search", "take")]
         + [o("iface.open", id=28)], players={"a": player(varbits={936: 3})})
    for v in (0, 1, 2, 3, 4):
        case(f"water-{v}", [INIT, o("enter"), o("enter", player="b"), o("parse", player="b", data={"bf-state": {"barsHot": True}}),
                            o("use", used=1929, target=9093)],
             players={"a": player(varbits={936: v}, inv=[(1929, 1)]), "b": player(uid=2)}, stackable=[])
    case("water-none", [INIT, o("enter"), o("use", used=1929, target=9096)], players={"a": player(varbits={936: 2}, inv=[(1929, 1)])}, stackable=[])
    for part, flag in ((9117, "potPipeBroken"), (9121, "pumpPipeBroken"), (9103, "beltBroken"), (9105, "cogBroken")):
        case(f"repair-{part}", [INIT, o("handle", type="SCENERY", id=part, option="repair"), o("furnace.set", key=flag, value=True),
                                o("handle", type="SCENERY", id=part, option="repair"), o("set", key="inv", value=[[2347, 1]] + [None] * 27),
                                o("handle", type="SCENERY", id=part, option="repair"), o("handle", type="SCENERY", id=part, option="repair")],
             stackable=[])
        case(f"repair-{part}-low", [INIT, o("handle", type="SCENERY", id=part, option="repair")], players={"a": player(levels={12: 29})})
    case("bar-buttons", [INIT, o("parse", data={"bf-state": {"bf-ore-cont": {"ores": ["-1"] * 56, "bars": ["2"] * 9, "coal": "0"}}})]
         + [o("iface.button", id=28, button=b) for b in (43, 44, 40, 41, 36, 38, 33, 35, 30, 32, 27, 29, 24, 26, 21, 23, 1)],
         players={"a": player()}, stackable=[])
    case("unregistered", [INIT, o("handle", type="SCENERY", id=9100, option="search"), o("use", used=1925, target=9093)])
    # BlastFurnaceForemanNPC: the scan's prototype and construct, then handleTickActions (the base tick, then a chat
    # one tick in 20).
    FOREMAN = o("foreman.new", id=2553, loc=[1944, 4958, 0])
    case("foreman-new", [FOREMAN])
    case("foreman-new-other", [o("foreman.new", id=1, loc=None)])
    case("foreman-chat", [FOREMAN, o("foreman.tick")], random=[0])
    case("foreman-quiet", [FOREMAN] + [o("foreman.tick")] * 3, random=[1, 19, 10])
    case("foreman-ticks", [FOREMAN] + [o("foreman.tick")] * 6, random=[5, 0, 0, 19, -1, 20])
    return cases
