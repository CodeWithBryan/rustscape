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
    # The compost bins: 7836-7839 carry the bins' varbits, each with two children; 7840 carries none of them.
    for i, node in enumerate(BIN_NODES):
        nodes[str(node)] = dict(varbit=740 + i if node != 7840 else 744, name="Compost Bin", children=[7810 + 2 * i, 7811 + 2 * i])
    return dict(nodes=nodes, names=names, items=ITEM_NAMES, durations=DURATIONS)


# The item names and animation durations the handlers read (declared case state, as the definitions answer).
ITEM_NAMES = {"5341": "Rake", "5343": "Seed dibber", "952": "Spade", "6032": "Compost", "6034": "Supercompost",
              "5325": "Gardening trowel"}
DURATIONS = {"830": 3, "2272": 2, "2288": 5, "2291": 1, "2281": 2, "879": 4, "832": 1, "2259": 4, "8905": 2}
BIN_NODES = [7836, 7837, 7838, 7839, 7840]
BINS = ["FALADOR_COMPOST", "CATHERBY_COMPOST", "PORT_PHAS_COMPOST", "ARDOUGNE_COMPOST"]


def seed_items():
    """Each plantable's item id, from the pinned enum's Items constant."""
    body = text("Plantable.kt").split("enum class Plantable", 1)[1].split(";\n", 1)[0]
    out = {m.group(1): int(m.group(2)) for m in re.finditer(r"^\s*([A-Z_]+)\(\s*Items\.\w+?_(\d+)\s*,", body, re.M)}
    if len(out) != 61:
        raise RuntimeError("Plantable item ids differ from the 61 constants this corpus expects")
    return out


def node_of(patch):
    """The synthetic node carrying the patch's varbit."""
    i = next(i for i, p in enumerate(patches()) if p["name"] == patch)
    return NODES[i]


TOOLS = {"5341": 1, "5343": 1, "952": 1, "5329": 1, "5325": 1}


def act_state(held=None, **changes):
    base = dict(held=dict(TOOLS if held is None else held), level=99, space=True, myArms=True, taskDone=False,
                ent=False)
    base.update(changes)
    return state(**base)


