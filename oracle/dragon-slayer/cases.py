"""Designed Dragon Slayer content corpus: every class's registration; DragonSlayerPlugin's options on every scenery,
NPC and item it registers, from the tiles and in the states each branch names (Melzar's maze doors, ladders and
chest, the coloured key doors, the map pieces, the Dwarven Mine chest, the Lady Lumbridge's repair, Crandor's
entrances, climbs, secret door and wall, Elvarg's and Wormbrain's attack, Oziach's trade), its destinations and walk
flags; CrandorMapPlugin's join; DSMagicDoorPlugin's four items and destination with handleMagicDoor's pulse run to
its end; DSListeners' cell door and Wormbrain's destination; and the NPC classes' members (the maze NPCs', the
zombie rats', Wormbrain's and Melzar's drops, Melzar's init and tick chatter, Elvarg's death, head and attack
checks)."""

MAZE_KEY, RED, ORANGE, YELLOW, BLUE, PURPLE, GREEN = 1542, 1543, 1544, 1545, 1546, 1547, 1548
MAZE_PIECE, WORMBRAIN_PIECE, MAGIC_PIECE, CRANDOR_MAP = 1535, 1536, 1537, 1538
NAILS, PLANK, HAMMER, HEAD = 1539, 960, 2347, 11279
DOOR_ITEMS = [301, 1791, 950, 1907]
NAMES = {"301": "Lobster pot", "1791": "Unfired bowl", "950": "Silk", "1907": "Wizard's mind bomb"}
ELSEWHERE = [3000, 3000, 0]
DOOR_OBJECT = {"3050,9839,0": 25115}
CLASSES = ["CrandorMapPlugin", "DragonSlayerPlugin", "DSMagicDoorPlugin", "MazeDemonNPC", "MazeGhostNPC",
           "MazeSkeletonNPC", "MazeZombieNPC", "MeldarMadNPC", "WormbrainNPC", "ZombieRatNPC", "ElvargNPC",
           "DSListeners", "DragonSlayer"]


def player(stage=20, inventory=None, bank=None, location=None, ds=None, planks=0, full=False, api=None):
    p = dict(location=list(location or ELSEWHERE), inventory={str(k): v for k, v in (inventory or {}).items()},
             bank={str(k): v for k, v in (bank or {}).items()}, questStage=stage, planks=planks,
             ds=[i in (ds or ()) for i in range(9)])
    if full:
        p["full"] = True
    if api:
        p["apiStages"] = api
    return p


def state(p=None, npcs=None, objects=None, local=None, random=None, **extra):
    s = dict(players=[p or player()], npcs=npcs or [], objects=objects if objects is not None else DOOR_OBJECT,
             names=NAMES)
    if local is not None:
        s["local"] = local
    if random is not None:
        s["random"] = list(random)
    s.update(extra)
    return s


SETUP = dict(op="setup")
STATE = dict(op="state")


def scenery(id, at, rotation=None):
    return {"scenery": [id] + list(at) + ([rotation] if rotation is not None else [])}


def option(kind, id, opt, node):
    return dict(op="option", kind=kind, id=id, option=opt, node=node)


def obj(id, opt, at=(2940, 3248, 0)):
    return option("scenery", id, opt, scenery(id, at))


CASES = []


def case(name, st, ops):
    CASES.append(dict(id=f"{len(CASES):04d}-{name}", state=st, ops=ops))


def registrations():
    for c in CLASSES:
        case(f"define-{c}", state(), [dict(op="define", **{"class": c})])
    for c in ["MazeDemonNPC", "MazeGhostNPC", "MazeSkeletonNPC", "MazeZombieNPC", "MeldarMadNPC", "WormbrainNPC",
              "ZombieRatNPC", "ElvargNPC"]:
        case(f"ids-{c}", state(), [dict(op="ids", **{"class": c})])
    # An option no class registered.
    case("unregistered", state(), [SETUP, obj(2595, "close")])


