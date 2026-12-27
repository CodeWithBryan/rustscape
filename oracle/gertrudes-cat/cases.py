"""Designed Gertrude's Cat content corpus: every class's registration, each item on Fluffs at every stage band (the
kittens' pulse run to its end), the lumber yard's crates, kittens and fence, Fluffs' and the kittens' NPC classes
(isHidden, the kittens' tick through their timers), the doogle leaves on a sardine and the doogle bush.

The state's "players" each have a location, an "inventory" and "bank" (id -> amount), "questStage", "attrs", "free"
(free slots, 28 when absent) and "full" (an add fails); the world has "npcs", "ticks", "now" (the clock) and "draws"
(RandomFunction.RANDOM.nextInt's answers, in turn, reduced modulo the bound)."""

FLUFFS, KITTEN, PULSE_KITTEN = 2997, 767, 761
CRATE, FENCE, BUSH = 2620, 31149, 31155
MILK, BUCKET, DOOGLE_SARDINE, SARDINE, LEAVES, KITTENS = 1927, 1925, 1552, 327, 1573, 13236
CLASSES = ["GCItemOnCat", "LumberYardCratePlugin", "FluffNPC", "LumberKittenNPC", "SeasonedSardinePlugin",
           "DoogleLeafInteraction"]
YARD = [3306, 3507, 1]
FENCE_AT = [3295, 3498, 0]
NOW = 1700000000000
STAGES = [0, 10, 19, 20, 21, 30, 40, 50, 51, 60, 100]
SETUP = {"op": "setup"}
CASES = []


def player(stage=0, inventory=None, bank=None, location=None, attrs=None, free=None, full=False):
    p = dict(location=location or YARD, inventory={str(k): v for k, v in (inventory or {}).items()},
             bank={str(k): v for k, v in (bank or {}).items()}, questStage=stage, attrs=attrs or {})
    if free is not None:
        p["free"] = free
    if full:
        p["full"] = True
    return p


def state(p=None, ticks=1000, draws=None, now=NOW):
    s = dict(players=[p or player()], npcs=[dict(id=FLUFFS, location=[3308, 3511, 1]), dict(id=KITTEN, location=[3307, 3507, 0])],
             ticks=ticks, now=now)
    if draws is not None:
        s["draws"] = draws
    return s


def add(name, st, ops):
    CASES.append(dict(id=len(CASES), name=name, state=st, ops=ops))


def use_on_cat(used, npc=0):
    return {"op": "useWith", "used": used, "node": {"npc": npc}}


def search(kind="scenery", node=None):
    if node is None:
        node = {"scenery": [CRATE, 3304, 3508, 0]} if kind == "scenery" else {"npc": 1}
    return {"op": "option", "kind": kind, "id": CRATE if kind == "scenery" else KITTEN, "option": "search", "node": node}


def squeeze():
    return {"op": "option", "kind": "scenery", "id": FENCE, "option": "squeeze-under", "node": {"scenery": [FENCE] + FENCE_AT}}


def pulses(n=1):
    return {"op": "pulses", "rounds": n}


def kitten(member, **extra):
    return dict(op="kitten", member=member, **extra)


def set_world(**changes):
    return {"op": "set", "state": changes}


def registrations():
    for name in CLASSES:
        add(f"define {name}", state(), [{"op": "define", "class": name}])
    add("define every class", state(), [{"op": "define", "class": n} for n in CLASSES])
    add("before define", state(), [use_on_cat(MILK), search(), squeeze(), {"op": "use", "used": SARDINE, "with": LEAVES},
                                   {"op": "interact", "option": "pick-leaf", "node": {"scenery": [BUSH, 3300, 3500, 0]}}])


def item_on_cat():
    for stage in STAGES:
        for used in (MILK, DOOGLE_SARDINE, SARDINE):
            add(f"{used} on Fluffs at {stage}", state(player(stage, {used: 1})), [SETUP, use_on_cat(used)])
            add(f"{used} on Fluffs at {stage}, none held", state(player(stage)), [SETUP, use_on_cat(used)])
    add("milk on Fluffs, a full inventory", state(player(20, {MILK: 1}, full=True)), [SETUP, use_on_cat(MILK)])
    add("milk then the sardine", state(player(20, {MILK: 1, DOOGLE_SARDINE: 1})), [SETUP, use_on_cat(MILK), use_on_cat(DOOGLE_SARDINE)])
    add("a bucket on Fluffs", state(player(20, {BUCKET: 1})), [SETUP, use_on_cat(BUCKET)])
    add("milk on the kitten", state(player(20, {MILK: 1})), [SETUP, use_on_cat(MILK, 1)])
    for stage in (0, 40, 50, 60):
        add(f"the kittens on Fluffs at {stage}", state(player(stage, {KITTENS: 1})), [SETUP, use_on_cat(KITTENS)])
    add("the kittens on Fluffs, none held", state(player(50)), [SETUP, use_on_cat(KITTENS), pulses(2)])
    for rounds in (1, 5, 6, 7):
        add(f"the kittens' pulse, {rounds} rounds", state(player(50, {KITTENS: 1})), [SETUP, use_on_cat(KITTENS), pulses(rounds)])
    add("the kittens' pulse round by round", state(player(50, {KITTENS: 1}), now=NOW + 5), [SETUP, use_on_cat(KITTENS)] + [pulses()] * 7)
    add("the kittens twice", state(player(50, {KITTENS: 2})), [SETUP, use_on_cat(KITTENS), use_on_cat(KITTENS), pulses(6)])
    add("Fluffs hidden after the pulse", state(player(50, {KITTENS: 1})),
        [SETUP, use_on_cat(KITTENS), pulses(6), {"op": "fluff", "id": FLUFFS, "at": [3308, 3511, 1]},
         set_world(now=NOW + 60000), {"op": "fluff", "id": FLUFFS, "at": [3308, 3511, 1]},
         set_world(now=NOW + 59999), {"op": "fluff", "id": FLUFFS, "at": [3308, 3511, 1]}])