def action_cases():
    """UseWithPatchHandler, PatchRaker, CropHarvester and InspectionHandler over every patch type."""
    ps = patches()
    pl = plantables()
    seeds = seed_items()
    cases = []
    live = [p for p in ps if node_of(p["name"]) is not None and ps.index(p) < 43]

    def start(patch, value):
        return [op("get", patch=patch, add=True), op("varbit", id=next(p["varbit"] for p in ps if p["name"] == patch), value=value)]

    cases.append(dict(state=act_state(), ops=[op("listen")]))
    # The rake on every patch at every weed state, the pulse run to its end, then once more on the weeded patch.
    for p in live:
        for value in [0, 1, 2, 3]:
            ops = start(p["name"], value) + [put(p["name"], stage=value), op("use", item=5341, amount=1, object=node_of(p["name"]))]
            ops += [op("pulse", index=0)] * (5 - value if value < 3 else 0)
            ops += [op("use", item=5341, amount=1, object=node_of(p["name"]))]
            cases.append(dict(state=act_state(), ops=ops))
    # Every plantable used on every live patch: its own patch type plants (both script stages), the others refuse.
    for plant in pl:
        for p in live:
            if p["type"] != plant["type"] and p["name"] not in ("S_FALADOR_ALLOTMENT_NW", "S_FALADOR_HERB_NE", "LUMBRIDGE_TREE"):
                continue
            held = dict(TOOLS); held[str(seeds[plant["name"]])] = 4
            ops = start(p["name"], 3) + [put(p["name"], stage=3),
                   op("use", item=seeds[plant["name"]], amount=1, object=node_of(p["name"])),
                   op("script", index=0, stage=0), op("script", index=0, stage=1), op("script", index=0, stage=2)]
            cases.append(dict(state=act_state(held=held), ops=ops))
    # The plant refusals: level, weeds, something growing, seeds missing, tools missing, the spirit tree, the diary.
    def plant_case(patch, plant, value=3, held=None, ops_after=(), **st):
        h = dict(TOOLS) if held is None else held
        h.setdefault(str(seeds[plant]), 4)
        ops = start(patch, value) + [op("use", item=seeds[plant], amount=1, object=node_of(patch)),
                                     op("script", index=0, stage=0), op("script", index=0, stage=1)]
        cases.append(dict(state=act_state(held=h, **st), ops=list(ops_after) + ops))
    plant_case("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", level=0)
    plant_case("S_FALADOR_ALLOTMENT_NW", "WATERMELON_SEED", level=46)
    for value in [0, 1, 2, 4, 10]:
        plant_case("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", value=value)
    plant_case("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", held={"5318": 2, "5343": 1})
    plant_case("S_FALADOR_HERB_NE", "GUAM_SEED", held={"5291": 0, "5343": 1})
    plant_case("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", held={"5318": 3})
    plant_case("LUMBRIDGE_TREE", "OAK_SAPLING", held={"5370": 1, "5343": 1})
    plant_case("S_FALADOR_FLOWER_C", "SCARECROW", held={"6059": 1})
    plant_case("S_FALADOR_FLOWER_C", "MARIGOLD_SEED", held={"5096": 1})
    for varbit in [720, 722, 724]:
        plant_case("ETCETERIA_SPIRIT_TREE", "SPIRIT_SAPLING", ops_after=[op("varbit", id=varbit, value=4)])
    plant_case("PORT_SARIM_SPIRIT_TREE", "SPIRIT_SAPLING", ops_after=[op("varbit", id=724, value=3)])
    for done in [False, True]:
        plant_case("MCGRUBOR_HOPS", "JUTE_SEED", taskDone=done)
        plant_case("LUMBRIDGE_HOPS", "JUTE_SEED", taskDone=done)
    plant_case("LUMBRIDGE_HOPS", "HAMMERSTONE_SEED", held={"5307": 3, "5343": 1})
    for my_arms in [False, True]:
        plant_case("TROLL_STRONGHOLD_HERB", "GUAM_SEED", myArms=my_arms)
    # The seed dibber, an item that is not a plantable, an object that is no patch.
    for item in [5343, 995, 5329, 7409]:
        cases.append(dict(state=act_state(), ops=start("S_FALADOR_ALLOTMENT_NW", 3) + [op("use", item=item, amount=1, object=8550)]))
    cases.append(dict(state=act_state(), ops=start("S_FALADOR_ALLOTMENT_NW", 3) + [op("use", item=5341, amount=1, object=1000)]))
    # Watering cans on allotments, flowers, hops and a herb patch in every state.
    for patch, plant in [("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED"), ("S_FALADOR_FLOWER_C", "MARIGOLD_SEED"),
                         ("S_FALADOR_FLOWER_C", "SCARECROW"), ("LUMBRIDGE_HOPS", "HAMMERSTONE_SEED"),
                         ("S_FALADOR_HERB_NE", "GUAM_SEED")]:
        for can in [5331, 5333, 5334, 5340]:
            for setup in [None, "weedy", "empty", dict(watered=True), dict(diseased=True), dict(dead=True), "grown"]:
                ops = start(patch, 3)
                if setup == "weedy":
                    ops.append(op("varbit", id=next(p["varbit"] for p in ps if p["name"] == patch), value=1))
                elif setup != "empty":
                    ops.append(call(patch, "plant", arg=plant))
                    if isinstance(setup, dict):
                        ops.append(put(patch, **setup))
                    elif setup == "grown":
                        stages = next(x["stages"] for x in pl if x["name"] == plant)
                        ops.append(put(patch, stage=stages))
                held = dict(TOOLS); held[str(can)] = 1
                ops += [op("use", item=can, amount=1, object=node_of(patch)), op("pulse", index=0)]
                cases.append(dict(state=act_state(held=held), ops=ops))
    # Compost and supercompost: on a weeded patch, a planted one, a treated one, a flower patch, without the bucket.
    for item in [6032, 6034]:
        for patch in ["S_FALADOR_ALLOTMENT_NW", "S_FALADOR_FLOWER_C", "S_FALADOR_HERB_NE", "LUMBRIDGE_TREE"]:
            for setup in ["weeded", "planted", "treated", "plantable", "missing", "weedy"]:
                held = dict(TOOLS); held[str(item)] = 0 if setup == "missing" else 2
                ops = start(patch, 1 if setup == "weedy" else 3)
                if setup == "planted":
                    ops.append(call(patch, "plant", arg=next(x["name"] for x in pl if x["type"] == next(p["type"] for p in ps if p["name"] == patch))))
                if setup == "treated":
                    ops.append(put(patch, compost="SUPERCOMPOST" if item == 6032 else "COMPOST"))
                if setup == "plantable":
                    ops.append(put(patch, plantable="POTATO_SEED" if patch != "S_FALADOR_FLOWER_C" else "MARIGOLD_SEED", harvestAmt=3, cropLives=2))
                ops += [op("use", item=item, amount=1, object=node_of(patch)), op("pulse", index=0)]
                ops += [op("use", item=item, amount=1, object=node_of(patch))]
                cases.append(dict(state=act_state(held=held), ops=ops))
    # The spade: a dead patch dug clear through every script stage, a living one opens DigUpPatchDialogue.
    for patch in ["S_FALADOR_ALLOTMENT_NW", "LUMBRIDGE_TREE", "S_FALADOR_HERB_NE"]:
        for dead in [True, False]:
            ops = start(patch, 3) + [put(patch, dead=dead, diseased=dead)]
            ops += [op("use", item=952, amount=1, object=node_of(patch))]
            if dead:
                ops += [op("script", index=0, stage=s) for s in range(4)]
            cases.append(dict(state=act_state(), ops=ops))
    # Secateurs on every trimmable patch type and an allotment: diseased, dead, the willow's branches.
    for patch in ["LUMBRIDGE_TREE", "RIMMINGTON_BUSH", "CATHERBY_FRUIT_TREE", "PORT_SARIM_SPIRIT_TREE", "S_FALADOR_ALLOTMENT_NW"]:
        for item in [5329, 7409]:
            for setup in [dict(diseased=True), dict(diseased=True, dead=True), dict(plantable="WILLOW_SAPLING", harvestAmt=2),
                          dict(plantable="WILLOW_SAPLING", harvestAmt=0), dict()]:
                ops = start(patch, 3) + [put(patch, **setup), op("use", item=item, amount=1, object=node_of(patch)),
                                         op("pulse", index=0), op("pulse", index=0)]
                held = dict(TOOLS); held[str(item)] = 1
                cases.append(dict(state=act_state(held=held, draws=[NO_DISEASE] * 4), ops=ops))
    # The trowel and plant pots.
    for held in [{"5350": 2}, {"5325": 1, "5350": 2}, {"5325": 1, "5350": 0}, {"5325": 1, "5350": 3}]:
        for value, stage in [(3, 3), (0, 0), (3, 1), (10, 3)]:
            for item in [5325, 5350]:
                ops = start("S_FALADOR_ALLOTMENT_NW", value) + [put("S_FALADOR_ALLOTMENT_NW", stage=stage),
                       op("use", item=item, amount=1, object=8550)] + [op("pulse", index=0)] * 4
                cases.append(dict(state=act_state(held=held), ops=ops))
    # Plant cure: a diseased allotment cured through both stages, a dead one, a healthy one, a tree, the cure gone.
    for patch in ["S_FALADOR_ALLOTMENT_NW", "LUMBRIDGE_TREE", "S_FALADOR_HERB_NE"]:
        for setup, cures in [(dict(diseased=True), 1), (dict(diseased=True, dead=True), 1), (dict(), 1), (dict(diseased=True), 0)]:
            ops = start(patch, 3) + [call(patch, "plant", arg=next(x["name"] for x in pl if x["type"] == next(p["type"] for p in ps if p["name"] == patch))),
                                     put(patch, **setup), op("use", item=6036, amount=1, object=node_of(patch)),
                                     op("script", index=0, stage=0), op("script", index=0, stage=1), op("script", index=0, stage=2)]
            held = dict(TOOLS); held["6036"] = cures
            cases.append(dict(state=act_state(held=held), ops=ops))
    # Harvest every plantable on its first live patch, grown: each pulse until it empties, with lives rolls.
    for plant in pl:
        patch = next((p for p in live if p["type"] == plant["type"]), None)
        if patch is None:
            continue
        n = patch["name"]
        for variant in ["plain", "magic", "ent", "nospace", "notool"]:
            held = dict(TOOLS)
            if variant == "magic":
                held["7409"] = 1
            if variant == "notool":
                held.pop("952"); held.pop("5329")
            ops = start(n, 3) + [call(n, "plant", arg=plant["name"]), put(n, stage=max(plant["stages"], 0)),
                                 call(n, "setNewHarvestAmount"), op("harvest", object=node_of(n), option="harvest")]
            ops += [op("pulse", index=0)] * 8
            cases.append(dict(state=act_state(held=held, level=60, space=variant != "nospace", ent=variant == "ent",
                                              draws=[0, 1, 0, 1, 1, 0, 0, 1, 1, 1, 0, 0] * 3), ops=ops))
    # Harvest refusals: weedy, empty, nothing planted, no space, an object that is no patch.
    for setup in ["weedy", "empty", "none", "nospace", "nopatch"]:
        ops = start("S_FALADOR_ALLOTMENT_NW", 1 if setup == "weedy" else 3)
        if setup in ("weedy", "empty"):
            ops.append(put("S_FALADOR_ALLOTMENT_NW", plantable="POTATO_SEED"))
        if setup == "nospace":
            ops += [call("S_FALADOR_ALLOTMENT_NW", "plant", arg="POTATO_SEED")]
        ops.append(op("harvest", object=1000 if setup == "nopatch" else 8550, option="pick"))
        cases.append(dict(state=act_state(space=setup != "nospace"), ops=ops))
    # Inspect: every live patch in each state.
    for p in live:
        n = p["name"]
        first = next(x["name"] for x in pl if x["type"] == p["type"])
        for setup in ["weedy", "empty", "growing", "diseased", "dead", "grown", "compost", "paid", "scarecrow"]:
            ops = start(n, 1 if setup == "weedy" else 3)
            if setup not in ("weedy", "empty"):
                ops.append(call(n, "plant", arg="SCARECROW" if setup == "scarecrow" else first))
            fields = dict(diseased=dict(diseased=True), dead=dict(diseased=True, dead=True), compost=dict(compost="COMPOST"),
                          paid=dict(protectionPaid=True, compost="SUPERCOMPOST"),
                          grown=dict(stage=next(x["stages"] for x in pl if x["name"] == first))).get(setup)
            if fields:
                ops.append(put(n, **fields))
            ops.append(op("inspect", object=node_of(n)))
            cases.append(dict(state=act_state(), ops=ops))
    cases.append(dict(state=act_state(), ops=start("S_FALADOR_ALLOTMENT_NW", 3) + [op("inspect", object=1000)]))
    # HealthChecker: every plantable grown on its first live patch, with and without the check-health flag, and the
    # Brimhaven fruit tree's diary task.
    for plant in pl:
        patch = next((p for p in live if p["type"] == plant["type"]), None)
        if patch is None:
            continue
        extra = "BRIMHAVEN_FRUIT_TREE" if plant["type"] == "FRUIT_TREE_PATCH" else patch["name"]
        for p_name in dict.fromkeys([patch["name"], extra]):
            for flag in [True, False]:
                ops = start(p_name, 3) + [call(p_name, "plant", arg=plant["name"]),
                                          put(p_name, stage=max(plant["stages"], 0), checkHealth=flag),
                                          op("check", object=node_of(p_name)), op("check", object=node_of(p_name))]
                cases.append(dict(state=act_state(draws=[NO_DISEASE] * 4), ops=ops))
    cases.append(dict(state=act_state(), ops=start("S_FALADOR_ALLOTMENT_NW", 3) + [op("check", object=1000)]))
    # FruitAndBerryPicker: every bush, fruit tree and cactus plant grown with fruit, picked until empty, with a Giant
    # entity, a wolpertinger, no space, and the Champions' Guild poison ivy.
    for plant in [x for x in pl if x["type"] in ("BUSH_PATCH", "FRUIT_TREE_PATCH", "CACTUS_PATCH", "ALLOTMENT")]:
        patches_of = [p for p in live if p["type"] == plant["type"]][:1]
        if plant["name"] == "POISON_IVY_SEED":
            patches_of.append(next(p for p in live if p["name"] == "CHAMPIONS_GUILD_BUSH"))
        for patch in patches_of:
            n = patch["name"]
            for variant in ["plain", "ent", "wolp", "nospace", "late"]:
                ops = start(n, 3) + [call(n, "plant", arg=plant["name"]), put(n, stage=max(plant["stages"], 0)),
                                     call(n, "setCurrentState", arg=plant["value"] + max(plant["stages"], 0))]
                ops += [call(n, "update")] * 4
                if variant == "late":
                    ops.append(op("clock", value=1_000_000_000 + 50 * 60 * 1000))
                ops += [op("pick", object=node_of(n))] + [op("pulse", index=0)] * 7
                cases.append(dict(state=act_state(draws=[NO_DISEASE, 1, 0] * 8, space=variant != "nospace",
                                                  ent=variant == "ent", wolp=variant == "wolp"), ops=ops))
    # FruitTreeChopper: every fruit tree and tree plant, with and without a hatchet.
    for plant in [x for x in pl if x["type"] in ("FRUIT_TREE_PATCH", "TREE_PATCH")]:
        n = next(p["name"] for p in live if p["type"] == plant["type"])
        for hatchet in [879, None]:
            ops = start(n, 3) + [call(n, "plant", arg=plant["name"]), put(n, stage=max(plant["stages"], 0)),
                                 op("chop", object=node_of(n)), op("pulse", index=0)]
            cases.append(dict(state=act_state(draws=[3, 0], hatchet=hatchet), ops=ops))
    cases.append(dict(state=act_state(hatchet=879), ops=start("S_FALADOR_ALLOTMENT_NW", 3) + [op("chop", object=8550)]))
    return cases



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
    cases += action_cases()
    cases += compost_cases()
    cases += leprechaun_cases()
    cases += farmer_cases()
    cases += dig_cases()
    cases += sack_cases()
    cases += seedling_cases()
    return cases