def maze():
    entrance = (2940, 3248, 0)
    for at in [entrance, (2941, 3248, 0)]:
        for inv in [{}, {MAZE_KEY: 1}]:
            case(f"maze-door-{at[0]}-{len(inv)}", state(player(location=at, inventory=inv)),
                 [SETUP, obj(2595, "open", (2939, 3248, 0)), STATE])
    tiles = [(2931, 9640, 0), (2927, 9649, 0), (2924, 9654, 0), (2938, 3252, 0), (2930, 9640, 0), ELSEWHERE]
    for door in [32968, 2602]:
        for at in tiles:
            case(f"locked-door-{door}-{at[0]}-{at[1]}", state(player(location=at)), [SETUP, obj(door, "open", at)])
    keys = [(2596, RED), (2597, ORANGE), (2598, YELLOW), (2599, BLUE), (2600, PURPLE), (2601, GREEN)]
    for door, key in keys:
        for inv in [{}, {key: 1}, {key: 2}]:
            for at in [ELSEWHERE, (2931, 9640, 0)]:
                case(f"key-door-{door}-{len(inv) and list(inv.values())[0]}-{at[0]}",
                     state(player(location=at, inventory=inv)), [SETUP, obj(door, "open"), STATE])
    # The wrong key held.
    case("key-door-wrong", state(player(inventory={GREEN: 1})), [SETUP, obj(2596, "open"), STATE])
    case("broken-ladder", state(), [SETUP, obj(1752, "climb-up")])
    case("trapdoor-ladder", state(), [SETUP, obj(25038, "climb-up")])
    case("trapdoor", state(), [SETUP, obj(25214, "open")])
    case("basement-ladder", state(), [SETUP, obj(2605, "climb-down")])
    for at in [(2923, 3241, 1), (2924, 3242, 1), (2925, 3243, 1), (2932, 3245, 2), (2934, 3245, 2), (2923, 3241, 0),
               ELSEWHERE]:
        case(f"ladder-1746-{at}", state(player(location=at)), [SETUP, obj(1746, "climb-down", at)])
    for at in [(2940, 3256, 1), (2942, 3256, 1), (2943, 3256, 1), (2940, 3256, 2), ELSEWHERE]:
        case(f"ladder-1747-{at}", state(player(location=at)), [SETUP, obj(1747, "climb-up", at)])
    for at in [(2925, 3259, 1), (2927, 3259, 1), (2928, 3259, 1), (2925, 3259, 0), ELSEWHERE]:
        case(f"ladder-25045-{at}", state(player(location=at)), [SETUP, obj(25045, "climb-down", at)])
    for at in [(2939, 9656, 0), (2939, 9671, 0), (2939, 9672, 0), (2939, 9656, 1), ELSEWHERE]:
        case(f"ladder-1755-{at}", state(player(location=at)), [SETUP, obj(1755, "climb-up", at)])
    chest = (2934, 9651, 0)
    case("chest-open", state(), [SETUP, obj(2603, "open", chest)])
    case("chest-open-rotated", state(), [SETUP, option("scenery", 2603, "open", scenery(2603, chest, 3))])
    case("chest-close", state(), [SETUP, obj(2604, "close", chest)])
    for inv, full in [({}, False), ({MAZE_PIECE: 1}, False), ({}, True)]:
        case(f"chest-search-{len(inv)}-{full}", state(player(inventory=inv, full=full)),
             [SETUP, obj(2604, "search", chest), STATE])
    case("chest-search-twice", state(), [SETUP, obj(2604, "search", chest), obj(2604, "search", chest), STATE])


