"""Designed Fremennik Trials listener corpus (oracle/fremennik-trials): each case a declared state and a list of operations.

The state's "player": location, the quest's "stage" and "complete", "questPoints", "mastered" (the skill names at 99),
"varrockTask" (Varrock's level 1 task 1), "levels" {skill: static level}, "lifepoints", "prayer", "teleBlocked",
"username", "male", "inactive", "inventory" and "equipment" [[id, amount]], "addFails" (ids the inventory refuses) and
"attributes" {key: value}. The world's: "defs" {id: [name, equipment slot, weapon interface]}, "scenery" [[id, x, y,
z]] (getScenery), "region" [[id, x, y, z]] (the region's objects), "npcs" [[id, x, y, z]] (npc#0.., before any the
content makes), "local" (getLocalNPCs: npc indices), "find" {id: npc index} (Repository.findNPC), "attacking" (the
entities whose combat pulse is attacking, by trace name) and "kdraws" (Kotlin Random.Default's draws).
"""

TFT = {"op": "define", "class": "tft"}
SEERS = {"op": "define", "class": "seers"}
HUNTER = {"op": "define", "class": "hunter"}
LOCK = {"op": "define", "class": "seerlock"}

BEERS = (3803, 1917)
WORKER = 1287
FISH = (383, 395, 389)
ALTAR = 4141
LOW_ALC, KEG, TINDERBOX, CHERRY, LIT = 3712, 3711, 590, 3713, 3714
PIPE = 4162
PORTALS = (2273, 2274, 2506, 2507, 2505, 2503, 2504, 5138)
SWENSEN_LADDER, THORVALD_LADDER, THORVALD_LOWER = 4158, 34286, 4188
KNIFE, BRANCH, UNSTRUNG, FLEECE, WOOL = 946, 3692, 3688, 3693, 3694
LYRES = (14591, 14590, 6127, 6126, 6125, 3691, 3690)
LYRE, ENCHANTED = 3689, 3690
STEW = 4149
INGREDIENTS = (1942, 1957, 1965, 3695)
BACKDOOR = 4148
SHOPS = (1301, 1303, 1300, 1282, 1315)
WHEELS = (2644, 4309, 8748, 20365, 21304, 25824, 26143, 34497, 36970, 37476)
BOOTS = (14571, 14572, 14573)
TALISMAN, CHARGED = 3696, 3697
CRAFTING, FLETCHING = "12", "9"

# The Seer's house.
WEST_DOOR, EAST_DOOR, WEST_LADDER, EAST_LADDER = 4165, 4166, 4163, 4164
TAP, RANGE, DRAIN, CUPBOARD, BALANCE, UNICORN, SOUTH_BOXES = 4176, 4172, 4175, 4178, 4170, 4181, 4183
CHESTS, SOUTH_CRATES, EAST_CRATES, EAST_BOXES, TABLE, BOOKCASE, BULL, MURAL = (4167, 4168), 4186, 4185, 4184, 4169, 4171, 4182, 4179
OLD_DISK, WOOD_DISK, HERRING, THREAD, PICK, SHIP, MAGNET, GOOP, RED_DISK = 9947, 3744, 3742, 3719, 3720, 3721, 3718, 3746, 3743
LID, VASE, FULL_VASE, FROZEN_VASE, SEALED_EMPTY, SEALED_FULL, FROZEN_KEY, SEERS_KEY = 3737, 3734, 3735, 3736, 3738, 3739, 3741, 3745
BUCKETS = (3727, 3726, 3725, 3724, 3723, 3722)
FROZEN_BUCKET = 3728
JUGS = (3732, 3731, 3730, 3729)
FROZEN_JUG = 3733
TRAPDOORS = [[4174, 2631, 3663, 2], [4173, 2636, 3663, 2]]


def state(stage=10, location=(2660, 3660, 0), **extra):
    p = dict(stage=stage, location=list(location))
    for k in ("complete", "questPoints", "mastered", "varrockTask", "levels", "lifepoints", "prayer", "teleBlocked",
              "username", "male", "inactive", "inventory", "equipment", "addFails", "attributes"):
        if k in extra:
            p[k] = extra.pop(k)
    out = dict(player=p)
    out.update(extra)
    return out


def on(id, option, node):
    return {"op": "on", "id": id, "option": option, "node": node}


def use(used, with_, node, used_node=None):
    return {"op": "use", "used": used, "with": with_, "usedNode": used_node or item(used), "node": node}


def scen(id, x, y, z=0):
    return {"scenery": [id, x, y, z]}


def item(id, amount=1):
    return {"item": [id, amount]}


def npc(index):
    return {"npc": index}


PLAYER = {"player": True}


def pulse(k=0):
    return {"op": "pulse", "index": k}


def pulses(k, n):
    return [pulse(k) for _ in range(n)]


def script(stage, k=0):
    return {"op": "script", "index": k, "stage": stage}