def crates():
    for stage in STAGES:
        add(f"search a crate at {stage}", state(player(stage)), [SETUP, search()])
        add(f"search the kittens at {stage}", state(player(stage)), [SETUP, search("npc")])
    for draw in (0, 1, 2, 4):
        add(f"search at 40, draw {draw}", state(player(40), draws=[draw]), [SETUP, search()])
        add(f"search the kittens at 40, draw {draw}", state(player(40), draws=[draw]), [SETUP, search("npc")])
    add("search at 40 until the kitten", state(player(40), draws=[0, 2, 1]), [SETUP, search(), search(), search(), search(), search()])
    for name, p in [("found", player(40, attrs={"findkitten": True})),
                    ("found, no room", player(40, attrs={"findkitten": True}, free=0)),
                    ("found, one slot", player(40, attrs={"findkitten": True}, free=1)),
                    ("found, false", player(40, attrs={"findkitten": False})),
                    ("stage 50, none held", player(50, attrs={"findkitten": True})),
                    ("stage 50, held", player(50, {KITTENS: 1}, attrs={"findkitten": True})),
                    ("stage 50, banked", player(50, bank={KITTENS: 1}, attrs={"findkitten": True})),
                    ("stage 30, found", player(30, attrs={"findkitten": True}))]:
        add(f"search: {name}", state(p), [SETUP, search()])
        add(f"search the kittens: {name}", state(p), [SETUP, search("npc")])
    add("search with no node", state(player(10)), [SETUP, {"op": "option", "kind": "scenery", "id": CRATE, "option": "search", "node": None}])
    for x in (3294, 3295, 3296, 3297):
        add(f"squeeze-under from x {x}", state(player(location=[x, 3498, 0])), [SETUP, squeeze()])
    add("squeeze-under, no node", state(), [SETUP, {"op": "option", "kind": "scenery", "id": FENCE, "option": "squeeze-under", "node": None}])
    add("squeeze-under, no player location", state(player(location=None) | {"location": None}), [SETUP, squeeze()])
    add("another option", state(), [SETUP, {"op": "option", "kind": "scenery", "id": CRATE, "option": "open", "node": {"scenery": [CRATE, 1, 1, 0]}}])


def npcs():
    for stage in STAGES:
        add(f"Fluffs hidden at {stage}", state(player(stage)), [SETUP, {"op": "fluff", "id": FLUFFS, "at": [3308, 3511, 1]}])
    for offset in (-1, 0, 1, 60000):
        add(f"Fluffs hidden by the clock {offset:+}", state(player(40, attrs={"hidefluff": NOW + offset})),
            [SETUP, {"op": "fluff", "id": FLUFFS, "at": [3308, 3511, 1]}])
    base = [SETUP, kitten("construct", id=KITTEN, at=[3307, 3507, 0])]
    add("the kitten's ids and init", state(), base + [kitten("ids"), kitten("init")])
    for stage in STAGES:
        add(f"the kitten hidden at {stage}", state(player(stage)), base + [kitten("hidden")])
        add(f"the kitten mews at {stage}", state(player(stage), ticks=5, draws=[7]), base + [kitten("tick"), kitten("hidden")])
    timers = base + [kitten("tick")]
    for t in (6, 9, 10, 11, 12, 20, 30, 60):
        timers += [set_world(ticks=t), kitten("tick"), kitten("hidden")]
    add("the kitten's timers", state(player(30), ticks=0, draws=[3, 15, 2, 39, 0]), timers)
    add("the kitten at tick 0", state(player(30), ticks=0), base + [kitten("tick"), kitten("hidden")])
    add("the kitten, negative ticks", state(player(30), ticks=-5, draws=[1]), base + [kitten("tick"), kitten("hidden")])


def sardine():
    for name, inv in [("both", {SARDINE: 1, LEAVES: 1}), ("no leaves", {SARDINE: 1}), ("no sardine", {LEAVES: 1}),
                      ("neither", {}), ("two each", {SARDINE: 2, LEAVES: 2})]:
        add(f"leaves on a sardine: {name}", state(player(30, inv)), [SETUP, {"op": "use", "used": SARDINE, "with": LEAVES}])
    add("leaves on a sardine, a full inventory", state(player(30, {SARDINE: 1, LEAVES: 1}, full=True)), [SETUP, {"op": "use", "used": SARDINE, "with": LEAVES}])
    add("a sardine on the leaves' other handler", state(player(30, {SARDINE: 1, LEAVES: 1})), [SETUP, {"op": "use", "used": LEAVES, "with": SARDINE}])


def doogle():
    bush = {"op": "interact", "option": "pick-leaf", "node": {"scenery": [BUSH, 3300, 3500, 0]}}
    add("pick the leaves", state(), [SETUP, bush])
    add("pick the leaves twice", state(), [SETUP, bush, bush])
    add("pick the leaves, no room", state(player(full=True)), [SETUP, bush])
    add("pick-leaf on another bush", state(), [SETUP, {"op": "interact", "option": "pick-leaf", "node": {"scenery": [BUSH + 1, 1, 1, 0]}}])
    add("another option on the bush", state(), [SETUP, {"op": "interact", "option": "pick", "node": {"scenery": [BUSH, 1, 1, 0]}}])


def requests():
    CASES.clear()
    registrations()
    item_on_cat()
    crates()
    npcs()
    sardine()
    doogle()
    return list(CASES)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