def pieces():
    for item in [MAZE_PIECE, WORMBRAIN_PIECE, MAGIC_PIECE, CRANDOR_MAP]:
        case(f"study-{item}", state(), [SETUP, option("item", item, "study", {"item": item})])
    spot = (3056, 9841, 0)
    for inv, bank in [({}, {}), ({MAGIC_PIECE: 1}, {}), ({}, {MAGIC_PIECE: 1})]:
        case(f"dwarf-chest-{len(inv)}-{len(bank)}", state(player(inventory=inv, bank=bank)),
             [SETUP, obj(2587, "open", (3057, 9841, 0))])
    case("dwarf-chest-stage-0", state(player(stage=0)), [SETUP, obj(2587, "open", spot)])
    all3 = {MAZE_PIECE: 1, WORMBRAIN_PIECE: 1, MAGIC_PIECE: 1}
    for used in [MAZE_PIECE, WORMBRAIN_PIECE, MAGIC_PIECE]:
        for with_ in [MAZE_PIECE, WORMBRAIN_PIECE, MAGIC_PIECE]:
            if used == with_:
                continue
            case(f"join-{used}-{with_}", state(player(inventory=all3)),
                 [SETUP, dict(op="use", used=used, type=0, node={"item": with_}, **{"with": with_}), STATE])
    for missing in [MAZE_PIECE, WORMBRAIN_PIECE, MAGIC_PIECE]:
        inv = {k: v for k, v in all3.items() if k != missing}
        case(f"join-missing-{missing}", state(player(inventory=inv)),
             [SETUP, dict(op="use", used=MAZE_PIECE, type=0, node={"item": MAGIC_PIECE}, **{"with": MAGIC_PIECE}),
              STATE])
    case("join-full", state(player(inventory=all3, full=True)),
         [SETUP, dict(op="use", used=MAZE_PIECE, type=0, node={"item": MAGIC_PIECE}, **{"with": MAGIC_PIECE}), STATE])
    case("join-unregistered", state(player(inventory=all3)),
         [SETUP, dict(op="use", used=MAZE_PIECE, type=0, node={"item": 995}, **{"with": 995})])


def door_use(item, at=(3051, 9840, 0)):
    return dict(op="use", used=item, type=2, node=scenery(25115, (3050, 9840, 0)), **{"with": 25115})


def magic_door():
    door = scenery(25115, (3050, 9840, 0))
    opener = option("scenery", 25115, "open", door)
    for at in [(3051, 9840, 0), (3049, 9840, 0)]:
        case(f"magic-door-closed-{at[0]}", state(player(location=at)), [SETUP, opener])
        case(f"magic-door-open-{at[0]}", state(player(location=at, ds=[0, 1, 2, 3])),
             [SETUP, opener, dict(op="pulses", rounds=8)])
    for flags in [[0], [0, 1, 2], [1, 2, 3], [0, 1, 3], [0, 2, 3]]:
        case(f"magic-door-partial-{flags}", state(player(ds=flags)), [SETUP, opener])
    case("magic-door-no-object", state(player(ds=[0, 1, 2, 3]), objects={}), [SETUP, opener])
    case("magic-door-not-interaction", state(player(ds=[0])), [dict(op="magicDoor", interaction=False)])
    case("magic-door-direct", state(player(ds=[0, 1, 2, 3], location=(3049, 9840, 0))),
         [dict(op="magicDoor", interaction=False), dict(op="pulses", rounds=8)])
    for i, item in enumerate(DOOR_ITEMS):
        for stage in [0, 19, 20, 100]:
            case(f"door-item-{item}-{stage}", state(player(stage=stage, inventory={item: 1})),
                 [SETUP, door_use(item), STATE])
        case(f"door-item-{item}-missing", state(player()), [SETUP, door_use(item), STATE])
        others = [j for j in range(4) if j != i]
        case(f"door-item-{item}-last", state(player(inventory={item: 1}, ds=others, location=(3051, 9840, 0))),
             [SETUP, door_use(item), STATE, dict(op="pulses", rounds=8)])
    case("door-items-all", state(player(inventory={k: 1 for k in DOOR_ITEMS}, location=(3049, 9840, 0))),
         [SETUP] + [door_use(k) for k in DOOR_ITEMS] + [STATE, dict(op="pulses", rounds=8)])
    case("door-item-unnamed", state(player(inventory={301: 1}), names={}), [SETUP, door_use(301), STATE])
    for at in [(3049, 9840, 0), (3050, 9840, 0), (3051, 9840, 0)]:
        case(f"door-destinations-{at[0]}", state(player(location=at)),
             [SETUP, dict(op="destination", kind="scenery", id=25115, option="open", node=door),
              dict(op="useDestination", type=2, node=door, **{"with": 25115})])


