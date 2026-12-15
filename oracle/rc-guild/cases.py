"""Designed corpus for the Runecrafting Guild's listeners and interfaces."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


TOWER = [3106, 3160, 1]
GUILD = [1696, 5460, 2]
TOKEN = 13650
TALISMANS = [1438, 1448, 1444, 1440, 1442, 1446, 1454, 1452, 1462, 1458, 1456, 1450]
ELEMENTAL, OMNI = 5516, 13649
TIARAS = [5527, 5529, 5531, 5535, 5537, 5533, 5539, 5543, 9106, 5541, 5545, 5547, 5549, 13655]
HATS = [13615, 13616, 13625, 13626, 13620, 13621]
# The exchange's priced buttons (TokenExchangeInterface.getItem) and a few unpriced ones.
BUTTONS = [6, 13, 15, 10, 11, 7, 9, 8, 14, 12, 36, 39, 42, 45, 37, 40, 43, 46, 38, 41, 44, 47,
           72, 80, 83, 77, 78, 73, 75, 74, 81, 82, 79, 76, 84, 85, 114, 115]
EXAMINES = {str(i): f"examine of {i}" for i in TALISMANS + [ELEMENTAL, OMNI, 995, 1, TOKEN]}
STACKABLE = [995, TOKEN, 7937] + list(range(13599, 13612))
MAP, SIDE, EXCHANGE = 780, 778, 779


def player(loc=None, rc=50, inv=(), equip=None, attrs=None):
    slots = [None] * 28
    for i, item in enumerate(inv):
        slots[i] = list(item) if item else None
    eq = [None] * 14
    for slot, item in (equip or {}).items():
        eq[slot] = list(item)
    return dict(loc=list(loc or TOWER), static={"20": rc}, inv=slots, equip=eq, attrs=dict(attrs or {}))


def state(players=None):
    return dict(players=players or {"a": player()}, examines=EXAMINES, stackable=STACKABLE)


def o(op, **kw):
    return dict(op=op, **kw)


INIT = o("init")


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("init", [INIT])

    # The portal: below y 4000 the level check and the guild; above it the tower.
    for rc in (1, 49, 50, 99):
        case(f"portal-tower-rc{rc}", [INIT, o("handle", type="SCENERY", id=38279, option="enter", at=[3104, 3162, 1])],
             players={"a": player(rc=rc)})
    for loc in ([1696, 5460, 2], [3106, 3999, 0], [3106, 4000, 0]):
        case(f"portal-{loc[1]}", [INIT, o("handle", type="SCENERY", id=38279, option="enter", at=[1696, 5461, 2])],
             players={"a": player(loc=loc, rc=1)})
    case("portal-unregistered", [INIT, o("handle", type="SCENERY", id=38279, option="use")])

    # The machines and the bookcases.
    for sid in (38331, 38329, 38327, 38330):
        case(f"activate-{sid}", [INIT, o("handle", type="SCENERY", id=sid, option="activate", at=[1690, 5465, 2])],
             players={"a": player(loc=GUILD)})
    for sid in (38322, 38323, 38324):
        case(f"search-{sid}", [INIT, o("handle", type="SCENERY", id=sid, option="search", at=[1700, 5470, 2])])

    # The map table: study, every talisman (and a tiara, which is not registered) used on it.
    case("study", [INIT, o("handle", type="SCENERY", id=38315, option="study", at=[1695, 5465, 2])])
    for t in TALISMANS + [ELEMENTAL, OMNI]:
        case(f"use-{t}", [INIT, o("use", used=t, target=38315)])
    for t in TIARAS:
        case(f"use-tiara-{t}", [INIT, o("use", used=t, target=38315)])

    # The map's onOpen with no attribute, with each one, with all; onClose.
    attrs = ["air", "mind", "water", "earth", "fire", "body", "cosmic", "chaos", "nature", "law", "death", "blood"]
    case("map-open-none", [INIT, o("iface.open", id=MAP), o("iface.close", id=MAP)])
    for a in attrs:
        case(f"map-open-{a}", [INIT, o("iface.open", id=MAP)],
             players={"a": player(attrs={f"rcmap-{a}": True})})
    case("map-open-all", [INIT, o("iface.open", id=MAP)],
         players={"a": player(attrs={f"rcmap-{a}": True for a in attrs})})
    case("map-open-false", [INIT, o("iface.open", id=MAP)],
         players={"a": player(attrs={"rcmap-air": False, "rcmap-law": True})})
    case("map-use-then-open", [INIT, o("use", used=OMNI, target=38315), o("iface.open", id=MAP)])

    # The side tab: its onOpen lists the inventory; use (155) and examine (9) of each slot.
    inv = [(t, 1) for t in TALISMANS + [ELEMENTAL, OMNI]] + [(995, 500), (1, 1), (TOKEN, 3)]
    ops = [INIT, o("iface.open", id=SIDE)]
    for slot in range(len(inv)):
        ops.append(o("iface.button", id=SIDE, opcode=155, button=0, slot=slot))
        ops.append(o("iface.button", id=SIDE, opcode=9, button=0, slot=slot))
    ops.append(o("iface.button", id=SIDE, opcode=196, button=0, slot=0))
    case("side-tab", ops, players={"a": player(inv=inv)})
    case("side-tab-empty-slot", [INIT, o("iface.open", id=SIDE), o("iface.button", id=SIDE, opcode=155, button=0, slot=5)],
         players={"a": player(inv=[(1438, 1)])})
    case("side-tab-examine-undeclared", [INIT, o("iface.button", id=SIDE, opcode=9, button=0, slot=0)],
         players={"a": player(inv=[(1442, 1)])})

    # The token exchange.
    case("exchange-open", [INIT, o("iface.open", id=EXCHANGE)], players={"a": player(inv=[(TOKEN, 1234)])})
    for b in BUTTONS + [0, 1, 50, 163]:
        case(f"select-{b}", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=b),
                              o("iface.button", id=EXCHANGE, opcode=155, button=163)],
             players={"a": player(inv=[(TOKEN, 20000)])})
    # Buy X: the prompt, its answer (0, negative, many) and the buy.
    for b, amount in ((6, 3), (115, 100), (72, 5), (36, 2), (114, 1), (6, 0), (6, -2), (115, 30000)):
        case(f"buy-x-{b}-{amount}", [INIT, o("iface.button", id=EXCHANGE, opcode=196, button=b),
                                     o("input", value=amount),
                                     o("iface.button", id=EXCHANGE, opcode=155, button=163)],
             players={"a": player(inv=[(TOKEN, 20000)])})
    case("buy-x-163", [INIT, o("iface.button", id=EXCHANGE, opcode=196, button=163)],
         players={"a": player(inv=[(TOKEN, 100)])})
    case("buy-x-no-answer", [INIT, o("iface.button", id=EXCHANGE, opcode=196, button=6),
                             o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 100)])})
    case("buy-nothing", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=163)])
    case("buy-too-poor", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=114),
                          o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 9999)])})
    case("buy-exact", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=9),
                       o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 125)])})
    case("buy-no-room", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=6),
                         o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 500)] + [(1, 1)] * 27)})
    case("buy-x-no-room", [INIT, o("iface.button", id=EXCHANGE, opcode=196, button=6), o("input", value=3),
                           o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 500)] + [(1, 1)] * 25)})
    case("buy-stack-full-inv", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=115),
                                o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 500)] + [(1, 1)] * 27)})
    case("buy-twice", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=72),
                       o("iface.button", id=EXCHANGE, opcode=155, button=163),
                       o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 100)])})
    case("select-then-reselect", [INIT, o("iface.button", id=EXCHANGE, opcode=196, button=6), o("input", value=4),
                                  o("iface.button", id=EXCHANGE, opcode=155, button=36),
                                  o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 5000)])})
    case("select-other-opcode", [INIT, o("iface.button", id=EXCHANGE, opcode=9, button=6),
                                 o("iface.button", id=EXCHANGE, opcode=155, button=163)],
         players={"a": player(inv=[(TOKEN, 5000)])})
    case("buy-163-opcode-196", [INIT, o("iface.button", id=EXCHANGE, opcode=155, button=6),
                                o("iface.button", id=EXCHANGE, opcode=196, button=163)],
         players={"a": player(inv=[(TOKEN, 5000)])})

    # The hats: goggles (inventory) and operate (equipment), each id; an unregistered option.
    for h in HATS:
        case(f"goggles-{h}", [INIT, o("handle", type="ITEM", id=h, option="goggles", slot=3)],
             players={"a": player(inv=[(1, 1), None, None, (h, 1)])})
        case(f"operate-{h}", [INIT, o("handle", type="ITEM", id=h, option="operate", slot=0)],
             players={"a": player(equip={0: (h, 1)})})
    case("hat-wear-unregistered", [INIT, o("handle", type="ITEM", id=13615, option="wear", slot=0)])
    case("hat-13613-goggles", [INIT, o("handle", type="ITEM", id=13613, option="goggles", slot=0)])
    return cases
