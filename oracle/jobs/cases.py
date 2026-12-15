"""Designed jobs corpus: each case a declared state and a list of operations."""

TASK_LIST = 13464
COINS = 995
BONES, BIG_BONES_2530 = 526, 2530
EMPLOYERS = {
    "WOODCUTTING_TUTOR": 4906, "MAGIC_TUTOR": 4707, "MELEE_TUTOR": 705, "RANGED_TUTOR": 1861,
    "COOKING_TUTOR": 4899, "CRAFTING_TUTOR": 4900, "FISHING_TUTOR": 4901, "MINING_TUTOR": 4902,
    "SMELTING_TUTOR": 4904, "PRAYER_TUTOR": 4903, "HANS": 0, "GILLIE_GROATS": 3807, "AGGIE": 922,
}
NPC_NAMES = {
    4906: "Woodsman tutor", 4707: "Magic tutor", 705: "Melee tutor", 1861: "Ranged tutor", 4899: "Cooking tutor",
    4900: "Crafting tutor", 4901: "Fishing tutor", 4902: "Mining tutor", 4904: "Smelting tutor",
    4903: "Prayer tutor", 0: "Hans", 3807: "Gillie Groats", 922: "Aggie",
    1017: "Chicken", 81: "Cow", 59: "Giant spider", 107: "Scorpion", 100: "Goblin",
}
# (name, lower, upper, level, item, skill, employer), ProductionJobs' order.
PRODUCTION = [
    ("LOG", 20, 28, 1, 1511, 8, "WOODCUTTING_TUTOR"), ("COWHIDES", 20, 28, 1, 1739, 0, "HANS"),
    ("OAK", 22, 28, 15, 1521, 8, "WOODCUTTING_TUTOR"), ("WATER_RUNE", 20, 28, 5, 555, 20, "HANS"),
    ("EARTH_RUNE", 20, 28, 9, 557, 20, "AGGIE"), ("FIRE_RUNE", 20, 28, 14, 554, 20, "AGGIE"),
    ("AIR_RUNE", 20, 28, 1, 556, 20, "HANS"), ("RUNE_ESS", 20, 28, 1, 1436, 14, "MINING_TUTOR"),
    ("BALL_OF_WOOL", 20, 28, 1, 1759, 12, "GILLIE_GROATS"), ("LEATHER_GLOVE", 20, 28, 1, 1059, 12, "GILLIE_GROATS"),
    ("WILLOW", 22, 28, 30, 1519, 8, "WOODCUTTING_TUTOR"), ("LEATHER_BOOT", 24, 24, 1, 1061, 12, "HANS"),
    ("BRONZE_DAGGER", 24, 24, 1, 1205, 13, "SMELTING_TUTOR"), ("BRONZE_HELMS", 22, 22, 1, 1139, 13, "SMELTING_TUTOR"),
    ("BRONZE_FULL_HELM", 10, 10, 7, 1155, 13, "SMELTING_TUTOR"),
    ("BRONZE_CHAINBODY", 10, 10, 11, 1103, 13, "SMELTING_TUTOR"),
    ("BRONZE_2H", 10, 10, 14, 1307, 13, "SMELTING_TUTOR"), ("BRONZE_SCIM", 10, 10, 5, 1321, 13, "SMELTING_TUTOR"),
    ("BRONZE_PLATEBODY", 9, 10, 18, 1117, 13, "SMELTING_TUTOR"),
    ("BRONZE_PLATELEGS", 9, 10, 16, 1075, 13, "SMELTING_TUTOR"),
    ("BRONZE_PLATESKIRTS", 9, 10, 16, 1087, 13, "SMELTING_TUTOR"),
    ("BRONZE_WARHAMMER", 9, 9, 9, 1337, 13, "SMELTING_TUTOR"), ("IRON_DAGGER", 13, 13, 15, 1203, 13, "SMELTING_TUTOR"),
    ("IRON_CHAINBODY", 10, 10, 26, 1101, 13, "SMELTING_TUTOR"), ("IRON_2H", 9, 9, 29, 1309, 13, "SMELTING_TUTOR"),
    ("STEEL_BATTLEAXE", 9, 9, 40, 1365, 13, "SMELTING_TUTOR"),
    ("STEEL_SCIMITAR", 9, 9, 35, 1325, 13, "SMELTING_TUTOR"),
    ("STEEL_PLATEBODY", 9, 10, 48, 1119, 13, "SMELTING_TUTOR"),
    ("STEEL_WARHAMMER", 9, 10, 39, 1339, 13, "SMELTING_TUTOR"),
    ("LEATHER_CHAPS", 22, 28, 18, 1095, 12, "CRAFTING_TUTOR"), ("LEATHER_BODY", 22, 28, 14, 1129, 12, "CRAFTING_TUTOR"),
    ("LEATHER_COWL", 22, 28, 9, 1167, 12, "CRAFTING_TUTOR"), ("LEATHER_COIF", 22, 28, 38, 1169, 12, "CRAFTING_TUTOR"),
    ("RAW_SHRIMP", 22, 28, 1, 317, 10, "FISHING_TUTOR"), ("COOKED_SHRIMP", 22, 28, 1, 315, 7, "COOKING_TUTOR"),
    ("RAW_CRAYFISH", 22, 28, 1, 13435, 10, "FISHING_TUTOR"), ("COOKED_CRAYFISH", 22, 28, 1, 13433, 7, "COOKING_TUTOR"),
    ("RAW_TROUT", 22, 28, 20, 335, 10, "FISHING_TUTOR"), ("COOKED_TROUT", 22, 28, 15, 333, 7, "COOKING_TUTOR"),
    ("RAW_SALMON", 22, 28, 30, 331, 10, "FISHING_TUTOR"), ("COOKED_SALMON", 22, 28, 25, 329, 7, "COOKING_TUTOR"),
    ("CAKE", 12, 16, 40, 1891, 7, "GILLIE_GROATS"), ("MEAT_PIE", 12, 16, 20, 2327, 7, "COOKING_TUTOR"),
    ("PLAIN_PIZZA", 12, 16, 35, 2289, 7, "COOKING_TUTOR"), ("MEAT_PIZZA", 12, 16, 45, 2293, 7, "COOKING_TUTOR"),
    ("ANCHOVY_PIZZA", 12, 16, 55, 2297, 7, "COOKING_TUTOR"), ("REDBERRY_PIE", 12, 16, 10, 2325, 7, "GILLIE_GROATS"),
    ("COPPER_ORE", 22, 28, 1, 436, 14, "MINING_TUTOR"), ("TIN_ORE", 23, 26, 1, 438, 14, "MINING_TUTOR"),
    ("IRON_ORE", 24, 24, 15, 440, 14, "MINING_TUTOR"), ("SILVER_ORE", 22, 28, 20, 442, 14, "PRAYER_TUTOR"),
    ("COAL", 22, 26, 30, 453, 14, "MINING_TUTOR"), ("GOLD_ORE", 22, 24, 40, 444, 14, "MINING_TUTOR"),
    ("BRONZE_BAR", 10, 12, 1, 2349, 13, "SMELTING_TUTOR"), ("IRON_BAR", 22, 28, 15, 2351, 13, "SMELTING_TUTOR"),
    ("STEEL_BAR", 22, 28, 30, 2353, 13, "SMELTING_TUTOR"), ("ASHES", 26, 26, 1, 592, 0, "AGGIE"),
]
COMBAT = [("CHICKENS", "RANGED_TUTOR", 1017), ("COWS", "MAGIC_TUTOR", 81), ("GIANT_SPIDERS", "MAGIC_TUTOR", 59),
          ("SCORPIONS", "MELEE_TUTOR", 107), ("GOBLINS", "MELEE_TUTOR", 100)]