def harvest_items():
    """Each plantable's harvest item id, from the pinned enum (UseWithBinHandler.loadNodes)."""
    body = text("Plantable.kt").split("enum class Plantable", 1)[1].split(";\n", 1)[0]
    out = []
    for m in re.finditer(r"PatchType\.[A-Z_]+\s*,\s*(?:Items\.\w+?_)?(\d+)", body):
        out.append(int(m.group(1)))
    if len(out) != 61:
        raise RuntimeError(f"Plantable harvest items differ from the 61 constants this corpus expects ({len(out)})")
    return out


def bin_call(bin, method, **args):
    return dict(op="binCall", bin=bin, method=method, **args)


def compost_cases():
    """CompostBin, CompostBins, the Compost timer, CompostBinOptionHandler and UseWithBinHandler."""
    cases = []
    harvest = harvest_items()
    allowed = sorted(set(h for h in harvest if h != 6059)) + [5978, 6055, 6470, 6472, 6474, 6476, 1925]
    fal = BINS[0]
    clock = 1_000_000_000

    def bstate(held=None, **changes):
        return act_state(held={} if held is None else held, **changes)

    def filled(bin, item=6055, n=15):
        return [op("binStart", bin=bin), bin_call(bin, "addItems", arg=item, amount=n)]

    def closed(bin, item=6055, n=15, draw=7):
        return filled(bin, item, n) + [bin_call(bin, "close")]

    def finished(bin, item=6055, n=15, opened=True):
        ops = closed(bin, item, n) + [op("clock", value=clock + 60 * 60_000), op("binRun")]
        return ops + ([op("binOption", object=BIN_NODES[BINS.index(bin)], option="open")] if opened else [])

    cases.append(dict(state=bstate(), ops=[op("binListen")]))
    # checkSuperCompostItem over every allowed item and a few others.
    cases.append(dict(state=bstate(), ops=[op("binStart", bin=fal)] + [bin_call(fal, "checkSuperCompostItem", arg=i) for i in allowed + [0, 1982, 6032, 6034, 2518]]))
    # Items added one by one up to and past full, for every bin; then each kind of finish.
    for b in BINS:
        for item in [6055, 1982, 5982, 6034]:
            ops = [op("binStart", bin=b)] + [bin_call(b, "addItem", arg=item)] * 16 + [bin_call(b, "isFull"), bin_call(b, "isDefaultState")]
            cases.append(dict(state=bstate(draws=[3]), ops=ops + [bin_call(b, "close"), bin_call(b, "isReady"),
                     op("clock", value=clock + 50 * 60_000), bin_call(b, "isReady"), bin_call(b, "updateBit"), bin_call(b, "finish"),
                     bin_call(b, "updateBit"), bin_call(b, "open"), bin_call(b, "convert"), bin_call(b, "takeItem"), bin_call(b, "takeItem")]))
    # Mixed contents, partial amounts and the readiness edge.
    for items in [[1982, 6055], [5982, 1982], [5982, 6051], [1982] * 3, [6055, 5982, 1982]]:
        ops = [op("binStart", bin=fal)] + [bin_call(fal, "addItem", arg=i) for i in items]
        ops += [bin_call(fal, "close"), bin_call(fal, "finish"), bin_call(fal, "updateBit"), bin_call(fal, "open")]
        ops += [bin_call(fal, "takeItem")] * (len(items) + 1) + [bin_call(fal, "isDefaultState")]
        cases.append(dict(state=bstate(draws=[0]), ops=ops))
    for draw in [0, 7, 14, 15, -1]:
        for at in [0, 35 * 60_000, 35 * 60_000 + 1, 50 * 60_000]:
            ops = closed(fal) + [op("clock", value=clock + at), bin_call(fal, "isReady"), op("binRun")]
            cases.append(dict(state=bstate(draws=[draw]), ops=ops))
    for n, amount in [(0, 3), (5, 3), (13, 5), (15, 1), (14, 20), (0, -2)]:
        ops = [op("binStart", bin=fal)] + [bin_call(fal, "addItem", arg=6055)] * n + [bin_call(fal, "addItems", arg=1982, amount=amount)]
        cases.append(dict(state=bstate(), ops=ops + [bin_call(fal, "reset")]))
    # The timer: an empty bin is dropped, a ready bin finishes once, several bins.
    cases.append(dict(state=bstate(), ops=[op("binStart", bin=fal), op("binDelay"), op("binRun"), op("binRun")]))
    ops = []
    for i, b in enumerate(BINS):
        ops += [op("binStart", bin=b), bin_call(b, "addItems", arg=[6055, 1982, 5982, 6055][i], amount=15 - i)]
        if i % 2 == 0:
            ops.append(bin_call(b, "close"))
    ops += [op("binRun"), op("clock", value=clock + 51 * 60_000), op("binRun"), op("binRun"), op("binSave")]
    cases.append(dict(state=bstate(draws=[1, 2, 3, 4]), ops=ops))
    # CompostBinOptionHandler: every option on every bin node in each state.
    options = ["open", "close", "take-tomato", "empty"]
    for node in BIN_NODES + [8550]:
        for o in options:
            cases.append(dict(state=bstate(), ops=[op("binOption", object=node, option=o)]))
    for b in BINS[:2]:
        node = BIN_NODES[BINS.index(b)]
        for prefix in [filled(b, n=7), filled(b), closed(b), finished(b, opened=False), finished(b), finished(b, 1982),
                       finished(b, 1982, opened=False), finished(b, 5982), finished(b, 1982, 4)]:
            for o in options:
                for full in [False, True]:
                    ops = prefix + [op("binOption", object=node, option=o)]
                    if o == "take-tomato":
                        ops += [op("binOption", object=node, option=o)] * 3
                    cases.append(dict(state=bstate(draws=[5], full=full), ops=ops))
    # UseWithBinHandler: every allowed item on an empty bin, its pulse run to the end.
    for item in allowed:
        for amount, held in [(1, 20), (1, 3), (1, 0), (2, 40)]:
            ops = [op("binUse", item=item, amount=amount, object=7836)] + [op("binPulse", index=0)] * 18
            cases.append(dict(state=bstate(held={str(item): held}, draws=[2]), ops=ops))
    # Items on a bin in each state: full, closed, finished regular/super/tomato, open and closed.
    states = [filled(fal, n=14), filled(fal), closed(fal), finished(fal, opened=False), finished(fal),
              finished(fal, 5982), finished(fal, 1982), finished(fal, 6055, 6)]
    for prefix in states:
        for item in [6055, 1982, 1925, 6470, 6472, 6474, 6476]:
            held = {str(item): 20, "1925": 20}
            ops = prefix + [op("binUse", item=item, amount=1, object=7836)] + [op("binPulse", index=0)] * 17
            ops += [op("binUse", item=6055, amount=1, object=7836)]
            cases.append(dict(state=bstate(held=held, draws=[9]), ops=ops))
    # A bucket that runs out, a potion the player no longer holds.
    cases.append(dict(state=bstate(held={"1925": 3}, draws=[9]), ops=finished(fal) + [op("binUse", item=1925, amount=1, object=7836)] + [op("binPulse", index=0)] * 5))
    cases.append(dict(state=bstate(held={}, draws=[9]), ops=finished(fal) + [op("binUse", item=6470, amount=1, object=7836), op("binPulse", index=0)]))
    # Objects that are not a bin, and every bin node.
    for node in BIN_NODES + [8550, 1]:
        cases.append(dict(state=bstate(held={"6055": 2}), ops=[op("binUse", item=6055, amount=1, object=node), op("binPulse", index=0), op("binPulse", index=0)]))
    # Save and parse: round trips and malformed data.
    def saved(**f):
        d = {"isSuper": False, "items": [6032] * 15, "finishTime": clock - 1, "isTomato": False, "isClosed": True, "isFinished": False}
        d.update(f)
        return {k: v for k, v in d.items() if v is not None}
    rows = [dict(binData=saved()), dict(binData=saved(items=[1982] * 4, isTomato=True, isClosed=False)),
            dict(binData=saved(isFinished=True, isClosed=False, items=[6034] * 15, isSuper=True)),
            dict(binData={}), dict(binData=saved(items=[6055] * 20)), dict(binData=saved(finishTime=0, items=[]))]
    for i, r in enumerate(rows):
        r["bin-ordinal"] = i % 4
        cases.append(dict(state=bstate(), ops=[op("binLoad", data=json.dumps(dict(bins=[r]))), op("binSave"), op("binRun"), op("binSave")]))
    cases.append(dict(state=bstate(), ops=[op("binLoad", data=json.dumps(dict(bins=[dict(rows[0], **{"bin-ordinal": b}) for b in [0, 1, 2, 3, 0]]))), op("binSave")]))
    bad = [dict(bins=None), dict(), dict(bins=[None]), dict(bins=[1]), dict(bins=[{"bin-ordinal": 4, "binData": {}}]),
           dict(bins=[{"bin-ordinal": "x", "binData": {}}]), dict(bins=[{"bin-ordinal": 1}]), dict(bins=[{"bin-ordinal": 1, "binData": 3}]),
           dict(bins=[{"bin-ordinal": 1, "binData": {"isSuper": None}}]), dict(bins=[{"bin-ordinal": 1, "binData": {"isSuper": "true"}}]),
           dict(bins=[{"bin-ordinal": 1, "binData": {"items": [6055, None]}}]), dict(bins=[{"bin-ordinal": 1, "binData": {"items": 3}}]),
           dict(bins=[{"bin-ordinal": 1, "binData": {"items": [6055, "6055"], "finishTime": "12"}}]),
           dict(bins=[{"bin-ordinal": 1, "binData": {"finishTime": None}}]), dict(bins=[{"bin-ordinal": 1, "binData": {"isClosed": 1}}]),
           dict(bins=[{"bin-ordinal": 2, "binData": {"isFinished": True}}, {"bin-ordinal": -1, "binData": {}}])]
    for b in bad:
        cases.append(dict(state=bstate(), ops=[op("binLoad", data=json.dumps(b)), op("binSave")]))
    return cases


