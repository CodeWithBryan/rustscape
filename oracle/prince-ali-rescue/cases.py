"""Designed Prince Ali Rescue content corpus: every class's registration, the toll gates' options and the border
guard's dialogue (from the gate and from talking, on every tile its locations name), the prison door at every stage,
the guard tiles of getDestination, the wig dye, Lady Keli's NPC class, her dialogue, Prince Ali's escape with its
pulses, Aggie's paste, dyes and fine, and the rope on Lady Keli, with sweeps over the dialogues' buttons."""

GATES = [35549, 35551, 2882]
BORDER_GUARD, KELI, ALI, AGGIE, KELI_GUARD = 925, 919, 920, 922, 917
PRISON_DOOR, JAIL_DOOR = 2881, 4639
COINS, ROPE, KEY, CLAY, KEY_PRINT = 995, 954, 2418, 1761, 2423
WIG, YELLOW_WIG, YELLOW_DYE, PASTE, SKIRT = 2421, 2419, 1765, 2424, 1013
ASHES, FLOUR, REDBERRIES, BUCKET, JUG = 592, 1933, 1951, 1929, 1937
WOAD, ONIONS = 1793, 1957
CLASSES = ["TollGateOptionPlugin", "BorderGuardDialogue", "PrinceAliRescuePlugin", "PrinceAliDialogue",
           "AggieDialogue", "LadyKeliDialogue", "LadyKeliNPC", "WigDyePlugin", "RopeOnLadyKeli"]
# BorderGuardDialogue's LOCATIONS: the first three find the gate at 3268,3228, the next two the one at 3268,3227.
GUARD_TILES = [[3267, 3228, 0], [3267, 3229, 0], [3268, 3228, 0], [3267, 3227, 0], [3268, 3227, 0]]
ELSEWHERE = [3270, 3227, 0]
OBJECTS = {"3268,3228,0": 35551, "3268,3227,0": 35549}
TICKS = 1000


def player(stage=0, inventory=None, location=None, attrs=None, full=False):
    p = dict(location=location or ELSEWHERE, inventory={str(k): v for k, v in (inventory or {}).items()},
             questStage=stage, attrs=attrs or {})
    if full:
        p["full"] = True
    return p


def state(p=None, npcs=None, objects=None, local=None, ticks=TICKS):
    s = dict(players=[p or player()], npcs=npcs if npcs is not None else [], objects=OBJECTS if objects is None else objects,
             ticks=ticks, name="2009scape")
    if local is not None:
        s["local"] = local
    return s


def npc(id, at=(3268, 3226, 0)):
    return dict(id=id, location=list(at))


SETUP = dict(op="setup")


def option(kind, id, opt, node):
    return dict(op="option", kind=kind, id=id, option=opt, node=node)


def destination(kind, id, opt, node):
    return dict(op="destination", kind=kind, id=id, option=opt, node=node)


def scenery(id, at):
    return {"scenery": [id] + list(at)}


def open_(key, args):
    return dict(op="open", key=key, args=args)


def dialogue(button=1):
    return dict(op="dialogue", button=button)


def path(buttons):
    return [dialogue(b) for b in buttons]


CASES = []


def case(name, st, ops):
    CASES.append(dict(id=f"{len(CASES):04d}-{name}", state=st, ops=ops))


def sweeps(tail):
    """The button sweeps of a dialogue: every button held throughout, and each first button then each held."""
    out = [[b] * tail for b in range(1, 6)]
    out += [[a] + [b] * (tail - 1) for a in range(1, 6) for b in range(1, 6) if a != b]
    return out