BURY = [("BURY_DRAYNOR", (3107, 3265, 3132, 3293)), ("BURY_LUMBRIDGE_GRAVEYARD", (3238, 3191, 3252, 3204))]
# Item names: the definitions' (a few made plural-ending to reach plusS's branches).
NAMES = {
    1511: "Logs", 1739: "Cowhide", 1521: "Oak logs", 555: "Water rune", 557: "Earth rune", 554: "Fire rune",
    556: "Air rune", 1436: "Rune essence", 1759: "Ball of wool", 1059: "Leather gloves", 1519: "Willow logs",
    1061: "Leather boots", 1205: "Bronze dagger", 1139: "Bronze med helm", 1155: "Bronze full helm",
    1103: "Bronze chainbody", 1307: "Bronze 2h sword", 1321: "Bronze scimitar", 1117: "Bronze platebody",
    1075: "Bronze platelegs", 1087: "Bronze plateskirt", 1337: "Bronze warhammer", 1203: "Iron dagger",
    1101: "Iron chainbody", 1309: "Iron 2h sword", 1365: "Steel battleaxe", 1325: "Steel scimitar",
    1119: "Steel platebody", 1339: "Steel warhammer", 1095: "Leather chaps", 1129: "Leather body",
    1167: "Leather cowl", 1169: "Coif", 317: "Raw shrimps", 315: "Shrimps", 13435: "Raw crayfish",
    13433: "Crayfish", 335: "Raw trout", 333: "Trout", 331: "Raw salmon", 329: "Salmon", 1891: "Cake",
    2327: "Meat pie", 2289: "Plain pizza", 2293: "Meat pizza", 2297: "Anchovy pizza", 2325: "Redberry pie",
    436: "Copper ore", 438: "Tin ore", 440: "Iron ore", 442: "Silver ore", 453: "Coal", 444: "Gold ore",
    2349: "Bronze bar", 2351: "Iron bar", 2353: "Steel bar", 592: "Ashes", 526: "Bones", 2530: "Bones",
    TASK_LIST: "Task list",
}
CONTINUE = {"op": "button", "b": 1}
LOGIN = {"op": "login"}
DEFINE = {"op": "define"}
STATE = {"op": "state"}