STORE_NAMES = {"5341": "Rake", "5343": "Seed dibber", "952": "Spade", "5329": "Secateurs", "7409": "Magic secateurs",
               "5325": "Gardening trowel", "1925": "Bucket", "6032": "Compost", "6034": "Supercompost",
               "5331": "Watering can", "1942": "Potato", "1943": "Potato", "995": "Coins", "1965": "Cabbage"}
STORE_NAMES.update({str(5333 + i): f"Watering can({i + 1})" for i in range(8)})
TOOL_FLAGS = {5341: 1435, 5343: 1436, 952: 1437, 5325: 1440}


def leprechaun_cases():
    """ToolLeprechaunInterface, LeprechaunNoter and ToolLeprechaunHandler."""
    cases = []

    def lstate(varbits=None, held=None, slots=None, free=10, space=True, **changes):
        return state(varbits={str(k): v for k, v in (varbits or {}).items()}, held={str(k): v for k, v in (held or {}).items()},
                     slots=slots if slots is not None else [], freeSlots=free, space=space, itemNames=STORE_NAMES, **changes)

    listen = op("leprechaunListen")

    def store(c, opcode, button):
        return op("storeButton", component=c, opcode=opcode, button=button)
    cases.append(dict(state=lstate(), ops=[listen, op("storeOpen", component=125), op("storeClose", component=125)]))
    # Withdrawals of the single tools, stored or not, with and without space.
    for button, item in [(33, 5341), (34, 5343), (35, 952), (38, 5325)]:
        for stored in [0, 1, 2]:
            for space in [True, False]:
                cases.append(dict(state=lstate(varbits={TOOL_FLAGS[item]: stored}, space=space),
                                  ops=[listen, store(125, 155, button), store(125, 155, button)]))
    for magic in [0, 1]:
        for stored in [0, 1]:
            for space in [True, False]:
                cases.append(dict(state=lstate(varbits={1438: stored, 1848: magic}, space=space), ops=[listen, store(125, 155, 36)]))
    # The watering can: none, each stored value, a full inventory.
    for can in [0, 1, 2, 5, 9]:
        for free in [0, 3]:
            cases.append(dict(state=lstate(varbits={1439: can}, free=free), ops=[listen, store(125, 155, 37), store(125, 155, 37)]))
    # Stacked withdrawals: every opcode, stored amounts, free slots and space.
    for button, varbit in [(39, 1441), (40, 1442), (41, 1443)]:
        for opcode in [155, 196, 124, 199, 0]:
            for stored in [0, 3, 10]:
                for free, space in [(28, True), (2, True), (0, False)]:
                    ops = [listen, store(125, opcode, button)]
                    if opcode == 199:
                        ops.append(op("storeInput", value=4))
                    cases.append(dict(state=lstate(varbits={varbit: stored}, free=free, space=space), ops=ops))
    for value in [1, 100, 0, -3, "x"]:
        for free in [0, 5]:
            cases.append(dict(state=lstate(varbits={1442: 10}, free=free),
                              ops=[listen, store(125, 199, 40), op("storeInput", value=value), op("storeInput", value=value)]))
    # Deposits of the single tools: held or not, stored or not.
    for button, item in [(18, 5341), (19, 5343), (20, 952), (23, 5325)]:
        for held in [0, 1]:
            for stored in [0, 1]:
                cases.append(dict(state=lstate(varbits={TOOL_FLAGS[item]: stored}, held={item: held}),
                                  ops=[listen, store(126, 155, button), store(126, 155, button)]))
    # Secateurs: none, plain, magic, both, with one stored or not.
    for held in [{}, {5329: 1}, {7409: 1}, {5329: 1, 7409: 1}]:
        for stored in [0, 1]:
            cases.append(dict(state=lstate(varbits={1438: stored, 1848: 1 - stored}, held=held),
                              ops=[listen, store(126, 155, 21), store(126, 155, 21)]))
    # Watering cans: the highest in the inventory, none, one already stored.
    for slots in [[], [None, 1925], [5331], [5335, None, 5340, 5333], [5338, 1925]]:
        for stored in [0, 4]:
            held = {i: 1 for i in slots if i is not None}
            cases.append(dict(state=lstate(varbits={1439: stored}, held=held, slots=slots),
                              ops=[listen, store(126, 155, 22), store(126, 155, 22), store(125, 155, 37)]))
    # Stacked deposits: every opcode, held amounts, stored amounts near the caps.
    for button, item, varbit in [(24, 1925, 1441), (25, 6032, 1442), (26, 6034, 1443)]:
        for opcode in [155, 196, 124, 199, 0]:
            for held in [0, 3, 40]:
                for stored in [0, 29, 254]:
                    ops = [listen, store(126, opcode, button)]
                    if opcode == 199:
                        ops.append(op("storeInput", value=10))
                    cases.append(dict(state=lstate(varbits={varbit: stored}, held={item: held}), ops=ops))
    for value in [2, 500, 0, -1, "ten"]:
        cases.append(dict(state=lstate(varbits={1441: 20}, held={1925: 15}),
                          ops=[listen, store(126, 199, 24), op("storeInput", value=value)]))
    # Buttons no branch names, and an input with none pending.
    cases.append(dict(state=lstate(), ops=[listen, store(125, 155, 32), store(125, 155, 42), store(126, 155, 17), store(126, 155, 27),
                                           op("storeInput", value=1)]))
    # The noter: a crop with a note, a banknote, a coin, a crop without a note, with each leprechaun and amounts.
    for npc in [3021, 8000, 4965, 2861]:
        for item, held in [(1942, 5), (1942, 0), (1943, 3), (995, 10), (1965, 2), (6055, 1)]:
            cases.append(dict(state=lstate(held={item: held}, noted=[1943], notes={"1942": 1943, "1943": 1942, "6055": 6056}),
                              ops=[listen, op("note", item=item, npc=npc)]))
    # The handler: exchange, teleport, another option, no node.
    for npc in [3021, 4965]:
        for option in ["exchange", "teleport", "talk-to"]:
            cases.append(dict(state=lstate(), ops=[listen, op("leprechaun", npc=npc, option=option)]))
    cases.append(dict(state=lstate(), ops=[op("leprechaun", npc=None, option="exchange")]))
    return cases


