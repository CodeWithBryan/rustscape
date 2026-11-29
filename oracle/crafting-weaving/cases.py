"""Designed corpus for weaving. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
LOOM = 8717
# Declared names; the live world reads the cache's.
NAMES = {
    5418: "Empty sack", 5376: "Basket", 3224: "Strip of cloth", 5931: "Jute fibre", 5933: "Willow branch", 1759: "Ball of wool",
}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def table():
    source = text("skill/crafting/WeaveOptionPlugin.java")
    rows = re.findall(r"^\t\t([A-Z]+)\(new Item\((\d+)\), new Item\((\d+), (\d+)\), (\d+), \d+\)[,;]$", source, re.M)
    if [r[0] for r in rows] != ["SACK", "BASKET", "CLOTH"]:
        raise RuntimeError("WeavingItem differs from the three rows this corpus expects")
    return [dict(name=n, product=int(p), required=int(r), amount=int(a), level=int(l)) for n, p, r, a, l in rows]


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def change(**changes):
    return dict(op="set", state=changes)


def handle(node=LOOM):
    return dict(op="handle", node=node)


def create(amount, index):
    return dict(op="create", amount=amount, index=index)


def get_all(index):
    return dict(op="getAll", index=index)


PULSE, STOP = dict(op="pulse"), dict(op="stop")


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
        base = dict(level=99, held={}, near=False, taskDone=False, renamed={})
        base.update(changes)
        return base

    everything = held(*[(r["required"], 20) for r in rows], *[(r["product"], 3) for r in rows])
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"), dict(op="names")])]

    # handle over its node, and the dialogue's create and getAll over every index and around the three.
    indexes = range(-1, 5)
    for node in [LOOM, 8748, 0, None, "item"]:
        cases.append(dict(state=state(held=everything), ops=[handle(node)] + [get_all(i) for i in indexes]))
        for i in indexes:
            for near in [False, True]:
                cases.append(dict(state=state(held=everything, near=near), ops=[handle(node), create(1, i)] + [PULSE] * 6 + [STOP]))
    cases.append(dict(state=state(held=everything), ops=[create(1, 0), get_all(0), PULSE, STOP]))

    renamed = {"5418": "Sack", "5376": "Hamper", "3224": "", "5931": "Ball of jute", "5933": "BALL", "1759": "wool"}
    odd = {"5418": "", "5376": "Hi basket", "3224": "Heavy cloth", "5931": "", "5933": "Twig", "1759": "Ballball"}
    missing = {str(id): None for id in NAMES}
    products = {str(r["product"]): None for r in rows}
    materials = {str(r["required"]): None for r in rows}
    for n, row in enumerate(rows):
        need = row["amount"]
        for at in [row["level"], row["level"] - 1]:
            for holding in [held((row["required"], need * 3)), held((row["required"], need)), held((row["required"], need - 1)), {},
                            held((row["product"], 5))]:
                for amount in [1, 2, 5, 0, -1]:
                    for near in [False, True]:
                        for done in [False, True]:
                            for node in [LOOM, 8748]:
                                cases.append(dict(state=state(level=at, held=holding, near=near, taskDone=done),
                                                  ops=[handle(node), create(amount, n)] + [PULSE] * 11 + [STOP, PULSE]))
            for other in [renamed, odd, missing, products, materials]:
                for holding in [held((row["required"], need * 2)), {}]:
                    cases.append(dict(state=state(level=at, held=holding, renamed=other, near=True),
                                      ops=[handle(), create(2, n)] + [PULSE] * 11))
        # The world changes under a running pulse.
        changes = [dict(held={}), dict(level=row["level"] - 1), dict(held=held((row["required"], need))), dict(near=True),
                   dict(taskDone=True), dict(renamed=missing), dict(renamed=odd)]
        for changed in changes:
            for near in [False, True]:
                cases.append(dict(state=state(held=held((row["required"], need * 4)), near=near),
                                  ops=[handle(), create(4, n)] + [PULSE] * 6 + [change(**changed)] + [PULSE] * 16))
        # No node: the pulse runs until the basket asks for its id.
        cases.append(dict(state=state(held=held((row["required"], need * 2)), near=True),
                          ops=[handle(None), create(2, n)] + [PULSE] * 11 + [STOP]))
    # A second create replaces the kept pulse; a pulse that never started is still pulsed.
    cases.append(dict(state=state(held=everything), ops=[handle(), create(3, 0)] + [PULSE] * 7 + [create(1, 2)] + [PULSE] * 6))
    cases.append(dict(state=state(held=everything, level=1), ops=[handle(), create(3, 1), PULSE, STOP, create(3, 2)] + [PULSE] * 16))
    cases.append(dict(state=state(held=everything), ops=[PULSE, STOP]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
