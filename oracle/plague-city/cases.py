"""Designed Plague City listener corpus (oracle/plague-city): each case a declared state and a list of operations.

The state's "player": location, Plague City "stage", "complete", "run", "inventory" [[id, amount]], "equipment" ids,
"elsewhere" ids (hasAnItem finds them in the bank), "freeSlots", "addFails", "attributes" {key: value}. "scenery"
[[id, x, y, z]] answers getScenery, "npcs" [[id, x, y, z]] are the world's NPCs (npc#0..), "local" {distance:
[npc indices]} answers getLocalNPCs, "base" is the cutscene region's base. Every case starts from a fresh JVM state
for MournerKidnapDialogueFile's companion (closeMourner, farMourner, east), which the original shares between all
dialogues.
"""

LISTENERS = {"op": "define", "class": "listeners"}
SARAH = {"op": "define", "class": "sarah"}
HQ = {"op": "define", "class": "hq"}

# Items, scenery and NPCs (org.rs09.consts).
SCROLL, NOTE, MASK, BUCKET_OF_WATER, BUCKET, SPADE, ROPE, BOOK, KEY, CURE, WARRANT, GOWN = (
    1505, 1508, 1506, 1929, 1925, 952, 954, 1509, 1507, 1504, 1503, 430)
MOURNER = 3216

STAGES = (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 98, 99, 100)


def state(stage=0, location=(2514, 9740, 0), **extra):
    p = dict(stage=stage, location=list(location))
    for k in ("complete", "run", "inventory", "equipment", "elsewhere", "freeSlots", "addFails", "attributes"):
        if k in extra:
            p[k] = extra.pop(k)
    out = dict(player=p)
    out.update(extra)
    return out


def scen(id, x, y, z=0):
    return {"scenery": [id, x, y, z]}


def on(id, option, node):
    return {"op": "on", "id": id, "option": option, "node": node}


def use(used, with_, node, used_node=None):
    return {"op": "use", "used": used, "with": with_, "node": node, "usedNode": used_node or {"item": [used, 1]}}


def script(index, stage):
    return {"op": "script", "index": index, "stage": stage}


def file(button=0):
    return {"op": "file", "button": button}


def set_stage(stage):
    return {"op": "setStage", "stage": stage}


