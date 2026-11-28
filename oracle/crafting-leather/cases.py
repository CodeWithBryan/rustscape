"""Designed corpus for leather crafting. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
NEEDLE, THREAD, LEATHER, HARD = 1733, 1734, 1741, 1743
GREEN, BLUE, RED, BLACK = 1745, 2505, 2507, 2509
ONE, FIVE, ALL, X = 155, 196, 124, 199
# Declared names; the live world reads the cache's.
NAMES = {
    0: "Dwarf remains", 1129: "Leather body", 1059: "Leather gloves", 1061: "Leather boots", 1063: "Leather vambraces",
    1095: "Leather chaps", 1169: "Coif", 1167: "Leather cowl", 1131: "Hardleather body",
    1065: "Green d'hide vamb", 1099: "Green d'hide chaps", 1135: "Green d'hide body",
    2487: "Blue d'hide vamb", 2493: "Blue d'hide chaps", 2499: "Blue d'hide body",
    2489: "Red d'hide vamb", 2495: "Red d'hide chaps", 2501: "Red d'hide body",
    2491: "Black d'hide vamb", 2497: "Black d'hide chaps", 2503: "Black d'hide body",
    GREEN: "Green dragon leather", BLUE: "Blue dragon leather", RED: "Red dragon leather", BLACK: "Black dragon leather",
}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def tables():
    source = text("skill/crafting/armour/LeatherCrafting.java")
    hides = re.findall(r"^\t\t([A-Z_]+)\((\d+), (\d+), (\d+), (\d+), (\d+)\)[,;]$", source, re.M)
    soft = re.findall(r"^\t\t([A-Z_]+)\((\d+), (\d+), ([\d.]+), new Item\((\d+)\)\)[,;]$", source, re.M)
    if len(hides) != 12 or len(soft) != 7:
        raise RuntimeError("LeatherCrafting differs from the 12 hides and 7 soft rows this corpus expects")
    return ([dict(name=n, button=int(b), level=int(l), product=int(p)) for n, b, l, _, p in soft],
            [dict(name=n, leather=int(le), amount=int(a), product=int(p), level=int(l)) for n, le, a, p, l, _ in hides])


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def button(opcode, id):
    return dict(op="button", opcode=opcode, button=id)


def enter(value):
    return dict(op="input", value=value)


def change(**changes):
    return dict(op="set", state=changes)


def handle(used, with_):
    return dict(op="handle", used=used, **{"with": with_})


def opened(kind, leather=None):
    return dict(op="open", kind=kind, leather=leather)


def choose(id, interface=0):
    return dict(op="choose", interface=interface, button=id)


PULSE, STOP, DECAY = dict(op="pulse"), dict(op="stop"), dict(op="decay")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    soft, hides = tables()

    def state(**changes):
        base = dict(level=99, held={}, charges=None, renamed={})
        base.update(changes)
        return base

    leathers = [LEATHER, HARD, GREEN, BLUE, RED, BLACK]
    tools = [(NEEDLE, 1), (THREAD, 2)]
    everything = held(*tools, *[(l, 9) for l in leathers])
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"), dict(op="names")])]

    # LeatherCraftPlugin.handle: every pair of the needle, the leathers and two other items, both ways.
    ids = [NEEDLE] + leathers + [THREAD, 995]
    cases.append(dict(state=state(held=everything), ops=[handle(a, b) for a in ids for b in ids]))

    # decayThread over the stored charges and the thread held.
    for charges in [None, -3, 0, 1, 2, 5, 6]:
        for holding in [{}, held((THREAD, 1)), held((THREAD, 3))]:
            cases.append(dict(state=state(charges=charges, held=holding), ops=[DECAY] * 12))

    # LeatherCraftInterface: every button around the seven, with every opcode.
    for id in range(26, 37):
        for opcode in [ONE, FIVE, ALL, X, 0]:
            cases.append(dict(state=state(held=everything), ops=[button(opcode, id), enter(2)] + [PULSE] * 11 + [STOP]))
    renamed = {"1129": "Armour", "1059": "Hide gloves", "1169": "Helmet of leather", "1167": "", "1135": "Oddity", "2487": "",
               str(GREEN): "HIDE"}
    missing = {"1129": None, "1059": None, "1063": None, "1135": None, "1065": None, str(GREEN): None, "0": None}
    for row in soft:
        full = held(*tools, (LEATHER, 3))
        for at in [row["level"], row["level"] - 1]:
            for holding in [full, held((THREAD, 1), (LEATHER, 3)), held((NEEDLE, 1), (LEATHER, 3)), held(*tools),
                            held((NEEDLE, 1), (THREAD, 1), (LEATHER, 1)), {}]:
                for opcode in [ONE, FIVE, ALL]:
                    for charges in [None, 1]:
                        cases.append(dict(state=state(level=at, held=holding, charges=charges),
                                          ops=[button(opcode, row["button"])] + [PULSE] * 11 + [STOP]))
            for other in [renamed, missing]:
                cases.append(dict(state=state(level=at, held=full, renamed=other), ops=[button(ONE, row["button"])] + [PULSE] * 6))
    stocked = held(*tools, (LEATHER, 6))
    for value in [0, -1, 1, 3, 28, "2", "abc", ""]:
        cases.append(dict(state=state(held=stocked), ops=[button(X, 28), enter(value)] + [PULSE] * 21 + [STOP, PULSE]))
    cases.append(dict(state=state(held=stocked), ops=[enter(3), PULSE, STOP, choose(6)]))
    # The world changes under a running pulse.
    changes = [dict(held={}), dict(level=1), dict(held=held(*tools)), dict(held=held((NEEDLE, 1), (LEATHER, 4))),
               dict(held=held((THREAD, 1), (LEATHER, 4))), dict(held=held((NEEDLE, 1), (THREAD, 1), (LEATHER, 1), (HARD, 1), (GREEN, 3)))]
    for changed in changes:
        cases.append(dict(state=state(held=stocked), ops=[button(FIVE, 28)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
    # The thread runs out while the charges count down.
    for charges in [None, 1, 2]:
        cases.append(dict(state=state(held=held((NEEDLE, 1), (THREAD, 1), (LEATHER, 9)), charges=charges),
                          ops=[button(ALL, 29)] + [PULSE] * 50))

    # LeatherCraftDialogue.open over its type and its leather.
    for kind in ["hard", "dragon", "other", ""]:
        for leather in [None, GREEN, BLUE, RED, BLACK, NEEDLE, LEATHER, 0]:
            for other in [{}, renamed, missing]:
                cases.append(dict(state=state(held=everything, renamed=other), ops=[opened(kind, leather), choose(7), PULSE]))
    # The hard dialogue's buttons.
    for id in range(0, 9):
        for level in [28, 27]:
            for holding in [held(*tools, (HARD, 3)), held((NEEDLE, 1), (HARD, 3)), held((THREAD, 1), (HARD, 3)), held(*tools), {}]:
                cases.append(dict(state=state(level=level, held=holding),
                                  ops=[opened("hard"), choose(id, 309), enter(2)] + [PULSE] * 11 + [STOP]))
    for value in [0, -1, 1, 7, "2", "x"]:
        cases.append(dict(state=state(held=held(*tools, (HARD, 4))), ops=[opened("hard"), choose(3), enter(value)] + [PULSE] * 21))
    for changed in changes:
        cases.append(dict(state=state(held=held(*tools, (HARD, 6))),
                          ops=[opened("hard"), choose(4)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
    # The dragon dialogue's buttons, for each leather and for leathers that are none of the four.
    for leather in [GREEN, BLUE, RED, BLACK, NEEDLE, 0]:
        for id in range(0, 18):
            cases.append(dict(state=state(held=held(*tools, (leather, 9))),
                              ops=[opened("dragon", leather), choose(id, 304), enter(2)] + [PULSE] * 11 + [STOP]))
    for id in range(0, 18):
        cases.append(dict(state=state(held=everything), ops=[opened("other", GREEN), choose(id), enter(1), PULSE]))
    of = {4: "BODY", 8: "VAMBS", 12: "CHAPS"}
    for row in hides:
        first = next(b for b, piece in of.items() if row["name"].endswith(piece))
        full = held(*tools, (row["leather"], row["amount"] * 3))
        for at in [row["level"], row["level"] - 1]:
            for holding in [full, held((THREAD, 1), (row["leather"], 9)), held((NEEDLE, 1), (row["leather"], 9)), held(*tools),
                            held(*tools, (row["leather"], row["amount"] - 1)), held(*tools, (row["leather"], row["amount"])), {}]:
                for offset in [3, 2, 1]:
                    cases.append(dict(state=state(level=at, held=holding),
                                      ops=[opened("dragon", row["leather"]), choose(first + offset)] + [PULSE] * 11 + [STOP]))
            for other in [renamed, missing]:
                for holding in [full, held(*tools)]:
                    cases.append(dict(state=state(level=at, held=holding, renamed=other),
                                      ops=[opened("dragon", row["leather"]), choose(first + 3)] + [PULSE] * 6))
        for value in [0, -1, 2, 40, "2", "x"]:
            cases.append(dict(state=state(held=full), ops=[opened("dragon", row["leather"]), choose(first), enter(value)] + [PULSE] * 16))
    for changed in changes + [dict(held=held(*tools, (GREEN, 2)))]:
        cases.append(dict(state=state(held=held(*tools, (GREEN, 30))),
                          ops=[opened("dragon", GREEN), choose(5)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
    # The level drops between a prompt and its answer.
    cases.append(dict(state=state(held=held(*tools, (GREEN, 30))),
                      ops=[opened("dragon", GREEN), choose(4), change(level=1), enter(2), PULSE, STOP]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
