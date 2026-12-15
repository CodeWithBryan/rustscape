"""Designed corpus for the dungeon entrance handlers."""
EDGEVILLE = "content.region.misthalin.edgeville.handlers.EdgevilleNodePlugin"
WILDERNESS = "content.region.wilderness.handlers.WildernessInterfacePlugin"
ROSEBUSHES = [9262, 9261, 30806]
TRAPDOOR_SHUT, TRAPDOOR_OPEN = 26933, 26934
TRAPDOOR_AT = (3097, 3468, 0)
GATES = [29319, 29320]
GATE_AT = (3103, 9917, 0)
VARROCK = "content.region.misthalin.varrock.handlers.VarrockInteractionListener"
SCENERY = 1  # IntType.SCENERY.ordinal


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(objects=None, player=(3094, 3470, 0), inventory=(), **flags):
    return dict(objects=dict(objects or {}), player=list(player), inventory=list(inventory), **flags)


def reg(cls):
    return dict(op="register", **{"class": cls})


def handle(cls, node, option, at=(3097, 3468, 0), rotation=0):
    return dict(op="handle", node=node, option=option, at=list(at), rotation=rotation, **{"class": cls})


def destination(cls, node, at=(3097, 3468, 0)):
    return dict(op="destination", node=node, at=list(at), **{"class": cls})


def button(b, component=382, opcode=155, slot=-1, item=-1):
    return dict(op="button", component=component, opcode=opcode, button=b, slot=slot, item=item)


def at(tile):
    return dict(op="at", at=list(tile))


def attribute(key, node, tile, rotation=0):
    return dict(op="attribute", key=key, node=node, at=list(tile), rotation=rotation)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register", [reg(EDGEVILLE), reg(WILDERNESS)])
    # EdgevilleNodePlugin: every registered key, and the options it does not register.
    for node in ROSEBUSHES:
        case(f"rosebush-{node}", [reg(EDGEVILLE), handle(EDGEVILLE, node, "take-seed")])
    case("climb-12265", [reg(EDGEVILLE), handle(EDGEVILLE, 12265, "climb")])
    for option in ["open", "close", "OPEN", "Close", "search"]:
        case(f"12266-{option}", [reg(EDGEVILLE), handle(EDGEVILLE, 12266, option)])
    trap = {"3097,3468,0": TRAPDOOR_SHUT}
    for option in ["open", "Open", "close", "climb-down"]:
        case(f"trapdoor-shut-{option}", [reg(EDGEVILLE), handle(EDGEVILLE, TRAPDOOR_SHUT, option, TRAPDOOR_AT, 2)],
             objects=trap)
    for option in ["close", "CLOSE", "climb-down", "Climb-down", "open"]:
        case(f"trapdoor-open-{option}", [reg(EDGEVILLE), handle(EDGEVILLE, TRAPDOOR_OPEN, option, TRAPDOOR_AT, 2)],
             objects={"3097,3468,0": TRAPDOOR_OPEN})
    case("trapdoor-open-close-down", [reg(EDGEVILLE), handle(EDGEVILLE, TRAPDOOR_SHUT, "open", TRAPDOOR_AT, 2),
                                      handle(EDGEVILLE, TRAPDOOR_OPEN, "climb-down", TRAPDOOR_AT, 2),
                                      handle(EDGEVILLE, TRAPDOOR_OPEN, "close", TRAPDOOR_AT, 2)], objects=trap)
    # The wilderness gates: south of y 9918 the warning opens, otherwise (or another option) the door walk.
    for node in GATES:
        for y in [9916, 9917, 9918, 9919]:
            for option in ["open", "Open", "close"]:
                case(f"gate-{node}-{y}-{option}", [reg(EDGEVILLE), handle(EDGEVILLE, node, option, GATE_AT)],
                     player=(3103, y, 0))
    case("unknown-id", [reg(EDGEVILLE), handle(EDGEVILLE, 1234, "open"), handle(EDGEVILLE, 0, "climb")])
    case("destination", [reg(EDGEVILLE)] + [destination(EDGEVILLE, n) for n in
                                            ROSEBUSHES + [12265, 12266, TRAPDOOR_SHUT, TRAPDOOR_OPEN] + GATES])
    # WildernessInterfacePlugin on 382: the gate set by Edgeville, then each button.
    for b in [18, 17, 0, 19, -1]:
        case(f"gate-warning-{b}", [reg(EDGEVILLE), reg(WILDERNESS), handle(EDGEVILLE, 29319, "open", GATE_AT),
                                   button(b), button(18)], player=(3103, 9917, 0))
    case("gate-warning-twice", [reg(EDGEVILLE), reg(WILDERNESS), handle(EDGEVILLE, 29320, "open", GATE_AT),
                                handle(EDGEVILLE, 29319, "open", GATE_AT), button(18), button(18)],
         player=(3103, 9915, 0))
    case("warning-nothing-set", [reg(WILDERNESS), button(18), button(17)])
    # handleDitch: the ditch's rotation and the player's side of it (WildernessDitchPlugin sets the attribute).
    ditch = (3087, 3520, 0)
    for rotation in [0, 1, 2, 3]:
        for tile in [(3087, 3519, 0), (3087, 3520, 0), (3087, 3521, 0), (3086, 3520, 0), (3088, 3520, 0),
                     (3090, 3523, 0)]:
            case(f"ditch-{rotation}-{tile[0]}-{tile[1]}", [reg(WILDERNESS), attribute("wildy_ditch", 23271, ditch, rotation),
                                                          button(18), button(18)], player=tile)
    case("ditch-before-gate", [reg(EDGEVILLE), reg(WILDERNESS), handle(EDGEVILLE, 29319, "open", GATE_AT),
                               attribute("wildy_ditch", 23271, ditch, 0), button(18), button(18), button(18)],
         player=(3103, 9917, 0))
    case("ditch-other-button", [reg(WILDERNESS), attribute("wildy_ditch", 23271, ditch, 0), button(17), button(18)],
         player=(3087, 3519, 0))
    varrock_cases(case)
    swamp_cases(case)
    taverley_cases(case)
    kalphite_cases(case)
    saniboch_cases(case)
    karamja_cases(case)
    return cases