def protection_items():
    """Each plantable's protection items (primary, secondary, tertiary) as [id, amount] or None, from the pinned enum."""
    body = text("Plantable.kt").split("enum class Plantable", 1)[1].split(";\n", 1)[0]
    out = {}
    for line in body.splitlines():
        m = re.match(r"^\s*([A-Z_]+)\(", line)
        if not m:
            continue
        rest = line.split("PatchType.", 1)[1]
        items = [None, None, None]
        slots = [a.strip() for a in re.split(r",(?![^()]*\))", rest)][2:]
        def item(a):
            g = re.match(r"Item\(Items\.\w+?_(\d+)\s*(?:,\s*(\d+))?\)", a or "")
            return [int(g.group(1)), int(g.group(2) or 1)] if g else None
        items[0] = item(slots[0] if slots else None)
        items[1] = item(slots[2] if len(slots) > 2 else None)
        items[2] = item(slots[3] if len(slots) > 3 else None)
        out[m.group(1)] = items
    if len(out) != 61:
        raise RuntimeError(f"Plantable protection items differ from the 61 constants this corpus expects ({len(out)})")
    return out


def farmers():
    """Each Farmers constant's NPC id and patch names, from the pinned enum."""
    out = [(int(i), re.findall(r"FarmingPatch\.([A-Z_]+)", ps)) for i, ps in
           re.findall(r"^\s*[A-Z_]+\((\d+),\s*arrayOf\(([^)]*)\)\)", text("Farmers.kt"), re.M)]
    if len(out) != 25:
        raise RuntimeError("Farmers differs from the 25 constants this corpus expects")
    return out


PROTECTION_NAMES = {"2114": "Pineapple", "4012": "Monkey nuts", "4014": "Monkey bar", "9082": "Ground tooth",
                    "5970": "Curry leaf", "5972": "Papaya fruit", "5982": "Watermelon", "5986": "Sweetcorn",
                    "6004": "Bittercap mushroom", "6008": "Barley malt", "6012": "Nasturtiums", "6018": "Poison ivy berries",
                    "995": "Coins"}


