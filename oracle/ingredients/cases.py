"""Designed corpus for SoftclayPlugin, FieldPickingPlugin and MillingListener.

The plant table is read from the pinned source, not typed here.
"""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
CLAY, SOFT_CLAY = 434, 1761
BOWL_OF_WATER, BUCKET_OF_WATER, JUG_OF_WATER = 1921, 1929, 1937
GRAIN, SWEETCORN, EMPTY_POT = 1947, 5986, 1931
# Declared names (the case world's ItemDefinition); the live world reads the cache's.
NAMES = {
    0: "Dwarf remains", 1942: "Potato", 5318: "Potato seed", GRAIN: "Grain", 1965: "Cabbage", 1967: "Cabbage",
    4241: "Nettles", 2114: "Pineapple", 1963: "Banana", 1779: "Flax", 1957: "Onion", 2970: "Mort myre fungus",
    2972: "Mort myre stem", 2974: "Mort myre pear", 4075: "Glowing fungus", 4620: "Black mushroom", 7516: "Kelp",
    7572: "Red banana", 7573: "Tchiki monkey nuts", 8938: "Red flowers", 8936: "Blue flowers", 3261: "Goutweed",
    199: "Grimy guam", 201: "Grimy marrentill", 203: "Grimy tarromin", 205: "Grimy harralander",
    12574: "Fever grass", 12572: "Lavender", 12576: "Tansymum", 12588: "Primweed", 12590: "Stinkbloom",
    4086: "Trollweiss", 10968: "Hollow log", SWEETCORN: "Sweetcorn", 1059: "Leather gloves", 776: "Goldsmith gauntlets",
    2902: "Grey gloves",
}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def plants():
    source = text("handlers/scenery/FieldPickingPlugin.java")
    rows = re.findall(r"^\t\t([A-Z_0-9]+)\((\d+), (\d+), (-?\d+)\)[,;]$", source, re.M)
    if len(rows) != 63 or rows[0][0] != "POTATO" or rows[-1][0] != "HOLLOW_LOG":
        raise RuntimeError("PickingPlant differs from the 63 rows this corpus expects")
    return [dict(name=n, id=int(i), reward=int(r), respawn=int(s)) for n, i, r, s in rows]


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def change(**changes):
    return dict(op="set", state=changes)


def clay(used, with_):
    return dict(op="clay", used=used, **{"with": with_})


def create(amount, index=0):
    return dict(op="create", amount=amount, index=index)


def get_all(index=0):
    return dict(op="getAll", index=index)


def pick(id, option="pick"):
    return dict(op="pick", id=id, option=option)


def interact(which, id):
    return dict(op="interact", which=which, id=id)


def use(which, used, id):
    return dict(op="use", which=which, used=used, id=id)


PULSE = dict(op="pulse")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(**changes):
    base = dict(held={}, ticks=100, region=12850, diaryDone=False, noSpace=False, freeSlot=5, refuseAdd=False,
                hands=None, draws=[], attributes={}, active=True, charge=1000)
    base.update(changes)
    return base


