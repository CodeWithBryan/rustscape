"""Designed guild door corpus: each class registered as ClassScanner does, then its door options from each side,
at each level and with each worn item that decides them."""

MINING = "content.region.asgarnia.falador.handlers.MiningGuildPlugin"
FISHING = "content.region.kandarin.guilds.FishingGuild"
CHEF = "content.region.misthalin.varrock.handlers.ChefGuildDoorPlugin"
RANGING = "content.region.kandarin.seers.handlers.RangingGuildPlugin"
WIZARD = "content.region.kandarin.guilds.WizardGuildPlugin"
WARRIORS = "content.region.asgarnia.burthorpe.handlers.wguild.WarriorsGuild"
HERO = "content.region.asgarnia.burthorpe.handlers.HeroGuildPlugin"
CHAMPIONS = "content.region.misthalin.varrock.handlers.ChampionsGuildDoor"
CLASSES = [MINING, FISHING, CHEF, RANGING, WIZARD, WARRIORS, HERO, CHAMPIONS]

# Skills: ATTACK 0, STRENGTH 2, RANGE 4, MAGIC 6, COOKING 7, FISHING 10, MINING 14.


def state(**changes):
    base = dict(player=[0, 0, 0], static={}, dynamic={}, worn=[], weapon=None, weaponName="Shortbow", hasAction=True,
                destination=[1, 2, 0], requirement=False, questPoints=0, complete=False, archeryTargets=0, opens=True)
    base.update(changes)
    return base


def handle(cls, node, option, at=(0, 0, 0)):
    return dict(op="handle", **{"class": cls}, node=node, at=list(at), option=option)


def where(player, **more):
    return dict(op="set", state=dict(player=list(player), **more))


def walk(cls, node, option, tiles, at=(0, 0, 0)):
    """The option from each tile in turn."""
    ops = []
    for tile in tiles:
        ops += [where(tile), handle(cls, node, option, at)]
    return ops


def register(cls):
    return dict(op="register", **{"class": cls})