def ship():
    hole = (3047, 3207, 1)
    full_kit = {NAILS: 30, PLANK: 1, HAMMER: 1}
    for id in [25036, 2589]:
        case(f"repair-{id}-memorized", state(player(inventory=full_kit, ds=[5])), [SETUP, obj(id, "repair", hole)])
        for inv in [{}, {NAILS: 29, PLANK: 1, HAMMER: 1}, {NAILS: 30}, {NAILS: 30, PLANK: 1}]:
            case(f"repair-{id}-{sorted(inv.items())}", state(player(inventory=inv)), [SETUP, obj(id, "repair", hole)])
        for planks in [0, 1, 2, 3]:
            case(f"repair-{id}-planks-{planks}", state(player(inventory=full_kit, planks=planks)),
                 [SETUP, obj(id, "repair", hole), STATE])
    case("repair-three", state(player(inventory={NAILS: 90, PLANK: 3, HAMMER: 1})),
         [SETUP] + [obj(25036, "repair", hole)] * 4 + [STATE])


def crandor():
    case("crandor-enter", state(), [SETUP, obj(25154, "enter", (2833, 3256, 0))])
    case("crandor-climb", state(), [SETUP, obj(25213, "climb", (2834, 9657, 0))])
    for at in [(2836, 9600, 0), (2836, 9599, 0)]:
        for stage, ds in [(40, []), (40, [5]), (100, []), (30, [])]:
            case(f"secret-door-{at[1]}-{stage}-{ds}", state(player(stage=stage, ds=ds, location=at)),
                 [SETUP, obj(2606, "open", (2836, 9600, 0)), STATE])
    wall = (2846, 9636, 0)
    for x in [2845, 2846, 2847, 2848, 2844]:
        for stage, inv in [(40, {}), (40, {HEAD: 1}), (100, {}), (30, {}), (20, {})]:
            case(f"wall-{x}-{stage}-{len(inv)}", state(player(stage=stage, inventory=inv, location=(x, 9636, 0)),
                                                      npcs=[dict(id=742, location=[2855, 9637, 0])], local=[0]),
                 [SETUP, obj(25161, "climb-over", wall)])
    for local, npcs in [([], []), ([0], [dict(id=753, location=[2855, 9637, 0])]),
                        ([0, 1], [dict(id=75, location=[2850, 9637, 0]), dict(id=742, location=[2855, 9637, 0])])]:
        case(f"wall-local-{len(npcs)}", state(player(stage=40, location=(2845, 9636, 0)), npcs=npcs, local=local),
             [SETUP, obj(25161, "climb-over", wall)])
    elvarg = [dict(id=742, location=[2855, 9637, 0])]
    for stage, inv in [(40, {}), (40, {HEAD: 1}), (100, {}), (30, {}), (0, {HEAD: 1})]:
        case(f"elvarg-attack-{stage}-{len(inv)}", state(player(stage=stage, inventory=inv), npcs=elvarg),
             [SETUP, option("npc", 742, "attack", {"npc": 0})])