def registrations():
    for name in CLASSES:
        case(f"define-{name}", state(), [dict(op="define", **{"class": name})])
    case("define-all", state(), [dict(op="define", **{"class": n}) for n in CLASSES])
    case("define-unknown", state(), [dict(op="define", **{"class": "PrinceAliRescue"})])
    # Nothing is registered before the scan.
    case("before-setup", state(), [option("scenery", 35549, "pay-toll(10gp)", scenery(35549, (3268, 3227, 0))),
                                   open_(BORDER_GUARD, [{"npc": 0}]),
                                   dict(op="use", used=YELLOW_DYE, **{"with": WIG}),
                                   dict(op="useWith", type="NPC", used=ROPE, **{"with": KELI}, node={"npc": 0})])


def toll_gates():
    for gate in GATES:
        at = (3268, 3227, 0)
        for stage in [0, 10, 50, 51, 60, 100]:
            for coins in [0, 9, 10, 25]:
                inv = {COINS: coins} if coins else {}
                case(f"toll-{gate}-{stage}-{coins}", state(player(stage, inv)),
                     [SETUP, option("scenery", gate, "pay-toll(10gp)", scenery(gate, at))])
        for npcs in [[npc(BORDER_GUARD)], [], [npc(BORDER_GUARD, (3267, 3226, 0)), npc(BORDER_GUARD)]]:
            for stage in [0, 60]:
                for loc in [ELSEWHERE, GUARD_TILES[0], GUARD_TILES[3]]:
                    case(f"toll-open-{gate}-{stage}-{len(npcs)}", state(player(stage, {COINS: 10}, loc), npcs),
                         [SETUP, option("scenery", gate, "open", scenery(gate, at))] + path([1, 1, 1, 1]))
    # Options and ids that are not registered.
    case("toll-unregistered", state(player(0, {COINS: 10})),
         [SETUP, option("scenery", 35550, "pay-toll(10gp)", scenery(35550, (3268, 3227, 0))),
          option("scenery", 35549, "close", scenery(35549, (3268, 3227, 0))),
          option("scenery", 2882, "open", scenery(2882, (3268, 3227, 0)))])
    # The stats attribute adds to a saved count.
    case("toll-stats-count", state(player(0, {COINS: 30}, attrs={"stats_manager:alkharid_gate": 20})),
         [SETUP] + [option("scenery", 35551, "pay-toll(10gp)", scenery(35551, (3268, 3228, 0)))] * 4)


BORDER_PATHS = [[1, 1, 1], [1, 1, 2, 1, 1, 1], [1, 1, 2, 1, 1, 2, 1], [1, 1, 3, 1], [1, 1, 1, 1]]


def border_guard():
    gate = scenery(35549, (3268, 3227, 0))
    for stage in [0, 50, 51, 100]:
        for coins in [0, 10, 15]:
            inv = {COINS: coins} if coins else {}
            for loc in GUARD_TILES + [ELSEWHERE]:
                for args in [[{"npc": 0}], [{"npc": 0}, gate], [None, gate]]:
                    paths = BORDER_PATHS if stage <= 50 else [[1, 1], [1, 1, 1]]
                    for buttons in paths:
                        case(f"border-{stage}-{coins}", state(player(stage, inv, loc), [npc(BORDER_GUARD)]),
                             [SETUP, open_(BORDER_GUARD, args)] + path(buttons))
    for objects in [{}, {"3268,3228,0": 35551}]:
        for loc in GUARD_TILES:
            case("border-no-object", state(player(0, {COINS: 10}, loc), [npc(BORDER_GUARD)], objects),
                 [SETUP, open_(BORDER_GUARD, [{"npc": 0}])] + path([1, 1, 1]))
    for buttons in sweeps(8):
        case("border-sweep", state(player(0, {COINS: 10}, GUARD_TILES[0]), [npc(BORDER_GUARD)]),
             [SETUP, open_(BORDER_GUARD, [{"npc": 0}])] + path(buttons))
    # The toll paid while the coins leave between the check and the removal, and a bare open.
    case("border-coins-gone", state(player(0, {COINS: 10}, GUARD_TILES[3]), [npc(BORDER_GUARD)]),
         [SETUP, open_(BORDER_GUARD, [{"npc": 0}])] + path([1, 1, 2, 1])
         + [dict(op="set", player=0, state={"inventory": {}})] + path([1, 1]))
    case("border-no-args", state(player(0, {COINS: 10}, GUARD_TILES[0])), [SETUP, open_(BORDER_GUARD, [])] + path([1, 1]))


