"""Designed corpus for studded armour, snakeskin and stitch crafting. Table rows are read from the pinned sources."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
STUDS, NEEDLE, THREAD, SNAKESKIN, LEATHER = 2370, 1733, 1734, 6289, 1741
CHAPS, BODY = 1095, 1129
# Declared names; the live world reads the cache's.
NAMES = {
    CHAPS: "Leather chaps", BODY: "Leather body", 1097: "Studded chaps", 1133: "Studded body", STUDS: "Steel studs",
    SNAKESKIN: "Snakeskin", NEEDLE: "Needle", THREAD: "Thread", LEATHER: "Leather",
    6328: "Snakeskin boots", 6330: "Snakeskin v'brace", 6326: "Snakeskin bandana", 6324: "Snakeskin chaps",
    6322: "Snakeskin body",
}


YAK_HIDE, YAK_BODY, YAK_LEGS, COINS = 10820, 10822, 10824, 995
# The yak and tanning cases' declared names (the hides, leathers and products of TanningProduct).
NAMES2 = {
    YAK_HIDE: "Cured yak-hide", YAK_BODY: "Yak-hide armour", YAK_LEGS: "Yak-hide armour", 1739: "Cowhide",
    6287: "Snake hide", 7801: "Snake hide", 1753: "Green dragonhide", 1751: "Blue dragonhide", 1749: "Red dragonhide",
    1747: "Black dragonhide", 1743: "Hard leather", 1745: "Green d-leather", 2505: "Blue dragon leather",
    2507: "Red dragon leather", 2509: "Black dragon leather",
}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def tables():
    studded = re.findall(r"(CHAPS|BODY)\(new Item\((\d+)\), new Item\((\d+)\), (\d+), (\d+)\)",
                         text("skill/crafting/StuddedArmourPlugin.java"))
    skins = re.findall(r"(SNAKESKIN_[A-Z]+)\(new Item\((\d+)\), (\d+), (\d+), (\d+)\)",
                       text("skill/crafting/armour/SnakeSkin.java"))
    if len(studded) != 2 or len(skins) != 5:
        raise RuntimeError("StuddedArmour or SnakeSkin differs from the 2 and 5 rows this corpus expects")
    return ([dict(name=n, item=int(i), studded=int(s), level=int(l)) for n, i, s, l, _ in studded],
            [dict(name=n, product=int(p), level=int(l), required=int(r)) for n, p, l, _, r in skins])


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def change(**changes):
    return dict(op="set", state=changes)


def handle(plugin, used, with_):
    return dict(op="handle", plugin=plugin, used=used, **{"with": with_})


def create(amount, index=0):
    return dict(op="create", amount=amount, index=index)


def every(index=0):
    return dict(op="all", index=index)


def label(item):
    return dict(op="label", item=item)


PULSE, STOP, DECAY = dict(op="pulse"), dict(op="stop"), dict(op="decay")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    studded, skins = tables()

    def state(**changes):
        base = dict(level=99, held={}, charges=None, renamed={})
        base.update(changes)
        return base

    tools = [(NEEDLE, 1), (THREAD, 2)]
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"), dict(op="names")])]

    # StuddedArmourPlugin.handle over the items it can be given, with one, two or none of the armour held.
    ids = [STUDS, CHAPS, BODY, NEEDLE, 995, None]
    for chaps, body in [(1, 1), (2, 3), (0, 0), (1, 2)]:
        stock = held((STUDS, 9), (CHAPS, chaps), (BODY, body))
        for used in ids:
            for with_ in ids:
                cases.append(dict(state=state(held=stock), ops=[handle("studs", used, with_), every(), PULSE, STOP]))
    # The dialogue's create and getAll, then the pulse to its end.
    for row in studded:
        for amount in [1, 2, 3, 0, -1, 9]:
            for index in [0, 4]:
                cases.append(dict(state=state(held=held((STUDS, 2), (row["item"], 4))),
                                  ops=[handle("studs", STUDS, row["item"]), every(1), create(amount, index)] + [PULSE] * 16 + [STOP, PULSE]))
        for at in [row["level"], row["level"] - 1]:
            for holding in [held((STUDS, 1), (row["item"], 1)), held((row["item"], 1)), held((STUDS, 1)), {},
                            held((STUDS, 5), (row["item"], 1))]:
                cases.append(dict(state=state(level=at, held=holding), ops=[handle("studs", STUDS, row["item"])] + [PULSE] * 6))
        for renamed in [{str(row["item"]): None}, {str(row["studded"]): None}, {str(row["item"]): "ODD Armour"},
                        {str(row["studded"]): "Studded THING"}, {str(row["studded"]): ""}]:
            cases.append(dict(state=state(held=held((STUDS, 3), (row["item"], 1)), renamed=renamed),
                              ops=[handle("studs", STUDS, row["item"])] + [PULSE] * 6))
    # The world changes under a running studded pulse.
    for changed in [dict(held={}), dict(level=1), dict(held=held((CHAPS, 3))), dict(held=held((STUDS, 3))),
                    dict(held=held((STUDS, 1), (CHAPS, 1), (BODY, 2)))]:
        cases.append(dict(state=state(held=held((STUDS, 5), (CHAPS, 5))),
                          ops=[handle("studs", STUDS, CHAPS), create(5)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 12))

    # SnakeSkinPlugin.handle over the items it can be given, then its getName for each product and others.
    for used in [SNAKESKIN, NEEDLE, None, 995]:
        for with_ in [NEEDLE, SNAKESKIN, None]:
            cases.append(dict(state=state(held=held(*tools, (SNAKESKIN, 20))),
                              ops=[handle("skin", used, with_), every(), every(3)] + [label(r["product"]) for r in skins]
                              + [label(0), label(CHAPS), label(None), create(1, 2), PULSE]))
    # create over every index around the five, each pulse to its end.
    for index in range(-1, 7):
        for amount in [1, 2, 0]:
            cases.append(dict(state=state(held=held(*tools, (SNAKESKIN, 40))),
                              ops=[handle("skin", SNAKESKIN, NEEDLE), create(amount, index)] + [PULSE] * 11 + [STOP]))
    # Each product over its requirements.
    for row in skins:
        need = row["required"]
        for at in [row["level"], row["level"] - 1]:
            for holding in [held(*tools, (SNAKESKIN, need * 2)), held((THREAD, 1), (SNAKESKIN, need)),
                            held((NEEDLE, 1), (SNAKESKIN, need)), held(*tools, (SNAKESKIN, need - 1)),
                            held(*tools, (SNAKESKIN, need)), held(*tools), {}]:
                for charges in [None, 1]:
                    cases.append(dict(state=state(level=at, held=holding, charges=charges),
                                      ops=[handle("skin", SNAKESKIN, NEEDLE), create(2, skins.index(row))] + [PULSE] * 11 + [STOP]))
    # The world changes under a running snakeskin pulse, and the thread runs out.
    for changed in [dict(held={}), dict(level=1), dict(held=held(*tools)), dict(held=held((NEEDLE, 1), (SNAKESKIN, 30))),
                    dict(held=held((THREAD, 1), (SNAKESKIN, 30)))]:
        cases.append(dict(state=state(held=held(*tools, (SNAKESKIN, 60))),
                          ops=[handle("skin", SNAKESKIN, NEEDLE), create(5, 0)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 12))
    for charges in [None, 1, 2, 6]:
        cases.append(dict(state=state(held=held((NEEDLE, 1), (THREAD, 1), (SNAKESKIN, 60)), charges=charges),
                          ops=[handle("skin", SNAKESKIN, NEEDLE), create(10, 2)] + [PULSE] * 50))

    # StitchCraftPlugin.handle over the items it can be given.
    for used in [LEATHER, NEEDLE, None, 995]:
        for with_ in [NEEDLE, LEATHER, None]:
            cases.append(dict(state=state(held=held(*tools, (LEATHER, 3))), ops=[handle("stitch", used, with_), every()]))

    # decayThread over the stored charges and the thread held.
    for charges in [None, -3, 0, 1, 2, 5, 6]:
        for holding in [{}, held((THREAD, 1)), held((THREAD, 3))]:
            cases.append(dict(state=state(charges=charges, held=holding), ops=[DECAY] * 12))
    cases += yak_and_tanning(state, tools)
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def yak_and_tanning(state, tools):
    """YakArmourPlugin, TanningProduct and TanningInterface (appended after the first 422 cases)."""
    out = [dict(state=state(), ops=[dict(op="yak_registrations"), dict(op="tan_tables"), dict(op="names2")])]
    # YakArmourPlugin.handle, the dialogue's getAll and create, and the pulse to its end.
    for used in [YAK_HIDE, NEEDLE, None]:
        for index in [0, 1, 2, -1]:
            for amount in [1, 2, 0]:
                out.append(dict(state=state(held=held(*tools, (YAK_HIDE, 5))),
                                ops=[handle("yak", used, YAK_HIDE), every(), create(amount, index)] + [PULSE] * 11 + [STOP]))
    for index in [0, 1]:
        for at in [43, 42, 46, 45]:
            for holding in [held(*tools, (YAK_HIDE, 4)), held((THREAD, 1), (YAK_HIDE, 2)), held((NEEDLE, 1), (YAK_HIDE, 2)),
                            held(*tools, (YAK_HIDE, 1)), held(*tools), {}]:
                for charges in [None, 1]:
                    out.append(dict(state=state(level=at, held=holding, charges=charges),
                                    ops=[handle("yak", YAK_HIDE, NEEDLE), create(3, index)] + [PULSE] * 16 + [STOP]))
    for renamed in [{str(YAK_BODY): None}, {str(YAK_BODY): "YAK Body"}, {str(YAK_LEGS): ""}]:
        for index in [0, 1]:
            out.append(dict(state=state(held=held(*tools, (YAK_HIDE, 4)), renamed=renamed),
                            ops=[handle("yak", YAK_HIDE, NEEDLE), create(1, index)] + [PULSE] * 6))
    for changed in [dict(held={}), dict(level=1), dict(held=held(*tools, (YAK_HIDE, 1)))]:
        out.append(dict(state=state(held=held(*tools, (YAK_HIDE, 10))),
                        ops=[handle("yak", YAK_HIDE, NEEDLE), create(4, 1)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 12))

    # TanningProduct.tan over each product, the amounts and coins held.
    tan = lambda amount, button: dict(op="tan", amount=amount, button=button)
    for button in range(0, 10):
        for amount in [1, 3, 0, -1, 40]:
            for hides, coins in [(5, 1000), (1, 1), (5, 3), (0, 1000), (5, 0), (2, 40)]:
                hide = [1739, 1739, 6287, 7801, 1753, 1751, 1749, 1747][button - 1] if 1 <= button <= 8 else 1739
                out.append(dict(state=state(held=held((hide, hides), (COINS, coins))), ops=[tan(amount, button)]))
    for renamed in [{"1739": None}, {"1739": "COW Hide"}]:
        for hides in [0, 1, 2]:
            out.append(dict(state=state(held=held((1739, hides), (COINS, 0)), renamed=renamed), ops=[tan(5, 1), tan(1, 2)]))
    # TanningInterface's on(324) over the opcodes and buttons, then the input dialogue's value.
    iface = lambda opcode, button: dict(op="iface", opcode=opcode, button=button)
    inp = lambda value: dict(op="input", value=value)
    for opcode in [155, 196, 124, 234, 199, 9, 0]:
        for button in [1, 2, 5, 8, 0, 9]:
            out.append(dict(state=state(held=held((1739, 12), (1753, 2), (1747, 7), (COINS, 500))),
                            ops=[iface(opcode, button), inp(3)]))
    for value in [1, 7, 0, -2, "3", None, 2.5]:
        out.append(dict(state=state(held=held((1751, 4), (COINS, 100))), ops=[inp(value), iface(199, 6), inp(value), inp(value)]))
    for npc in [804, 2824, 1041, 0]:
        out.append(dict(state=state(), ops=[dict(op="tan_open", npc=npc)]))
    return out


def names2():
    """The yak and tanning cases' declared names as the ItemDefinition adapter's second table."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES2.items())


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