def define(cls):
    return dict(op="define", **{"class": cls})


def interact(node, option, at=(3237, 3458, 0), kind=SCENERY, rotation=0):
    return dict(op="interact", type=kind, node=node, option=option, at=list(at), rotation=rotation)


def varrock_cases(case):
    manhole = (3237, 3458, 0)
    case("varrock-define", [define(VARROCK), define(VARROCK)])
    # The manhole: open on the closed one, close on the open one, and each option on the other (one handler).
    for node in [881, 882]:
        for option in ["open", "close", "Open", "CLOSE", "climb-down"]:
            case(f"manhole-{node}-{option}", [define(VARROCK), interact(node, option, manhole)],
                 objects={"3237,3458,0": node})
    case("manhole-open-close", [define(VARROCK), interact(881, "open", manhole), interact(882, "close", manhole)])
    case("plaque", [define(VARROCK), interact(23636, "read"), interact(23636, "open")])
    for button in [6, 1, 2, 7]:
        case(f"census-{button}", [define(VARROCK), interact(37209, "read"), dict(op="dialogueAction", button=button)])
    case("cart", [define(VARROCK), interact(23055, "search")])
    case("guidor-door", [define(VARROCK), interact(2032, "open")])
    case("drawers", [define(VARROCK), interact(17466, "open"), interact(17466, "search")])
    case("brass-door-locked", [define(VARROCK), interact(1804, "open", (3115, 3450, 0))])
    case("brass-door-key", [define(VARROCK), interact(1804, "open", (3115, 3450, 0))], inventory=[983])
    case("brass-door-other-item", [define(VARROCK), interact(1804, "open", (3115, 3450, 0))], inventory=[982, 984])
    case("bank-door", [define(VARROCK), interact(24389, "knock-at")])
    case("varrock-unregistered", [define(VARROCK), interact(1234, "open"), interact(881, "search")])
    case("varrock-before-define", [interact(881, "open")])


SWAMP = "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener"
TAVERLEY = "content.region.asgarnia.taverley.handlers.TaverleyDungeonListeners"


def swamp_cases(case):
    hole = (3169, 3172, 0)
    case("swamp-define", [define(SWAMP), define(SWAMP)])
    for rope in [False, True]:
        case(f"swamp-hole-rope-{rope}", [define(SWAMP), interact(5947, "climb-down", hole)], rope=rope)
    case("swamp-hole-other-option", [define(SWAMP), interact(5947, "climb", hole), interact(5947, "Climb-Down", hole)],
         rope=True)
    case("swamp-rope", [define(SWAMP), interact(5946, "climb", (3168, 9572, 0))])
    case("swamp-sign", [define(SWAMP), interact(15566, "read", (3169, 3175, 0))])
    store = (3201, 3168, 0)
    for free in [0, 1, 2, 3, 28]:
        case(f"swamp-tools-free-{free}", [define(SWAMP), interact(10375, "take", store)], freeSlots=free)
    case("swamp-tools-add-fails", [define(SWAMP), interact(10375, "take", store)], freeSlots=5, addSucceeds=False)
    case("swamp-tools-empty", [define(SWAMP), interact(10373, "take", store)])
    case("swamp-unregistered", [define(SWAMP), interact(5946, "climb-up"), interact(1234, "take")])