def prince_plugin():
    door = scenery(PRISON_DOOR, (3123, 3243, 0))
    for stage in [0, 40, 50, 60, 100]:
        for gone in [None, TICKS - 1, TICKS, TICKS + 1]:
            for key in [0, 1]:
                attrs = {} if gone is None else {"keli-gone": gone}
                case(f"prison-{stage}-{gone}-{key}", state(player(stage, {KEY: 1} if key else {}, attrs=attrs)),
                     [SETUP, option("scenery", PRISON_DOOR, "open", door)])
    case("jail-door", state(player(50)), [SETUP, option("scenery", JAIL_DOOR, "open", scenery(JAIL_DOOR, (3128, 3244, 0)))])
    case("prince-plugin-unregistered", state(player(50)),
         [SETUP, option("scenery", PRISON_DOOR, "close", door), option("npc", BORDER_GUARD, "attack", {"npc": 0})])
    # Talking to the guard: the dialogue with the NPC only, its gate found from the player's tile.
    for loc in GUARD_TILES + [ELSEWHERE]:
        for stage in [0, 60]:
            case(f"guard-talk-{stage}", state(player(stage, {COINS: 10}, loc), [npc(BORDER_GUARD)]),
                 [SETUP, option("npc", BORDER_GUARD, "talk-to", {"npc": 0})] + path([1, 1, 1, 1]))
    for at in [(3268, 3226, 0), (3268, 3229, 0), (3267, 3229, 0), (3267, 3226, 0), (3269, 3226, 0), (3268, 3226, 1)]:
        case("guard-destination", state(npcs=[npc(BORDER_GUARD, at)]),
             [SETUP, destination("npc", BORDER_GUARD, "talk-to", {"npc": 0})])
    case("door-destination", state(), [SETUP, destination("scenery", PRISON_DOOR, "open", door),
                                       destination("scenery", JAIL_DOOR, "open", scenery(JAIL_DOOR, (3128, 3244, 0)))])


def wig_dye():
    for inv in [{WIG: 1, YELLOW_DYE: 1}, {WIG: 1}, {YELLOW_DYE: 1}, {}, {WIG: 2, YELLOW_DYE: 3}]:
        for full in [False, True]:
            case("wig-dye", state(player(0, inv, full=full)),
                 [SETUP, dict(op="use", used=YELLOW_DYE, **{"with": WIG}), dict(op="use", used=WIG, **{"with": YELLOW_DYE})])


def keli_npc():
    for gone in [None, TICKS - 1, TICKS, TICKS + 1, TICKS + 350]:
        attrs = {} if gone is None else {"keli-gone": gone}
        case(f"keli-npc-{gone}", state(player(50, attrs=attrs)),
             [dict(op="keli", id=KELI, at=[3128, 3244, 0], member=m) for m in ["hidden", "walkRadius", "ids", "id"]])
    case("keli-npc-other-id", state(), [dict(op="keli", id=5, at=None, member="id")])


KELI_PATHS = [
    [1, 1, 1, 1, 2] + [1] * 16,
    [1, 1, 2, 1, 1], [1, 1, 3, 1, 1], [1, 1, 4, 1, 1],
    [1, 1, 1, 1, 1, 1, 1], [1, 1, 1, 1, 3, 1, 1], [1, 1, 1, 1, 4, 1, 1],
]