def farmer_cases():
    """Farmers, FarmerPayOptionHandler and FarmerPayOptionDialogue."""
    cases = []
    ps = {p["name"]: p for p in patches()}
    pl = plantables()
    prot = protection_items()
    ids = sorted({i[0] for items in prot.values() for i in items if i})
    notes = {str(i): i + 1 for i in ids}
    noted = [i + 1 for i in ids]

    def fstate(held=None, **changes):
        base = dict(itemNames=PROTECTION_NAMES, notes=notes, noted=noted, male=True, questStage=100)
        base.update(changes)
        return state(held={str(k): v for k, v in (held or {}).items()}, **base)
    listen = op("payListen")

    def grow(name, plant, stage):
        return [op("varbit", id=ps[name]["varbit"], value=3), call(name, "plant", arg=plant), put(name, stage=stage)]

    def handle(stage=None):
        return op("fileHandle", button=1, **({} if stage is None else dict(stage=stage)))
    # Every farmer's options: the patch each pays for (an index past one patch throws), another NPC.
    for npc, names in farmers():
        for option in ["pay", "pay (north)", "pay (north-west)", "pay (south)", "pay (south-east)"]:
            cases.append(dict(state=fstate(), ops=[listen, op("pay", npc=npc, option=option), handle()]))
    cases.append(dict(state=fstate(), ops=[listen, op("pay", npc=3021, option="pay"), handle()]))
    cases.append(dict(state=fstate(), ops=[op("pay", npc=2323, option="pay")]))
    # Every plantable of a farmer's patch type, growing on that farmer's first patch of the type.
    first = {}
    for npc, names in farmers():
        for n in names:
            first.setdefault(ps[n]["type"], (npc, n))
    for p in pl:
        if p["type"] not in first:
            continue
        npc, name = first[p["type"]]
        items = prot[p["name"]]
        full = {i[0]: i[1] for i in items if i}
        notes_held = {i[0] + 1: i[1] for i in items if i}
        part = {i[0]: i[1] for i in items[:1] if i}
        for held in [full, {}, notes_held, part, {k: v - 1 for k, v in full.items()}]:
            # Quick pay: the right-click option, then "Yes" (stage 20) or the refusal's line.
            ops = [listen] + grow(name, p["name"], 1) + [op("pay", npc=npc, option="pay"), handle(), handle(20), op("pay", npc=npc, option="pay"), handle(), handle()]
            cases.append(dict(state=fstate(held=held), ops=ops))
            # The full dialogue (GardenerDialoguePlugin's): the offer, the answer, the deal or the refusal.
            ops = grow(name, p["name"], 1) + [op("payFile", patch=name, quick=False, npc=npc), handle(), handle(), handle(), handle(20), handle(10)]
            cases.append(dict(state=fstate(held=held, male=False), ops=ops))
    # The patch states before the offer: weeds, weeded, dead, diseased, protected, grown; with and without an NPC.
    for npc, name, plant, grown in [(2323, "S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", 4), (2340, "N_FALADOR_TREE", "OAK_SAPLING", 4),
                                    (2331, "CATHERBY_FRUIT_TREE", "APPLE_SAPLING", 6), (4560, "PORT_SARIM_SPIRIT_TREE", "SPIRIT_SAPLING", 12),
                                    (8041, "CALQUAT_TREE", "CALQUAT_SAPLING", 8), (2335, "CHAMPIONS_GUILD_BUSH", "REDBERRY_SEED", 5)]:
        v = ps[name]["varbit"]
        variants = [[op("varbit", id=v, value=0)], [op("varbit", id=v, value=3)],
                    grow(name, plant, 1) + [put(name, dead=True)], grow(name, plant, 1) + [put(name, diseased=True)],
                    grow(name, plant, 1) + [put(name, protectionPaid=True)], grow(name, plant, grown),
                    grow(name, plant, grown) + [put(name, diseased=True)]]
        for ops in variants:
            for quick in [True, False]:
                for coins in [0, 200]:
                    cases.append(dict(state=fstate(held={995: coins}), ops=ops + [op("payFile", patch=name, quick=quick, npc=npc), handle(), handle(), handle(300)]))
            cases.append(dict(state=fstate(), ops=ops + [op("payFile", patch=name, quick=True), handle(), handle()]))
    # The grown tree's removal through the right-click option, with and without the coins.
    for coins in [0, 199, 200, 500]:
        cases.append(dict(state=fstate(held={995: coins}), ops=[listen] + grow("N_FALADOR_TREE", "WILLOW_SAPLING", 6)
                          + [op("pay", npc=2340, option="pay"), handle(300), handle()]))
    # The calquat before and after Jungle Potion, quick and not.
    for quest in [0, 99, 100]:
        for quick in [True, False]:
            cases.append(dict(state=fstate(held={6018: 8}, questStage=quest), ops=grow("CALQUAT_TREE", "CALQUAT_SAPLING", 1)
                              + [op("payFile", patch="CALQUAT_TREE", quick=quick, npc=8041), handle(), handle(), handle(20)]))
    # Stages without their fields: the deal before an offer, an unknown stage, no file.
    cases.append(dict(state=fstate(held={6032: 2}), ops=grow("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED", 1)
                      + [op("payFile", patch="S_FALADOR_ALLOTMENT_NW", quick=True, npc=2323), handle(20), handle(1), handle(7), handle(200), handle(100)]))
    cases.append(dict(state=fstate(), ops=[handle()]))
    # A spirit tree paid with notes of each item and with a missing tertiary.
    for held in [{4013: 5, 4015: 1, 9083: 1}, {4012: 5, 4014: 1}, {4012: 10, 4014: 2, 9082: 2}]:
        cases.append(dict(state=fstate(held=held), ops=grow("KARAMJA_SPIRIT_TREE", "SPIRIT_SAPLING", 2)
                          + [op("payFile", patch="KARAMJA_SPIRIT_TREE", quick=True, npc=4562), handle(), handle(20), handle(1)]))
    return cases


def dig_cases():
    """DigUpPatchDialogue: open on each kind of patch state, both answers, the queued script to its end."""
    cases = []
    ps = {p["name"]: p for p in patches()}
    pl = {p["name"]: p for p in plantables()}

    def grow(name, plant, stage):
        return [op("varbit", id=ps[name]["varbit"], value=3), call(name, "plant", arg=plant), put(name, stage=stage)]
    rows = []
    for name, plant in [("S_FALADOR_ALLOTMENT_NW", "POTATO_SEED"), ("LUMBRIDGE_TREE", "OAK_SAPLING"),
                        ("CATHERBY_FRUIT_TREE", "APPLE_SAPLING"), ("S_FALADOR_FLOWER_C", "SCARECROW"),
                        ("S_FALADOR_FLOWER_C", "MARIGOLD_SEED"), ("CHAMPIONS_GUILD_BUSH", "REDBERRY_SEED"),
                        ("VARROCK_TREE", "MAGIC_SAPLING"), ("BRIMHAVEN_FRUIT_TREE", "PALM_SAPLING")]:
        v, p = ps[name]["varbit"], pl[plant]
        stages = max(p["stages"], 1)
        rows += [(name, [op("varbit", id=v, value=0)]), (name, [op("varbit", id=v, value=3)]),
                 (name, grow(name, plant, 1)), (name, grow(name, plant, stages)),
                 (name, grow(name, plant, 1) + [put(name, dead=True)])]
        if ps[name]["type"] == "TREE_PATCH":
            rows.append((name, grow(name, plant, stages) + [op("varbit", id=v, value=p["value"] + p["stages"] + 2)]))
            rows.append((name, grow(name, plant, stages) + [op("varbit", id=v, value=p["value"] + p["stages"] + 1)]))
        if ps[name]["type"] == "FRUIT_TREE_PATCH":
            rows.append((name, grow(name, plant, stages) + [op("varbit", id=v, value=p["value"] + 25)]))
            rows.append((name, grow(name, plant, stages) + [op("varbit", id=v, value=p["value"] + 26)]))
    # A tree or fruit tree patch with no plantable in a state past the weeds.
    rows += [("LUMBRIDGE_TREE", [op("varbit", id=ps["LUMBRIDGE_TREE"]["varbit"], value=20)]),
             ("CATHERBY_FRUIT_TREE", [op("varbit", id=ps["CATHERBY_FRUIT_TREE"]["varbit"], value=40)])]
    for name, ops in rows:
        for button in [1, 2]:
            tail = [op("digOpen", patch=name), op("digHandle", button=button)]
            tail += [op("script", index=0, stage=n) for n in range(4)]
            cases.append(dict(state=state(held={}), ops=ops + tail))
    # The handle at stage 1000 and a second handle after the answer.
    cases.append(dict(state=state(held={}), ops=[op("varbit", id=708, value=0), op("digOpen", patch="S_FALADOR_ALLOTMENT_NW"),
                                                  op("digHandle", button=1), op("digHandle", button=1)]))
    # The script after the patch changed: weeds grown back, a new crop planted.
    for after in [[op("varbit", id=ps["LUMBRIDGE_TREE"]["varbit"], value=0)], grow("LUMBRIDGE_TREE", "WILLOW_SAPLING", 2)]:
        p = pl["OAK_SAPLING"]
        ops = grow("LUMBRIDGE_TREE", "OAK_SAPLING", p["stages"]) + [op("varbit", id=ps["LUMBRIDGE_TREE"]["varbit"], value=p["value"] + p["stages"] + 2),
                                                                    op("digOpen", patch="LUMBRIDGE_TREE"), op("digHandle", button=1)]
        ops += after + [op("script", index=0, stage=n) for n in range(3)]
        cases.append(dict(state=state(held={}), ops=ops))
    return cases


