"""Designed corpus for the Mage Training Arena (oracle/mta)."""
import copy

NAMES = {
    "6893": "Leather boots", "6894": "Adamant kiteshield", "6895": "Adamant helm", "6896": "Emerald",
    "6897": "Rune longsword", "6908": "Beginner wand", "6910": "Apprentice wand", "6912": "Teacher wand",
    "6914": "Master wand", "6926": "Bones to peaches", "561": "Nature rune", "555": "Water rune",
    "557": "Earth rune", "564": "Cosmic rune", "565": "Blood rune", "560": "Death rune", "563": "Law rune",
    "4695": "Mist rune", "6916": "Infinity top", "6918": "Infinity hat", "6920": "Infinity boots",
    "6922": "Infinity gloves", "6924": "Infinity bottoms", "6889": "Mage's book", "4694": "Steam rune",
    "4696": "Dust rune", "4697": "Smoke rune", "4698": "Mud rune", "4699": "Lava rune", "562": "Chaos rune",
    "566": "Soul rune", "8890": "Coins",
}

ALCH_PULSE = "content.minigame.mta.impl.AlchemistZone$1"
ENCH_PULSE = "content.minigame.mta.impl.EnchantingZone$1"
GRAVE_PULSE = "content.minigame.mta.impl.GraveyardZone$1"
RESTOCK = "content.minigame.mta.MTAShop$2"
POINTS = "content.minigame.mta.MTAShop$3"
MOVER = "content.minigame.mta.impl.TelekineticZone$3"


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def player(magic=99, started=True, pizazz=(0, 0, 0, 0), inv=None, equip=None, bank=None, space=None,
           free=28, loc=(3363, 3318, 0), attrs=None, b2p=False, solved=0, dialogue=False, inactive=False):
    return dict(levels={"6": magic}, startedMta=started, pizazz=list(pizazz), bonesToPeaches=b2p,
                solvedMazes=solved, containers=dict(inventory=dict(inv or {}), equipment=dict(equip or {}),
                                                    bank=dict(bank or {})),
                space=dict(space or {}), freeSlots=free, location=list(loc), attributes=dict(attrs or {}),
                dialogue=dialogue, inactive=inactive)


# The registration draws: EnchantingZone's BONUS_SHAPE at MTAType's load.
REG_RANDOM = [0]


def state(players=None, random=(), regions=(), paths=(), npcs=None, sceneries=None, seed=7, dev=False):
    return dict(players=players or {"a": player()}, random=list(REG_RANDOM) + list(random),
                regions=[[0, 0]] + [list(r) for r in regions], paths=[list(p) for p in paths],
                npcs=npcs if npcs is not None else {"3099": "alchGuard", "3100": "enchGuard"},
                sceneries=sceneries or {}, names=NAMES, shuffleSeed=seed, devMode=dev)


REG = dict(op="register")


def op(_name, **kw):
    out = dict(op=_name)
    out.update(kw)
    return out


def node(kind, id, at=None, name=None, tag=None):
    out = dict(kind=kind, id=id)
    if at:
        out.update(x=at[0], y=at[1], z=at[2])
    if name is not None:
        out["name"] = name
    if tag is not None:
        out["tag"] = tag
    return out


def handle(n, option, p="a"):
    return op("handle", node=n, option=option, player=p)


def case(name, st, ops):
    return dict(id=name, state=st, ops=[REG] + ops)