def keli_dialogue():
    for stage in [0, 30, 50]:
        for inv, full in [({}, False), ({CLAY: 1}, False), ({CLAY: 2}, False), ({CLAY: 1}, True)]:
            for buttons in KELI_PATHS:
                case(f"keli-{stage}", state(player(stage, inv), [npc(KELI)]), [SETUP, open_(KELI, [{"npc": 0}])] + path(buttons))
    for stage in [60, 100]:
        for npcs, local in [([npc(KELI), npc(KELI_GUARD), npc(KELI_GUARD, (3127, 3245, 0)), npc(5)], [0, 1, 2, 3]),
                            ([npc(KELI)], [0]), ([npc(KELI), npc(KELI_GUARD)], [])]:
            case(f"keli-{stage}-guards", state(player(stage), npcs, local=local), [SETUP, open_(KELI, [{"npc": 0}])] + path([1]))
    for buttons in sweeps(22):
        case("keli-sweep", state(player(30, {CLAY: 1}), [npc(KELI)]), [SETUP, open_(KELI, [{"npc": 0}])] + path(buttons))


DISGUISE = {PASTE: 1, YELLOW_WIG: 1, KEY: 1, SKIRT: 1}


def prince_dialogue():
    for stage in [0, 40, 50, 60, 100]:
        case(f"ali-{stage}", state(player(stage, DISGUISE, attrs={"guard-drunk": True}), [npc(ALI)]),
             [SETUP, open_(ALI, [{"npc": 0}])] + path([1] * 9) + [dict(op="pulses", rounds=55)] + path([1]))
    for missing in DISGUISE:
        inv = {k: v for k, v in DISGUISE.items() if k != missing}
        case(f"ali-missing-{missing}", state(player(50, inv), [npc(ALI)]), [SETUP, open_(ALI, [{"npc": 0}])] + path([1] * 5))
    case("ali-pulses-step", state(player(50, DISGUISE), [npc(ALI)]),
         [SETUP, open_(ALI, [{"npc": 0}])] + path([1] * 5) + [dict(op="pulses", rounds=19), dict(op="pulses", rounds=1),
                                                          dict(op="pulses", rounds=29), dict(op="pulses", rounds=1),
                                                          dict(op="pulses", rounds=2)] + path([1] * 3))
    case("ali-extra-items", state(player(50, {PASTE: 2, YELLOW_WIG: 1, KEY: 3, SKIRT: 1}), [npc(ALI)]),
         [SETUP, open_(ALI, [{"npc": 0}])] + path([1] * 8))
    for buttons in sweeps(9):
        case("ali-sweep", state(player(50, DISGUISE), [npc(ALI)]), [SETUP, open_(ALI, [{"npc": 0}])] + path(buttons))


PASTE_KIT = {ASHES: 1, REDBERRIES: 1, FLOUR: 1}
AGGIE_TOPICS_QUEST = [
    [1, 1, 1, 1, 1, 1], [1, 1, 1, 1, 2, 1, 1], [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 2, 1, 1], [1, 3, 1, 1], [1, 4, 1, 1, 1, 1], [1, 5, 1, 1, 1, 1, 1, 1], [1, 5, 1, 1, 2, 1, 1, 1],
    [1, 5, 1, 1, 3, 1, 1, 1],
]
AGGIE_TOPICS = [[1, 1, 1, 1], [1, 2, 1, 1], [1, 3, 1, 1, 1, 1], [1, 4, 1, 1, 1, 1, 1, 1], [1, 4, 1, 1, 2, 1, 1, 1],
                [1, 4, 1, 1, 3, 1, 1, 1], [1, 5, 1, 1]]