def requests():
    table = plants()
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="names")])]

    # SoftclayPlugin: one clay is made at once; more open the dialogue, whose create runs the pulse.
    waters = [BOWL_OF_WATER, BUCKET_OF_WATER, JUG_OF_WATER]
    for water in waters:
        for used, with_ in [(water, CLAY), (CLAY, water)]:
            for region in [12341, 12850]:
                for done in [False, True]:
                    cases.append(dict(state=state(held=held((CLAY, 1), (water, 1)), region=region, diaryDone=done),
                                      ops=[clay(used, with_), clay(used, with_)]))
            cases.append(dict(state=state(held=held((CLAY, 1))), ops=[clay(used, with_)]))
            for clays, waters_held in [(0, 3), (2, 2), (5, 3), (3, 0), (4, 9)]:
                for amount in [1, 3, 5, 0, -1]:
                    cases.append(dict(state=state(held=held((CLAY, clays), (water, waters_held)), region=12341),
                                      ops=[clay(used, with_), get_all(), create(amount)] + [PULSE] * 7))
    # A use of two clays, or of clay with something else: removeItem stays null.
    for used, with_ in [(CLAY, CLAY), (CLAY, 995), (None, CLAY)]:
        for clays in [0, 1, 2]:
            cases.append(dict(state=state(held=held((CLAY, clays), (BOWL_OF_WATER, 1))),
                              ops=[clay(used, with_), create(2), PULSE, PULSE]))
    # The world changes under a running pulse.
    for changed in [dict(held=held((CLAY, 1))), dict(held=held((BUCKET_OF_WATER, 4))), dict(region=12341)]:
        cases.append(dict(state=state(held=held((CLAY, 6), (BUCKET_OF_WATER, 6))),
                          ops=[clay(BUCKET_OF_WATER, CLAY), create(6), PULSE, PULSE, change(**changed)] + [PULSE] * 5))
    cases.append(dict(state=state(), ops=[create(1), get_all(), PULSE]))

    # FieldPickingPlugin: every plant picked, then its pulse.
    for plant in table:
        option = "take-cutting" if plant["id"] == 3511 else "pick"
        for active in [True, False]:
            cases.append(dict(state=state(active=active), ops=[pick(plant["id"], option), PULSE, PULSE]))
        cases.append(dict(state=state(refuseAdd=True), ops=[pick(plant["id"], option), PULSE]))
        if plant["name"].startswith("NETTLES"):
            for hands in [1059, 776, 2902, 1]:
                cases.append(dict(state=state(hands=hands), ops=[pick(plant["id"]), PULSE]))
    # The delay, an unknown id, a full inventory and no free slot.
    for ticks, delay in [(100, 101), (100, 100), (100, 99), (5, 103)]:
        cases.append(dict(state=state(ticks=ticks, attributes={"delay:picking": delay}), ops=[pick(1161), PULSE]))
    for id in [1, 2073 - 1, 5006 + 1]:
        cases.append(dict(state=state(), ops=[pick(id)]))
    cases.append(dict(state=state(noSpace=True), ops=[pick(1161), PULSE]))
    cases.append(dict(state=state(freeSlot=-1), ops=[pick(1161), PULSE]))
    cases.append(dict(state=state(noSpace=True, freeSlot=-1), ops=[pick(313)]))
    # The potato's seed draw.
    for draw in [0, 1, 9]:
        cases.append(dict(state=state(draws=[draw]), ops=[pick(312), PULSE]))
    # Flax: the charge, and when it runs out.
    for charge in [1000, 1001, 1002, 1005, 1007, 1008, 1009, 1050]:
        for draw in [0, 3, 5]:
            cases.append(dict(state=state(charge=charge, draws=[draw]), ops=[pick(2646), PULSE, PULSE]))
    cases.append(dict(state=state(charge=1000, draws=[0] * 12),
                      ops=[pick(2646), PULSE, change(ticks=102), pick(2646), PULSE, change(ticks=104), pick(2646), PULSE]))
    # The same plant picked twice: the delay holds the second.
    cases.append(dict(state=state(), ops=[pick(1161), PULSE, pick(1161), change(ticks=103), pick(1161), PULSE]))
    # Options other than "pick" still reach handle.
    cases.append(dict(state=state(), ops=[pick(1161, "take-cutting"), PULSE, pick(3511, "pick"), PULSE]))

    # MillingListener: the hopper, its controls and the flour bin.
    controls = [2718, 2721, 24072, 2720, 22424]
    bins = [1782, 5792, 22420, 22421, 24070, 36878]
    hoppers = [36881, 2717, 24071, 2716, 22422]
    for control in controls:
        for hopper, grain, corn in [(0, 0, 0), (GRAIN, 0, 0), (SWEETCORN, 0, 0), (GRAIN, 29, 1), (GRAIN, 30, 0), (SWEETCORN, 3, 27),
                                    (SWEETCORN, 0, 30), (GRAIN, 5, 2), (995, 1, 1)]:
            attributes = {k: v for k, v in [("milling:hopper", hopper), ("milling:grain", grain), ("milling:sweetcorn", corn)] if v}
            cases.append(dict(state=state(attributes=attributes), ops=[interact(0, control), interact(0, control)]))
    for which in [1, 2]:
        for bin_ in bins:
            for pots, grain, corn in [(0, 3, 0), (1, 0, 0), (1, 2, 0), (1, 1, 0), (2, 1, 1), (1, 0, 2), (3, 1, 0), (1, 0, 1)]:
                attributes = {k: v for k, v in [("milling:grain", grain), ("milling:sweetcorn", corn)] if v}
                ops = [interact(1, bin_), interact(1, bin_)] if which == 1 else [use(1, EMPTY_POT, bin_), use(1, EMPTY_POT, bin_)]
                cases.append(dict(state=state(held=held((EMPTY_POT, pots)), attributes=attributes), ops=ops))
        cases.append(dict(state=state(held=held((EMPTY_POT, 1)), attributes={"milling:grain": 1}, refuseAdd=True),
                          ops=[interact(1, 1782) if which == 1 else use(1, EMPTY_POT, 1782)]))
    for hopper in hoppers:
        for used in [GRAIN, SWEETCORN]:
            for held_, before in [(1, 0), (0, 0), (2, GRAIN), (1, SWEETCORN)]:
                attributes = {"milling:hopper": before} if before else {}
                cases.append(dict(state=state(held=held((used, held_)), attributes=attributes),
                                  ops=[use(0, used, hopper), use(0, used, hopper)]))
    # The whole windmill: grain in, controls, flour out, twice.
    cases.append(dict(state=state(held=held((GRAIN, 3), (EMPTY_POT, 3))),
                      ops=[use(0, GRAIN, 2717), interact(0, 2718), use(0, GRAIN, 2717), interact(0, 2718),
                           interact(1, 1782), use(1, EMPTY_POT, 1782), interact(1, 1782)]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