def file(button=0):
    return {"op": "file", "button": button}


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def inv(*ids):
    return [[i, 1] for i in ids]


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    seers_world = dict(scenery=TRAPDOORS)

    # Registrations.
    add("define tft", state(), [TFT])
    add("define tft twice", state(), [TFT, TFT])
    add("define seers", state(**seers_world), [SEERS])
    add("define seers without the trapdoors", state(), [SEERS])
    add("define seers without the east trapdoor", state(scenery=TRAPDOORS[:1]), [SEERS])
    add("define seers with one trapdoor id", state(scenery=[[4174, 2631, 3663, 2], [4174, 2636, 3663, 2]]),
        [SEERS, on(4174, "climb-down", scen(4174, 2631, 3663, 2)), on(4174, "close", scen(4174, 2631, 3663, 2))])
    add("define hunter", state(), [HUNTER])
    add("define seerlock", state(), [LOCK])
    add("before define", state(), [on(BACKDOOR, "open", scen(BACKDOOR, 2660, 3690)), use(LOW_ALC, KEG, item(KEG)),
                                   pulse(), script(0), file(), {"op": "action", "button": 1},
                                   {"op": "ifaceOpen"}, {"op": "ifaceClose"}, {"op": "ifaceButton", "button": 1}])

    # The council workman and the beer.
    for beer in BEERS:
        for male in (True, False):
            add(f"beer {beer} on the workman male={male}", state(npcs=[[WORKER, 2663, 3672, 0]], male=male, inventory=inv(beer)),
                [TFT, use(beer, WORKER, npc(0)), file(0), file(0), file(0), file(0)])
    add("beer on the workman, the beer gone", state(npcs=[[WORKER, 2663, 3672, 0]], inventory=[]),
        [TFT, use(3803, WORKER, npc(0)), file(0), file(0), file(0)])
    add("beer on the workman, no room", state(npcs=[[WORKER, 2663, 3672, 0]], inventory=inv(1917), addFails=[CHERRY]),
        [TFT, use(1917, WORKER, npc(0)), file(0), file(0), file(0)])

    # The Fossegrimen offering.
    for fish in FISH:
        for boots in (None,) + BOOTS[:1] + BOOTS[2:]:
            for lyre in (LYRE, ENCHANTED):
                eq = [[boots, 1]] if boots else []
                add(f"fish {fish} on the altar, boots {boots}, lyre {lyre}",
                    state(inventory=inv(fish, lyre), equipment=eq, location=(2626, 3596, 0)),
                    [TFT, use(fish, ALTAR, scen(ALTAR, 2627, 3596))] + pulses(0, 12))
    add("fish on the altar without a lyre", state(inventory=inv(383)), [TFT, use(383, ALTAR, scen(ALTAR, 2627, 3596))])
    add("fish on the altar, both lyres", state(inventory=inv(389, LYRE, ENCHANTED)),
        [TFT, use(389, ALTAR, scen(ALTAR, 2627, 3596))] + pulses(0, 7))
    add("fish on the altar, the fish gone", state(inventory=inv(LYRE)),
        [TFT, use(395, ALTAR, scen(ALTAR, 2627, 3596))] + pulses(0, 11))
    add("fish on the altar, the lyre gone before the gift", state(inventory=inv(383)),
        [TFT, {"op": "use", "used": 383, "with": ALTAR, "usedNode": item(383), "node": scen(ALTAR, 2627, 3596)}])

    # The kegs, the cherry bomb and the pipe.
    for attrs in ({}, {"fremtrials:cherrybomb": True}, {"fremtrials:keg-mixed": True},
                  {"fremtrials:cherrybomb": True, "fremtrials:keg-mixed": True}, {"fremtrials:cherrybomb": 1},
                  {"fremtrials:keg-mixed": 0}):
        for local in ([], [0], [0, 1]):
            add(f"low-alcohol keg on keg {attrs} local {local}",
                state(attributes=attrs, inventory=inv(LOW_ALC, KEG),
                      npcs=[[1286, 2658, 3672, 0], [1278, 2659, 3674, 0]], local=local),
                [TFT, use(LOW_ALC, KEG, item(KEG))])
    add("low-alcohol keg on keg, the keg gone", state(attributes={"fremtrials:cherrybomb": True}, inventory=inv(KEG)),
        [TFT, use(LOW_ALC, KEG, item(KEG))])
    add("tinderbox on the strange object", state(inventory=inv(TINDERBOX, CHERRY)), [TFT, use(TINDERBOX, CHERRY, item(CHERRY))])
    add("tinderbox on the strange object, none held", state(inventory=inv(TINDERBOX)), [TFT, use(TINDERBOX, CHERRY, item(CHERRY))])
    add("tinderbox on the strange object, no room", state(inventory=inv(TINDERBOX, CHERRY), addFails=[LIT]),
        [TFT, use(TINDERBOX, CHERRY, item(CHERRY))])
    add("put the lit object in the pipe", state(inventory=inv(LIT)), [TFT, on(PIPE, "put-inside", scen(PIPE, 2663, 3675))])
    add("put nothing in the pipe", state(inventory=inv(CHERRY)), [TFT, on(PIPE, "put-inside", scen(PIPE, 2663, 3675))])
    add("the whole distraction", state(inventory=inv(TINDERBOX, CHERRY, LOW_ALC, KEG), npcs=[[1286, 2658, 3672, 0]], local=[0]),
        [TFT, use(TINDERBOX, CHERRY, item(CHERRY)), on(PIPE, "put-inside", scen(PIPE, 2663, 3675)),
         use(LOW_ALC, KEG, item(KEG)), use(LOW_ALC, KEG, item(KEG))])

    # The branch and the lyre.
    for level in (39, 40, 99):
        for knife in (True, False):
            add(f"knife on branch crafting {level} knife {knife}",
                state(levels={CRAFTING: level}, inventory=inv(BRANCH) + (inv(KNIFE) if knife else [])),
                [TFT, use(KNIFE, BRANCH, item(BRANCH))] + pulses(0, 5))
    add("knife on branch, the branch gone", state(levels={CRAFTING: 40}, inventory=inv(KNIFE)),
        [TFT, use(KNIFE, BRANCH, item(BRANCH))] + pulses(0, 4))
    for level in (24, 25, 60):
        add(f"golden wool on the unstrung lyre fletching {level}", state(levels={FLETCHING: level}, inventory=inv(UNSTRUNG, WOOL)),
            [TFT, use(UNSTRUNG, WOOL, item(WOOL))])
    add("golden wool on the unstrung lyre, the wool gone", state(levels={FLETCHING: 25}, inventory=inv(UNSTRUNG)),
        [TFT, use(UNSTRUNG, WOOL, item(WOOL))])
    add("golden wool on the unstrung lyre, the lyre gone", state(levels={FLETCHING: 25}, inventory=inv(WOOL)),
        [TFT, use(UNSTRUNG, WOOL, item(WOOL))])
    for wheel in (2644, 37476):
        add(f"fleece on wheel {wheel}", state(inventory=inv(FLEECE)), [TFT, use(FLEECE, wheel, scen(wheel, 2711, 3471))])
    add("fleece on a wheel, none held", state(inventory=[]), [TFT, use(FLEECE, 2644, scen(2644, 2711, 3471))])
    add("fleece on a wheel, no room", state(inventory=inv(FLEECE), addFails=[WOOL]), [TFT, use(FLEECE, 2644, scen(2644, 2711, 3471))])

    # Lalli's stew.
    for ing in INGREDIENTS:
        add(f"{ing} in the stew", state(inventory=inv(ing)), [TFT, use(ing, STEW, scen(STEW, 2733, 3677))])
    add("the stew, all four", state(inventory=inv(*INGREDIENTS)),
        [TFT] + [use(i, STEW, scen(STEW, 2733, 3677)) for i in INGREDIENTS])
    add("the stew, the onion gone", state(inventory=[]), [TFT, use(1957, STEW, scen(STEW, 2733, 3677))])

    # The longhall's back door.
    for attrs in ({}, {"LyreEnchanted": True}, {"lyreConcertPlayed": True}, {"LyreEnchanted": True, "lyreConcertPlayed": True},
                  {"LyreEnchanted": 1}, {"lyreConcertPlayed": "yes"}):
        for complete in (False, True):
            add(f"backdoor {attrs} complete {complete}", state(attributes=attrs, complete=complete),
                [TFT, on(BACKDOOR, "open", scen(BACKDOOR, 2659, 3690))])

    # Playing the lyre.
    concert_ops = [script(s) for s in range(16)]
    for lyre in LYRES:
        for stage, complete in ((10, False), (19, True), (20, True), (100, True)):
            add(f"play {lyre} stage {stage} complete {complete}",
                state(stage=stage, complete=complete, inventory=inv(lyre)), [TFT, on(lyre, "play", item(lyre))] + pulses(0, 9))
    add("play a charged lyre while teleblocked", state(stage=100, complete=True, teleBlocked=True, inventory=inv(6127)),
        [TFT, on(6127, "play", item(6127))])
    add("play a charged lyre, the lyre gone", state(stage=100, complete=True, inventory=[]),
        [TFT, on(6127, "play", item(6127))])
    add("play a charged lyre, no room", state(stage=100, complete=True, inventory=inv(6127), addFails=[6126]),
        [TFT, on(6127, "play", item(6127))] + pulses(0, 8))
    for name, extra in (("generic", {}), ("champions", dict(varrockTask=True)), ("heroes", dict(questPoints=5)),
                        ("legends", dict(questPoints=111)), ("one 99", dict(mastered=["Cooking"], questPoints=200)),
                        ("two 99s", dict(mastered=["Attack", "Fishing"], kdraws=[1])),
                        ("no name", dict(username=None)), ("a lower name", dict(username="sven the bold"))):
        st = state(attributes={"onStage": True}, inventory=inv(ENCHANTED), **extra)
        if name == "no name":
            st["player"].pop("username", None)
            st["player"]["username"] = ""
        add(f"concert {name}", st, [TFT, on(ENCHANTED, "play", item(ENCHANTED))] + concert_ops)
    add("concert with lyre 2, the lyre gone at the end", state(attributes={"onStage": True}, inventory=[]),
        [TFT, on(6125, "play", item(6125))] + concert_ops)
    add("concert already played", state(stage=10, attributes={"onStage": True, "lyreConcertPlayed": True}, inventory=inv(ENCHANTED)),
        [TFT, on(ENCHANTED, "play", item(ENCHANTED))])
    add("concert onStage mistyped", state(attributes={"onStage": 1}, inventory=inv(ENCHANTED)),
        [TFT, on(ENCHANTED, "play", item(ENCHANTED))])

    # Swensen's maze.
    for portal in PORTALS[:-1]:
        add(f"portal {portal}", state(location=(2640, 10015, 0)), [TFT, on(portal, "use", scen(portal, 2640, 10016))])
    add("portal 5138 with another in the region", state(location=(2640, 10015, 0),
                                                         region=[[2273, 2639, 10012, 0], [5138, 2660, 10020, 0], [5138, 2600, 10000, 1]]),
        [TFT, on(5138, "use", scen(5138, 2641, 10016))])
    add("portal 5138 alone", state(location=(2640, 10015, 0), region=[[2273, 2639, 10012, 0]]),
        [TFT, on(5138, "use", scen(5138, 2641, 10016))])
    add("portal 5138 empty region", state(location=(2640, 10015, 1)), [TFT, on(5138, "use", scen(5138, 2641, 10016, 1))])
    for attrs in ({}, {"fremtrials:swensen-accepted": True}, {"fremtrials:swensen-accepted": 2}):
        add(f"swensen's ladder {attrs}", state(attributes=attrs), [TFT, on(SWENSEN_LADDER, "climb-down", scen(SWENSEN_LADDER, 2644, 3657))])

    # Thorvald's ladders.
    defs = {"1351": ["Bronze axe", 3, -1], "558": ["Mind rune", -1, -1], "1925": ["Bucket", -1, -1],
            "841": ["Shortbow", -1, 6], "1265": ["Bronze pickaxe", -1, -1], "4151": ["Abyssal whip", 3, 2],
            "561": ["Nature rune", -1, -1], "9075": ["Astral rune", -1, -1], "1381": ["Staff of air", 3, 1]}
    ladder = on(THORVALD_LADDER, "climb-down", scen(THORVALD_LADDER, 2667, 3694))
    for name, st in (
        ("complete", state(complete=True)),
        ("vote given", state(attributes={"fremtrials:thorvald-vote": True})),
        ("not accepted", state()),
        ("accepted, a rune held", state(attributes={"fremtrials:warrior-accepted": True}, inventory=inv(558), defs=defs)),
        ("accepted, a weapon worn", state(attributes={"fremtrials:warrior-accepted": True}, equipment=inv(4151), defs=defs)),
        ("accepted, a bow held", state(attributes={"fremtrials:warrior-accepted": True}, inventory=inv(841), defs=defs)),
        ("accepted, a bucket held", state(attributes={"fremtrials:warrior-accepted": True}, inventory=inv(1925, 1265), defs=defs)),
        ("accepted, nothing", state(attributes={"fremtrials:warrior-accepted": True})),
        ("vote mistyped", state(attributes={"fremtrials:thorvald-vote": 1})),
    ):
        add(f"thorvald's ladder {name}", st, [TFT, ladder, {"op": "action", "button": 1}] + pulses(0, 22))
    add("thorvald's ladder with a session", state(attributes={"fremtrials:warrior-accepted": True}, location=(2667, 3694, 0)),
        [{"op": "kCreate"}, TFT, ladder] + pulses(0, 21))
    add("thorvald's lower ladder", state(location=(2671, 10099, 2)), [TFT, on(THORVALD_LOWER, "climb-up", scen(THORVALD_LOWER, 2671, 10100, 2))])
    add("thorvald's lower ladder with a session", state(location=(2671, 10099, 2)),
        [{"op": "kCreate"}, TFT, on(THORVALD_LOWER, "climb-up", scen(THORVALD_LOWER, 2671, 10100, 2))])
    add("the koschei pulse in the arena", state(attributes={"fremtrials:warrior-accepted": True}, location=(2671, 10099, 2)),
        [TFT, ladder] + pulses(0, 21) + pulses(1, 6) + [{"op": "kTick", "npc": 0}])
    add("the koschei pulse outside the arena", state(attributes={"fremtrials:warrior-accepted": True}, location=(2666, 3694, 0)),
        [TFT, ladder] + pulses(0, 21))

    # The shop NPCs.
    for shop in SHOPS:
        for complete in (False, True):
            add(f"trade {shop} complete {complete}", state(complete=complete, npcs=[[shop, 2660, 3670, 0]]),
                [TFT, on(shop, "trade", npc(0))])

    # The Seer's house.
    s = seers_world
    west, east = scen(WEST_DOOR, 2631, 3667), scen(EAST_DOOR, 2636, 3667)
    for name, st in (
        ("not started", state(**s)),
        ("started, a riddle", state(attributes={"PeerStarted": True, "PeerRiddle": 1}, **s)),
        ("riddle 2", state(attributes={"PeerStarted": True, "PeerRiddle": 2}, **s)),
        ("riddle 3", state(attributes={"PeerStarted": True, "PeerRiddle": 3}, **s)),
        ("riddle 0", state(attributes={"PeerStarted": True, "PeerRiddle": 0}, **s)),
        ("riddle 4", state(attributes={"PeerStarted": True, "PeerRiddle": 4}, **s)),
        ("no riddle, not solved", state(attributes={"PeerStarted": True}, **s)),
        ("solved, empty-handed", state(attributes={"PeerStarted": True, "riddlesolved": True}, **s)),
        ("solved, holding items", state(attributes={"PeerStarted": True, "riddlesolved": True}, inventory=inv(1925),
                                         npcs=[[1288, 2633, 3666, 0]], find={"1288": 0}, **s)),
        ("solved, wearing items", state(attributes={"PeerStarted": True, "riddlesolved": True}, equipment=inv(1351),
                                         npcs=[[1288, 2633, 3666, 0]], find={"1288": 0}, **s)),
        ("solved, holding items, no seer", state(attributes={"PeerStarted": True, "riddlesolved": True}, inventory=inv(1925), **s)),
        ("solved, inside", state(attributes={"PeerStarted": True, "riddlesolved": True}, location=(2631, 3666, 0),
                                 inventory=inv(3742, 3727), **s)),
        ("vote given", state(attributes={"fremtrials:peer-vote": True, "PeerStarted": True}, **s)),
        ("vote given, not started", state(stage=0, attributes={"fremtrials:peer-vote": True}, **s)),
        ("vote given before the quest", state(stage=0, attributes={"fremtrials:peer-vote": True, "PeerRiddle": 0}, **s)),
        ("riddle mistyped", state(attributes={"PeerStarted": True, "PeerRiddle": "0"}, **s)),
    ):
        add(f"seer's west door {name}", st, [SEERS, on(WEST_DOOR, "open", west)])
    for riddle in (0, 1, 2, 3):
        st = state(attributes={"PeerStarted": True, "PeerRiddle": riddle}, **s)
        add(f"riddle {riddle} read", st, [SEERS, on(WEST_DOOR, "open", west), file(), file(), file(1), file(), file()])
        add(f"riddle {riddle} solve", st, [SEERS, on(WEST_DOOR, "open", west), file(), file(), file(2)])
        add(f"riddle {riddle} forget", st, [SEERS, on(WEST_DOOR, "open", west), file(), file(), file(3)])
    add("riddle stage 15", state(attributes={"PeerStarted": True, "PeerRiddle": 1}, **s),
        [SEERS, on(WEST_DOOR, "open", west), {"op": "file", "button": 0}])

    for name, holds in (("with the key", inv(SEERS_KEY, 1925)), ("without", inv(1925))):
        add(f"seer's east door {name}", state(attributes={"fremtrials:votes": 3}, **s, inventory=holds),
            [SEERS, on(EAST_DOOR, "open", east)])
    add("seer's east door, votes mistyped", state(attributes={"fremtrials:votes": True}, **s, inventory=inv(SEERS_KEY)),
        [SEERS, on(EAST_DOOR, "open", east)])
    for loc in ((2633, 3664, 2), (2634, 3664, 2), (2635, 3664, 2)):
        add(f"west trapdoor at {loc}", state(location=loc, **s),
            [SEERS, on(4174, "climb-down", scen(4174, 2631, 3663, 2)), on(4173, "climb-down", scen(4173, 2636, 3663, 2))])
    add("trapdoors open and close", state(**s),
        [SEERS, on(4174, "open", scen(4174, 2631, 3663, 2)), on(4174, "close", scen(4174, 2631, 3663, 2)),
         on(4173, "open", scen(4173, 2636, 3663, 2)), on(4173, "close", scen(4173, 2636, 3663, 2))])
    add("seer's ladders", state(**s), [SEERS, on(WEST_LADDER, "climb-up", scen(WEST_LADDER, 2631, 3663)),
                                        on(EAST_LADDER, "climb-up", scen(EAST_LADDER, 2636, 3663))])
    for (sid, held) in ((CUPBOARD, 3727), (BOOKCASE, HERRING), (SOUTH_BOXES, THREAD), (EAST_CRATES, PICK), (SOUTH_CRATES, SHIP)):
        for has in (False, True):
            add(f"search {sid} holding {has}", state(**s, inventory=inv(held) if has else []), [SEERS, on(sid, "search", scen(sid, 2632, 3665))])
    add("search a scenery, no room", state(**s, addFails=[3727]), [SEERS, on(CUPBOARD, "search", scen(CUPBOARD, 2632, 3665))])
    for c in CHESTS:
        for has in (False, True):
            add(f"chest {c} holding {has}", state(**s, inventory=inv(3732) if has else []),
                [SEERS, on(c, "open", scen(c, 2632, 3665)), on(c, "close", scen(c, 2632, 3665)), on(c, "search", scen(c, 2632, 3665))])
    add("the balance chest", state(**s), [SEERS, on(BALANCE, "open", scen(BALANCE, 2632, 3665))])
    add("the mural studied", state(**s), [SEERS, on(MURAL, "study", scen(MURAL, 2632, 3665))])
    for head, disk in ((BULL, WOOD_DISK), (UNICORN, OLD_DISK)):
        for has in (False, True):
            add(f"study {head} holding {has}", state(**s, inventory=inv(disk) if has else []),
                [SEERS, on(head, "study", scen(head, 2632, 3665)), file(), file(), file(), file()])
    add("herring on the range", state(**s, inventory=inv(HERRING)), [SEERS, use(HERRING, RANGE, scen(RANGE, 2632, 3665))])
    add("goop on the wooden disk", state(**s, inventory=inv(GOOP, WOOD_DISK)), [SEERS, use(GOOP, WOOD_DISK, item(WOOD_DISK))])
    add("goop on the wooden disk, none", state(**s), [SEERS, use(GOOP, WOOD_DISK, item(WOOD_DISK))])
    for attrs in ({}, {"olddiskplaced": True}, {"reddiskplaced": True}, {"olddiskplaced": True, "reddiskplaced": True}):
        for disk in (RED_DISK, OLD_DISK):
            add(f"disk {disk} on the mural {attrs}", state(**s, attributes=attrs, inventory=inv(disk)),
                [SEERS, use(disk, MURAL, scen(MURAL, 2632, 3665))])
    add("both disks on the mural", state(**s, inventory=inv(RED_DISK, OLD_DISK)),
        [SEERS, use(RED_DISK, MURAL, scen(MURAL, 2632, 3665)), use(OLD_DISK, MURAL, scen(MURAL, 2632, 3665))])
    for b in BUCKETS:
        for target in (TAP, DRAIN, BALANCE, TABLE):
            add(f"bucket {b} on {target}", state(**s, inventory=inv(b)), [SEERS, use(b, target, scen(target, 2632, 3665))])
        for j in JUGS:
            add(f"bucket {b} on jug {j}", state(**s, inventory=inv(b, j)), [SEERS, use(b, j, item(j))])
            add(f"jug {j} on bucket {b}", state(**s, inventory=inv(j, b)), [SEERS, use(j, b, item(b))])
    for j in JUGS:
        for target in (TAP, DRAIN, BALANCE, TABLE):
            add(f"jug {j} on {target}", state(**s, inventory=inv(j)), [SEERS, use(j, target, scen(target, 2632, 3665))])
    add("the four-fifths bucket on the balance twice", state(**s, inventory=inv(3723)),
        [SEERS, use(3723, BALANCE, scen(BALANCE, 2632, 3665)), use(3723, BALANCE, scen(BALANCE, 2632, 3665))])
    for target, used in ((RANGE, FROZEN_BUCKET), (RANGE, FROZEN_JUG), (RANGE, FROZEN_VASE), (RANGE, FROZEN_KEY),
                         (TAP, VASE), (TABLE, FULL_VASE), (TABLE, SEALED_FULL)):
        add(f"{used} on {target}", state(**s, inventory=inv(used)), [SEERS, use(used, target, scen(target, 2632, 3665))])
    for a, b in ((3729, VASE), (VASE, LID), (FULL_VASE, LID), (PICK, VASE), (MAGNET, VASE)):
        add(f"{a} on {b}", state(**s, inventory=inv(a, b)), [SEERS, use(a, b, item(b))])
    for v, opt in ((VASE, "shake"), (FULL_VASE, "shake"), (SEALED_EMPTY, "remove-lid"), (SEALED_FULL, "remove-lid")):
        add(f"{v} {opt}", state(**s, inventory=inv(v)), [SEERS, on(v, opt, item(v))])
    add("the whole house", state(**s, attributes={"PeerStarted": True, "riddlesolved": True, "fremtrials:votes": 6},
                                 location=(2631, 3666, 0)),
        [SEERS, on(BULL, "study", scen(BULL, 2632, 3665)), file(), file(), on(UNICORN, "study", scen(UNICORN, 2632, 3665)),
         file(), file(), on(BOOKCASE, "search", scen(BOOKCASE, 2632, 3665)), use(HERRING, RANGE, scen(RANGE, 2632, 3665)),
         use(GOOP, WOOD_DISK, item(WOOD_DISK)), use(RED_DISK, MURAL, scen(MURAL, 2632, 3665)),
         use(OLD_DISK, MURAL, scen(MURAL, 2632, 3665)), on(CUPBOARD, "search", scen(CUPBOARD, 2632, 3665)),
         use(3727, TAP, scen(TAP, 2632, 3665)), on(4167, "search", scen(4167, 2632, 3665)),
         use(3722, 3732, item(3732)), use(3725, DRAIN, scen(DRAIN, 2632, 3665)), use(3729, 3727, item(3727)),
         use(3725, TAP, scen(TAP, 2632, 3665)), use(3722, 3730, item(3730)), use(3723, BALANCE, scen(BALANCE, 2632, 3665)),
         use(VASE, TAP, scen(TAP, 2632, 3665)), use(FULL_VASE, LID, item(LID)), use(SEALED_FULL, TABLE, scen(TABLE, 2632, 3665)),
         use(FROZEN_KEY, RANGE, scen(RANGE, 2632, 3665)), on(EAST_DOOR, "open", east)])

    # The door's lock.
    btn = lambda b: {"op": "ifaceButton", "button": b}
    add("the lock opened and closed", state(), [LOCK, {"op": "ifaceOpen"}, {"op": "ifaceClose"}])
    answers = {0: "LIFE", 1: "MIND", 2: "TIME", 3: "WIND"}
    fwd = {0: 40, 1: 36, 2: 32, 3: 28}
    back = {0: 39, 1: 35, 2: 31, 3: 27}
    for riddle, word in answers.items():
        for wrong in (False, True):
            ops = [LOCK, {"op": "ifaceOpen"}]
            for k, ch in enumerate(word):
                n = ord(ch) - ord("A")
                if n <= 13:
                    ops += [btn(fwd[k])] * n
                else:
                    ops += [btn(back[k])] * (26 - n)
            if wrong:
                ops.append(btn(fwd[3]))
            ops.append(btn(1))
            add(f"the lock riddle {riddle} wrong {wrong}", state(attributes={"PeerRiddle": riddle}), ops)
    add("the lock wraps", state(), [LOCK, {"op": "ifaceOpen"}, btn(39), btn(40), btn(35), btn(36), btn(31), btn(32),
                                    btn(27), btn(28), btn(1)])
    add("the lock without a riddle", state(), [LOCK, {"op": "ifaceOpen"}] + [btn(40)] * 11 + [btn(36)] * 8 + [btn(32)] * 5 + [btn(28)] * 4 + [btn(1)])
    add("the lock riddle 4", state(attributes={"PeerRiddle": 4}), [LOCK, {"op": "ifaceOpen"}, btn(1)])
    add("the lock before open", state(), [LOCK, btn(40), btn(1), btn(2), btn(99)])
    add("the lock letters mistyped", state(attributes={"riddle-letter-one": True}), [LOCK, btn(40), btn(39), btn(1)])
    add("the lock letter out of range", state(attributes={"riddle-letter-one": 30}), [LOCK, btn(1)])

    # The longhall stage zone.
    add("stage zone", state(npcs=[[1269, 2658, 3683, 0]]),
        [{"op": "zone", "call": "enter", "who": PLAYER}, {"op": "zone", "call": "new"},
         {"op": "zone", "call": "enter", "who": PLAYER}, {"op": "zone", "call": "leave", "who": PLAYER},
         {"op": "zone", "call": "enter", "who": npc(0)}, {"op": "zone", "call": "leave", "who": npc(0), "logout": True},
         {"op": "zone", "call": "enter", "who": None}, {"op": "zone", "call": "leave", "who": None},
         {"op": "zone", "call": "leave", "who": PLAYER, "logout": True}])

    # The hunter's talisman and the draugen.
    talisman = on(TALISMAN, "locate", item(TALISMAN))
    spots = [(2625, 3608), (2602, 3628), (2668, 3714), (2711, 3602), (2664, 3592)]
    for k, (x, y) in enumerate(spots):
        for dx, dy in ((0, 0), (5, 0), (3, 4), (4, 4), (0, 30), (0, -30), (30, 0), (-30, 0), (20, 20), (-20, 20),
                       (20, -20), (-20, -20), (40, 1), (1, 40), (40, 30), (-7, 40), (1, -40), (-40, -1)):
            add(f"talisman spot {k} offset {dx},{dy}", state(location=(x + dx, y + dy, 0), kdraws=[k]),
                [HUNTER, talisman] + pulses(0, 5))
    add("talisman with a saved spot", state(location=(2700, 3700, 0), attributes={"fremtrials:draugen-loc": "2700,3702"}),
        [HUNTER, talisman] + pulses(0, 4) + [{"op": "dInit", "npc": 0}])
    add("talisman with a saved spot far", state(location=(2700, 3700, 0), attributes={"fremtrials:draugen-loc": "2600,3600"}),
        [HUNTER, talisman])
    add("talisman on another plane", state(location=(2625, 3608, 1), kdraws=[0]), [HUNTER, talisman])
    add("talisman, the draugen spawned", state(location=(2625, 3608, 0), kdraws=[0],
                                               attributes={"fremtrials:draugen-spawned": True}),
        [HUNTER, talisman] + pulses(0, 4))
    add("talisman spot malformed", state(location=(2700, 3700, 0), attributes={"fremtrials:draugen-loc": "2700"}), [HUNTER, talisman])
    add("talisman spot not a number", state(location=(2700, 3700, 0), attributes={"fremtrials:draugen-loc": "a,b"}), [HUNTER, talisman])
    add("talisman spot mistyped", state(location=(2700, 3700, 0), attributes={"fremtrials:draugen-loc": 3}), [HUNTER, talisman])
    add("talisman twice", state(location=(2625, 3608, 0), kdraws=[0]), [HUNTER, talisman] + pulses(0, 4) + [talisman] + pulses(1, 4))
    for attacking in ([], ["npc#0"]):
        for inactive in (False, True):
            add(f"draugen tick attacking {attacking} inactive {inactive}",
                state(location=(2625, 3608, 0), inactive=inactive, attacking=attacking,
                      attributes={"fremtrials:draugen-spawned": True}),
                [{"op": "dNew"}, {"op": "dInit", "npc": 0}, {"op": "dTick", "npc": 0}])
    for inv_ in (inv(TALISMAN), [], inv(TALISMAN, TALISMAN)):
        add(f"draugen death holding {inv_}", state(location=(2625, 3608, 0), inventory=inv_,
                                                    attributes={"fremtrials:draugen-loc": "2625,3608"}),
            [{"op": "dNew"}, {"op": "dDeath", "npc": 0, "killer": PLAYER}])
    add("draugen death no room", state(inventory=inv(TALISMAN), addFails=[CHARGED]),
        [{"op": "dNew"}, {"op": "dDeath", "npc": 0, "killer": PLAYER}])
    add("draugen death by an npc", state(npcs=[[1, 2625, 3608, 0]]), [{"op": "dNew"}, {"op": "dDeath", "npc": 1, "killer": npc(0)}])

    # Koschei.
    arena = (2671, 10099, 2)
    k0 = lambda op, **kw: dict(op=op, npc=0, **kw)
    add("koschei session", state(location=arena),
        [{"op": "kCreate"}, k0("kType"), k0("kIds"), {"op": "kStart"}] + pulses(0, 6) + [{"op": "kClose"}, {"op": "kClose"}])
    add("koschei session twice", state(location=arena), [{"op": "kCreate"}, {"op": "kCreate"}, {"op": "kStart"}])
    add("koschei session outside", state(location=(2666, 3694, 0)), [{"op": "kCreate"}, {"op": "kStart"}])
    add("koschei close without a session", state(), [{"op": "kClose"}, {"op": "kStart"}])
    for form in range(4):
        ops = [{"op": "kCreate"}, {"op": "kStart"}] + pulses(0, 5)
        for f in range(form):
            ops += [k0("kStartDeath", killer=PLAYER)] + pulses(f + 1, 5)
        ops += [k0("kType"), k0("kStartDeath", killer=PLAYER), k0("kType")]
        add(f"koschei form {form} killed", state(location=arena, attributes={"fremtrials:votes": 4, "fremtrials:warrior-accepted": True}), ops)
    add("koschei killed by an npc", state(location=arena, npcs=[[1, 2671, 10098, 2]]),
        [{"op": "kCreate"}, k0("kStartDeath", killer=npc(0)) | {"npc": 1}])
    add("koschei fourth form, votes mistyped", state(location=arena, attributes={"fremtrials:votes": True}),
        [{"op": "kCreate"}] + [k0("kStartDeath", killer=PLAYER) | {"npc": 0}] * 4)
    add("koschei fourth form, no room", state(location=arena, addFails=[3757]),
        [{"op": "kCreate"}] + [k0("kStartDeath", killer=PLAYER)] * 4)
    for lp in (1, 2, 50):
        add(f"koschei impact lifepoints {lp}", state(location=arena, lifepoints=lp, prayer=37.5,
                                                    npcs=[[1289, 2666, 3694, 1]], find={"1289": 0},
                                                    attributes={"fremtrials:votesplayer": 2}),
            [{"op": "kCreate"}, {"npc": 1, "op": "kImpact"}] + [k0("kStartDeath", killer=PLAYER) | {"npc": 1}] * 3
            + [{"npc": 1, "op": "kImpact"}] + pulses(3, 9))
    add("koschei fight end, thorvald missing", state(location=arena, lifepoints=1),
        [{"op": "kCreate"}] + [k0("kStartDeath", killer=PLAYER)] * 3 + [k0("kImpact")] + pulses(3, 9))
    add("koschei fight end, votesplayer mistyped", state(location=arena, lifepoints=1, attributes={"fremtrials:votesplayer": "x"}),
        [{"op": "kCreate"}] + [k0("kStartDeath", killer=PLAYER)] * 3 + [k0("kImpact")] + pulses(3, 3))
    add("koschei targets", state(location=arena, npcs=[[1, 2671, 10098, 2]]),
        [{"op": "kCreate"}, {"op": "kAttackable", "npc": 1, "entity": PLAYER}, {"op": "kAttackable", "npc": 1, "entity": npc(0)},
         {"op": "kSelect", "npc": 1, "target": PLAYER}, {"op": "kSelect", "npc": 1, "target": npc(0)},
         {"op": "kConstruct", "npc": 1, "id": 1291, "at": [2672, 10099, 2]}])
    add("sessionless koschei", state(location=arena),
        [{"op": "kNew", "id": 1292, "at": [2672, 10100, 2]}, k0("kType"), k0("kAttackable", entity=PLAYER),
         k0("kSelect", target=PLAYER), k0("kTick"), k0("kInit"), k0("kStartDeath", killer=PLAYER), k0("kImpact")])
    add("koschei of an unknown id", state(location=arena), [{"op": "kNew", "id": 1, "at": [2672, 10100, 2]}, k0("kType"),
                                                           k0("kStartDeath", killer=PLAYER)])
    for inactive in (False, True):
        add(f"koschei tick inactive {inactive}", state(location=arena, inactive=inactive),
            [{"op": "kCreate"}, k0("kTick"), k0("kTick")])
    add("koschei spawn pulse of the fourth form", state(location=arena),
        [{"op": "kCreate"}] + [k0("kStartDeath", killer=PLAYER)] * 3 + pulses(3, 6))

    # Manni's drinking contest.
    for low in (False, True, None):
        for has in (True, False):
            add(f"drinking low {low} keg {has}", state(npcs=[[1286, 2658, 3672, 0]], inventory=inv(KEG) if has else [],
                                                      attributes={"fremtrials:votes": 2, "fremtrials:manni-accepted": True,
                                                                  "fremtrials:keg-mixed": True, "fremtrials:cherrybomb": True}),
                [{"op": "drinking", "npc": 0, "low": low}] + pulses(0, 24))
    add("drinking with no npc", state(), [{"op": "drinking", "npc": None, "low": True}] + pulses(0, 24))
    add("drinking low, votes mistyped", state(npcs=[[1286, 2658, 3672, 0]], attributes={"fremtrials:votes": "two"}),
        [{"op": "drinking", "npc": 0, "low": True}] + pulses(0, 23))
    return cases
