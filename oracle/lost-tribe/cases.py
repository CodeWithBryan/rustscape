"""Designed Lost Tribe listener corpus (oracle/lost-tribe): each case a declared state and a list of actions.

The state's "player": location, The Lost Tribe's "stage", "inventory" [[id, amount]], "bank" [[id, amount]],
"equipment" {slot: id}, "full" (inventory adds fail), "attributes" {key: value}, "levels" {skill: level}, "pickaxe"
[id, animation] (absent: no usable pick), "run", "username", "storeBook". "npcs" [[id, x, y, z]] are the world's NPCs
(npc#0..), "local" the indices getLocalNPCs answers, "draws" RandomFunction.random's answers, "durations"
{animation: ticks}.
"""

REGISTER = {"op": "register"}
BROOCH, BOOK, SILVERWARE, KEY = 5008, 5009, 5011, 423
MISTAG, KAZGAR, SIGMUND = 2084, 2085, 2082
MINING = 14
TRAPS = [[3241, 9614, 0], [3257, 9616, 0], [3258, 9633, 0], [3244, 9635, 0], [3233, 9626, 0], [3249, 9646, 0],
         [3260, 9638, 0], [3273, 9641, 0], [3275, 9631, 0], [3287, 9631, 0], [3302, 9618, 0]]
MISTAG_AT = [3245, 9608, 0]  # region 13206


def state(stage=0, location=(3222, 3218, 0), **extra):
    p = dict(stage=stage, location=list(location))
    for k in ("inventory", "bank", "equipment", "full", "attributes", "levels", "pickaxe", "run", "username",
              "storeBook"):
        if k in extra:
            p[k] = extra.pop(k)
    out = dict(player=p)
    out.update(extra)
    return out


def opt(handler, node, option):
    return {"op": "option", "handler": handler, "option": option, **node}


def item(i):
    return {"item": i}


def scen(i, x=3200, y=3200, z=0, d="NORTH"):
    return {"scenery": [i, x, y, z, d]}


def npc(i):
    return {"npc": i}


TICK = {"op": "tick"}