def player(name="Jobber", inventory=None, levels=None, room=28, elsewhere=None, location=(3222, 3218, 0),
           artificial=False, attributes=None):
    p = dict(name=name, inventory={str(k): v for k, v in (inventory or {}).items()},
             levels={str(k): v for k, v in (levels or {}).items()}, room=room, location=list(location))
    if elsewhere:
        p["elsewhere"] = elsewhere
    if artificial:
        p["artificial"] = True
    if attributes:
        p["attributes"] = attributes
    return p


def state(p=None, kints=None, rolls=None, store=None, names=True):
    s = dict(player=p or player(), npcNames={str(k): v for k, v in NPC_NAMES.items()})
    if names:
        s["names"] = {str(k): v for k, v in NAMES.items()}
    if kints is not None:
        s["kints"] = kints
    if rolls is not None:
        s["rolls"] = rolls
    if store is not None:
        s["store"] = store
    return s


def work_for(npc):
    return {"op": "workFor", "npc": npc}


def button(b):
    return {"op": "button", "b": b}


def assign(job, amount, original):
    return {"op": "assign", "job": job, "amount": amount, "original": original}


def conts(n):
    return [CONTINUE] * n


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

    ALL = {str(s): 99 for s in range(24)}
    add("define", state(), [DEFINE, work_for(922), {"op": "read"}])
    add("handlers before define", state(), [work_for(922), {"op": "read"}, button(1)])
    add("login", state(), [LOGIN, STATE, {"op": "save"}, STATE])
    add("login artificial", state(player(artificial=True)), [LOGIN, STATE, DEFINE, work_for(922), STATE,
                                                            {"op": "bury", "bone": BONES}])

    # Start: every employer from no task list through to the job (all levels 1, then 99).
    take = [CONTINUE, CONTINUE, button(2)] + conts(7) + [STATE, CONTINUE, STATE]
    for employer, npc in EMPLOYERS.items():
        add(f"take a job from {employer}", state(kints=[0], rolls=[0]), [LOGIN, DEFINE, work_for(npc)] + take)
    for employer, npc in EMPLOYERS.items():
        jobs = [j for j in PRODUCTION if j[6] == employer] + \
            ([b for b in BURY] if employer == "PRAYER_TUTOR" else []) + \
            [c for c in COMBAT if c[1] == employer]
        for k in range(len(jobs)):
            add(f"{employer} offers job {k} of {len(jobs)} at 99", state(player(levels=ALL, inventory={TASK_LIST: 1}),
                                                                           kints=[k], rolls=[k % 3]),
                [LOGIN, DEFINE, work_for(npc)] + conts(5) + [STATE, CONTINUE])

    # Every job's messages: the assignment, the task list, CheckJob's reminder, StartJob at another employer.
    every = [(("PRODUCTION", i), j[6], j[4]) for i, j in enumerate(PRODUCTION)] + \
        [(("COMBAT", i), c[1], None) for i, c in enumerate(COMBAT)] + \
        [(("BONE_BURYING", i), "PRAYER_TUTOR", None) for i, b in enumerate(BURY)]
    for job, employer, item in every:
        npc = EMPLOYERS[employer]
        other = 922 if npc != 922 else 0
        for amount, original in [(5, 7), (1, 1)]:
            add(f"{job[0]} {job[1]} at {amount}/{original}", state(player(inventory={TASK_LIST: 1})),
                [LOGIN, DEFINE, assign(list(job), amount, original), {"op": "message"}, {"op": "read"},
                 work_for(npc), button(3) if item else button(2), CONTINUE, CONTINUE,
                 work_for(other), CONTINUE, CONTINUE, button(2), CONTINUE, STATE])
        add(f"{job[0]} {job[1]} done", state(player(inventory={TASK_LIST: 1})),
            [LOGIN, DEFINE, assign(list(job), 0, 9), {"op": "read"}, work_for(other), CONTINUE, CONTINUE, CONTINUE,
             work_for(npc), STATE, {"op": "read"}])

    # StartJob's branches.
    add("start: task list held, no job", state(player(inventory={TASK_LIST: 1}), kints=[0], rolls=[0]),
        [LOGIN, DEFINE, work_for(922)] + conts(6) + [STATE])
    add("start: task list in the bank", state(player(elsewhere=[TASK_LIST]), kints=[0], rolls=[0]),
        [LOGIN, DEFINE, work_for(922), CONTINUE, STATE])
    add("start: no thanks, no job", state(kints=[0]), [LOGIN, DEFINE, work_for(922), CONTINUE, CONTINUE, button(3),
                                                        CONTINUE, CONTINUE, STATE])
    add("start: no thanks, employed", state(),
        [LOGIN, DEFINE, assign(["PRODUCTION", 0], 4, 20), work_for(922), CONTINUE, CONTINUE, button(3), CONTINUE,
         button(3), CONTINUE, STATE])
    add("start: yes, employed", state(),
        [LOGIN, DEFINE, assign(["COMBAT", 4], 3, 25), work_for(922), CONTINUE, CONTINUE, button(2), CONTINUE,
         CONTINUE, button(2), CONTINUE, CONTINUE])
    add("start: no room for the task list", state(player(room=0)),
        [LOGIN, DEFINE, work_for(922), CONTINUE, CONTINUE, button(2), CONTINUE, CONTINUE, CONTINUE, STATE])
    add("start: an option past the topics", state(), [LOGIN, DEFINE, work_for(922), CONTINUE, CONTINUE, button(5),
                                                       STATE])
    add("start: crafting tutor at level 1", state(player(inventory={TASK_LIST: 1})),
        [LOGIN, DEFINE, work_for(4900), CONTINUE, CONTINUE, CONTINUE, STATE])
    for count in [2, 3, 7, 2.9, 3.5, "x"]:
        add(f"start: {count} jobs today", state(player(name="JoBbEr", inventory={TASK_LIST: 1}), kints=[0],
                                                rolls=[1], store={"jobber": count, "other": 1}),
            [LOGIN, DEFINE, {"op": "limit"}, work_for(922), CONTINUE, CONTINUE, CONTINUE, STATE])
    add("start: three in a row", state(player(inventory={TASK_LIST: 1}), kints=[0, 0, 0, 0], rolls=[0, 1, 2, 3]),
        [LOGIN, DEFINE] + ([work_for(922)] + conts(6)) * 4 + [STATE])
    add("start: unregistered player", state(player(inventory={TASK_LIST: 1}), kints=[0], rolls=[2]),
        [DEFINE, work_for(922), CONTINUE, CONTINUE, CONTINUE, STATE])
    add("start: after the end", state(player(inventory={TASK_LIST: 1}), kints=[0], rolls=[2]),
        [LOGIN, DEFINE, work_for(922)] + conts(7) + [CONTINUE, STATE])

    # CheckJob's branches.
    ash = ["PRODUCTION", 56]
    for held, amount, original in [(26, 26, 26), (10, 26, 26), (30, 12, 26), (5, 12, 26), (12, 12, 12)]:
        add(f"check: hand in {held} at {amount}/{original}", state(player(inventory={592: held, TASK_LIST: 1})),
            [LOGIN, DEFINE, assign(ash, amount, original), work_for(922), button(2)] + conts(4) +
            [button(2), STATE, CONTINUE, STATE, {"op": "read"}])
        add(f"check: keep {held} at {amount}/{original}", state(player(inventory={592: held, TASK_LIST: 1})),
            [LOGIN, DEFINE, assign(ash, amount, original), work_for(922), button(2)] + conts(4) +
            [button(3), STATE, CONTINUE])
    add("check: no items, remind", state(), [LOGIN, DEFINE, assign(ash, 26, 26), work_for(922), button(2), CONTINUE,
                                              CONTINUE, STATE])
    for inv, room, extra in [({TASK_LIST: 1}, 28, None), ({}, 28, None), ({}, 0, None), ({}, 28, [TASK_LIST])]:
        add(f"check: task list {inv} room {room} {extra}", state(player(inventory=inv, room=room, elsewhere=extra)),
            [LOGIN, DEFINE, assign(ash, 26, 26), work_for(922), button(4), CONTINUE, CONTINUE, STATE])
    for store, rolls in [({}, [0]), ({"jobber": 3}, [0])]:
        add(f"check: a new job, store {store}", state(kints=[0], rolls=rolls, store=store),
            [LOGIN, DEFINE, assign(ash, 20, 26), work_for(922), button(5)] + conts(6) + [STATE])
    add("check: a new job, none at level 1", state(),
        [LOGIN, DEFINE, assign(["PRODUCTION", 30], 20, 26), work_for(4900), button(4), CONTINUE, CONTINUE, STATE])
    add("check: a combat job, a new one", state(kints=[1], rolls=[4]),
        [LOGIN, DEFINE, assign(["COMBAT", 3], 2, 25), work_for(705), button(4), CONTINUE, CONTINUE, CONTINUE, STATE])

    # WorkFor's reward on a finished job, and a job of another employer.
    for job, npc in [(["COMBAT", 0], 1861), (["BONE_BURYING", 1], 4903), (ash, 922)]:
        add(f"work-for: reward {job}", state(), [LOGIN, DEFINE, assign(job, 0, 25), work_for(npc), STATE,
                                                 {"op": "save"}, STATE, work_for(npc), CONTINUE])
    add("work-for: overflowing reward", state(), [LOGIN, DEFINE, assign(ash, 0, 9000000), work_for(922), STATE])

    # The hooks.
    for i, (name, (x1, y1, x2, y2)) in enumerate(BURY):
        job = ["BONE_BURYING", i]
        for at, bone in [((x1, y1, 0), BONES), ((x2, y2, 0), BIG_BONES_2530), ((x1 - 1, y1, 0), BONES),
                         ((x1, y2 + 1, 0), BONES), ((x1 + 2, y1 + 2, 1), BONES), ((x1 + 2, y1 + 2, 0), 532)]:
            add(f"bury {name} at {at} bone {bone}", state(player(location=at)),
                [LOGIN, assign(job, 3, 22), {"op": "bury", "bone": bone}, STATE])
        add(f"bury {name} to zero", state(player(location=(x1, y1, 0))),
            [LOGIN, assign(job, 2, 22)] + [{"op": "bury", "bone": BONES}] * 3 + [STATE])
    add("bury without a job", state(), [LOGIN, {"op": "bury", "bone": BONES}, STATE])
    add("bury on a combat job", state(player(location=(3240, 3195, 0))),
        [LOGIN, assign(["COMBAT", 0], 3, 22), {"op": "bury", "bone": BONES}, STATE])
    add("bury at -1", state(player(location=(3240, 3195, 0))),
        [LOGIN, assign(["BONE_BURYING", 1], -1, 22), {"op": "bury", "bone": BONES}, STATE])
    for i, (name, employer, first) in enumerate(COMBAT):
        job = ["COMBAT", i]
        add(f"kill for {name}", state(),
            [LOGIN, assign(job, 2, 22), {"op": "kill", "npc": first}, {"op": "kill", "npc": 1}, STATE,
             {"op": "kill", "npc": first}, {"op": "kill", "npc": first}, STATE])
    for npc in [41, 951, 2310, 397, 60, 4403, 444, 7965, 6495, 2]:
        add(f"kill {npc} for every combat job", state(),
            [LOGIN] + sum([[assign(["COMBAT", i], 5, 22), {"op": "kill", "npc": npc}, STATE] for i in range(5)], []))
    add("kill on a production job", state(), [LOGIN, assign(ash, 3, 26), {"op": "kill", "npc": 1017}, STATE])
    add("kill without a login", state(), [{"op": "kill", "npc": 1017}, STATE])
    add("login twice", state(), [LOGIN, LOGIN, assign(["COMBAT", 0], 3, 22), {"op": "kill", "npc": 1017}, STATE])

    # Save and parse.
    add("save unregistered", state(), [{"op": "save"}, STATE])
    add("save a job", state(), [LOGIN, assign(["BONE_BURYING", 1], 7, 24), {"op": "save"}, STATE])
    attrs = {"jobs:id": 3, "jobs:type": 1, "jobs:amount": 4, "jobs:original_amount": 26}
    add("parse before login", state(player(attributes=attrs)), [{"op": "parse"}, STATE, LOGIN, STATE])
    add("parse after login", state(player(attributes=attrs)), [LOGIN, {"op": "parse"}, STATE, {"op": "message"}])
    for ty, i in [(0, 56), (0, 57), (1, 5), (2, 1), (2, 2), (3, 0), (-1, 0), (0, -1)]:
        add(f"parse type {ty} id {i}", state(player(attributes={"jobs:id": i, "jobs:type": ty})),
            [LOGIN, {"op": "parse"}, STATE])
    add("parse nothing", state(), [LOGIN, {"op": "parse"}, STATE])

    # The manager's members directly.
    add("generate fresh beside a stored manager", state(kints=[0], rolls=[0]),
        [LOGIN, assign(["COMBAT", 0], 7, 9), {"op": "generateFresh", "npc": 922}, STATE, {"op": "message"}])
    add("generate fresh unregistered", state(kints=[0], rolls=[0]), [{"op": "generateFresh", "npc": 922}, STATE])
    add("generate for a non-employer", state(), [LOGIN, {"op": "generate", "npc": 1}, STATE])
    add("generate artificial", state(player(artificial=True)), [{"op": "generate", "npc": 922}, STATE,
                                                               {"op": "message"}, {"op": "reward"},
                                                               {"op": "turnIn"}])
    add("message without a job", state(), [LOGIN, {"op": "message"}])
    add("message without names", state(names=False),
        [LOGIN, assign(ash, 2, 2), {"op": "message"}, assign(["BONE_BURYING", 0], 1, 1), {"op": "message"}])
    add("turn in on a combat job", state(), [LOGIN, assign(["COMBAT", 1], 3, 3), {"op": "turnIn"}, STATE])
    add("turn in nothing held", state(), [LOGIN, assign(ash, 3, 3), {"op": "turnIn"}, STATE])
    add("reward without a job", state(), [LOGIN, {"op": "reward"}, STATE, {"op": "read"}])
    add("read unregistered", state(), [DEFINE, {"op": "read"}])
    return cases