def npcs():
    wormbrain = [dict(id=745, location=[3014, 3189, 0])]
    case("wormbrain-talk", state(npcs=wormbrain), [SETUP, option("npc", 745, "talk-to", {"npc": 0})])
    case("wormbrain-attack", state(npcs=wormbrain), [SETUP, option("npc", 745, "attack", {"npc": 0})])
    oziach = [dict(id=747, location=[3068, 3516, 0])]
    for stage in [0, 5, 10, 15, 20, 30, 40, 50, 100]:
        case(f"oziach-trade-{stage}", state(player(stage=stage), npcs=oziach),
             [SETUP, option("npc", 747, "trade", {"npc": 0})])
    for (kind, id, opt, node) in [("npc", 745, "talk-to", {"npc": 0}), ("npc", 745, "attack", {"npc": 0}),
                                  ("scenery", 2587, "open", scenery(2587, (3057, 9841, 0))),
                                  ("scenery", 2595, "open", scenery(2595, (2939, 3248, 0))),
                                  ("item", 1535, "study", {"item": 1535}),
                                  ("npc", 747, "trade", {"npc": 0})]:
        npc_list = [dict(id=id, location=[3014, 3189, 0])] if kind == "npc" else []
        case(f"destination-{kind}-{id}-{opt}", state(npcs=npc_list),
             [SETUP, dict(op="destination", kind=kind, id=id, option=opt, node=node),
              dict(op="walk", kind=kind, id=id, option=opt, node=node)])
    # Listeners.
    case("cell-door", state(), [SETUP, dict(op="listener", type="SCENERY", id=40184, option="open",
                                            node=scenery(40184, (3014, 3188, 0)))])
    for at in [(3013, 3188, 0), (3015, 3190, 0), (3016, 3190, 0), (3014, 3189, 1), (3012, 3188, 0)]:
        case(f"wormbrain-dest-{at}", state(player(location=at), npcs=wormbrain),
             [SETUP, dict(op="listenerDestination", type="NPC", id=745, option="talk-to", node={"npc": 0})])


def maze_npcs():
    kinds = [("MazeDemonNPC", 82, (2936, 9652, 0)), ("MazeGhostNPC", 103, (2926, 3253, 1)),
             ("MazeSkeletonNPC", 90, (2927, 3253, 2)), ("MazeZombieNPC", 75, (2933, 9641, 0))]
    for cls, id, centre in kinds:
        spots = [centre, (centre[0] + 15, centre[1], centre[2]), (centre[0] + 16, centre[1], centre[2]),
                 (centre[0], centre[1], (centre[2] + 1) % 4)] if centre else [None]
        for at in spots:
            for rnd in [[2], [0], [1]]:
                p = player(location=at or ELSEWHERE)
                case(f"{cls}-death-{at}-{rnd}", state(p, random=rnd),
                     [dict(op="construct", id=id, at=[2930, 9645, 0], **{"class": cls}),
                      dict(op="npc", member="finalizeDeath", killer={"player": 0})])
        case(f"{cls}-npc-killer", state(npcs=[dict(id=1, location=list(centre or ELSEWHERE))], random=[2]),
             [dict(op="construct", id=id, at=[2930, 9645, 0], **{"class": cls}),
              dict(op="npc", member="finalizeDeath", killer={"npc": 0})])
    for rnd in [[2], [0]]:
        for stage in [0, 1, 50, 99, 100]:
            case(f"rat-{rnd}-{stage}", state(player(api={"WITCHS_POTION": stage}), random=rnd),
                 [dict(op="construct", id=6088, at=[3100, 9900, 0], **{"class": "ZombieRatNPC"}),
                  dict(op="npc", member="finalizeDeath", killer={"player": 0})])
    case("rat-npc-killer", state(npcs=[dict(id=1, location=[3100, 9900, 0])], random=[2]),
         [dict(op="construct", id=6089, at=[3100, 9900, 0], **{"class": "ZombieRatNPC"}),
          dict(op="npc", member="finalizeDeath", killer={"npc": 0})])