def census(out):
    kinds = {}
    for case in out:
        for action, result in zip(case["actions"], case["expected"]):
            key = action["op"] + (":throws" if result["error"] else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(name, st, actions):
        cases.append(dict(name=name, state=st, actions=actions))

    add("register", state(), [REGISTER])
    # LostTribeOptionHandler.
    add("brooch look-at", state(40), [opt("tribe", item(BROOCH), "look-at")])
    for store in (True, False):
        add(f"book read, stored {store}", state(43, storeBook=store), [opt("tribe", item(BOOK), "read")])
    for stage in (0, 40, 41, 42, 100):
        add(f"bookcase at {stage}", state(stage), [opt("tribe", scen(6916), "search")])
    add("bookcase, book held", state(41, inventory=[[BOOK, 1]]), [opt("tribe", scen(6916), "search")])
    add("bookcase, book banked", state(41, bank=[[BOOK, 1]]), [opt("tribe", scen(6916), "search")])
    add("bookcase, full", state(42, full=True), [opt("tribe", scen(6916), "search")])
    for stage in (0, 47, 48, 49):
        add(f"crate at {stage}", state(stage), [opt("tribe", scen(6911), "search")])
    add("crate, silverware held", state(48, inventory=[[SILVERWARE, 1]]), [opt("tribe", scen(6911), "search")])
    for door in (32952, 32953):
        add(f"door {door}", state(50), [opt("tribe", scen(door), "open")])
    W2 = dict(npcs=[[MISTAG, 3245, 9608, 0], [KAZGAR, 3230, 9610, 0], [2086, 3230, 9611, 0]])
    for i, who in enumerate(("mistag", "kazgar", "2086")):
        follow = [opt("tribe", npc(i), "follow")] + [TICK] * 8
        add(f"follow {who}", state(100, **W2), follow)
    add("talk-to mistag (another option)", state(100, **W2), [opt("tribe", npc(0), "talk-to")])
    add("an unhandled item", state(), [opt("tribe", item(995), "look-at")])
    # GoblinFollower.
    for to in ("mines", "lumbridge"):
        add(f"follower to {to}", state(100), [{"op": "follow", "to": to}] + [TICK] * 8)
    # PickaxeOnRubble.
    PICK = [1265, 625]
    for stage in (0, 29):
        add(f"pickaxe at {stage}", state(stage), [{"op": "use", "item": 1275, **scen(6898)}])
    add("pickaxe, none usable", state(30), [{"op": "use", "item": 1265, **scen(6898)}])
    add("pickaxe, mining 12", state(30, pickaxe=PICK, levels={str(MINING): 12}), [{"op": "use", "item": 1265, **scen(6903)}])
    dig = [{"op": "use", "item": 1265, **scen(6904)}] + [TICK] * 4
    add("pickaxe, the dig", state(30, pickaxe=PICK, levels={str(MINING): 13}, durations={"625": 4}), dig)
    add("pickaxe at 40, rune pick", state(40, pickaxe=[1275, 624], levels={str(MINING): 99}), [{"op": "use", "item": 1275, **scen(6905)}] + [TICK] * 4)
    # PickpocketSigmund.
    W3 = dict(npcs=[[SIGMUND, 3209, 3217, 1]])
    for stage in (46, 47, 48):
        add(f"pickpocket at {stage}", state(stage, **W3), [REGISTER, {"op": "pickpocket", **npc(0)}] + [TICK] * 5)
    add("pickpocket, key held", state(47, inventory=[[KEY, 1]], **W3), [REGISTER, {"op": "pickpocket", **npc(0)}] + [TICK] * 4)
    add("pickpocket, full", state(47, full=True, **W3), [REGISTER, {"op": "pickpocket", **npc(0)}] + [TICK] * 4)
    # SigmundChestHandler.
    for stage in (46, 47, 48):
        add(f"chest at {stage} with the key", state(stage, inventory=[[KEY, 1]]), [opt("chest", scen(6910), "open")])
    add("chest at 47 without the key", state(47), [opt("chest", scen(6910), "open")])
    add("chest at 47, full", state(47, inventory=[[KEY, 1]], full=True), [opt("chest", scen(6910), "open")])
    # CaveRockHandler.
    for rock in (6921, 6922, 6923, 6924, 6925):
        add(f"rock {rock}", state(), [opt("rock", scen(rock), "look-at")])
    for d in ("NORTH", "SOUTH", "EAST", "WEST", "NORTH_EAST"):
        add(f"rock destination {d}", state(), [{"op": "dest", **scen(6921, 3250, 9620, 0, d)}])
    # HistoryOfTheGoblinRace.
    for stage in (40, 41, 42, 43):
        add(f"book at {stage}", state(stage), [{"op": "bookOpen"}, {"op": "bookClose"}])
    add("book stage read at open", state(42), [{"op": "bookOpen"}, {"op": "bookButton", "b": 16}, {"op": "bookClose"}])
    pages = [{"op": "bookOpen"}] + [{"op": "bookButton", "b": b} for b in (16, 16, 16, 17, 17, 17, 5)] + [{"op": "bookClose"}]
    add("book pages", state(41), pages)
    add("book index of another type", state(41, attributes={"hgr-index": True}), [{"op": "bookButton", "b": 16}])
    add("book index set", state(41, attributes={"hgr-index": 2}), [{"op": "bookButton", "b": 3}])
    # CaveZone.
    for i, trap in enumerate(TRAPS):
        draws = [1] if i % 3 == 0 else [2] if i % 3 == 1 else [3, 5]
        add(f"trap {i}", state(), [REGISTER, {"op": "move", "from": trap, "to": [trap[0] + 1, trap[1], 0]}, TICK])
        cases[-1]["state"]["draws"] = draws
    add("trap: the fall", dict(state(), draws=[2]), [REGISTER, {"op": "move", "from": TRAPS[0], "to": TRAPS[1]}, TICK, TICK])
    add("trap: the hit", dict(state(), draws=[6, 7]), [REGISTER, {"op": "move", "from": TRAPS[4], "to": TRAPS[1]}, TICK])
    add("no trap", state(), [REGISTER, {"op": "move", "from": [3242, 9614, 0], "to": TRAPS[0]}, TICK])
    add("trap, another plane", state(), [REGISTER, {"op": "move", "from": [3241, 9614, 1], "to": TRAPS[0]}])
    # Emotes: GOBLIN_BOW and BOW.
    WM = dict(npcs=[[MISTAG, 3317, 9614, 0], [2085, 3316, 9614, 0]], local=[1, 0])
    for stage in (44, 45, 46):
        add(f"goblin bow at {stage}", state(stage, location=(3316, 9612, 0), **WM), [{"op": "emote", "e": "GOBLIN_BOW"}])
    add("goblin bow, greeted", state(45, location=(3316, 9612, 0), attributes={"mistag-greeted": True}, **WM), [{"op": "emote", "e": "GOBLIN_BOW"}])
    add("goblin bow, greeted of another type", state(45, location=(3316, 9612, 0), attributes={"mistag-greeted": 1}, **WM), [{"op": "emote", "e": "GOBLIN_BOW"}])
    for at in ((3317, 9612, 0), (3319, 9612, 0), (3320, 9614, 0), (3317, 9611, 0), (3317, 9614, 1), (3200, 3200, 0)):
        add(f"goblin bow at {at}", state(45, location=at, durations={"2127": 3}, **WM), [{"op": "emote", "e": "GOBLIN_BOW"}])
    add("goblin bow, two Mistags", state(45, location=(3316, 9612, 0), npcs=[[MISTAG, 3317, 9614, 0], [MISTAG, 3316, 9613, 0]], local=[0, 1]), [{"op": "emote", "e": "GOBLIN_BOW"}])
    add("bow", state(), [{"op": "emote", "e": "BOW"}])
    add("bow, the legs", state(equipment={"7": 10396}), [{"op": "emote", "e": "BOW"}])
    add("bow, other legs", state(equipment={"7": 1075}, durations={"858": 2}), [{"op": "emote", "e": "BOW"}])
    # LostTribeCutscene.
    for run in (True, False):
        add(f"cutscene setup, run {run}", state(50, run=run), [{"op": "cutscene"}])
    stages = [{"op": "cutscene"}] + [{"op": "runStage", "s": s} for s in range(21)] + [{"op": "end"}]
    add("cutscene stages", state(50, username="Tester", equipment={"7": 10396}), stages)
    add("cutscene stages, plain bow", state(50, durations={"858": 3}), stages[:8])
    return cases