SACKS = [("POTATO", 1942, 5420, 10), ("ONION", 1957, 5440, 10), ("CABBAGE", 1965, 5460, 10), ("APPLE", 1955, 5378, 5),
         ("BANANA", 1963, 5408, 5), ("ORANGE", 2108, 5388, 5), ("STRAWBERRY", 5504, 5398, 5), ("TOMATO", 1982, 5960, 5)]


def sack_cases():
    """BasketsAndSacks and SackBasketOptionHandler: every container with every option over held produce and space."""
    cases = []
    ids = sorted({i for _, p, b, c in SACKS for i in [p] + [b + 2 * k for k in range(c)]} | {5418, 5376, 1, 5419, 5379})
    cases.append(dict(state=state(held={}), ops=[op("sackListen")] + [op("sackFor", item=i) for i in ids]))
    for name, produce, base, capacity in SACKS:
        for k in range(capacity):
            c = base + 2 * k
            for held, space in [(0, True), (1, True), (3, True), (12, True), (0, False)]:
                h = {str(c): 1, str(produce): held}
                ops = [op("sack", item=c, amount=1, option=o) for o in ["fill"]]
                cases.append(dict(state=state(held=h, space=space), ops=ops))
                if held in (0, 3):
                    cases.append(dict(state=state(held=h, space=space), ops=[op("sack", item=c, amount=1, option="empty")]))
                    cases.append(dict(state=state(held=h, space=space), ops=[op("sack", item=c, amount=1, option="remove-one"),
                                                                            op("sack", item=c, amount=1, option="remove-one")]))
        # The produce itself under each option, and a container not held.
        for o in ["fill", "empty", "remove-one"]:
            for space in [True, False]:
                cases.append(dict(state=state(held={str(produce): 4}, space=space), ops=[op("sack", item=produce, amount=1, option=o)]))
            cases.append(dict(state=state(held={}), ops=[op("sack", item=base + 2, amount=1, option=o)]))
    # The empty sack and basket: each produce or fruit first in the handler's order, several held, none.
    for empty, crops in [(5418, [1942, 1957, 1965]), (5376, [2108, 1955, 1963, 5504, 1982])]:
        for crop in crops:
            for held in [1, 4, 10, 25]:
                cases.append(dict(state=state(held={str(empty): 1, str(crop): held}), ops=[op("sack", item=empty, amount=1, option="fill")]))
        cases.append(dict(state=state(held={str(empty): 1, **{str(c): 2 for c in crops}}), ops=[op("sack", item=empty, amount=1, option="fill")]))
        cases.append(dict(state=state(held={str(empty): 1}), ops=[op("sack", item=empty, amount=1, option="fill")]))
        cases.append(dict(state=state(held={str(empty): 0, "1942": 3, "1955": 3}), ops=[op("sack", item=empty, amount=1, option="fill")]))
    # Another item, an unknown option, a null node, two containers held.
    cases.append(dict(state=state(held={"1": 1, "1942": 3}), ops=[op("sack", item=1, amount=1, option="fill"), op("sack", item=5420, amount=1, option="drop")]))
    cases.append(dict(state=state(held={}), ops=[op("sack", item=None, option="fill")]))
    cases.append(dict(state=state(held={"5420": 2, "1942": 20}), ops=[op("sack", item=5420, amount=2, option="fill"), op("sack", item=5420, amount=1, option="fill")]))
    return cases


TREE_SEEDS = [5312, 5313, 5314, 5315, 5316, 5283, 5284, 5285, 5286, 5287, 5288, 5289, 5317, 5290]
TREE_SEEDLINGS = [5358, 5359, 5360, 5361, 5362, 5480, 5481, 5482, 5483, 5484, 5485, 5486, 5363, 5487]
WATERING_CANS = [5340, 5339, 5338, 5337, 5336, 5335, 5334, 5333]


