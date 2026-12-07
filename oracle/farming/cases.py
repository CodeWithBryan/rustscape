"""Designed farming corpus. Plantable and FarmingPatch rows are read from the pinned source, not typed here."""
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
FARMING = ROOT / "reference/server/Server/src/main/content/global/skill/farming"


def text(name):
    return (FARMING / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def plantables():
    """Each constant's name, value, stages and patch type, from the pinned enum."""
    body = text("Plantable.kt").split("enum class Plantable", 1)[1].split(";\n", 1)[0].split("{", 1)[1]
    out = []
    for m in re.finditer(r"^\s*([A-Z_]+)\(\s*Items\.\w+\s*,\s*\"[^\"]*\"\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,[^,]*,[^,]*,[^,]*,\s*\d+\s*,\s*PatchType\.([A-Z_]+)", body, re.M):
        out.append(dict(name=m.group(1), value=int(m.group(2)), stages=int(m.group(3)), type=m.group(4)))
    if len(out) != 61:
        raise RuntimeError(f"Plantable differs from the 61 constants this corpus expects ({len(out)})")
    return out


def patches():
    out = [dict(name=n, varbit=int(v), type=t) for n, v, t in
           re.findall(r"^\s*([A-Z_]+)\((\d+),\s*PatchType\.([A-Z_]+)\)", text("FarmingPatch.kt"), re.M)]
    if len(out) != 45:
        raise RuntimeError("FarmingPatch differs from the 45 constants this corpus expects")
    return out


NODES = (list(range(8550, 8558)) + list(range(7847, 7854)) + list(range(8150, 8157)) + list(range(8388, 8392)) + [19147]
         + list(range(7962, 7966)) + list(range(8173, 8177)) + list(range(7577, 7581)) + [23760, 7572, 8337, 27197, 7771, 7807]
         + [8382, 8383, 8338, 18816, 21950, 28919])


def child_name(index):
    return "Patch" if (index & 0x3F) <= 3 else f"Crop {index}"


def defs():
    """The synthetic patch definitions: node i carries the i-th patch's varbit (the last patches have no node), its
    children are 200 ids named by the state they show; one node has no children and one lists -1."""
    ps = patches()
    nodes, names = {}, {}
    children = list(range(1000, 1200))
    for i, c in enumerate(children):
        names[str(c)] = child_name(i)
    names["1199"] = "Patch"  # the child shown for an index past the list
    for i, node in enumerate(NODES):
        varbit = ps[i]["varbit"] if i < len(ps) - 2 else 9000 + i
        nodes[str(node)] = dict(varbit=varbit, name=f"Node {node}", children=children)
    # The herb patch at Port Phasmatys: no children (getChildObjectAtIndex answers the node itself).
    nodes[str(NODES[12])]["children"] = None
    # The Ardougne bush: a -1 child and a -1 last child.
    nodes[str(NODES[41])]["children"] = [1000, 1001, 1002, 1003, -1, -1]
    return dict(nodes=nodes, names=names)


def state(**changes):
    base = dict(username="farmer", clock=1_000_000_000, minute=7, ticks=100, draws=[], varbits={})
    base.update(changes)
    return base


def op(name, **args):
    return dict(op=name, **args)


def call(patch, method, **args):
    return dict(op="call", patch=patch, method=method, **args)


def put(patch, **fields):
    return dict(op="set", patch=patch, fields=fields)


QUERIES = ["isWeedy", "isEmptyAndWeeded", "isGrown", "getFruitOrBerryCount", "getStageGrowthMinutes", "isCheckable",
           "isFertilized", "isChoppedFruitTree", "isFlowerProtected"]
NO_DISEASE = 127


def first_patch(kind):
    return next(p for p in patches() if p["type"] == kind)


def requests():
    ps = patches()
    pl = plantables()
    cases = [dict(state=state(), ops=[op("data")], defs=defs())]
    # Every plantable in the first patch of its type: planted on an empty patch, grown to the end and past it.
    for p in pl:
        patch = first_patch(p["type"])
        ops = [op("varbit", id=patch["varbit"], value=3), call(patch["name"], "plant", arg=p["name"])]
        ops += [call(patch["name"], q) for q in QUERIES]
        for _ in range(max(p["stages"], 0) + 4):
            ops.append(call(patch["name"], "update"))
        ops += [call(patch["name"], q) for q in QUERIES]
        ops += [call(patch["name"], "setNewHarvestAmount"), put(patch["name"], compost="COMPOST"),
                call(patch["name"], "setNewHarvestAmount"), put(patch["name"], compost="SUPERCOMPOST"),
                call(patch["name"], "setNewHarvestAmount"), call(patch["name"], "regrowIfTreeStump")]
        cases.append(dict(state=state(draws=[NO_DISEASE] * 40), ops=ops))
    # Disease and death for every plantable, after a stage: disease, death, the cure on a living one, water.
    for p in pl:
        patch = first_patch(p["type"])
        n = patch["name"]
        ops = [op("varbit", id=patch["varbit"], value=3), call(n, "plant", arg=p["name"]), call(n, "update"),
               call(n, "update"), call(n, "isWeedy"), call(n, "update"), call(n, "update"), call(n, "cureDisease")]
        cases.append(dict(state=state(draws=[NO_DISEASE, 0, 0, 0, 0]), ops=ops))
        ops = [op("varbit", id=patch["varbit"], value=3), call(n, "plant", arg=p["name"]), call(n, "update"),
               call(n, "update"), call(n, "cureDisease"), call(n, "update"), call(n, "water"), call(n, "update")]
        cases.append(dict(state=state(draws=[NO_DISEASE, 0, NO_DISEASE, 0]), ops=ops))
    # The disease roll's bounds with each compost and a forced disease (diseaseMod < 0).
    for compost in ["NONE", "COMPOST", "SUPERCOMPOST"]:
        for draw in [0, 4, 5, 9, 10, 17, 18, 127]:
            ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
                   put("S_FALADOR_ALLOTMENT_NW", compost=compost, stage=1), call("S_FALADOR_ALLOTMENT_NW", "update")]
            cases.append(dict(state=state(draws=[draw]), ops=ops))
    for draw in [0, 50, 127]:
        ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
               put("S_FALADOR_ALLOTMENT_NW", diseaseMod=-1, stage=1), call("S_FALADOR_ALLOTMENT_NW", "update"),
               put("S_FALADOR_ALLOTMENT_NW", diseaseMod=-5, protectionPaid=True), call("S_FALADOR_ALLOTMENT_NW", "update")]
        cases.append(dict(state=state(draws=[draw, draw]), ops=ops))
    # Protections: paid, watered, the troll stronghold herb patch, poison ivy, evil turnips, a grown crop.
    for patch, plant in [("TROLL_STRONGHOLD_HERB", "GUAM_SEED"), ("TROLL_STRONGHOLD_HERB", "SPIRIT_WEED_SEED"),
                         ("CATHERBY_HERB_CE", "SPIRIT_WEED_SEED"), ("CHAMPIONS_GUILD_BUSH", "POISON_IVY_SEED"),
                         ("EVIL_TURNIP", "EVIL_TURNIP_SEED")]:
        v = next(p["varbit"] for p in ps if p["name"] == patch)
        ops = [op("varbit", id=v, value=3), call(patch, "plant", arg=plant)] + [call(patch, "update")] * 6
        cases.append(dict(state=state(draws=[0] * 10), ops=ops))
    for fields in [dict(protectionPaid=True), dict(watered=True)]:
        ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
               put("S_FALADOR_ALLOTMENT_NW", stage=1, **fields), call("S_FALADOR_ALLOTMENT_NW", "update")]
        cases.append(dict(state=state(draws=[0]), ops=ops))
    # Flower protection of every allotment, by every flower in its flower patch, grown or not.
    allotments = [p for p in ps if p["type"] == "ALLOTMENT"]
    flowers = {"S_FALADOR": ("S_FALADOR_FLOWER_C", 728), "CATHERBY": ("CATHERBY_FLOWER_C", 729),
               "ARDOUGNE": ("ARDOUGNE_FLOWER_C", 730), "PORT_PHAS": ("PORT_PHAS_FLOWER_C", 731)}
    crops = [p["name"] for p in pl if p["type"] == "ALLOTMENT"]
    for a in allotments:
        town = next((t for t in flowers if a["name"].startswith(t)), None)
        for crop in crops:
            for flower in ["MARIGOLD_SEED", "ROSEMARY_SEED", "NASTURTIUM_SEED", "WHITE_LILY_SEED", "SCARECROW", None]:
                for grown in [False, True]:
                    if town is None and (flower is not None or grown):
                        continue
                    ops = [op("varbit", id=a["varbit"], value=3), call(a["name"], "plant", arg=crop),
                           put(a["name"], stage=1)]
                    if flower is not None:
                        fname, fvarbit = flowers[town]
                        stages = next(p["stages"] for p in pl if p["name"] == flower)
                        ops += [op("varbit", id=fvarbit, value=3), call(fname, "plant", arg=flower),
                                put(fname, stage=stages if grown else 1)]
                    ops += [call(a["name"], "isFlowerProtected"), call(a["name"], "update")]
                    cases.append(dict(state=state(draws=[0]), ops=ops))
    # Weeds: a weedy patch grows back one state a cycle; raking-like state changes.
    for start in [0, 1, 2, 3, 4]:
        for patch in ["S_FALADOR_ALLOTMENT_NW", "S_FALADOR_HERB_NE", "LUMBRIDGE_TREE", "S_FALADOR_FLOWER_C"]:
            v = next(p["varbit"] for p in ps if p["name"] == patch)
            ops = [op("varbit", id=v, value=start), put(patch, stage=start)] + [call(patch, "update")] * 4
            ops += [call(patch, "setCurrentState", arg=2), call(patch, "clear"), call(patch, "isEmptyAndWeeded")]
            cases.append(dict(state=state(draws=[NO_DISEASE] * 4), ops=ops))
    # rollLivesDecrement: every herb at three levels, with and without magic secateurs; the chance patches.
    herbs = [p["name"] for p in pl if p["type"] == "HERB_PATCH"]
    for herb in herbs + ["POTATO_SEED"]:
        for level in [1, 40, 99]:
            for magic in [False, True]:
                ops = [op("varbit", id=780, value=3), call("S_FALADOR_HERB_NE", "plant", arg=herb),
                       put("S_FALADOR_HERB_NE", cropLives=2)]
                ops += [call("S_FALADOR_HERB_NE", "rollLivesDecrement", level=level, magic=magic)] * 3
                cases.append(dict(state=state(draws=[30, 60, 255]), ops=ops))
    for patch, plant in [("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED"), ("LUMBRIDGE_HOPS", "BARLEY_SEED"),
                         ("ALKHARID_CACTUS", "CACTUS_SEED"), ("LUMBRIDGE_TREE", "OAK_SAPLING")]:
        v = next(p["varbit"] for p in ps if p["name"] == patch)
        for magic in [False, True]:
            ops = [op("varbit", id=v, value=3), call(patch, "plant", arg=plant), put(patch, cropLives=2)]
            ops += [call(patch, "rollLivesDecrement", level=50, magic=magic)] * 4
            cases.append(dict(state=state(draws=[1, 0, 1, 5]), ops=ops))
    # ensureStateSanity and setVisualState on every patch for interesting states.
    for patch in ps:
        ops = []
        for s in [0, 3, 4, 0x41, 0x43, 0x44, 0x82, 0x83, 0xC2, 7, 0x47, 0x87, 300, -1]:
            ops += [call(patch["name"], "ensureStateSanity", arg=s), call(patch["name"], "setVisualState", arg=s)]
        cases.append(dict(state=state(), ops=ops))
    # Check-health states: the flag on every patch type (non-checkable types warn), with and without a plantable.
    for patch in ps:
        kind_plant = next((p["name"] for p in pl if p["type"] == patch["type"]), None)
        for plant in [kind_plant, None]:
            fields = dict(checkHealth=True, stage=2)
            if plant:
                fields["plantable"] = plant
            ops = [put(patch["name"], **fields), call(patch["name"], "updateBit"), call(patch["name"], "update")]
            cases.append(dict(state=state(draws=[NO_DISEASE]), ops=ops))
    # Dead and diseased display of every plantable at a few stages.
    for p in pl:
        patch = first_patch(p["type"])
        for stage in [1, 2]:
            for fields in [dict(diseased=True), dict(dead=True), dict(dead=True, diseased=True), dict(watered=True)]:
                ops = [put(patch["name"], plantable=p["name"], stage=stage, **fields), call(patch["name"], "updateBit")]
                cases.append(dict(state=state(), ops=ops))
    # Fruit trees, bushes, cacti and calquats restock; a chopped fruit tree; tree stumps regrow; willow branches.
    for patch, plant in [("CATHERBY_FRUIT_TREE", "APPLE_SAPLING"), ("CHAMPIONS_GUILD_BUSH", "REDBERRY_SEED"),
                         ("ALKHARID_CACTUS", "CACTUS_SEED"), ("CALQUAT_TREE", "CALQUAT_SAPLING"),
                         ("LUMBRIDGE_TREE", "WILLOW_SAPLING"), ("LUMBRIDGE_TREE", "MAGIC_SAPLING")]:
        prow = next(p for p in pl if p["name"] == plant)
        v = next(p["varbit"] for p in ps if p["name"] == patch)
        full = prow["value"] + prow["stages"]
        ops = [put(patch, plantable=plant, stage=prow["stages"]), op("varbit", id=v, value=full)]
        ops += [call(patch, "update"), call(patch, "getFruitOrBerryCount")] * 8
        ops += [op("varbit", id=v, value=prow["value"] + 25), call(patch, "isChoppedFruitTree"),
                op("varbit", id=v, value=full + 2), call(patch, "regrowIfTreeStump"), call(patch, "getStageGrowthMinutes")]
        cases.append(dict(state=state(draws=[NO_DISEASE] * 20), ops=ops))
    # CropGrowth.run: windows of nextGrowth around the clock, several patches, the weed timer, removal at state 0.
    clock = 1_000_000_000
    for offset in [-1, 0, 239_999, 240_000, 240_001, 10_000_000]:
        ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
               put("S_FALADOR_ALLOTMENT_NW", nextGrowth=clock + offset), op("run")]
        cases.append(dict(state=state(draws=[NO_DISEASE] * 4), ops=ops))
    ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
           op("varbit", id=780, value=3), call("S_FALADOR_HERB_NE", "plant", arg="GUAM_SEED"),
           op("varbit", id=728, value=3), call("S_FALADOR_FLOWER_C", "plant", arg="MARIGOLD_SEED"),
           op("get", patch="S_FALADOR_ALLOTMENT_SE", add=True), op("varbit", id=709, value=0),
           op("get", patch="CATHERBY_HERB_CE", add=True), op("varbit", id=781, value=2),
           op("get", patch="LUMBRIDGE_TREE", add=False)]
    for i in range(12):
        ops += [op("clock", value=clock + 600_000 * (i + 1) * 5), op("run")]
    cases.append(dict(state=state(draws=[NO_DISEASE, 3, NO_DISEASE, NO_DISEASE, 50, 90] * 20), ops=ops))
    for diseaseMod in [0, -1]:
        ops = [op("varbit", id=780, value=3), call("S_FALADOR_HERB_NE", "plant", arg="GUAM_SEED"),
               put("S_FALADOR_HERB_NE", diseaseMod=diseaseMod, nextGrowth=clock - 1), op("run"),
               put("S_FALADOR_HERB_NE", nextGrowth=clock - 1), op("run"), op("run")]
        cases.append(dict(state=state(draws=[0, 0, 0]), ops=ops))
    # Dead and chopped fruit trees do not grow; a state-0 patch leaves the map.
    ops = [put("CATHERBY_FRUIT_TREE", plantable="APPLE_SAPLING", stage=6), op("varbit", id=707, value=8 + 25),
           put("S_FALADOR_ALLOTMENT_NW", plantable="POTATO_SEED", stage=2, dead=True), op("varbit", id=708, value=8),
           put("S_FALADOR_HERB_NE", stage=0, nextGrowth=5), op("varbit", id=780, value=1), op("run"), op("run")]
    cases.append(dict(state=state(draws=[NO_DISEASE] * 8), ops=ops))
    # The initial delay for every minute of the hour.
    for minute in range(60):
        cases.append(dict(state=state(minute=minute), ops=[op("get", patch="S_FALADOR_ALLOTMENT_NW", add=True), op("delay")]))
    # Save and load: a mixed map, saved, loaded fresh and caught up after offline time.
    base_ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
                op("varbit", id=780, value=3), call("S_FALADOR_HERB_NE", "plant", arg="RANARR_SEED"),
                put("S_FALADOR_HERB_NE", compost="SUPERCOMPOST", protectionPaid=True, cropLives=5, harvestAmt=2),
                op("get", patch="CATHERBY_ALLOTMENT_N", add=True), op("varbit", id=710, value=1),
                put("CHAMPIONS_GUILD_BUSH", plantable="REDBERRY_SEED", stage=5), op("varbit", id=732, value=10),
                put("CATHERBY_FRUIT_TREE", plantable="APPLE_SAPLING", stage=6), op("varbit", id=707, value=16),
                put("LUMBRIDGE_TREE", plantable="WILLOW_SAPLING", stage=6, harvestAmt=2), op("varbit", id=703, value=21),
                op("save")]
    cases.append(dict(state=state(draws=[NO_DISEASE] * 4), ops=base_ops))
    saved = [
        dict(o=0, pl=7, st=1, state=7, ng=clock - 1, ha=1, cl=3, c=0),
        dict(o=0, pl=7, st=1, state=9, ng=clock - 1, ha=1, cl=3, c=1),
        dict(o=10, pl=43, st=0, state=32, ng=clock - 30 * 60_000, ha=1, cl=3, c=2),
        dict(o=10, pl=43, st=2, state=33, ng=clock + 1, ha=1, cl=3, c=0),
        dict(o=2, pl=-1, st=0, state=1, ng=0, ha=0, cl=3, c=0),
        dict(o=34, pl=33, st=5, state=10, ng=clock - 200 * 60_000, ha=0, cl=3, c=0),
        dict(o=22, pl=26, st=6, state=16, ng=clock - 1000 * 60_000, ha=0, cl=3, c=0),
        dict(o=20, pl=22, st=6, state=21, ng=clock - 100 * 60_000, ha=2, cl=3, c=0),
        dict(o=22, pl=26, st=6, state=33, ng=clock - 1000 * 60_000, ha=0, cl=3, c=0),
    ]
    for row in saved:
        for dead in [False, True]:
            patch = dict(**{"patch-ordinal": row["o"], "patch-plantable-ordinal": row["pl"], "patch-watered": False,
                            "patch-diseased": False, "patch-dead": dead, "patch-stage": row["st"],
                            "patch-state": row["state"], "patch-nextGrowth": row["ng"], "patch-harvestAmt": row["ha"],
                            "patch-checkHealth": False, "patch-compost": row["c"], "patch-paidprot": False,
                            "patch-croplives": row["cl"]})
            data = json.dumps(dict(patches=[patch]))
            cases.append(dict(state=state(draws=[NO_DISEASE] * 30), ops=[op("load", data=data, register=True), op("save")]))
    # Older saves and malformed ones.
    old = {"patch-ordinal": 0, "patch-plantable-ordinal": 7, "patch-watered": False, "patch-diseased": False,
           "patch-dead": False, "patch-stage": 2, "patch-state": 8, "patch-nextGrowth": "123",
           "patch-checkHealth": False, "patch-compost": 0, "patch-paidprot": True}
    bad = [old, dict(old, **{"patch-ordinal": 45}), dict(old, **{"patch-plantable-ordinal": 61}),
           dict(old, **{"patch-compost": 3}), dict(old, **{"patch-watered": "false"}),
           {k: v for k, v in old.items() if k != "patch-dead"}, dict(old, **{"patch-stage": "x"}),
           dict(old, **{"patch-nextGrowth": "9999999999999"}), dict(old, **{"patch-state": 300})]
    for row in bad:
        data = json.dumps(dict(patches=[row, dict(row, **{"patch-stage": 1})]))
        cases.append(dict(state=state(), ops=[op("load", data=data, register=False), op("save")]))
    cases.append(dict(state=state(), ops=[op("load", data="{}", register=False)]))
    # Draws run out in the middle of a growth cycle.
    ops = [op("varbit", id=708, value=3), call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED"),
           call("S_FALADOR_ALLOTMENT_NW", "update"), call("S_FALADOR_ALLOTMENT_NW", "update")]
    cases.append(dict(state=state(draws=[NO_DISEASE]), ops=ops))
    for i, case in enumerate(cases):
        case["id"] = i
    return cases


def census(out):
    kinds = {}
    for case in out:
        for row in case["expected"]:
            for event in row["trace"]:
                kinds[event[0]] = kinds.get(event[0], 0) + 1
            if "throws" in row:
                kinds["throws:" + row["throws"]] = kinds.get("throws:" + row["throws"], 0) + 1
    return dict(sorted(kinds.items()))