def taverley_cases(case):
    gate = (2924, 9803, 0)
    case("taverley-define", [define(TAVERLEY), define(TAVERLEY)])
    for inventory in [[], [1590], [1591], [1589, 1590]]:
        key = "-".join(map(str, inventory)) or "none"
        case(f"taverley-gate-{key}", [define(TAVERLEY), interact(2623, "open", gate)], inventory=inventory)
        for y in [9688, 9689, 9690, 9691]:
            case(f"taverley-jail-{key}-{y}", [define(TAVERLEY), interact(31838, "open", (2930, 9690, 0))],
                 inventory=inventory, player=(2930, y, 0))
    case("taverley-other-options", [define(TAVERLEY), interact(2623, "close", gate), interact(2623, "OPEN", gate)],
         inventory=[1590])


KALPHITE = "content.region.desert.handlers.KalphiteEntranceHandler"
SANIBOCH = "content.region.karamja.brimhaven.handlers.SanibochPlugin"


def use(item, node, at, amount=1, rotation=0):
    return dict(op="use", item=item, amount=amount, node=node, at=list(at), rotation=rotation)


def kalphite_cases(case):
    entrances = {3827: (3228, 3108, 0), 23609: (3509, 9497, 2)}
    case("kalphite-register", [reg(KALPHITE), reg(KALPHITE)])
    # The rope on each entrance: removed (the tunnel for 500 ticks), not removed, and other items and nodes.
    for node, tile in entrances.items():
        for removes in [True, False]:
            case(f"kalphite-rope-{node}-{removes}", [reg(KALPHITE), use(954, node, tile)],
                 objects={",".join(map(str, tile)): node}, removeSucceeds=removes)
        case(f"kalphite-rope-amount-{node}", [reg(KALPHITE), use(954, node, tile, amount=3)])
        case(f"kalphite-other-item-{node}", [reg(KALPHITE), use(1755, node, tile)])
    case("kalphite-rope-other-node", [reg(KALPHITE), use(954, 3828, (3228, 3108, 0)), use(954, 1234, (3228, 3108, 0))])
    case("kalphite-before-register", [use(954, 3827, (3228, 3108, 0))])
    # The climbs: each registered id, with either option (the handler does not read it).
    for node, tile in [(3828, (3228, 3108, 0)), (3829, (3483, 9510, 2)), (23610, (3509, 9497, 2)),
                       (3832, (3508, 9494, 0))]:
        for option in ["climb-down", "climb-up"]:
            case(f"kalphite-climb-{node}-{option}", [reg(KALPHITE), handle(KALPHITE, node, option, tile)])
    case("kalphite-destination", [reg(KALPHITE), destination(KALPHITE, 3828, (3228, 3108, 0))])


def saniboch_cases(case):
    case("saniboch-register", [reg(SANIBOCH), reg(SANIBOCH)])
    for option in ["pay", "talk-to", "PAY"]:
        case(f"saniboch-{option}", [reg(SANIBOCH), handle(SANIBOCH, 1595, option, (2744, 3152, 0))])
    case("saniboch-destination", [reg(SANIBOCH), destination(SANIBOCH, 1595, (2744, 3152, 0))])


KARAMJA = "content.region.karamja.handlers.KaramjaListeners"


def script(stage):
    return dict(op="script", stage=stage)


def karamja_cases(case):
    case("karamja-define", [define(KARAMJA), define(KARAMJA)])
    case("karamja-pot-hole", [define(KARAMJA), interact(492, "climb-down", (2856, 3168, 0))])
    case("karamja-rope", [define(KARAMJA), interact(1764, "climb-up", (2856, 9568, 0))])
    # The pineapple plants: each id, the last, no space and a failed add.
    for node in range(1408, 1414):
        case(f"karamja-pineapple-{node}", [define(KARAMJA), interact(node, "pick", (2752, 3154, 0))],
             objects={"2752,3154,0": node})
    case("karamja-pineapple-no-space", [define(KARAMJA), interact(1408, "pick", (2752, 3154, 0))], hasSpace=False)
    case("karamja-pineapple-no-space-empty", [define(KARAMJA), interact(1413, "pick", (2752, 3154, 0))],
         hasSpace=False)
    case("karamja-pineapple-add-fails", [define(KARAMJA), interact(1408, "pick", (2752, 3154, 0))],
         addSucceeds=False)
    case("karamja-banana", [define(KARAMJA), interact(2078, "search", (3264, 2888, 0))])
    # The palm tree: the registration's "Shake" (lower-cased by the registry), its script's stages.
    palm = (2777, 2906, 0)
    case("karamja-palm", [define(KARAMJA), interact(2975, "Shake", palm), script(0), script(1), script(2)],
         objects={"2777,2906,0": 2975}, pathable=[2778, 2906, 0])
    case("karamja-palm-lower", [define(KARAMJA), interact(2975, "shake", palm), script(1)], pathable=[2776, 2907, 0])
    case("karamja-unregistered", [define(KARAMJA), interact(2976, "shake", palm), interact(492, "climb-up")])