def aggie():
    inventories = [
        ({}, False), ({**PASTE_KIT, BUCKET: 1}, False), ({**PASTE_KIT, JUG: 1}, False),
        ({**PASTE_KIT, BUCKET: 1, JUG: 1}, False), (dict(PASTE_KIT), False), ({**PASTE_KIT, BUCKET: 1}, True),
        ({COINS: 5, WOAD: 2, ONIONS: 2, REDBERRIES: 3}, False), ({COINS: 4, WOAD: 2, ONIONS: 2, REDBERRIES: 3}, False),
        ({COINS: 30, WOAD: 1, ONIONS: 1, REDBERRIES: 2}, False), ({COINS: 20}, False),
    ]
    for stage in [0, 20, 30, 40, 50, 60, 100]:
        paths = AGGIE_TOPICS_QUEST if 20 <= stage <= 60 else AGGIE_TOPICS
        for inv, full in inventories:
            for buttons in paths:
                if stage in (30, 40, 50) and inv and buttons not in paths[:3]:
                    continue
                case(f"aggie-{stage}", state(player(stage, inv, full=full), [npc(AGGIE)]),
                     [SETUP, open_(AGGIE, [{"npc": 0}])] + path(buttons))
    # Two arguments: straight to the dye question, no quest read.
    for b in [1, 2, 3]:
        case("aggie-dye-args", state(player(0, {COINS: 5, WOAD: 2, ONIONS: 2, REDBERRIES: 3}), [npc(AGGIE)]),
             [SETUP, open_(AGGIE, [{"npc": 0}, 1])] + path([b, 1, 1, 1]))
    # The ingredients leave between the offer and the hand-over: 732 removes what it can and stays.
    case("aggie-paste-gone", state(player(20, {**PASTE_KIT, BUCKET: 1}), [npc(AGGIE)]),
         [SETUP, open_(AGGIE, [{"npc": 0}])] + path([1, 1, 1, 1, 1])
         + [dict(op="set", player=0, state={"inventory": {str(REDBERRIES): 1, str(FLOUR): 1, str(BUCKET): 1}})]
         + path([1, 1, 1]))
    case("aggie-water-gone", state(player(20, {**PASTE_KIT, BUCKET: 1}), [npc(AGGIE)]),
         [SETUP, open_(AGGIE, [{"npc": 0}])] + path([1, 1, 1, 1, 1])
         + [dict(op="set", player=0, state={"inventory": {str(ASHES): 1, str(REDBERRIES): 1, str(FLOUR): 1}})]
         + path([1, 1, 1]))
    case("aggie-full-paste", state(player(20, {**PASTE_KIT, JUG: 1}), [npc(AGGIE)]),
         [SETUP, open_(AGGIE, [{"npc": 0}])] + path([1, 1, 1, 1, 1, 1])
         + [dict(op="set", player=0, state={"full": True})] + path([1, 1])
         + [dict(op="set", player=0, state={"full": False})] + path([1, 1, 1]))
    for buttons in sweeps(10):
        case("aggie-sweep", state(player(20, {**PASTE_KIT, BUCKET: 1, COINS: 25}), [npc(AGGIE)]),
             [SETUP, open_(AGGIE, [{"npc": 0}])] + path(buttons))


def rope():
    for stage in [0, 30, 40, 45, 50, 51, 60]:
        for drunk in [None, False, True]:
            for ropes in [0, 1]:
                attrs = {} if drunk is None else {"guard-drunk": drunk}
                case(f"rope-{stage}-{drunk}-{ropes}", state(player(stage, {ROPE: ropes} if ropes else {}, attrs=attrs), [npc(KELI)]),
                     [SETUP, dict(op="useWith", type="NPC", used=ROPE, **{"with": KELI}, node={"npc": 0})])
    case("rope-unregistered", state(player(40, {ROPE: 1}, attrs={"guard-drunk": True}), [npc(KELI)]),
         [SETUP, dict(op="useWith", type="NPC", used=ROPE, **{"with": KELI_GUARD}, node={"npc": 0}),
          dict(op="useWith", type="SCENERY", used=ROPE, **{"with": KELI}, node={"npc": 0})])


def requests():
    CASES.clear()
    registrations()
    toll_gates()
    border_guard()
    prince_plugin()
    wig_dye()
    keli_npc()
    keli_dialogue()
    prince_dialogue()
    aggie()
    rope()
    return list(CASES)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