def requests():
    cases = [dict(state=state(), ops=[register(cls) for cls in CLASSES])]

    # MiningGuildPlugin: the ladders by distance (2 from the upper ladder, 4 from the guild's, 15 below), the door,
    # each at Mining 59 and 60.
    tiles = [(3021, 3343, 1), (3022, 3345, 1), (3023, 3343, 1), (3021, 3343, 0), (3019, 3339, 0), (3023, 3339, 0),
             (3022, 3342, 0), (3023, 3342, 0), (3019, 9739, 0), (3019, 9754, 0), (3019, 9755, 0), (3030, 9749, 0),
             (3019, 3339, 1), (0, 0, 0)]
    for level in [59, 60, 99]:
        for node, option in [(2113, "climb-down"), (35783, "climb-down"), (30941, "climb-up"), (2112, "open"),
                             (2112, "close"), (2113, "climb-up"), (30941, "Climb-up")]:
            cases.append(dict(state=state(dynamic={"14": level}, static={"14": 99 if level < 60 else 1}),
                              ops=[register(MINING)] + walk(MINING, node, option, tiles, (3019, 3340, 0))))

    # FishingGuild: the door from inside and outside its distance, at Fishing 67 and 68.
    tiles = [(2611, 3394, 0), (2611, 3393, 0), (2611, 3409, 0), (2611, 3410, 0), (2622, 3405, 0), (2611, 3394, 1)]
    for level in [67, 68]:
        for node, option in [(2025, "open"), (2025, "Open"), (2024, "open"), (2025, "close")]:
            cases.append(dict(state=state(dynamic={"10": level}),
                              ops=[register(FISHING)] + walk(FISHING, node, option, tiles, (2611, 3394, 0))))

    # ChefGuildDoorPlugin: both doors, Cooking 31 and 32, each item it accepts, each side.
    for level in [31, 32]:
        for worn in [[], [1949], [9801], [9802], [11758], [1949, 11758], [1950]]:
            ops = [register(CHEF)]
            ops += walk(CHEF, 2712, "open", [(3143, 3443, 0), (3143, 3444, 0), (3143, 3442, 0)], (3143, 3443, 0))
            ops += walk(CHEF, 26810, "open", [(3143, 3446, 0), (3144, 3446, 0)], (3143, 3446, 0))
            ops += walk(CHEF, 1, "open", [(3143, 3443, 0)])
            ops += [dict(op="destination", **{"class": CHEF}, node=node, at=[3143, 3443, 0]) for node in [2712, 26810]]
            cases.append(dict(state=state(dynamic={"7": level}, static={"7": 99}, worn=worn), ops=ops))

    # RangingGuildPlugin: the door from each side at Ranged 39 and 40, the targets, the ladders, other options and the
    # destination with and without the definition's "open".
    for level in [39, 40]:
        ops = [register(RANGING)]
        ops += walk(RANGING, 2514, "open", [(2658, 3438, 0), (2658, 3437, 0), (2657, 3439, 0), (2659, 3437, 0)], (2658, 3438, 0))
        ops += walk(RANGING, 2511, "climb-up", [(2668, 3427, 0)], (2669, 3427, 0))
        ops += walk(RANGING, 2512, "climb-down", [(2668, 3427, 2)], (2669, 3427, 2))
        ops += walk(RANGING, 2514, "close", [(2658, 3438, 0)])
        ops += walk(RANGING, 1, "open", [(2658, 3438, 0)])
        cases.append(dict(state=state(static={"4": level}, dynamic={"4": 99 - level}), ops=ops))
    for targets in [0, 1, -1]:
        for worn, weapon, name in [([], None, "Shortbow"), ([882], None, "Shortbow"), ([882], 841, "Shortbow"),
                                   ([882], 845, "Oak longbow"), ([882], 1277, "Bronze sword"), ([], 841, "Shortbow"),
                                   ([882], 4212, "New crystal bow"), ([882], 841, "SHORTBOW")]:
            cases.append(dict(state=state(archeryTargets=targets, worn=worn, weapon=weapon, weaponName=name),
                              ops=[register(RANGING), handle(RANGING, 2513, "fire-at", (2681, 3420, 0))]))
    for has in [True, False]:
        ops = [register(RANGING)]
        for node in [2514, 2513, 2511, 1]:
            for tile in [(2658, 3438, 0), (2658, 3437, 0)]:
                ops += [where(tile), dict(op="destination", **{"class": RANGING}, node=node, at=[2658, 3438, 0])]
        cases.append(dict(state=state(hasAction=has, destination=[2660, 3440, 0]), ops=ops))

    # WizardGuildPlugin: the doors at Magic 65 and 66, the zombie gates, the ladder on and off its tile, the
    # teleport option reaching a scenery, other options.
    for level in [65, 66]:
        for complete in [False, True]:
            ops = [register(WIZARD)]
            for node in [1600, 1601, 2154, 2155, 1722, 1]:
                for option in ["open", "climb-up", "teleport", "close"]:
                    for at in [(2590, 3089, 0), (2597, 3087, 0)]:
                        ops.append(handle(WIZARD, node, option, at))
            cases.append(dict(state=state(dynamic={"6": level}, static={"6": 99}, complete=complete), ops=ops))

    # WarriorsGuild: the entrance door and the other 1530s, 15653, by Attack and Strength; other ids reach the NPC
    # options.
    for attack, strength in [(65, 65), (65, 64), (99, 1), (1, 99), (98, 1), (1, 98), (66, 64), (1, 1)]:
        ops = [register(WARRIORS)]
        for node, at in [(1530, (2837, 3549, 0)), (1530, (2837, 3550, 0)), (1530, (2837, 3549, 1)), (15653, (2876, 3546, 0)),
                         (4287, (0, 0, 0))]:
            for option in ["open", "claim-shield", "claim-tokens"]:
                ops.append(handle(WARRIORS, node, option, at))
        cases.append(dict(state=state(static={"0": attack, "2": strength}, dynamic={"0": 1, "2": 1}), ops=ops))

    # HeroGuildPlugin: the doors with and without Heroes' Quest, other options and ids.
    for met in [False, True]:
        ops = [register(HERO)]
        for node in [2624, 2625, 1]:
            for option in ["open", "close", "Open"]:
                ops.append(handle(HERO, node, option, (2902, 3510, 0)))
        cases.append(dict(state=state(requirement=met), ops=ops))

    # ChampionsGuildDoor: north and south of the door, on and off the greeting tile, at 31 and 32 Quest Points.
    for points in [31, 32, 0]:
        ops = [register(CHAMPIONS)]
        for tile in [(3191, 3363, 0), (3191, 3362, 0), (3190, 3363, 0), (3191, 3364, 0), (3192, 3363, 0), (3191, 3363, 1)]:
            ops += [where(tile), dict(op="listener", node=1805, at=[3191, 3362, 0])]
        cases.append(dict(state=state(questPoints=points), ops=ops))

    for number, case in enumerate(cases):
        case["id"] = number
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