def seedling_cases():
    """SeedlingListener, SeedlingGrowth and StumpGrowth: sowing, watering, growth in the inventory and bank, the stumps."""
    cases = []
    names = {"5312": "Acorn", "5283": "Apple tree seed", "5313": "Willow seed", "5317": "Spirit seed", "1": "Toolkit"}
    clock = 1_000_000_000
    ids = TREE_SEEDS + TREE_SEEDLINGS + [1, -1, 5354, 5331]
    cases.append(dict(state=state(held={}), ops=[op("seedListen"), op("seedTimers")] + [op("seedling", item=i) for i in ids]))
    # Sowing: every seed with and without the trowel; seed or pot missing; another item; a pot of 0 or 2.
    for seed in TREE_SEEDS + [1]:
        for trowel in [True, False]:
            held = {str(seed): 1, "5354": 1, **({"5325": 1} if trowel else {})}
            cases.append(dict(state=state(held=held, itemNames=names), ops=[op("seedListen"), op("seedUse", index=0, item=seed, amount=1, other=5354, otherAmount=1)]))
    for held, amount, pot in [({"5312": 0, "5354": 1, "5325": 1}, 1, 1), ({"5312": 1, "5354": 0, "5325": 1}, 1, 1),
                              ({"5312": 1, "5354": 3, "5325": 1}, 1, 2), ({"5312": 2, "5354": 1, "5325": 1}, 2, 0),
                              ({"5312": 1, "5354": 1, "5325": 1}, 1, 5)]:
        cases.append(dict(state=state(held=held, itemNames=names), ops=[op("seedListen"), op("seedUse", index=0, item=5312, amount=amount, other=5354, otherAmount=pot)]))
    # Watering: every seedling with every can (and the empty one and another item); seedling or can missing.
    for seedling in TREE_SEEDLINGS:
        for can in WATERING_CANS + [5331, 1]:
            held = {str(seedling): 1, str(can): 1}
            cases.append(dict(state=state(held=held), ops=[op("seedListen"), op("seedUse", index=1, item=seedling, amount=1, other=can, otherAmount=1)]))
    for held in [{"5358": 0, "5340": 1}, {"5358": 1, "5340": 0}, {"5358": 1}]:
        cases.append(dict(state=state(held=held), ops=[op("seedListen"), op("seedUse", index=1, item=5358, amount=1, other=5340, otherAmount=1),
                                                       op("seedUse", index=1, item=5358, amount=1, other=5340, otherAmount=1)]))
    # Two seedlings watered at different times, then the timer runs across their TTLs; inventory, bank, neither.
    for where in ["inventory", "bank", "none", "both"]:
        slots = [None, 5364, 5486] if where in ("inventory", "both") else [None, 1]
        bank = {"5364": 2, "5494": 1} if where in ("bank", "both") else {}
        ops = [op("seedListen"), op("seedUse", index=1, item=5358, amount=1, other=5340, otherAmount=1), op("clock", value=clock + 60_000),
               op("seedUse", index=1, item=5486, amount=1, other=5339, otherAmount=1)]
        for t in [299_999, 300_000, 300_001, 360_000, 360_001]:
            ops += [op("clock", value=clock + t), op("seedRun")]
        ops += [op("seedSave")]
        cases.append(dict(state=state(held={"5358": 1, "5486": 1, "5340": 1, "5339": 1}, slots=slots, bank=bank), ops=ops))
    # Saved seedlings: round trips, a bad id, ttl or sapling, a missing array, a non-object row, the empty array.
    good = json.dumps(dict(seedlings=[dict(id=5364, ttl=clock + 5, sapling=5370), dict(id=5493, ttl=str(clock - 5), sapling=5501)]))
    for data in [good, '{"seedlings":[]}', '{}', '{"seedlings":[1]}', '{"seedlings":[null]}', '{"seedlings":5}',
                 '{"seedlings":[{"id":"x","ttl":1,"sapling":2}]}', '{"seedlings":[{"id":1,"ttl":"1.5","sapling":2}]}',
                 '{"seedlings":[{"id":1,"ttl":1}]}', '{"seedlings":[{"id":2147483648,"ttl":1,"sapling":2}]}']:
        cases.append(dict(state=state(held={}, slots=[5364], bank={"5493": 1}),
                          ops=[op("seedLoad", data=data), op("seedSave"), op("seedRun"), op("seedSave")]))
    # Added directly, overflowing ids, a repeated seedling.
    cases.append(dict(state=state(held={}, slots=[5358, 5358], bank={}),
                      ops=[op("seedAdd", item=5358), op("seedAdd", item=5358), op("seedAdd", item=2147483647),
                           op("seedAdd", item=5401), op("clock", value=clock + 300_001), op("seedRun"), op("seedSave")]))
    # StumpGrowth: a stump of each tree patch (and a fruit tree, an unknown varbit), across its TTL.
    for patch, varbit in [("LUMBRIDGE_TREE", 703), ("VARROCK_TREE", 702), ("GNOME_STRONGHOLD_TREE", 2953),
                          ("CATHERBY_FRUIT_TREE", 707)]:
        for plant, value, stages in [("OAK_SAPLING", 8, 4), ("WILLOW_SAPLING", 15, 6)]:
            for state_off in [2, 1, 3]:
                ops = [put(patch, plantable=plant, stage=stages), op("varbit", id=varbit, value=value + stages + state_off),
                       op("stumpAdd", varbit=varbit, ttl=100)]
                for t in [59_999, 60_000, 60_001]:
                    ops += [op("clock", value=clock + t), op("stumpRun")]
                cases.append(dict(state=state(draws=[NO_DISEASE] * 4), ops=ops))
    for ttl in [0, 1, 2, -5, 2147483647, 3579139, 3579140]:
        cases.append(dict(state=state(), ops=[op("stumpAdd", varbit=703, ttl=ttl), op("stumpAdd", varbit=12345, ttl=ttl),
                                              op("stumpSave"), op("clock", value=clock + 1), op("stumpRun"), op("stumpSave")]))
    # A stump on a patch the map does not hold yet: getPatchFor adds it.
    cases.append(dict(state=state(varbits={"703": 14}), ops=[op("stumpAdd", varbit=703, ttl=1), op("clock", value=clock + 1),
                                                             op("stumpRun")]))
    good = json.dumps(dict(stumps=[dict(patch=703, ttl=clock - 1), dict(patch=702, ttl=str(clock + 9))]))
    for data in [good, '{"stumps":[]}', '{}', '{"stumps":[7]}', '{"stumps":[{"patch":"x","ttl":1}]}',
                 '{"stumps":[{"patch":703}]}', '{"stumps":[{"patch":703,"ttl":9223372036854775808}]}']:
        cases.append(dict(state=state(varbits={"703": 14, "702": 23}), ops=[op("stumpLoad", data=data), op("stumpSave"),
                                                                            op("stumpRun"), op("stumpSave")]))
    cases += zone_cases()
    return cases


def zone_cases():
    """FarmingPatchZone: its borders, who enters the map, the ticks to Githan and SpiritDialogue."""
    out = [dict(state=state(), ops=[op("zoneBorders")])]
    players = [dict(level=1), dict(level=15), dict(level=16), dict(level=99), dict(level=1, artificial=True)]
    enter = lambda n: op("zoneEnter", player=n)
    leave = lambda n, logout=False: op("zoneLeave", player=n, logout=logout)
    tick = lambda n: op("zoneTick", times=n)
    handle = lambda stage=None: op("fileHandle", button=0) if stage is None else op("fileHandle", button=0, stage=stage)
    # Who is kept: the level bound, a second entry, a leave, a re-entry (last, from 0), an NPC, a stranger's leave.
    out.append(dict(state=state(zone=players), ops=[
        enter(0), enter(1), enter(2), enter(3), enter(4), op("zoneMap"), tick(3), enter(0), op("zoneMap"),
        leave(1), op("zoneMap"), enter(1), op("zoneMap"), leave(2, True), leave(3), op("zoneEnter", npc=7122),
        op("zoneLeave", npc=7122, logout=False), op("zoneMap"), leave(0, True), leave(1), leave(4), op("zoneMap")]))
    # A level that drops below the bound only counts on the next entry.
    out.append(dict(state=state(zone=[dict(level=16)]), ops=[
        enter(0), op("zoneMap"), op("state", key="zone", value=[dict(level=10)]), op("zoneMap"), enter(0),
        op("zoneMap")]))
    # One player to both visits of Githan and past them: each line, then end with the poof.
    out.append(dict(state=state(zone=[dict(level=1)]), ops=[
        enter(0), tick(499), op("zoneMap"), tick(1), op("zoneMap"), tick(1), op("zoneMap"), handle(), handle(),
        handle(), tick(498), op("zoneMap"), tick(1), tick(1), op("zoneMap"), handle(), handle(), tick(500),
        op("zoneMap")]))
    # An artificial player stays at 0; leaving and coming back starts over.
    out.append(dict(state=state(zone=[dict(level=1, artificial=True), dict(level=5)]), ops=[
        enter(0), enter(1), tick(501), op("zoneMap"), leave(1), enter(1), tick(501), op("zoneMap")]))
    # Three players: the two who reach 500 on the same tick, in the map's order; one who left before.
    out.append(dict(state=state(zone=[dict(level=1), dict(level=2), dict(level=3)]), ops=[
        enter(2), enter(0), tick(10), enter(1), tick(490), op("zoneMap"), tick(1), tick(10), leave(2), tick(1000),
        op("zoneMap"), enter(2), op("zoneMap")]))
    # SpiritDialogue on its own: both lines, with and without its NPC, each stage.
    for first in [True, False]:
        for npc in [7122, None]:
            ops = [op("spiritFile", first=first) if npc is None else op("spiritFile", first=first, npc=npc)]
            ops += [handle(), handle(), handle(), handle(5), handle(1), handle(0)]
            out.append(dict(state=state(), ops=ops))
    return out


def census(out):
    kinds = {}
    for case in out:
        for row in case["expected"]:
            for event in row["trace"]:
                kinds[event[0]] = kinds.get(event[0], 0) + 1
            if "throws" in row:
                kinds["throws:" + row["throws"]] = kinds.get("throws:" + row["throws"], 0) + 1
    return dict(sorted(kinds.items()))
