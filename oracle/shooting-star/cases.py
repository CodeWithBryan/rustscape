"""Designed corpus for the shooting stars."""

STARDUST = 13727
BLUEPRINT = 14651
RING = 14652


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def case(name, ops, **state):
        base = dict(username="Star Miner", levels={"14": [99, 99]}, pickaxe="RUNE_PICKAXE", free=20, held={},
                    bank={}, attributes={}, draws={}, store={})
        draws = state.pop("draws", {})
        base.update(state)
        base["draws"] = dict(kotlin=[0] + draws.get("kotlin", []), random=draws.get("random", []))
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=base, ops=[dict(op="init")] + ops))

    def fired(level, location=0, **extra):
        """The first tick's draws for a star of `level` (0-8) at the location index."""
        return dict(kotlin=[location] + extra.get("kotlin", []), random=[level] + extra.get("random", []))

    tick = dict(op="tick")

    # The world event: the first tick fires a star; a level above five wakes the idle bots.
    for level in range(9):
        case(f"first-tick-level-{level}", [tick, dict(op="login")], draws=fired(level, level * 4))
    case("first-tick-bots", [tick], draws=fired(7, 3), bots={"0": "mining", "1": "idle", "2": "busy"})
    case("first-tick-dev", [tick, dict(op="tick", n=3)], draws=fired(2, 8), dev=True)
    # The stored star: restored on the first tick (a Long, Double, String or missing value).
    case("stored-star", [tick, dict(op="login")], draws=fired(2, 1),
         store={"shooting-star": {"level": 6, "location": "Varrock east bank", "isDiscovered": True, "dustLeft": 12,
                                  "ticks": 150}})
    case("stored-double", [tick], draws=fired(2, 1),
         store={"shooting-star": {"level": 3.0, "location": 7, "dustLeft": "x", "ticks": 2.75}})
    case("stored-sprite", [tick, dict(op="login"), tick], draws=fired(2, 1),
         store={"shooting-star": {"level": 0, "location": "Canifis Bank", "spriteSpawned": True, "ticks": 40}})
    case("stored-unknown-location", [tick], draws=fired(2, 1),
         store={"shooting-star": {"location": "Nowhere"}})
    case("stored-bad-level", [tick], draws=fired(2, 1), store={"shooting-star": {"level": 12}})
    # The next star: at the delay (dev 200, else 25000), once the sprite is gone.
    for dev, delay in [(True, 200), (False, 25000)]:
        tag = "dev" if dev else "live"
        case(f"next-star-{tag}", [tick, dict(op="set", ticks=delay - 2), tick, tick, tick],
             draws=dict(kotlin=[2, 30], random=[1, 5]), dev=dev)
        case(f"sprite-expires-{tag}",
             [tick, dict(op="set", spriteSpawned=True, ticks=delay + delay // 3 - 1), tick, tick],
             draws=dict(kotlin=[2, 30], random=[1, 4]), dev=dev)
    case("sprite-before-delay", [tick, dict(op="set", spriteSpawned=True, ticks=198), tick, tick, tick],
         draws=fired(1, 2), dev=True)
    case("login-before-fire", [dict(op="login"), tick, dict(op="set", spriteSpawned=True), dict(op="login")],
         draws=fired(0, 0))
    case("startup", [dict(op="startup")])

    # Commands.
    case("commands", [tick, dict(op="command", name="tostar"), dict(op="command", name="submit"),
                      dict(op="command", name="tostar"), dict(op="command", name="resetsprite")],
         draws=dict(kotlin=[3, 9], random=[2, 8]))
    case("submit-before-fire", [dict(op="command", name="submit"), dict(op="command", name="submit")],
         draws=dict(kotlin=[4, 5], random=[3, 0]))

    # Prospecting.
    case("prospect", [dict(op="prospect"), tick, dict(op="prospect"), dict(op="set", dustLeft=3), dict(op="prospect")],
         draws=fired(5, 2))

    # Mining: before the star lands, then the discovery, then layers.
    def mining(name, ops, level=0, seed=1, **state):
        case(name, [tick] + ops, draws=fired(level, 18, **state.pop("more", {})), mathSeed=seed, **state)

    upd = dict(op="update")
    case("mine-before-fire", [dict(op="mine"), upd], mathSeed=3)
    for seed in range(1, 4):
        mining(f"discover-seed-{seed}", [dict(op="mine")] + [upd] * 9 + [dict(op="read")], level=seed, seed=seed,
               worldTicks=600)
    mining("discover-low-level", [dict(op="mine"), upd], level=5, levels={"14": [40, 38]})
    mining("discover-artificial", [dict(op="mine"), upd, upd, upd, upd], level=1, artificial=True)
    mining("low-level", [dict(op="set", discovered=True), dict(op="mine"), upd], level=4, levels={"14": [30, 30]})
    mining("level-drained", [dict(op="mine"), dict(op="state", set={"levels": {"14": [99, 5]}}), upd], level=0)
    mining("no-pickaxe", [dict(op="set", discovered=True), dict(op="mine")], level=2, pickaxe=None)
    mining("adze", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 4, level=2, pickaxe="INFERNO_ADZE2")
    mining("full", [dict(op="set", discovered=True), dict(op="mine")], level=2, free=0)
    mining("full-with-dust", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 4, level=2, free=0,
           held={str(STARDUST): 4})
    for dev in [False, True]:
        tag = "dev" if dev else "live"
        mining(f"layers-{tag}", [dict(op="set", discovered=True, dustLeft=2), dict(op="mine")] + [upd] * 13
               + [dict(op="mine")] + [upd] * 5, level=3, dev=dev, seed=7)
    mining("last-layer", [dict(op="set", discovered=True, dustLeft=1), dict(op="mine")] + [upd] * 5
           + [dict(op="login"), dict(op="mine"), upd], level=0, seed=2, bots={"0": "mining", "2": "mining"})
    mining("bonus-xp", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 12, level=4, seed=11,
           attributes={"shooting-star:bonus-xp": 60})
    mining("bonus-xp-large", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 8, level=8, seed=5,
           attributes={"shooting-star:bonus-xp": 5000})
    mining("dust-cap", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 8, level=1, seed=4,
           held={str(STARDUST): 150}, bank={str(STARDUST): 50})
    mining("dust-under-cap", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 8, level=1, seed=4,
           held={str(STARDUST): 150}, bank={str(STARDUST): 49})
    mining("boost", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 8, level=6, seed=9, boost=5)
    for found, draw in [(False, 1), (False, 0), (True, 1)]:
        mining(f"ring-blueprint-{found}-{draw}", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 8,
               level=1, seed=4, ring=True, answers={f"hasAnItem:{BLUEPRINT}": found}, more=dict(random=[draw] * 4))
    mining("stop", [dict(op="mine"), upd, dict(op="stop"), upd], level=2, bots={"1": "idle"})
    mining("stop-artificial", [dict(op="mine"), dict(op="stop")], level=2, artificial=True)
    mining("bots-on-join", [dict(op="mine"), upd], level=2, bots={"0": "busy", "1": "mining", "2": "mining"})
    mining("hundred-updates", [dict(op="set", discovered=True), dict(op="mine")] + [upd] * 40, level=7, seed=21,
           levels={"14": [80, 85]})

    # The ring of the star sprite.
    def ring(name, ops, location, **state):
        loc_index = LOCATIONS.index(location)
        case(name, [tick, dict(op="ring", option="rub")] + ops, draws=fired(2, loc_index), **state)

    ring("ring-recharging", [], "Canifis Bank", store={"daily-star-ring": {"star miner": True}})
    ring("ring-recharging-int", [dict(op="handle", button=0)], "Canifis Bank", store={"daily-star-ring": {"star miner": 1}})
    ring("ring-decline", [dict(op="handle", button=0), dict(op="handle", button=0), dict(op="handle", button=2)],
         "Falador East Bank")
    ring("ring-wilderness", [dict(op="handle", button=0)] * 3 + [dict(op="handle", button=1)], "Mage Arena bank")
    ring("ring-other-button", [dict(op="handle", button=0)] * 2 + [dict(op="handle", button=3)] * 2, "Yanille Bank")
    for location, key in [("Canifis Bank", "quest:PRIEST_IN_PERIL"), ("Burgh de Rott bank", "requirement:IN_AID_OF_THE_MYREQUE"),
                          ("Lletya bank", "requirement:MOURNINGS_END_PART_I"), ("Jatizso mine", "requirement:THE_FREMENNIK_ISLES"),
                          ("South Crandor mining site", "requirement:DRAGON_SLAYER"),
                          ("Shilo Village mining site", "requirement:SHILO_VILLAGE"),
                          ("Mos Le'Harmless bank", "requirement:CABIN_FEVER"), ("Lunar Isle mine", "requirement:LUNAR_DIPLOMACY"),
                          ("Miscellania coal mine", "quest:THE_FREMENNIK_TRIALS")]:
        for done in [False, True]:
            ring(f"ring-{location}-{done}", [dict(op="handle", button=0)] * 2 + [dict(op="handle", button=1),
                                                                                 dict(op="ring", option="operate")],
                 location, answers={key: done})
    for level in [39, 40]:
        ring(f"ring-crafting-{level}", [dict(op="handle", button=0)] * 2 + [dict(op="handle", button=1)],
             "Crafting Guild", levels={"14": [99, 99], "12": [level, 1]})
    ring("ring-teleport-fails", [dict(op="handle", button=0)] * 2 + [dict(op="handle", button=1)], "Nardah bank",
         answers={"teleport": False})
    ring("ring-sprite-freed", [dict(op="set", spriteSpawned=True)] + [dict(op="handle", button=0)] * 2
         + [dict(op="handle", button=1)], "Lava Maze mining site")
    ring("ring-moved", [dict(op="set", location="Nowhere"), dict(op="handle", button=0), dict(op="handle", button=0),
                        dict(op="handle", button=1)], "Nardah bank")

    # The star sprite.
    def sprite(name, buttons, **state):
        ops = [tick, dict(op="spriteOpen")] + [dict(op="spriteHandle", button=b) for b in buttons]
        case(name, ops, draws=fired(2, 5, **state.pop("more", {})), **state)

    sprite("sprite-hello", [0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0])
    sprite("sprite-paths", [0, 0, 0, 2, 0, 0, 2, 0, 0, 3, 0, 0, 3, 0, 0])
    sprite("sprite-gas", [0, 0, 0, 3, 0, 0, 1, 0, 0, 2, 0, 0, 2, 0, 0])
    sprite("sprite-glad", [0, 0, 0, 4, 0, 0])
    sprite("sprite-bad-button", [0, 0, 0, 5, 0, 7, 9])
    sprite("sprite-daily-done", [0], held={str(STARDUST): 10}, store={"daily-shooting-star": {"star miner": True}})
    for dust in [1, 3, 150, 200, 201, 260]:
        sprite(f"sprite-reward-{dust}", [0, 0, 0], held={str(STARDUST): dust}, more=dict(random=[0]))
    sprite("sprite-reward-room", [0, 0], held={str(STARDUST): 7}, room=2, more=dict(random=[0]))
    sprite("sprite-reward-bonus", [0, 0], held={str(STARDUST): 7}, more=dict(random=[0]))
    for draw in [1, 0]:
        sprite(f"sprite-blueprint-{draw}", [0, 0], held={str(STARDUST): 9}, more=dict(random=[draw]))
    sprite("sprite-blueprint-banked", [0, 0], held={str(STARDUST): 9}, bank={str(BLUEPRINT): 1})
    for item in range(4):
        for rolls, tag in [([1], "dim"), ([0, 1], "bright"), ([0, 0, 1], "vibrate"), ([0, 0, 0], "nothing")]:
            sprite(f"sprite-ring-{item}-{tag}", [0, 0], held={str(STARDUST): 33}, worn={str(RING): 1},
                   more=dict(kotlin=[item], random=rolls + [0]))
    sprite("sprite-blueprint-intro", list(range(0, 14)), held={str(BLUEPRINT): 1})
    sprite("sprite-blueprint-intro-int", [0, 0], held={str(BLUEPRINT): 1}, attributes={"star-ring:bp-shown": 1})
    sprite("sprite-ring-made", [0] * 8, held={str(BLUEPRINT): 1, "1615": 1, "1592": 1, str(STARDUST): 230, "2355": 1},
           attributes={"star-ring:bp-shown": True})
    for missing in ["1615", "1592", "2355"]:
        held = {str(BLUEPRINT): 1, "1615": 1, "1592": 1, str(STARDUST): 200, "2355": 1}
        held.pop(missing)
        sprite(f"sprite-ring-missing-{missing}", [0] * 4, held=held, attributes={"star-ring:bp-shown": True})
    sprite("sprite-ring-short-dust", [0] * 3, held={str(BLUEPRINT): 1, "1615": 1, "1592": 1, str(STARDUST): 199, "2355": 1},
           attributes={"star-ring:bp-shown": True})

    # A removal failing at the spell: the items change between the stages.
    case("sprite-ring-taken", [tick, dict(op="spriteOpen"), dict(op="spriteHandle", button=0), dict(op="spriteHandle", button=0),
                               dict(op="spriteHandle", button=0), dict(op="spriteHandle", button=0),
                               dict(op="state", set={"held": {str(BLUEPRINT): 1, "1592": 1, str(STARDUST): 200, "2355": 1}}),
                               dict(op="spriteHandle", button=0)],
         draws=fired(2, 5), held={str(BLUEPRINT): 1, "1615": 1, "1592": 1, str(STARDUST): 200, "2355": 1},
         attributes={"star-ring:bp-shown": True})

    # StarBonus.
    case("bonus-run", [dict(op="newBonus"), dict(op="bonusParse", value="502"), dict(op="bonusRun"), dict(op="bonusRun"),
                       dict(op="bonusRun"), dict(op="bonusParse", value="1"), dict(op="bonusRun"), dict(op="bonusRun"),
                       dict(op="bonusRun"), dict(op="bonusSave")])
    case("bonus-save", [dict(op="newBonus"), dict(op="bonusSave"), dict(op="bonusParse", value="-3"), dict(op="bonusSave"),
                        dict(op="bonusRun")])
    case("bonus-parse-bad", [dict(op="newBonus"), dict(op="bonusParse", value="12a"), dict(op="bonusParse", value=77)])

    # StarChartPlugin.
    case("chart", [dict(op="chartInit"), dict(op="chartLook"), dict(op="chartButton", button=3)])
    return cases


LOCATIONS = [
    "East of Dark Wizards' Tower", "Crafting Guild", "Falador East Bank", "Rimmington mining site",
    "Karamja northwestern mining site", "Brimhaven mining site", "South Crandor mining site", "Karamja mining site",
    "Shilo Village mining site", "Relleka mining site", "Jatizso mine", "Lunar Isle mine", "Miscellania coal mine",
    "Ardougne mining site", "Ardougne eastern mine", "Kandarin Coal trucks", "Yanille Bank", "Port Khazard mine",
    "Al Kharid bank", "Al Kharid mining site", "Duel Arena bank chest", "Kharidian Desert clay mine",
    "Nardah mining site", "Nardah bank", "Granite and sandstone quarry", "South-east Varrock mine",
    "South-west Varrock mine", "Varrock east bank", "Lumbridge Swamp south-east mine", "Burgh de Rott bank",
    "Canifis Bank", "Mos Le'Harmless bank", "Gnome stronghold Bank", "Lletya bank", "Piscatoris mining site",
    "North Edgeville mining site", "Southern wilderness mine", "Wilderness Volcano bank", "Wilderness hobgoblin mine",
    "Pirates' Hideout mine", "Lava Maze mining site", "Mage Arena bank",
]