def requests():
    out = []
    add = lambda name, st, ops: out.append(case(name, st, ops))
    hat_inv = {"6885": 1}

    # --- registration and the plugin's options
    add("register", state(), [])
    ent = node("scenery", 10721, (3363, 3298, 0), "Doorway", "door")
    add("entrance low magic", state({"a": player(magic=6, loc=(3363, 3296, 0))}), [handle(ent, "enter")])
    for at in [(3363, 3296, 0), (3363, 3300, 0), (3361, 3298, 0), (3365, 3299, 0), (3363, 3298, 0)]:
        add(f"entrance from {at}", state({"a": player(magic=7, loc=at)}), [handle(ent, "enter")])
    guard = node("npc", 3103, (3363, 9640, 2), None, "rewards")
    add("rewards not started", state({"a": player(started=False)}), [handle(guard, "trade-with")])
    add("rewards shop", state({"a": player(pizazz=(10, 20, 30, 40))}),
        [handle(guard, "trade-with"), op("pulse", **{"class": POINTS}), op("closeShop", player="a")])
    hat = node("item", 6885)
    add("hat talk", state(), [handle(hat, "talk-to"), handle(hat, "destroy")])
    maze = node("npc", 3102, (3350, 3300, 0), None, "maze")
    add("maze guardian talk", state(), [handle(maze, "talk-to")])
    for p_at in [(3348, 3300, 0), (3352, 3302, 0), (3350, 3298, 0)]:
        add(f"maze guardian destination {p_at}", state({"a": player(loc=p_at)}),
            [op("destination", player="a", node=maze), op("destination", player="a", node=ent)])
    statue = node("ground", 6888, (100, 100, 0), None, "st")
    add("is walk", state(), [op("isWalk", player="a", node=statue), op("isWalk", player="a", node=node("item", 6888)),
                             op("isWalk", player="a", node=node("ground", 995, (1, 1, 0), None, "coins")),
                             op("isWalk", player="a", node=ent)])
    add("unknown node", state(), [handle(node("scenery", 1, (0, 0, 0), "x", "x"), "enter")])

    # --- MTAType.enter through the portals
    portals = {"TELEKINETIC": 10778, "ALCHEMISTS": 10780, "ENCHANTERS": 10779, "GRAVEYARD": 10781}
    for t, oid in portals.items():
        portal = node("scenery", oid, (3363, 3318, 0), "Portal", "p")
        add(f"{t} not started", state({"a": player(started=False, inv=hat_inv)}), [handle(portal, "enter")])
        add(f"{t} no hat", state({"a": player()}), [handle(portal, "enter")])
        add(f"{t} hat worn, low magic", state({"a": player(magic=6, equip=hat_inv)}), [handle(portal, "enter")])
        rand = [3] if t == "TELEKINETIC" else []
        regions = [(6400, 6400)] if t == "TELEKINETIC" else []
        add(f"{t} enters", state({"a": player(inv=hat_inv)}, random=rand, regions=regions), [handle(portal, "enter")])
    add("ALCHEMISTS with coins", state({"a": player(inv={"6885": 1, "995": 5})}), [op("enterType", player="a", type="ALCHEMISTS")])
    add("GRAVEYARD with bananas", state({"a": player(inv={"6885": 1, "1963": 2})}), [op("enterType", player="a", type="GRAVEYARD")])
    add("GRAVEYARD with peaches", state({"a": player(inv={"6885": 1, "6883": 1})}), [op("enterType", player="a", type="GRAVEYARD")])
    for t in portals:
        add(f"{t} exit", state(), [op("exitType", player="a", type=t)])
    add("ALCHEMISTS exit with earnings", state({"a": player(attrs={"alch-earn": 150})}), [op("exitType", player="a", type="ALCHEMISTS")])
    add("ALCHEMISTS exit, bank full", state({"a": player(attrs={"alch-earn": 150}, space={"995": False})}),
        [op("exitType", player="a", type="ALCHEMISTS")])

    # --- the shop
    rich = player(pizazz=(9999, 9999, 99999, 9999))
    for slot in range(24):
        add(f"shop buy {slot}", state({"a": copy.deepcopy(rich)}), [op("shop", player="a", opcode=196, slot=slot),
                                                                   op("shop", player="a", opcode=155, slot=slot)])
    add("shop poor", state({"a": player(pizazz=(29, 30, 300, 30))}), [op("shop", player="a", opcode=196, slot=0)])
    for i in range(4):
        pz = [9999, 9999, 99999, 9999]
        pz[i] = 0
        add(f"shop short of points {i}", state({"a": player(pizazz=pz)}), [op("shop", player="a", opcode=196, slot=3)])
    add("shop no space", state({"a": player(pizazz=(9999,) * 4, space={"6908": False})}), [op("shop", player="a", opcode=196, slot=0)])
    add("shop peaches twice", state({"a": copy.deepcopy(rich)}), [op("shop", player="a", opcode=196, slot=10)] * 2)
    add("shop peaches known", state({"a": player(pizazz=(9999, 9999, 99999, 9999), b2p=True)}), [op("shop", player="a", opcode=196, slot=10)])
    for src in ["inventory", "equipment", "bank"]:
        p = player(pizazz=(9999, 9999, 99999, 9999))
        p["containers"][src]["6908"] = 1
        add(f"shop wand upgrade from {src}", state({"a": p}), [op("shop", player="a", opcode=196, slot=1)])
    add("shop wand upgrade with master wand", state({"a": player(pizazz=(9999, 9999, 99999, 9999), bank={"6914": 1})}),
        [op("shop", player="a", opcode=196, slot=2)])
    add("shop other opcodes and slots", state({"a": copy.deepcopy(rich)}),
        [op("shop", player="a", opcode=124, slot=0), op("shop", player="a", opcode=196, slot=24),
         op("shop", player="a", opcode=196, slot=-1)])
    add("shop stock runs out and restocks", state({"a": player(pizazz=(9999,) * 4)}),
        [op("setStock", slot=17, amount=2)] + [op("shop", player="a", opcode=196, slot=17)] * 3
        + [op("pulse", **{"class": RESTOCK})] * 2)
    two = {"a": copy.deepcopy(rich), "b": player(inactive=True)}
    add("shop viewers", state(two), [handle(guard, "trade-with"), handle(guard, "trade-with", "b"),
                                       op("shop", player="a", opcode=196, slot=20), op("pulse", **{"class": RESTOCK}),
                                       op("closeShop", player="b"), op("closeShop", player="a")])
    return out


