"""Designed corpus for light sources and snelms. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global"
TINDERBOX, CHISEL = 590, 1755
# Declared names; the live world reads the cache's.
NAMES = {33: "Lit candle", 594: "Lit torch", 4531: "Candle lantern", 4524: "Oil lamp", 5013: "Mining helmet"}


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def tables():
    lights = re.findall(r"^    ([A-Z_]+)\((\d+),(\d+),(\d+),(\d+),(true|false)\)[,;]$",
                        text("skill/crafting/lightsources/LightSources.kt"), re.M)
    shells = re.findall(r"\{ (\d+), (\d+) \}", text("skill/crafting/SnelmCraftPlugin.java"))
    if len(lights) != 11 or len(shells) != 9:
        raise RuntimeError("LightSources or SnelmCraftPlugin differs from the 11 and 9 rows this corpus expects")
    return ([dict(name=n, empty=int(e), full=int(f), lit=int(l), level=int(v)) for n, e, f, l, v, _ in lights],
            [(int(a), int(b)) for a, b in shells])


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def item(id, slot=0, amount=1):
    return [id, amount, slot]


def change(**changes):
    return dict(op="set", state=changes)


def handle(plugin, used, with_):
    return dict(op="handle", plugin=plugin, used=used, **{"with": with_})


def none(plugin):
    return dict(op="handle", plugin=plugin, none=True)


def extinguish(node):
    return dict(op="extinguish", node=node)


PULSE, STOP = dict(op="pulse"), dict(op="stop")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    lights, shells = tables()

    def state(crafting=99, firemaking=99, static=99, **changes):
        base = dict(level={"11": firemaking, "12": crafting}, static={"12": static}, held={}, region=12850, near=False,
                    at=[3222, 3218, 0], active=None, renamed={})
        base.update(changes)
        return base

    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"), dict(op="names")])]

    # LanternCrafting over its keys and the items around them.
    useds = [4527, 4540, 4544, 36, 1607, 0]
    withs = [36, 38, 4525, 4542, 1607, 590, 4527]
    for crafting in [20, 19]:
        for stock in [held(*[(i, 1) for i in useds + withs]), {}]:
            cases.append(dict(state=state(crafting=crafting, held=stock),
                              ops=[none("lantern")] + [handle("lantern", item(u, 1), item(w, 2)) for u in useds for w in withs]))

    # LightSourceLighter: the tinderbox with every light, and every key with the tinderbox.
    ids = sorted({x for l in lights for x in (l["full"], l["lit"], l["empty"])} | {0, 590, 1607})
    for firemaking in [0, 3, 4, 11, 12, 26, 48, 49, 65, 99]:
        stock = held(*[(i, 1) for i in ids])
        cases.append(dict(state=state(firemaking=firemaking, held=stock),
                          ops=[none("lighter")] + [handle("lighter", item(TINDERBOX, 0), item(i, 4)) for i in ids]
                          + [handle("lighter", item(i, 4), item(TINDERBOX, 0)) for i in ids]))
    cases.append(dict(state=state(held={}), ops=[handle("lighter", item(TINDERBOX), item(i, 3)) for i in ids]))
    # The damp platform and Temple of Ikov's dark basement.
    for region, near in [(11059, False), (11059, True), (10648, False), (10648, True), (10647, True)]:
        for firemaking in [99, 1]:
            cases.append(dict(state=state(firemaking=firemaking, region=region, near=near, at=[2640, 9740, 0],
                                          held=held((36, 1), (4537, 1))),
                              ops=[handle("lighter", item(TINDERBOX), item(36, 1)), handle("lighter", item(4537, 2), item(TINDERBOX)),
                                   handle("lighter", item(TINDERBOX), item(4527, 3))]))

    # LightSourceExtinguisher over the lit, the full and other items.
    nodes = [item(i, 5) for i in ids] + [None]
    for stock in [held(*[(i, 1) for i in ids]), {}]:
        cases.append(dict(state=state(held=stock), ops=[extinguish(n) for n in nodes]))
    for active, renamed in [(33, {}), (4531, {}), (None, {}), (33, {"33": None}), (5013, {"5013": "MINING Helmet"})]:
        cases.append(dict(state=state(region=10648, active=active, renamed=renamed, held=held((33, 1))),
                          ops=[extinguish(item(33, 2)), extinguish(item(4527, 2)), extinguish(None)]))

    # SnelmCraftPlugin over every shell, the helmets and other items, with the pulse to its end.
    for shell, helmet in shells:
        for static in [15, 14]:
            for slot in [3, -1, 28]:
                cases.append(dict(state=state(static=static, held=held((shell, 1), (CHISEL, 1))),
                                  ops=[handle("snelm", item(shell, slot), item(CHISEL, 0)), PULSE, PULSE, STOP, PULSE]))
        cases.append(dict(state=state(), ops=[handle("snelm", item(helmet, 2), item(CHISEL, 0)), PULSE]))
    for used in [None, item(CHISEL, 1), item(0, 1)]:
        cases.append(dict(state=state(), ops=[handle("snelm", used, item(shells[0][0], 2)), PULSE]))
    # The level drops between the start and the reward.
    cases.append(dict(state=state(static=15), ops=[handle("snelm", item(shells[2][0], 4), item(CHISEL)), change(static={"12": 1}),
                                                   PULSE, STOP]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def names():
    """The declared name table as the ItemDefinition adapter's rows."""
    return ",\n        ".join('{"%d", "%s"}' % (id, name) for id, name in NAMES.items())
