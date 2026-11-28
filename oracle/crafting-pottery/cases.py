"""Designed corpus for pottery. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
CLAY = 1761
# Declared names; the live world reads the cache's.
NAMES = {
    1787: "Unfired pot", 1789: "Unfired pie dish", 1791: "Unfired bowl", 5352: "Unfired plant pot", 4438: "Unfired pot lid",
    1931: "Empty pot", 2313: "Pie dish", 1923: "Bowl", 5350: "Plant pot", 4440: "Pot lid", CLAY: "Soft clay",
}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def table():
    source = text("skill/crafting/pottery/PotteryItem.java")
    rows = re.findall(r"([A-Z]+)\(new Item\((\d+)\), new Item\((\d+)\), (\d+), [\d.]+, [\d.]+\)", source)
    if [r[0] for r in rows] != ["POT", "DISH", "BOWL", "PLANT", "LID"]:
        raise RuntimeError("PotteryItem differs from the five rows this corpus expects")
    return [dict(name=n, unfinished=int(u), product=int(p), level=int(l)) for n, u, p, l in rows]


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def change(**changes):
    return dict(op="set", state=changes)


def wheel(used=CLAY):
    return dict(op="wheel", used=used)


def use(used):
    return dict(op="use", used=used)


def create(amount, index):
    return dict(op="create", amount=amount, index=index)


def get_all(index):
    return dict(op="getAll", index=index)


FIRE, PULSE, STOP = dict(op="fire"), dict(op="pulse"), dict(op="stop")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    rows = table()

    def state(**changes):
        base = dict(level=99, held={}, near=False, spun=False, renamed={})
        base.update(changes)
        return base

    everything = held((CLAY, 9), *[(r["unfinished"], 4) for r in rows])
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"), dict(op="names")])]

    # The three handles, and each dialogue's create and getAll over every index and around the five.
    indexes = range(-1, 7)
    for opener in [wheel(), wheel(995), wheel(None), FIRE, use(1787), use(4438), use(995), use(None)]:
        cases.append(dict(state=state(held=everything), ops=[opener] + [get_all(i) for i in indexes]))
        for i in indexes:
            cases.append(dict(state=state(held=everything), ops=[opener, create(1, i), PULSE, STOP]))
    cases.append(dict(state=state(held=everything), ops=[create(1, 0), get_all(0), PULSE, STOP]))

    renamed = {"1787": "Amphora", "1789": "Hollow dish", "1791": "", "5352": "herb pot", "4438": "Unfired Lid",
               "1931": "POT", "2313": "", "1923": "Oddity", "5350": "An urn", "4440": "Heavy lid"}
    missing = {str(id): None for id in NAMES}
    for n, row in enumerate(rows):
        # Spinning.
        for at in [row["level"], row["level"] - 1]:
            for holding in [held((CLAY, 3)), held((CLAY, 1)), {}, held((row["unfinished"], 2))]:
                for amount in [1, 2, 5, 0, -1]:
                    for near in [False, True]:
                        cases.append(dict(state=state(level=at, held=holding, near=near),
                                          ops=[wheel(), get_all(n), create(amount, n)] + [PULSE] * 11 + [STOP, PULSE]))
            for other in [renamed, missing]:
                cases.append(dict(state=state(level=at, held=held((CLAY, 2)), renamed=other),
                                  ops=[wheel(), create(2, n)] + [PULSE] * 11))
        # Firing, from the option and from an unfired item.
        for at in [row["level"], row["level"] - 1]:
            for holding in [held((row["unfinished"], 3)), held((row["unfinished"], 1)), {}, held((CLAY, 2)), held((row["product"], 2))]:
                for amount in [1, 2, 5, 0, -1]:
                    for near in [False, True]:
                        for spun in [False, True]:
                            opener = FIRE if spun == near else use(row["unfinished"])
                            cases.append(dict(state=state(level=at, held=holding, near=near, spun=spun),
                                              ops=[opener, get_all(n), create(amount, n)] + [PULSE] * 11 + [STOP, PULSE]))
            for other in [renamed, missing]:
                for near in [False, True]:
                    cases.append(dict(state=state(level=at, held=held((row["unfinished"], 2)), renamed=other, near=near, spun=True),
                                      ops=[FIRE, create(2, n)] + [PULSE] * 11))
        # The world changes under a running pulse.
        changes = [dict(held={}), dict(level=row["level"] - 1), dict(held=held((CLAY, 1), (row["unfinished"], 1))), dict(near=True),
                   dict(near=False), dict(renamed=missing)]
        for changed in changes:
            for near in [False, True]:
                cases.append(dict(state=state(held=held((CLAY, 6)), near=near),
                                  ops=[wheel(), create(4, n)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
                cases.append(dict(state=state(held=held((row["unfinished"], 6)), near=near, spun=near),
                                  ops=[use(row["unfinished"]), create(4, n)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
        # A bowl spun at the wheel and fired in the oven, and the same for each other row.
        for wheel_near in [False, True]:
            for oven_near in [False, True]:
                cases.append(dict(state=state(held=held((CLAY, 2)), near=wheel_near),
                                  ops=[wheel(), create(2, n)] + [PULSE] * 10 + [change(near=oven_near), FIRE, get_all(n), create(28, n)]
                                  + [PULSE] * 15 + [STOP]))
    # A second create replaces the kept pulse; a pulse that never started is still pulsed.
    cases.append(dict(state=state(held=everything), ops=[wheel(), create(3, 0)] + [PULSE] * 7 + [create(1, 4)] + [PULSE] * 6))
    cases.append(dict(state=state(held=everything, level=1), ops=[FIRE, create(3, 4), PULSE, STOP, create(3, 0)] + [PULSE] * 16))
    cases.append(dict(state=state(held=everything), ops=[PULSE, STOP]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