def run_stage(stage):
    return {"op": "runStage", "stage": stage}


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    for cls, define in (("listeners", LISTENERS), ("sarah", SARAH), ("hq", HQ)):
        add(f"define {cls}", state(), [define])
        add(f"define {cls} twice", state(), [define, define])
    add("before define", state(), [on(723, "talk-to", {"npc": 0}), use(BUCKET_OF_WATER, 11418, scen(11418, 2566, 3332)),
                                   {"op": "dig", "at": [2566, 3332, 0]}, {"op": "dest", "id": 11423, "option": "open",
                                                                         "node": scen(11423, 2514, 9737)},
                                   script(0, 0), file(), {"op": "continue"}, {"op": "endActions"}, run_stage(0)])
    add("an unregistered option", state(npcs=[[723, 2533, 3333, 0]]),
        [LISTENERS, on(723, "attack", {"npc": 0}), on(2543, "close", scen(2543, 2529, 3303))])

    # Billy, the manhole and its cover.
    add("Billy", state(npcs=[[723, 2533, 3333, 0]]), [LISTENERS, on(723, "talk-to", {"npc": 0})])
    add("Billy on another node", state(), [LISTENERS, on(723, "talk-to", scen(2543, 1, 2))])
    for at in ((2529, 3303, 0), (2529, 3303, 1), (3000, 3000, 0)):
        add(f"manhole open at {at}", state(), [LISTENERS, on(2543, "open", scen(2543, *at))])
    add("manhole open on an NPC", state(npcs=[[723, 1, 1, 0]]), [LISTENERS, on(2543, "open", {"npc": 0})])
    add("manhole cover close, the manhole there", state(scenery=[[2544, 2529, 3303, 0]]),
        [LISTENERS, on(2545, "close", scen(2545, 2529, 3302))])
    add("manhole cover close, nothing there", state(), [LISTENERS, on(2545, "close", scen(2545, 2529, 3302))])
    add("manhole cover close, upstairs", state(scenery=[[2544, 2529, 3303, 0]]),
        [LISTENERS, on(2545, "close", scen(2545, 2529, 3302, 1))])
    add("manhole climb down", state(location=(2529, 3304, 0)), [LISTENERS, on(2544, "climb-down", scen(2544, 2529, 3303))])

    # Bravek's door.
    for stage in STAGES:
        add(f"Bravek's door at {stage}", state(stage), [LISTENERS, on(2528, "open", scen(2528, 2524, 3315))])

    # The mud pile and the dug hole.
    add("mud pile", state(location=(2519, 9760, 0)),
        [LISTENERS, on(2533, "climb", scen(2533, 2519, 9759)), script(0, 0), script(0, 1), script(0, 2)])
    add("dug hole", state(location=(2566, 3333, 0)), [LISTENERS, on(11417, "climb-down", scen(11417, 2566, 3332))])
    add("dug hole, other option case", state(), [LISTENERS, on(11417, "climb-down", scen(11417, 2566, 3332)),
                                                  on(11417, "Climb-down", scen(11417, 2566, 3332))])

    # The magic scroll.
    for name, st in (
            ("scroll, not learnt", state(100, inventory=[[SCROLL, 1]])),
            ("scroll, learnt", state(100, inventory=[[SCROLL, 1]], attributes={"/save:Ardougne:teleport": True})),
            ("scroll, learnt false", state(100, inventory=[[SCROLL, 1]], attributes={"Ardougne:teleport": False})),
            ("scroll, learnt as an Int", state(100, inventory=[[SCROLL, 1]], attributes={"Ardougne:teleport": 1})),
            ("scroll, not held", state(100)),
            ("scroll, learnt, ashes fail", state(100, inventory=[[SCROLL, 1]], addFails=True,
                                                 attributes={"Ardougne:teleport": True}))):
        add(name, st, [LISTENERS, on(1505, "read", {"item": [SCROLL, 1]}), file(), file(), file(), file()])
    add("scroll, two at once", state(100, inventory=[[SCROLL, 2]]),
        [LISTENERS, on(1505, "read", {"item": [SCROLL, 2]})])
    add("scroll read twice", state(100, inventory=[[SCROLL, 2]]),
        [LISTENERS, on(1505, "read", {"item": [SCROLL, 1]}), file(), file(), on(1505, "read", {"item": [SCROLL, 1]})])
    add("scruffy note", state(13, inventory=[[NOTE, 1]]), [LISTENERS, on(1508, "read", {"item": [NOTE, 1]})])

    # The kidnap house's door, then the mourners at it.
    near = dict(npcs=[[MOURNER, 2534, 3274, 0], [MOURNER, 2539, 3274, 0]])
    for stage in (0, 11, 12, 16, 17, 98, 99, 100):
        add(f"kidnap door at {stage}", state(stage, location=(2534, 3273, 0), local={"2": [0], "10": [0, 1]}, **near),
            [LISTENERS, on(35991, "open", scen(35991, 2533, 3272)), file(), file(), file(), file(), file()])
    add("kidnap door, the mourners' answer", state(11, location=(2534, 3273, 0), local={"2": [0]}, **near),
        [LISTENERS, on(35991, "open", scen(35991, 2533, 3272)), file(), file(), file(), file(1), set_stage(10),
         file(), file(), set_stage(12), file(), file(), file(), file()])

    # The wardrobe.
    for stage in (0, 1, 2, 3, 99, 100):
        for name, extra in (("no mask", {}), ("mask held", {"inventory": [[MASK, 1]]}),
                            ("mask worn", {"equipment": [MASK]}), ("mask banked", {"elsewhere": [MASK]}),
                            ("full", {"freeSlots": 0})):
            add(f"wardrobe at {stage}, {name}", state(stage, **extra), [LISTENERS, on(2525, "search", scen(2525, 2574, 3333))])

    # Water on the mud patch, then the dig.
    patch = scen(11418, 2566, 3332)
    for uses in (None, 0, 1, 2, 3, 4, 5, -1, True):
        attrs = {} if uses is None else {"/save:elena:bucket": uses}
        add(f"water on the patch, {uses} uses", state(3, inventory=[[BUCKET_OF_WATER, 1]], attributes=attrs),
            [LISTENERS, use(BUCKET_OF_WATER, 11418, patch)])
        add(f"water on the patch without water, {uses} uses", state(3, attributes=attrs),
            [LISTENERS, use(BUCKET_OF_WATER, 11418, patch)])
    add("four buckets then the spade", state(3, inventory=[[BUCKET_OF_WATER, 4], [SPADE, 1]]),
        [LISTENERS] + [use(BUCKET_OF_WATER, 11418, patch)] * 5 + [use(SPADE, 11418, patch)]
        + [script(0, s) for s in range(6)])
    for dig_attr in (None, True, False, 1):
        attrs = {} if dig_attr is None else {"/save:elena:dig": dig_attr, "elena:bucket": 4}
        add(f"spade on the patch, dig {dig_attr}", state(3, attributes=attrs),
            [LISTENERS, use(SPADE, 11418, patch)] + [script(0, s) for s in range(5)])
        add(f"dig at the patch, dig {dig_attr}", state(3, location=(2566, 3332, 0), attributes=attrs),
            [LISTENERS, {"op": "dig", "at": [2566, 3332, 0]}] + [script(0, s) for s in range(5)])
    add("dig elsewhere", state(3, attributes={"elena:dig": True}), [LISTENERS, {"op": "dig", "at": [2566, 3331, 0]}])

    # The grill and the pipe.
    for stage in STAGES:
        add(f"grill at {stage}", state(stage), [LISTENERS, on(11423, "open", scen(11423, 2514, 9737))])
    for stage in (0, 6, 7, 8, 16, 99, 100):
        for name, extra in (("mask worn", {"equipment": [MASK]}), ("mask held", {"inventory": [[MASK, 1]]}), ("no mask", {})):
            add(f"pipe at {stage}, {name}", state(stage, **extra),
                [LISTENERS, on(2542, "climb-up", scen(2542, 2514, 9737)), script(0, 0), script(0, 1)])
    add("rope on the pipe", state(5, inventory=[[ROPE, 1]]), [LISTENERS, use(ROPE, 2542, scen(2542, 2514, 9737))])
    add("rope on the grill", state(5, inventory=[[ROPE, 1]]),
        [LISTENERS, use(ROPE, 11423, scen(11423, 2514, 9737))] + [script(0, s) for s in range(6)])
    add("rope on the grill, no rope", state(5), [LISTENERS, use(ROPE, 11423, scen(11423, 2514, 9737)), script(0, 0)])
    add("rope on the grill at 0", state(0, inventory=[[ROPE, 1]]),
        [LISTENERS, use(ROPE, 11423, scen(11423, 2514, 9737))] + [script(0, s) for s in range(5)])

    # Ted's door.
    door = [[2537, 2531, 3328, 0]]
    for stage in (0, 7, 8, 9, 10, 100):
        for name, extra in (("book", {"inventory": [[BOOK, 1]]}), ("no book", {}), ("book banked", {"elsewhere": [BOOK]})):
            add(f"Ted's door at {stage}, {name}", state(stage, scenery=door, **extra),
                [LISTENERS, on(2537, "open", scen(2537, 2531, 3328))] + [file() for _ in range(6)])
    add("Ted's door, the door gone", state(8, inventory=[[BOOK, 1]]),
        [LISTENERS, on(2537, "open", scen(2537, 2531, 3328))] + [file() for _ in range(6)])

    # The barrel and the stairs.
    for name, extra in (("no key", {}), ("key held", {"inventory": [[KEY, 1]]}), ("key banked", {"elsewhere": [KEY]}),
                        ("add fails", {"addFails": True})):
        add(f"barrel, {name}", state(17, **extra), [LISTENERS, on(2530, "search", scen(2530, 2536, 9673))])
    add("stairs down", state(17), [LISTENERS, on(2522, "walk-down", scen(2522, 2536, 3270))])
    add("stairs up", state(17), [LISTENERS, on(2523, "walk-up", scen(2523, 2536, 9672))])

    # Elena's door.
    for stage in (0, 16, 17, 98, 99, 100):
        for name, extra in (("key", {"inventory": [[KEY, 1]]}), ("no key", {}), ("key banked", {"elsewhere": [KEY]})):
            add(f"Elena's door at {stage}, {name}", state(stage, **extra),
                [LISTENERS, on(2526, "open", scen(2526, 2539, 9672))] + [file() for _ in range(6)])
    for button in (1, 2, 3):
        add(f"Elena's door, option {button}", state(17),
            [LISTENERS, on(2526, "open", scen(2526, 2539, 9672))] + [file() for _ in range(5)] + [file(button)]
            + [file() for _ in range(4)])
    add("key on Elena's door", state(17, inventory=[[KEY, 1]]), [LISTENERS, use(KEY, 2526, scen(2526, 2539, 9672))])
    add("cure on Bravek", state(14, inventory=[[CURE, 1]], npcs=[[711, 2526, 3314, 1]]),
        [LISTENERS, use(CURE, 711, {"npc": 0})])
    for complete in (False, True):
        add(f"door 2054, complete {complete}", state(100 if complete else 99, complete=complete),
            [LISTENERS, on(2054, "open", scen(2054, 2551, 3331))])

    # The destination overrides.
    for id, option, at in ((11423, "open", (2514, 9737, 0)), (2542, "climb-up", (2514, 9737, 0)),
                           (2544, "climb-down", (2529, 3303, 0)), (2544, "climb-down", (100, 200, 1))):
        add(f"dest {id} {option} {at}", state(), [LISTENERS, {"op": "dest", "id": id, "option": option, "node": scen(id, *at)}])

    # MournerKidnapDialogue and its file.
    add("kidnap ids", state(), [{"op": "ids"}])
    west = dict(npcs=[[MOURNER, 2534, 3274, 0], [MOURNER, 2539, 3274, 0]])
    for stage in (0, 10, 11, 12, 16, 17, 100):
        for side, at, local in (("west", (2534, 3273, 0), {"2": [0], "10": [0, 1]}),
                                ("east", (2539, 3273, 0), {"2": [1], "10": [0, 1]})):
            for name, extra in (("no warrant", {}), ("warrant", {"inventory": [[WARRANT, 1]]})):
                add(f"kidnap mourner at {stage}, {side}, {name}",
                    state(stage, location=at, local=local, **west, **extra),
                    [{"op": "kidnap", "npc": 0 if side == "west" else 1}, file(), file(), file(), file()])
    for topic, then in ((10, [file(), set_stage(12), file(), file(), file(), file(), file()]),
                        (30, [file(), file(), file(), file()]),
                        (40, [file(), file(), file()]),
                        (1000000, [file()])):
        add(f"kidnap mourner topic {topic}",
            state(11, location=(2534, 3273, 0), local={"2": [0], "10": [0, 1]}, **west),
            [{"op": "kidnap", "npc": 0}, file(), file(), set_stage(topic)] + then)
    add("kidnap mourner, good point", state(11, location=(2534, 3273, 0), local={"2": [0]}, **west),
        [{"op": "kidnap", "npc": 0}, file(), file(), set_stage(10), file(), file(), set_stage(1000000), file()])
    warrant_ops = [{"op": "kidnap", "npc": 0}, file(), file(), file(), file()] + [script(0, s) for s in range(12)]
    for side, at, local, npc in (("west", (2534, 3273, 0), {"2": [0], "10": [0, 1]}, 0),
                                 ("east", (2539, 3273, 0), {"2": [1], "10": [0, 1]}, 1),
                                 ("west, alone", (2534, 3273, 0), {"2": [0], "10": [0]}, 0),
                                 ("east, alone", (2539, 3273, 0), {"2": [1], "10": [1]}, 1),
                                 ("no one near", (2534, 3273, 0), {}, 0),
                                 ("inside already", (2534, 3272, 0), {"2": [0], "10": [0, 1]}, 0)):
        for stage in (16, 17, 99):
            ops = list(warrant_ops)
            ops[0] = {"op": "kidnap", "npc": npc}
            add(f"warrant, {side}, at {stage}", state(stage, location=at, local=local, inventory=[[WARRANT, 1]], **west), ops)
    add("warrant banked", state(16, location=(2534, 3273, 0), local={"2": [0], "10": [0, 1]}, elsewhere=[WARRANT], **west),
        warrant_ops)
    add("kidnap mourner without an NPC", state(11, local={"2": [0]}, **west), [{"op": "kidnap"}, file(), file()])

    # UndergroundCutscene.
    full = [{"op": "cutscene"}] + [run_stage(s) for s in range(15)]
    sceneries = [[2532, 2578, 9739, 0], [2532, 2578, 9740, 0], [2532, 2578, 9741, 0]]
    for run in (False, True):
        add(f"cutscene, run {run}", state(6, run=run, base=[2560, 9728, 0], scenery=sceneries),
            full + [{"op": "continue"}, {"op": "endActions"}, {"op": "continue"}, {"op": "endActions"}])
    add("cutscene without the base", state(6), full)
    add("cutscene without the grill's scenery", state(6, base=[2560, 9728, 0]), full)
    add("cutscene, one scenery missing", state(6, base=[2560, 9728, 0], scenery=sceneries[:2]), full)
    add("cutscene stages before setup", state(6), [run_stage(3), run_stage(13)])
    add("cutscene, the continue before the update", state(6, base=[2560, 9728, 0], scenery=sceneries),
        [{"op": "cutscene"}, {"op": "continue"}, run_stage(5), {"op": "continue"}, run_stage(9), run_stage(13),
         {"op": "endActions"}])

    # SarahsBox and MournerHQDoors.
    for complete in (False, True):
        for name, extra in (("empty", {}), ("gown held", {"inventory": [[GOWN, 1]]}), ("gown worn", {"equipment": [GOWN]}),
                            ("full", {"freeSlots": 0}), ("add fails", {"addFails": True})):
            add(f"Sarah's box, complete {complete}, {name}", state(100 if complete else 99, complete=complete, **extra),
                [SARAH, on(2062, "open", scen(2062, 2516, 3274)), on(2063, "search", scen(2063, 2516, 3274)),
                 on(2063, "close", scen(2063, 2516, 3274))])
        add(f"HQ door, complete {complete}", state(100 if complete else 99, complete=complete),
            [HQ, on(2036, "open", scen(2036, 2551, 3320)), file(), file(), file()])
    add("HQ trapdoor", state(100), [HQ, on(8783, "open", scen(8783, 2542, 3327))])
    return cases