def characters():
    worm = dict(op="construct", id=745, at=[3014, 3189, 0], **{"class": "WormbrainNPC"})
    for stage, inv, bank in [(20, {}, {}), (20, {WORMBRAIN_PIECE: 1}, {}), (20, {}, {WORMBRAIN_PIECE: 1}),
                             (30, {}, {}), (0, {}, {})]:
        case(f"wormbrain-death-{stage}-{len(inv)}-{len(bank)}", state(player(stage=stage, inventory=inv, bank=bank)),
             [worm, dict(op="npc", member="finalizeDeath", killer={"player": 0})])
        for message in [True, False]:
            case(f"wormbrain-attackable-{stage}-{len(inv)}-{message}", state(player(stage=stage, inventory=inv)),
                 [worm, dict(op="npc", member="attackable", killer={"player": 0}, style="MELEE", message=message)])
    case("wormbrain-attackable-refused", state(player(stage=20), attackable=False),
         [worm, dict(op="npc", member="attackable", killer={"player": 0}, style="MAGIC", message=True)])
    case("wormbrain-attackable-npc", state(npcs=[dict(id=1, location=[3014, 3189, 0])]),
         [worm, dict(op="npc", member="attackable", killer={"npc": 0}, style="MELEE", message=True)])
    case("wormbrain-npc-killer", state(npcs=[dict(id=1, location=[3014, 3189, 0])]),
         [worm, dict(op="npc", member="finalizeDeath", killer={"npc": 0})])
    meldar = dict(op="construct", id=753, at=[2935, 9647, 0], **{"class": "MeldarMadNPC"})
    case("meldar-init", state(), [meldar, dict(op="npc", member="init")])
    case("meldar-death", state(), [meldar, dict(op="npc", member="finalizeDeath", killer={"player": 0})])
    case("meldar-npc-killer", state(npcs=[dict(id=1, location=[2935, 9647, 0])]),
         [meldar, dict(op="npc", member="finalizeDeath", killer={"npc": 0})])
    for dead, attacking, rnd in [(True, True, [1]), (False, False, [1]), (False, True, [0]), (False, True, [1, 0]),
                                 (False, True, [1, 1]), (False, True, [1, 2]), (False, True, [1, 3]),
                                 (False, True, [1, 4])]:
        case(f"meldar-tick-{dead}-{attacking}-{rnd}", state(dead=dead, attacking=attacking, random=rnd),
             [meldar, dict(op="npc", member="tickActions")])
    elvarg = dict(op="construct", id=742, at=[2855, 9637, 0], **{"class": "ElvargNPC"})
    for at in [(2860, 9637, 0), (2850, 9637, 0), (2855, 9645, 0), (2855, 9630, 0), (2858, 9640, 0), (2855, 9637, 0)]:
        case(f"elvarg-commence-{at}", state(player(location=at)),
             [elvarg, dict(op="npc", member="commenceDeath", killer={"player": 0}), dict(op="pulses", rounds=2)])
    for direction in ["EAST", "NORTH", "WEST", "SOUTH", "NORTH_EAST", None]:
        op = dict(elvarg)
        if direction:
            op["direction"] = direction
        case(f"elvarg-rotation-{direction}", state(), [op, dict(op="npc", member="rotation")])
    for full, objects in [(False, {"2855,9637,0": 25203}), (True, {"2855,9637,0": 25203}), (False, {})]:
        case(f"elvarg-death-{full}-{len(objects)}", state(player(stage=40, full=full), objects=objects),
             [dict(elvarg, direction="WEST"), dict(op="npc", member="finalizeDeath", killer={"player": 0}),
              dict(op="pulses", rounds=13), STATE])
    for stage, inv in [(40, {}), (40, {HEAD: 1}), (100, {}), (30, {HEAD: 1}), (41, {})]:
        for message in [True, False]:
            case(f"elvarg-attackable-{stage}-{len(inv)}-{message}", state(player(stage=stage, inventory=inv)),
                 [elvarg, dict(op="npc", member="attackable", killer={"player": 0}, style="RANGE", message=message)])
    case("elvarg-attackable-npc", state(npcs=[dict(id=1, location=[2855, 9637, 0])]),
         [elvarg, dict(op="npc", member="attackable", killer={"npc": 0}, style="MELEE", message=True)])
    for fire in [True, False]:
        case(f"elvarg-protection-{fire}", state(), [elvarg, dict(op="npc", member="dragonfireProtection", fire=fire)])


def requests():
    CASES.clear()
    registrations()
    maze()
    pieces()
    magic_door()
    ship()
    crandor()
    npcs()
    maze_npcs()
    characters()
    return list(CASES)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