def room_cases():
    out = []
    add = lambda name, st, ops: out.append(case(name, st, ops))
    A = dict(player="a")

    def enter(zone, p="a"):
        return op("enter", zone=zone, player=p)

    def leave(zone, p="a", logout=False):
        return op("leave", zone=zone, player=p, logout=logout)

    def interact(zone, n, option="Search", p="a"):
        return op("interact", zone=zone, node=n, option=option, player=p)

    def pulse(cls):
        return op("pulse", **{"class": cls})

    # ------------------------------------------------------------ Alchemists' Playground
    coll = node("scenery", 10734, (3363, 9631, 2), "Coin Collector", "coll")
    add("alch enter and leave", state({"a": player(), "b": player()}),
        [enter("alch"), enter("alch"), enter("alch", "b"), leave("alch"), leave("alch"), leave("alch", "b")])
    add("alch enter, guardian missing", state(npcs={}, random=[0, 0]), [enter("alch"), pulse(ALCH_PULSE)])
    add("alch npc enter", state(), [op("enter", zone="alch", npc="n1"), op("enter", zone="alch", npc="n2")])
    add("alch leave on logout with coins", state({"a": player(inv={"8890": 250, "6893": 1}, equip={"6897": 1})}),
        [enter("alch"), leave("alch", logout=True)])
    add("alch leave on logout few coins", state({"a": player(inv={"8890": 50})}), [enter("alch"), leave("alch", logout=True)])
    for coins in [0, 50, 100, 999, 1234, 11999, 12000, 13000]:
        inv = {"8890": coins} if coins else {}
        add(f"alch deposit {coins}", state({"a": player(inv=inv)}), [enter("alch"), interact("alch", coll, "Deposit")])
    add("alch deposits accumulate", state({"a": player(inv={"8890": 500})}),
        [enter("alch"), interact("alch", coll), op("set", player="a", key="containers",
                                                    value=dict(inventory={"8890": 300}, equipment={}, bank={})),
         interact("alch", coll), op("exitType", player="a", type="ALCHEMISTS")])
    for opt in ["Wield", "drop", "take", "Drop"]:
        add(f"alch arena item {opt}", state(), [enter("alch"), interact("alch", node("item", 6895), opt)])
    add("alch npc target", state(), [enter("alch"), interact("alch", node("npc", 99, (1, 1, 2), None, "n"), "Talk-to")])
    add("alch exit portal", state(), [enter("alch"), interact("alch", node("scenery", 10782, (1, 1, 2), "Portal", "x"), "Enter")])
    add("alch exit portal before enter", state(), [interact("alch", node("scenery", 10782, (1, 1, 2), "Portal", "x"), "Enter")])
    add("alch other scenery", state(), [enter("alch"), interact("alch", node("scenery", 5, (1, 1, 2), "Table", "x"))])
    cupboards = []
    for c in [10797, 10795, 10793, 10791, 10789, 10787, 10785, 10783]:
        cupboards += [c, c + 1]
    ops = [enter("alch")]
    draws = []
    for k in range(8):
        for cid in cupboards:
            ops.append(interact("alch", node("scenery", cid, (3360, 9630, 2), "Cupboard", f"cb{cid}")))
        ops.append(pulse(ALCH_PULSE))
        if k % 2 == 0:
            draws += [k % 3, k % 5]
    add("alch cupboards through every indexer", state({"a": player()}, random=draws), ops)
    add("alch cupboard no room", state({"a": player(free=0)}),
        [enter("alch"), interact("alch", node("scenery", 10789, (3360, 9630, 2), "Cupboard", "c"))])
    add("alch pulse empty", state(), [pulse(ALCH_PULSE)])
    add("alch pulse players", state({"a": player(), "b": player(inactive=True)}, random=[1, 4]),
        [enter("alch"), enter("alch", "b"), pulse(ALCH_PULSE), pulse(ALCH_PULSE), leave("alch"), leave("alch", "b"),
         pulse(ALCH_PULSE)])
    for free in range(5):
        add(f"alch free convert {free}", state(random=[0, free], seed=free + 11), [enter("alch"), pulse(ALCH_PULSE)])
    add("alch zone rules", state(), [enter("alch"), op("teleport", zone="alch", type=0, **A),
                                     op("teleport", zone="alch", type=-1, **A), op("canRequest", zone="alch", **A),
                                     op("death", zone="alch", **A)])

    # ------------------------------------------------------------ Enchantment Chamber
    add("ench enter twice, leave, enter again", state({"a": player(), "b": player()}),
        [enter("ench"), enter("ench"), enter("ench", "b"), leave("ench"), enter("ench"), leave("ench", logout=True)])
    add("ench guardian missing", state(npcs={}, random=[2]), [enter("ench"), pulse(ENCH_PULSE)])
    add("ench npc enter", state(), [op("enter", zone="ench", npc="n1")])
    for sid in [10799, 10800, 10801, 10802]:
        add(f"ench take shape {sid}", state(), [enter("ench"), interact("ench", node("scenery", sid, (3360, 9640, 0), "Pile", "s"), "Take-from")])
    add("ench take no space", state({"a": player(space={"6899": False})}),
        [enter("ench"), interact("ench", node("scenery", 10799, (3360, 9640, 0), "Pile", "s"))])
    hole = node("scenery", 10803, (3363, 9639, 0), "Hole", "h")
    add("ench hole empty", state(), [enter("ench"), interact("ench", hole, "Deposit")])
    add("ench hole some", state({"a": player(inv={"6902": 5})}), [enter("ench"), interact("ench", hole)])
    for r in range(3):
        add(f"ench hole reward {r}", state({"a": player(inv={"6902": 15}, attrs={"mta-orb": 7})}, random=[r]),
            [enter("ench"), interact("ench", hole)])
    add("ench hole reward dropped", state({"a": player(inv={"6902": 20}, space={"560": False})}, random=[0]),
        [enter("ench"), interact("ench", hole)])
    add("ench pulse", state({"a": player(), "b": player(inactive=True)}, random=[0, 0, 3, 1, 2]),
        [enter("ench"), enter("ench", "b"), pulse(ENCH_PULSE), pulse(ENCH_PULSE), pulse(ENCH_PULSE)])
    add("ench pulse empty", state(), [pulse(ENCH_PULSE)])
    add("ench respawn delay", state(random=[37]), [op("respawnDelay"), op("setState", key="devMode", value=True),
                                                   op("respawnDelay")])
    add("ench exit portal", state(), [enter("ench"), interact("ench", node("scenery", 10782, (1, 1, 0), "Portal", "x"), "Enter"),
                                      interact("ench", node("scenery", 99, (1, 1, 0), "Thing", "y"))])
    add("ench bonus shape at load", state(random=[3]), [enter("ench")])

    # ------------------------------------------------------------ Creature Graveyard
    chute = node("scenery", 10735, (3363, 9640, 1), "Food chute", "chute")
    add("grave enter and leave", state({"a": player(inv={"6904": 3, "1963": 2}), "b": player()}),
        [enter("grave"), enter("grave"), enter("grave", "b"), leave("grave"), leave("grave", "b", logout=True)])
    add("grave npc enter", state(), [op("enter", zone="grave", npc="n1")])
    draws = [0, 11, 7, 8] * 9 + [3, 9] + [4]
    add("grave pulse", state({"a": player(), "b": player(dialogue=True), "c": player(inactive=True)}, random=draws),
        [enter("grave"), enter("grave", "b"), enter("grave", "c"), pulse(GRAVE_PULSE)])
    add("grave pulse empty", state(), [pulse(GRAVE_PULSE)])
    add("grave deposit nothing", state(), [enter("grave"), interact("grave", chute, "Deposit")])
    add("grave deposit some", state({"a": player(inv={"1963": 10})}), [enter("grave"), interact("grave", chute)])
    for r, extra in [(0, 0), (1, 4), (2, 30)]:
        add(f"grave deposit reward {r} {extra}",
            state({"a": player(inv={"1963": 10, "6883": 6 + extra}, attrs={"grave-amt": 0})}, random=[r]),
            [enter("grave"), interact("grave", chute)])
    add("grave deposit adds to earlier", state({"a": player(inv={"6883": 3}, attrs={"grave-amt": 14})}, random=[1]),
        [enter("grave"), interact("grave", chute)])
    for oid, life in [(10725, None), (10726, 1), (10727, 2), (10728, 1)]:
        sc = {} if life is None else {f"b{oid}": {"life": life}}
        add(f"grave grab {oid} life {life}", state(sceneries=sc),
            [enter("grave"), interact("grave", node("scenery", oid, (3360, 9630, 1), "Bones", f"b{oid}"), "Grab"),
             interact("grave", node("scenery", oid, (3360, 9630, 1), "Bones", f"b{oid}"), "Grab")])
    add("grave grab full", state({"a": player(free=0)}),
        [enter("grave"), interact("grave", node("scenery", 10725, (3360, 9630, 1), "Bones", "b"), "Grab")])
    for pts in [25, 10, 5, 0]:
        add(f"grave death {pts}", state({"a": player(pizazz=(0, 0, 0, pts))}), [enter("grave"), op("death", zone="grave", **A)])
    add("grave exit", state(), [enter("grave"), interact("grave", node("scenery", 10782, (1, 1, 1), "Portal", "x"), "Enter")])

    # ------------------------------------------------------------ Telekinetic Theatre
    hat = {"6885": 1}
    statue = node("ground", 6888, (6415, 6441, 0), None, "g1")
    # Maze FIRST (base 8,54; statue 15,41; end 19,50; data 51,40,9,20) in a region at 6400, 6400.
    B = 6400
    start = [op("enterType", player="a", type="TELEKINETIC"), enter("tele")]
    def tele(loc=(B + 30, B + 45, 0), solved=0, random=(0,), paths=(), extra=None):
        return state({"a": player(inv=hat, loc=loc, solved=solved)}, random=random, regions=[(B, B)], paths=paths)
    add("tele start and enter", tele(), start + [leave("tele"), enter("tele")])
    add("tele observe twice", tele(), start + [handle(statue, "observe"), handle(statue, "observe")])
    add("tele observe fourth maze", tele(random=(3,)), start + [handle(statue, "observe"), handle(statue, "observe")])
    add("tele reset", tele(), start + [handle(statue, "reset")])
    add("tele observe without zone", tele(random=(5,)), [handle(statue, "observe")])
    add("tele reset command", tele(), start + [op("parseCommand", zone="tele", name="reset", **A),
                                               handle(statue, "observe"),
                                               op("parseCommand", zone="tele", name="reset", **A),
                                               op("parseCommand", zone="tele", name="childs", **A),
                                               op("parseCommand", zone="tele", name="other", **A)])
    add("tele invalid move", tele(loc=(B + 15, B + 45, 0)), start + [op("moveStatue", **A)])
    for loc, name in [((B + 15, B + 55, 0), "north"), ((B + 15, B + 39, 0), "south"), ((B + 5, B + 45, 0), "west"),
                      ((B + 25, B + 45, 0), "east")]:
        add(f"tele move {name}", tele(loc=loc, paths=([True, False, 1], [True, False, 2], [False, False, 0])),
            start + [op("moveStatue", **A)] + [pulse(MOVER)] * 3)
    for p in ([True, True, 1], [True, False, 3]):
        add(f"tele move blocked {p}", tele(loc=(B + 15, B + 55, 0), paths=(p,)), start + [op("moveStatue", **A), pulse(MOVER)])
    north = [op("set", player="a", key="location", value=[B + 15, B + 55, 0]), op("moveStatue", **A)] + [pulse(MOVER)] * 10
    east = [op("set", player="a", key="location", value=[B + 25, B + 45, 0]), op("moveStatue", **A)] + [pulse(MOVER)] * 5
    paths = [[True, False, 1]] * 9 + [[False, False, 0]] + [[True, False, 1]] * 4
    for solved in [0, 4]:
        add(f"tele solve after {solved}", tele(solved=solved, paths=paths, random=(0, 2)),
            start + north + east + [op("action", **A)] * (1 if solved == 4 else 0) + [op("setUp", **A), leave("tele")])
    add("tele set up again", tele(random=(4, 4, 4, 7)), start + [op("setUp", **A), op("setUp", **A)])
    add("tele exit portal", tele(), start + [interact("tele", node("scenery", 10782, (1, 1, 0), "Portal", "x"), "Enter"),
                                            interact("tele", node("scenery", 5, (1, 1, 0), "x", "y"))])
    add("tele zone missing", tele(), [enter("tele"), leave("tele"), op("parseCommand", zone="tele", name="reset", **A)])
    return out


_requests = requests


def requests():
    return _requests() + room_cases()
