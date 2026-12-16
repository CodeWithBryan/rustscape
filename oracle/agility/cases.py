"""Designed corpus for AgilityHandler, AgilityCourse, the Gnome Stronghold and Barbarian Outpost courses and the first shortcuts."""

GNOME = [(2295, "walk-across"), (2285, "climb-over"), (35970, "climb"), (2312, "walk-on"), (4059, "walk-on"),
         (2314, "climb-down"), (2315, "climb-down"), (2286, "climb-over"), (4058, "squeeze-through"),
         (154, "squeeze-through"), (999, "walk-on")]
# Where each obstacle is in the world, and where a player stands to use it.
SPOTS = {2295: ([2474, 3435, 0], [2474, 3436, 0]), 2285: ([2475, 3426, 0], [2475, 3425, 0]),
         35970: ([2473, 3422, 1], [2473, 3423, 1]), 2312: ([2478, 3420, 2], [2477, 3420, 2]),
         4059: ([2483, 3420, 2], [2483, 3420, 2]), 2314: ([2486, 3419, 2], [2485, 3419, 2]),
         2315: ([2487, 3419, 2], [2485, 3420, 2]), 2286: ([2483, 3426, 0], [2485, 3425, 0]),
         4058: ([2487, 3431, 0], [2487, 3430, 0]), 154: ([2484, 3431, 0], [2484, 3430, 0]), 999: ([0, 0, 0], [0, 0, 0])}


def state(at=(2474, 3436, 0), level=50, lifepoints=99, ticks=100, queue=7, seed=1, durations=None, barcrawl=(False, False)):
    return dict(at=list(at), level=level, lifepoints=lifepoints, ticks=ticks, queue=queue, seed=seed,
                durations=durations or {"828": 2, "1950": 3, "760": 2}, barcrawl=list(barcrawl))


# The Barbarian Outpost's obstacles: id, option, where it is and where a player stands to use it.
BARB = [(2115, "open", [2545, 3569, 0], [2545, 3570, 0]), (2116, "open", [2546, 3569, 0], [2546, 3570, 0]),
        (2282, "swing-on", [2551, 3550, 0], [2551, 3554, 0]), (2294, "walk-across", [2550, 3546, 0], [2551, 3546, 0]),
        (20211, "climb-over", [2538, 3546, 0], [2539, 3546, 0]), (2302, "walk-across", [2535, 3547, 1], [2536, 3547, 1]),
        (1948, "climb-over", [2536, 3553, 0], [2535, 3553, 0]), (1948, "climb-over", [2539, 3553, 0], [2538, 3553, 0]),
        (1948, "climb-over", [2542, 3553, 0], [2541, 3553, 0]), (999, "x", [0, 0, 0], [0, 0, 0])]


# The Wilderness course: id, option, where it is, and where a player stands to use it.
WILD = [(2309, "open", [2998, 3917, 0], [[2998, 3916, 0], [2998, 3918, 0]]),
        (2308, "open", [2998, 3931, 0], [[2998, 3932, 0], [2998, 3930, 0]]),
        (2307, "open", [2997, 3931, 0], [[2997, 3932, 0]]),
        (2288, "squeeze-through", [3004, 3938, 0], [[3004, 3937, 0]]),
        (2288, "squeeze-through", [3004, 3948, 0], [[3004, 3949, 0]]),
        (2283, "swing-on", [3005, 3952, 0], [[3005, 3953, 0], [3005, 3550, 0]]),
        (37704, "cross", [3001, 3960, 0], [[3002, 3960, 0]]),
        (2297, "walk-across", [3001, 3945, 0], [[3002, 3945, 0]]),
        (2328, "climb", [2994, 3936, 0], [[2994, 3937, 0]]),
        (999, "x", [0, 0, 0], [[0, 0, 0]])]


SC = "content.global.skill.agility.shortcuts."
# Each shortcut class, the objects its handlers sit on (id, option, where it is) and places a player stands.
SHORTCUTS = [
    (SC + "CrumblingWallShortcut", [(11844, "climb-over", [2935, 3355, 0])], [[2936, 3355, 0], [2934, 3355, 0], [2937, 3355, 0]]),
    (SC + "LogBalanceShortcut", [(2296, "walk-across", [2601, 3477, 0]), (9322, "walk-across", [2722, 3593, 0]),
                                 (9324, "walk-across", [2722, 3595, 0]), (35997, "walk-across", [2601, 3336, 0]),
                                 (35999, "walk-across", [2599, 3336, 0]), (2332, "cross", [2908, 3049, 0]),
                                 (3933, "cross", [2290, 3235, 0]), (3932, "cross", [2261, 3250, 0]), (3931, "cross", [2199, 3237, 0])],
     [[2598, 3477, 0], [2603, 3477, 0], [2722, 3592, 0], [2722, 3596, 0], [2602, 3336, 0], [2598, 3336, 0], [2910, 3049, 0],
      [2906, 3049, 0], [2290, 3232, 0], [2290, 3239, 0], [2258, 3250, 0], [2264, 3250, 0], [2202, 3237, 0], [2196, 3237, 0]]),
    (SC + "FenceJumpShortcut", [(9300, "jump-over", [3240, 3335, 0])], [[3240, 3334, 0], [3240, 3335, 0], [3240, 3338, 0]]),
    (SC + "AlKharidPitShortcut", [(9331, "climb", [3303, 3315, 0]), (9332, "climb", [3307, 3315, 0])], [[3302, 3315, 0], [3308, 3315, 0]]),
    (SC + "ZanarisSqueezeShortcut", [(12127, "squeeze-past", [2408, 4395, 0]), (12127, "squeeze-past", [2415, 4402, 0]),
                                     (12127, "squeeze-past", [2400, 4400, 0])], [[2408, 4394, 0], [2408, 4396, 0], [2415, 4403, 0]]),
    (SC + "StrangeFloorShortcut", [(9294, "jump-over", [2879, 9813, 0]), (9294, "x", [2879, 9813, 0])], [[2880, 9813, 0], [2878, 9813, 0]]),
    (SC + "PipeShortcut", [(2290, "squeeze-through", [2577, 9506, 0]), (5099, "squeeze-through", [2698, 9498, 0]),
                           (5100, "squeeze-through", [2655, 9567, 0]), (9293, "squeeze-through", [2887, 9799, 0]),
                           (20210, "squeeze-through", [2552, 3560, 0]), (29370, "squeeze-through", [3150, 9906, 0])],
     [[2578, 9506, 0], [2576, 9506, 0], [2577, 9508, 0], [2698, 9500, 0], [2552, 3558, 0], [2553, 3558, 0], [3148, 9906, 0],
      [3152, 9905, 0], [2887, 9797, 0], [2655, 9565, 0]]),
]
SHORTCUTS2 = [
    (SC + "TunnelShortcut", [(9309, "climb-into", [2948, 3310, 0]), (9310, "climb-into", [2948, 3313, 0]),
                             (9302, "climb-into", [2575, 3108, 0]), (9301, "climb-under", [2575, 3111, 0]),
                             (14922, "enter", [2343, 3651, 0]), (9309, "x", [1, 1, 0])],
     [[2948, 3309, 0], [2948, 3314, 0], [2575, 3107, 0], [2575, 3112, 0], [2344, 3651, 0]], [1, 16, 26], True),
    (SC + "RockClimbShortcut", [(id, "climb", [2343, 3297, 0]) for id in [9335, 9336, 26327, 26328, 26324, 26323, 9296, 9297]]
     + [(2231, "climb", [2790, 3319, 0]), (19849, "climb", [2323, 3500, 0])],
     [[2346, 3300, 0], [2344, 3294, 0], [2338, 3281, 0], [2338, 3286, 0], [2332, 3252, 0], [2338, 3253, 0],
      [2791, 3319, 0], [2794, 3319, 0], [2322, 3500, 0], [2324, 3500, 0]], [1, 25, 59, 60, 68, 85], False),
    (SC + "BarSqueezeShortcut", [(9334, "squeeze-through", [3424, 3477, 0]), (9337, "squeeze-through", [3425, 3484, 0]),
                                 (2186, "squeeze-through", [3245, 3160, 0])],
     [[3424, 3476, 0], [3425, 3483, 0], [3425, 3485, 0], [3423, 3477, 0], [3245, 3161, 0], [3245, 3159, 0], [3245, 3158, 0]],
     [1, 66], True),
    (SC + "BasaltRockShortcut", [(id, "jump-to" if id in (4550, 4559) else "jump-across", [2520, 3600, 0]) for id in range(4550, 4561)],
     [[2522, 3597, 0], [2522, 3595, 0], [2522, 3602, 0], [2522, 3600, 0], [2516, 3611, 0], [2518, 3611, 0], [2514, 3615, 0],
      [2514, 3613, 0], [2514, 3619, 0], [2514, 3617, 0], [2522, 3596, 0], [2514, 3618, 0]], [1], False),
    (SC + "SteppingStoneShortcut", [(2335, "cross", [2925, 2949, 0]), (2333, "cross", [2925, 2950, 0]),
                                    (9315, "jump-onto", [3151, 3363, 0]), (2335, "jump-onto", [2925, 2949, 0])],
     [[2925, 2947, 0], [2925, 2951, 0], [3149, 3363, 0], [3154, 3363, 0], [3150, 3363, 0]], [1, 30, 31], False),
]
# The monkey bars: id, where each is, its rotation, and where a player stands.
MONKEY = [(29375, [3120, 9964, 0], r, at) for r in range(4) for at in ([3120, 9963, 0], [3120, 9969, 0], [3121, 9969, 0])] + \
         [(2321, [2598, 9489, 0], r, at) for r in (0, 1) for at in ([2597, 9488, 0], [2598, 9495, 0], [2600, 9495, 0])] + \
         [(2321, [2599, 9494, 0], 2, [2600, 9495, 0])]


# The Agility Pyramid: id, option, where it is, places a player stands.
PYRAMID = [
    (16535, "climb", [3338, 2829, 0], [[3337, 2829, 0], [3339, 2829, 0], [3338, 2833, 0]]),
    (16536, "climb", [3346, 2829, 0], [[3345, 2829, 0], [3347, 2829, 0]]),
    (10865, "climb-over", [3355, 2849, 1], [[3355, 2848, 1], [3355, 2850, 1], [3354, 2849, 1], [3356, 2849, 1]]),
    (10865, "climb-over", [3359, 2839, 3], [[3359, 2838, 3], [3359, 2840, 3]]),
    (10865, "climb-over", [3047, 4694, 2], [[3046, 4694, 2], [3048, 4694, 2]]),
    (10865, "climb-over", [3042, 4702, 2], [[3041, 4702, 2], [3043, 4702, 2]]),
    (10865, "climb-over", [3370, 2834, 2], [[3369, 2834, 2], [3371, 2834, 2]]),
    (10860, "cross", [3366, 2851, 1], [[3367, 2851, 1], [3364, 2851, 1]]),
    (10886, "cross", [3362, 2831, 1], [[3360, 2832, 1], [3363, 2832, 1]]),
    (10887, "cross", [3372, 2837, 2], [[3372, 2837, 2], [3372, 2840, 2]]),
    (10888, "cross", [3358, 2843, 3], [[3359, 2846, 3], [3359, 2843, 3]]),
    (10889, "cross", [3364, 2851, 1], [[3364, 2851, 1]]),
    (10867, "cross", [3365, 2835, 3], [[3364, 2835, 3], [3366, 2835, 3]]),
    (10868, "cross", [3370, 2835, 3], [[3369, 2835, 3], [3371, 2835, 3]]),
    (10868, "cross", [3375, 2840, 2], [[3375, 2839, 2], [3375, 2841, 2]]),
    (10882, "cross", [3368, 2831, 1], [[3371, 2832, 1], [3368, 2832, 1], [3367, 2832, 1], [3372, 2832, 1]]),
    (10883, "cross", [3370, 2831, 1], [[3371, 2832, 1], [3368, 2832, 1]]),
    (10884, "cross", [3356, 2837, 2], [[3357, 2840, 2], [3357, 2837, 2], [3357, 2841, 2]]),
    (10885, "cross", [3360, 2849, 2], [[3363, 2849, 2], [3360, 2849, 2], [3359, 2849, 2]]),
    (10863, "cross", [3372, 2832, 1], [[3372, 2832, 1], [3371, 2832, 1]]),
    (10859, "jump", [3356, 2847, 2], [[3356, 2849, 2], [3357, 2846, 2]]),
    (10859, "jump", [3364, 2833, 2], [[3363, 2834, 2], [3366, 2834, 2]]),
    (10859, "jump", [3370, 2841, 3], [[3370, 2843, 3], [3371, 2840, 3]]),
    (10859, "jump", [3040, 4697, 2], [[3041, 4699, 2], [3040, 4696, 2]]),
    (10859, "jump", [3048, 4695, 2], [[3048, 4697, 2], [3049, 4694, 2]]),
    (10859, "jump", [3046, 4697, 3], [[3046, 4699, 3], [3047, 4696, 3]]),
    (10857, "climb-up", [3360, 2837, 3], [[3360, 2836, 3], [3360, 2839, 3]]),
    (10858, "climb-down", [3040, 4693, 2], [[3040, 4695, 2], [3040, 4692, 2]]),
    (10857, "climb-up", [3354, 2831, 0], [[3354, 2830, 0], [3354, 2833, 0]]),
    (10857, "climb-up", [3365, 2840, 1], [[3365, 2839, 1], [3365, 2842, 1], [3364, 2840, 1]]),
    (10851, "climb", [3042, 4697, 3], [[3043, 4697, 3]]),
    (10855, "enter", [3044, 4700, 3], [[3044, 4701, 3]]),
    (10999, "x", [3044, 4700, 3], [[3044, 4701, 3], [3050, 4701, 3]]),
]
# The obstacles whose rotation the course reads.
ROTATED = {10860, 10886, 10887, 10888, 10889, 10882, 10883, 10884, 10885, 10863, 10859, 10867, 10868}
VARBIT_STATE = dict(object_varbits={"10869": 1550, "10872": 1551, "10873": 1552}, start_bits={"1550": 0, "1551": 1, "1552": 3},
                    varbits={"1550": 0, "1551": 1, "1552": 0}, varps={"640": 6})
# RollingBlock.BlockSets: the block's location and its tiles.
BLOCK_SETS = [([3354, 2841, 0], [[3354, 2842, 1], [3355, 2842, 1]]), ([3374, 2835, 0], [[3374, 2835, 1], [3375, 2836, 1]]),
              ([3368, 2849, 1], [[3368, 2849, 2], [3369, 2850, 2]]), ([3048, 4699, 1], [[3048, 4700, 2], [3049, 4699, 2]]),
              ([3044, 4699, 2], [[3044, 4700, 3], [3045, 4699, 3]])]
# MovingBlockNPC: id, spawn, its tile locations.
MOVING_BLOCKS = [(3124, [3372, 2847, 1], [[3374, 2847, 1], [3374, 2848, 1], [3375, 2848, 1], [3375, 2847, 1], [3374, 2849, 1], [3375, 2849, 1]]),
                 (3125, [3366, 2845, 3], [[3366, 2847, 3], [3367, 2847, 3], [3367, 2848, 3], [3366, 2848, 3], [3365, 2847, 3], [3365, 2848, 3]])]


# The Brimhaven arena's obstacles: id, option, where it is, places a player stands.
BRIM = [
    (3566, "swing-on", [2805, 9579, 3], [[2805, 9581, 3], [2803, 9579, 3]]),
    (3578, "jump-on", [2793, 9578, 3], [[2793, 9577, 3], [2792, 9578, 3]]),
    (3565, "climb-over", [2777, 9590, 3], [[2776, 9590, 3], [2777, 9589, 3]]),
    (3553, "walk-on", [2803, 9546, 3], [[2804, 9546, 3], [2803, 9547, 3]]),
    (3557, "walk-on", [2784, 9546, 3], [[2785, 9546, 3]]),
    (3570, "walk-on", [2798, 9590, 3], [[2797, 9590, 3], [2803, 9590, 3]]),
    (3571, "walk-on", [2765, 9557, 3], [[2764, 9557, 3]]),
    (3572, "walk-on", [2765, 9556, 3], [[2764, 9556, 3]]),
    (3559, "walk-across", [2783, 9590, 3], [[2783, 9591, 3], [2782, 9590, 3]]),
    (3561, "walk-across", [2783, 9563, 3], [[2783, 9564, 3]]),
    (3564, "swing-across", [2771, 9570, 3], [[2772, 9569, 3]]),
    (3564, "swing-across", [2781, 9545, 3], [[2782, 9546, 3]]),
    (3564, "swing-across", [2760, 9560, 3], [[2760, 9561, 3]]),
    (3551, "walk-on", [2790, 9568, 3], [[2790, 9568, 3]]),
    (3583, "climb-across", [2785, 9544, 3], [[2785, 9544, 3]]),
    (3583, "climb-across", [2765, 9590, 3], [[2765, 9590, 3]]),
    (3999, "x", [2765, 9590, 3], [[2765, 9590, 3]]),
]
# One tile of each trap's pair and its kind.
BRIM_TRAPS = [([2800, 9579, 3], "pad"), ([2772, 9584, 3], "pad"), ([2800, 9568, 3], "spikes"), ([2761, 9574, 3], "spikes"),
              ([2788, 9557, 3], "darts"), ([2794, 9573, 3], "darts"), ([2777, 9568, 3], "darts"),
              ([2778, 9579, 3], "blades"), ([2783, 9574, 3], "blades"), ([2778, 9557, 3], "blades"),
              ([2788, 9579, 3], "blade"), ([2783, 9552, 3], "blade"), ([2761, 9585, 3], "blade")]
# The objects the traps animate and the saw blades ahead of a player.
TRAP_OBJECTS = {"2800,9579,3": 3581, "2800,9568,3": 3582, "2761,9574,3": 3582, "2777,9580,3": 3580, "2782,9573,3": 3580,
                "2788,9579,3": [3568, 1, 22], "2789,9579,3": [3568, 1, 22], "2783,9551,3": [3568, 0, 22],
                "2783,9552,3": [3568, 0, 22], "2761,9584,3": [3568, 2, 22], "2761,9585,3": [3568, 2, 22],
                "2762,9585,3": 1}
# The planks' tiles (a gap at one of them) and the saw blades.
PLANK_OBJECTS = dict({f"{x},{y},3": [3572, 1, 22] for x in range(2797, 2803) for y in (9589, 9590, 9591) if (x, y) != (2799, 9590)},
                     **{f"{x},{y},3": [3571, 3, 22] for x in range(2764, 2770) for y in (9556, 9557, 9558)},
                     **{k: v for k, v in TRAP_OBJECTS.items() if isinstance(v, list)})
NAMES = {"2998": "Clean toadflax", "3000": "Clean snapdragon", "2997": "Pirate's hook"}


def op(name, **fields):
    return dict(op=name, **fields)


def set_(**changes):
    return op("set", state=changes)


def pulses(*ks):
    return [op("pulse", k=k) for k in ks]


def census(out):
    kinds = {}
    for case in out:
        for o, result in zip(case["ops"], case["expected"]):
            key = o["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(st, ops):
        cases.append(dict(state=st, ops=ops))

    # The course's configure, then every obstacle with and without its trainers made.
    add(state(), [op("configure")])
    for configured in [True, False]:
        for extension in [None, True]:
            for id, option in GNOME:
                loc, stand = SPOTS[id]
                ops = ([op("configure")] if configured else []) + ([op("extension", gnome=True)] if extension else [])
                ops += [op("handle", id=id, loc=loc, option=option)]
                # Every pulse it submitted, in turn, then a stop of each.
                ops += pulses(0, 1, 2, 3, 0) + [op("stop", k=k) for k in range(4)] + pulses(4, 5)
                ops += [op("logout", key="agility"), op("logout", key="forcewalk")]
                add(state(at=stand), ops)
    # A walk from elsewhere: the MovementPulse, then its pulse after arriving.
    for id in [2295, 2312]:
        loc, stand = SPOTS[id]
        add(state(at=[2470, 3440, 0]), [op("configure"), op("handle", id=id, loc=loc, option="walk-on"),
                                         op("pulse", k=0), set_(at=stand), op("pulse", k=0), op("pulse", k=1), op("pulse", k=2)])
    # The pipes: the wrong side, a pipe in use, the lap's last obstacle, the delayed movements.
    for id in [154, 4058]:
        loc, stand = SPOTS[id]
        for ticks, used in [(100, None), (95, 104), (95, 105), (95, 106)]:
            ops = [op("configure"), op("handle", id=id, loc=[loc[0], 3435, 0], option="squeeze-through")]
            if used is not None:
                ops += [set_(ticks=used - 10), op("handle", id=id, loc=loc, option="squeeze-through"), set_(ticks=ticks)]
            ops += [op("handle", id=id, loc=loc, option="squeeze-through")]
            ops += pulses(0, 1, 2, 3, 4, 5, 6) + [op("stop", k=k) for k in range(9)]
            add(state(at=stand, ticks=ticks), ops)
    # A whole lap: every obstacle's flag in order, the last one paying the lap.
    lap = [(2295, 0), (2285, 1), (35970, 2), (2312, 3), (2314, 4), (2286, 5), (154, 6)]
    ops = [op("configure")]
    for id, index in lap:
        ops += [op("setObstacleFlag", index=index)] if index == 0 else []
        ops += [op("handle", id=id, loc=SPOTS[id][0], option="x")]
    add(state(), ops + [op("getCourse")] + [op("setObstacleFlag", index=i) for i in [0, 1, 2, 3, 4, 5, 6, 6, 7, -1]])
    for skip in range(7):
        add(state(), [op("extension", gnome=True)] + [op("flag", index=i) for i in range(7) if i != skip] + [op("flag", index=6)])
    add(state(), [op("extension", gnome=True), op("flag", index=7), op("flag", index=-1)])
    add(state(), [op("setObstacleFlag", index=0), op("getCourse"), op("getCourse"), op("extension", gnome=False), op("getCourse")])

    # The handler's own forms.
    for level in [1, 10, 30, 50, 69, 70, 99]:
        for seed in [1, 2, 3]:
            add(state(level=level, seed=seed),
                [op("hasFailed", level=lv, chance=ch) for lv in [1, 20, 30, 60] for ch in [0.0, 0.5, 1.0, 2.0]])
    for hit, message in [(0, None), (5, "You fall."), (-1, "Ouch")]:
        for direction in [None, "NORTH", "WEST"]:
            for at in [[2474, 3436, 0], [2470, 3436, 0]]:
                add(state(at=at), [op("failWalk", delay=d, start=[2474, 3436, 0], end=[2474, 3431, 0], dest=[2474, 3430, 0], anim=a,
                                      speed=s, hit=hit, message=message, direction=direction)
                                   for d, a, s in [(1, 1950, 10), (3, None, 5)]]
                    + [op("stop", k=0), op("stop", k=1), op("pulse", k=0)])
    for anim in [None, 1950, 828]:
        for hit in [0, 4]:
            for at in [[2474, 3430, 0], [2474, 3431, 0]]:
                add(state(at=at), [op("fail", delay=2, dest=[2474, 3430, 0], anim=anim, hit=hit, message="You slip."),
                                   op("pulse", k=0), op("pulse", k=0), op("fail", delay=0, dest=[1, 2, 3], anim=anim, hit=hit, message=None),
                                   op("pulse", k=1)])
    for index in [-1, 0, 3, 6, 7]:
        for xp in [0.0, 7.5]:
            for message in [None, "Done."]:
                walks = [op("forceWalk", index=index, start=[2484, 3430, 0], end=[2484, 3433, 0], anim=a, speed=s, xp=xp, message=message, **extra)
                         for a, s, extra in [(844, 10, {}), (10580, 20, dict(direction="SOUTH")), (None, 10, dict(delay=0)),
                                              (844, 10, dict(delay=3)), (844, 10, dict(direction=None))]]
                add(state(at=[2484, 3429, 0]), [op("extension", gnome=True)] + walks + pulses(0, 1, 2, 3, 4, 5, 3, 4)
                    + [op("stop", k=k) for k in range(7)] + [op("logout", key="forcewalk")])
    for index in [-1, 1, 6]:
        for delay in [None, 0, 1, 4]:
            for message in [None, "Up."]:
                extra = {} if delay is None else dict(delay=delay)
                add(state(), [op("extension", gnome=True), op("climb", index=index, anim=828, dest=[2473, 3420, 2], xp=5.0, message=message, **extra),
                              op("climb", index=index, anim=None, dest=None, xp=0.0, message=None, **extra), op("pulse", k=0), op("pulse", k=1)])
    for index in [-1, 0, 6]:
        for infinite in [None, True, False]:
            for queue in [0, 7]:
                for anim in [None, 155]:
                    extra = {} if infinite is None else dict(infinite=infinite)
                    add(state(at=[2474, 3436, 0], queue=queue),
                        [op("extension", gnome=True), op("walk", index=index, start=[2474, 3436, 0], end=[2474, 3429, 0], anim=anim, xp=7.5,
                                                         message="Across.", **extra),
                         op("walk", index=index, start=[2474, 3437, 0], end=[2474, 3429, 0], anim=anim, xp=0.0, message=None, **extra),
                         op("pulse", k=0), op("pulse", k=1), op("logout", key="agility")])
    for lifepoints in [0, 10, 23, 24, 25, 99, 990]:
        add(state(lifepoints=lifepoints), [op("hit")])
    # getDestination over the obstacles, and the net's clamp.
    for id, (loc, stand) in SPOTS.items():
        add(state(at=stand), [op("destination", id=id, loc=loc), op("destination", id=id, loc=[loc[0], 3431, 0])])
    for x in [2480, 2483, 2484, 2485, 2490]:
        add(state(at=[x, 3424, 0]), [op("destination", id=2286, loc=[2483, 3426, 0])])
    # The Barbarian Outpost course: configure, each obstacle from its side and the other, failing and not.
    add(state(), [op("configure", barb=True)])
    for id, option, loc, stand in BARB:
        for seed in [1, 2, 3, 4]:
            for level in [1, 99]:
                for at in [stand, [stand[0] + 2, stand[1] - 5, stand[2]]]:
                    ops = [op("extension", barb=True)] if seed % 2 else []
                    ops += [op("handle", barb=True, id=id, loc=loc, option=option)]
                    ops += pulses(0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 4, 5) + [op("stop", k=k) for k in range(6)]
                    add(state(at=at, level=level, seed=seed), ops)
    # The gates by the barcrawl, the rope in use, the card and the scorpions.
    for barcrawl in [(False, False), (True, False), (True, True), (False, True)]:
        for id in [2115, 2116]:
            loc, stand = BARB[id - 2115][2:]
            add(state(at=stand, barcrawl=barcrawl), [op("handle", barb=True, id=id, loc=loc, option="open")])
    for ticks, delay_set in [(100, 99), (100, 101), (100, 102)]:
        add(state(at=[2551, 3554, 0], ticks=ticks, seed=7),
            [op("handle", barb=True, id=2282, loc=[2551, 3550, 0], option="swing-on"), set_(ticks=delay_set),
             op("handle", barb=True, id=2282, loc=[2551, 3550, 0], option="swing-on")])
    add(state(), [op("handle", barb=True, node="item", id=455, option="read")])
    for id in [385, 386, 387, 388]:
        add(state(), [op("handle", barb=True, node="npc", id=id, option="pick-up")])
    add(state(), [op("handle", barb=True, node="npc", id=2282, option="x"), op("handle", barb=True, node="item", id=20211, option="x")])
    # The swim pulse to its end, after a failed log.
    for seed in range(1, 12):
        add(state(at=[2551, 3546, 0], level=1, seed=seed, lifepoints=40),
            [op("extension", barb=True), op("handle", barb=True, id=2294, loc=[2550, 3546, 0], option="walk-across")]
            + pulses(*([0, 1, 2] * 12)) + pulses(3, 4, 5, 3, 4, 5))
    # A whole lap of flags: the walls give 4, 5 and 6.
    add(state(), [op("extension", barb=True)] + [op("setObstacleFlag", index=i) for i in range(6)] + [op("getCourse", barb=True),
                  op("getCourse"), op("getCourse", barb=True)])
    for id, option, loc, stand in BARB:
        add(state(at=stand), [op("destination", barb=True, id=id, loc=loc)])
    add(state(), [op("destination", barb=True, node="npc", id=2282)])
    # The shortcuts: each class's handlers, then every object at each place and level, with its pulses run out.
    for cls, objects, stands in SHORTCUTS:
        add(state(), [op("shortcut_configure", **{"class": cls})])
        for id, option, loc in objects:
            for at in stands:
                for level in [1, 5, 13, 38, 46, 48, 66, 80, 99]:
                    for diary in [False, True] if id in (9322, 9324) else [False]:
                        st = state(at=at, level=level)
                        st["diary"] = diary
                        ops = [op("shortcut_configure", **{"class": cls}), op("shortcut_handle", id=id, loc=loc, option=option)]
                        ops += pulses(0, 1, 0, 1, 2, 0, 1, 2, 3) + [op("stop", k=k) for k in range(4)]
                        add(st, ops)
                add(state(at=at), [op("shortcut_configure", **{"class": cls}), op("shortcut_destination", id=id, loc=loc, option=option)])
        add(state(), [op("shortcut_handle", id=objects[0][0], loc=objects[0][2], option=objects[0][1])])
    # The monkey bars: configured, each at each rotation and side and level, failing and not, with every pulse run out.
    add(state(), [op("shortcut_configure", **{"class": SC + "MonkeyBarShortcut"})])
    for id, loc, rot, at in MONKEY:
        for level in [1, 57, 99]:
            for seed in [1, 2, 3, 5]:
                st = state(at=at, level=level, seed=seed)
                st["rf"] = 1 + seed % 3
                ops = [op("shortcut_configure", **{"class": SC + "MonkeyBarShortcut"}),
                       op("shortcut_handle", id=id, loc=loc, rot=rot, option="swing across")]
                ops += pulses(0, 1, 0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 0) + [op("stop", k=k) for k in range(6)]
                ops += [op("logout", key="monkey-bar"), op("logout", key="agility"), op("logout", key="forcewalk")]
                add(st, ops)
        add(state(at=at), [op("shortcut_configure", **{"class": SC + "MonkeyBarShortcut"}),
                           op("shortcut_destination", id=id, loc=loc, option="swing across")])
    for loc in [[2598, 9489, 0], [2598, 9494, 0], [2599, 9489, 0], [2599, 9494, 0]]:
        for at in [[3119, 9969, 0], [2598, 9494, 0], [1, 1, 0]]:
            add(state(at=at), [op("shortcut_configure", **{"class": SC + "MonkeyBarShortcut"}),
                               op("shortcut_destination", id=2321, loc=loc, option="swing across")])
    # A pipe pulse run again after it finished.
    add(state(at=[2578, 9506, 0], level=99), [op("shortcut_configure", **{"class": SC + "PipeShortcut"}),
                                              op("shortcut_handle", id=2290, loc=[2577, 9506, 0], option="squeeze-through")]
        + pulses(0, 0, 1, 2))
    # The Wilderness course: configure, each obstacle from each side, at each level, failing and not, with its
    # pulses and queued script run out.
    add(state(), [op("configure", wild=True)])
    doors = {"2998,3917,0": 2309, "2998,3931,0": 2308}
    for id, option, loc, stands in WILD:
        for seed in [1, 2, 3, 4]:
            for level in [1, 49, 52, 99]:
                for at in stands:
                    st = state(at=at, level=level, seed=seed, durations={"771": 3, "770": 2})
                    if seed != 4:
                        st["objects"] = doors
                    ops = [op("extension", wild=True)] if seed % 2 else []
                    ops += [op("handle", wild=True, id=id, loc=loc, option=option)]
                    ops += pulses(*([0] * 17)) + pulses(1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 6, 7)
                    ops += [op("script", k=0, stage=stage) for stage in range(7)]
                    ops += [op("stop", k=k) for k in range(8)] + pulses(1, 2, 3, 4, 5, 6, 7)
                    ops += [op("logout", key="agility"), op("logout", key="forcewalk")]
                    add(st, ops)
    # The entrance from the south with the player on the walk's start when the walk begins.
    for seed in range(1, 7):
        for level in [1, 99]:
            st = state(at=[2998, 3916, 0], level=level, seed=seed, durations={"771": 3})
            st["objects"] = doors
            add(st, [op("extension", wild=True), op("handle", wild=True, id=2309, loc=[2998, 3917, 0], option="open"),
                     op("pulse", k=0), set_(at=[2998, 3917, 0])] + pulses(*([0] * 16)) + pulses(1, 2, 3, 1, 2, 3)
                + [op("stop", k=k) for k in range(4)] + [op("logout", key="agility")])
    for id, option, loc, stands in WILD:
        for at in stands:
            add(state(at=at), [op("destination", wild=True, id=id, loc=loc)])
    # The rope in use, and the hit of a fall at each lifepoints.
    for ticks, delay_set in [(100, 99), (100, 101), (100, 102)]:
        add(state(at=[3005, 3953, 0], ticks=ticks, seed=7, level=99),
            [op("handle", wild=True, id=2283, loc=[3005, 3952, 0], option="swing-on"), set_(ticks=delay_set),
             op("handle", wild=True, id=2283, loc=[3005, 3952, 0], option="swing-on")])
    for lifepoints in [1, 10, 50, 99]:
        for seed in range(1, 9):
            add(state(at=[3002, 3960, 0], level=1, seed=seed, lifepoints=lifepoints),
                [op("handle", wild=True, id=37704, loc=[3001, 3960, 0], option="cross")]
                + [op("script", k=0, stage=stage) for stage in range(6)] + pulses(*range(6)))
    # A lap of flags: the pipe's 0, the rope's 1, the stones' 2, the log's 3 and the rock's 4 pay the lap.
    add(state(), [op("extension", wild=True)] + [op("setObstacleFlag", index=i) for i in range(5)]
        + [op("getCourse", wild=True), op("getCourse"), op("getCourse", wild=True)])
    # The second shortcuts: each class's handlers, then every object from each place, at each level, with and
    # without the quests, at each rotation, with its pulses and queued scripts run out.
    for cls, objects, stands, levels, quested in SHORTCUTS2:
        add(state(), [op("shortcut_configure", **{"class": cls})])
        for id, option, loc in objects:
            for at in stands:
                for level in levels:
                    for quests in ([], ["PRIEST_IN_PERIL", "SWAN_SONG"]) if quested else ([],):
                        st = state(at=at, level=level)
                        st["quests"] = quests
                        ops = [op("shortcut_configure", **{"class": cls}),
                               op("shortcut_handle", id=id, loc=loc, option=option, rot=level % 4)]
                        ops += pulses(0, 1, 0, 1, 0, 1, 0, 2, 3) + [op("stop", k=k) for k in range(4)]
                        ops += [op("script", k=0, stage=0), set_(at=loc), op("script", k=0, stage=1)]
                        ops += [op("logout", key="forcewalk")]
                        add(st, ops)
                for rot in range(4):
                    add(state(at=at), [op("shortcut_configure", **{"class": cls}),
                                       op("shortcut_destination", id=id, loc=loc, option=option, rot=rot)])
    # A tunnel at x 2575 sets its object's offset for the next use of the same object.
    add(state(at=[2575, 3107, 0], level=99), [op("shortcut_configure", **{"class": SC + "TunnelShortcut"}),
        op("shortcut_handle", id=9309, loc=[2575, 3110, 0], option="climb-into"),
        op("shortcut_handle", id=9310, loc=[2580, 3110, 0], option="climb-into")] + pulses(*([1] * 6)) + [
        op("shortcut_configure", **{"class": SC + "TunnelShortcut"}),
        op("shortcut_handle", id=9310, loc=[2580, 3110, 0], option="climb-into")] + pulses(*([2] * 6)))
    for diary in [False, True]:
        st = state(at=[2948, 3309, 0], level=99)
        st["diary"] = diary
        add(st, [op("shortcut_configure", **{"class": SC + "TunnelShortcut"}),
                 op("shortcut_handle", id=9309, loc=[2948, 3310, 0], option="climb-into")] + pulses(*([1] * 6)))
    # The rope swing: the rope on the swing near and far, another item, another node.
    add(state(), [op("shortcut_configure", **{"class": SC + "RopeSwing"})])
    for at in [[2511, 3092, 0], [2511, 3093, 0], [2513, 3092, 0], [2514, 3093, 0], [2511, 3092, 1]]:
        for item in [954, 955]:
            for extension in [False, True]:
                ops = [op("shortcut_configure", **{"class": SC + "RopeSwing"})]
                ops += [op("extension", gnome=True)] if extension else []
                ops += [op("shortcut_use", id=2327, loc=[2511, 3090, 0], item=item)] + pulses(0, 1, 0) + [op("stop", k=1)]
                add(state(at=at), ops)
        add(state(at=at), [op("shortcut_configure", **{"class": SC + "RopeSwing"}),
                           op("shortcut_use", id=2327, item=954, **{"with": "npc"}), op("shortcut_use", id=2328, loc=[0, 0, 0], item=954)])
    # StileShortcut and the grapples (InteractionListeners): each class defined, then its handlers on their scenery
    # from each place, with and without the gear and the levels, with the queued scripts run out stage by stage.
    stile = SC + "StileShortcut"
    add(state(), [op("listener_define", **{"class": stile})])
    for id in [993, 19222, 39510, 12345]:
        for rot in range(4):
            for dx, dy in [(-1, 0), (2, 0), (0, -1), (0, 2), (0, 0), (1, 1), (-2, -1), (1, -3)]:
                loc = [2905, 3617, 0] if id == 19222 else [3197, 3277, 0]
                ops = [op("listener_define", **{"class": stile}),
                       op("listener_dest", id=id, loc=loc, option="climb-over", rot=rot),
                       op("listener_on", id=id, loc=loc, option="climb-over", rot=rot)]
                ops += [op("script", k=0, stage=s) for s in range(2)]
                st = state(at=[loc[0] + dx, loc[1] + dy, 0])
                st["cycles"] = {"839": 30 + rot}
                add(st, ops)
    # The stile at Falconry from the north (the end at y 3619 starts the activity) and the south.
    for at in [[2905, 3616, 0], [2905, 3617, 0], [2905, 3620, 0], [2905, 3621, 0], [2905, 3618, 0]]:
        add(state(at=at), [op("listener_define", **{"class": stile}),
                           op("listener_on", id=19222, loc=[2905, 3618 if at[1] in (3617, 3621) else 3617, 0], option="climb-over", rot=1),
                           op("script", k=0, stage=0), op("script", k=0, stage=1)])
    add(state(), [op("listener_on", id=993, loc=[1, 1, 0], option="climb-over", rot=0),
                  op("listener_define", **{"class": stile}), op("listener_on", id=993, loc=[1, 1, 0], option="x", rot=0)])
    G = SC + "grapple."
    GEAR = [[], [9419], [9419, 9181], [9419, 9183], [9419, 9185], [9419, 8880], [9185], [9419, 9174]]
    # Each grapple class: its id and option, where the scenery is, places to stand, the levels it needs and the
    # scenery its getScenery calls ask for.
    GRAPPLES = [
        (G + "AlKharidGrapple", [(17068, "grapple")], [3252, 3179, 0],
         [[3246, 3179, 0], [3247, 3180, 0], [3249, 3179, 0], [3251, 3179, 0], [3259, 3179, 0], [3258, 3178, 0], [3262, 3179, 0], [3240, 3179, 0]],
         {"16": 8, "4": 37, "2": 19}, {"3244,3179,0": 17074, "3260,3178,0": 17074, "3252,3179,0": 17068}),
        (G + "CatherbyGrappleShortcut", [(17042, "grapple")], [2869, 3429, 0],
         [[2866, 3429, 0], [2867, 3430, 0], [2865, 3428, 0], [2864, 3429, 0], [2869, 3430, 0]],
         {"16": 32, "4": 35, "2": 35}, {"2869,3429,0": 17042}),
        (G + "FaladorGrappleNorth", [(17049, "grapple"), (17051, "jump")], [3033, 3389, 0],
         [[3033, 3390, 0], [3029, 3392, 0], [3037, 3390, 0], [3038, 3390, 0], [3033, 3393, 0], [3033, 3389, 0], [3033, 3389, 1]],
         {"16": 11, "4": 19, "2": 37}, {}),
        (G + "FaladorGrappleSouth", [(17050, "grapple"), (17052, "jump")], [3032, 3389, 0],
         [[3032, 3388, 0], [3028, 3386, 0], [3036, 3388, 0], [3037, 3388, 0], [3032, 3385, 0], [3032, 3389, 0], [3032, 3389, 1]],
         {"16": 11, "4": 19, "2": 37}, {}),
        (G + "KaramjaGrapple", [(17074, "grapple")], [2873, 3134, 0],
         [[2874, 3127, 0], [2875, 3128, 0], [2874, 3125, 0], [2874, 3142, 0], [2873, 3141, 0], [2874, 3138, 0], [2874, 3137, 0]],
         {"16": 53, "4": 42, "2": 21}, {"2874,3144,0": 17074, "2873,3125,0": 17074, "2873,3134,0": 17074}),
        (G + "WaterOrbGrapple", [(17062, "grapple")], [2841, 3434, 0],
         [[2841, 3427, 0], [2842, 3428, 0], [2840, 3426, 0], [2843, 3427, 0]],
         {"16": 36, "4": 39, "2": 22}, {"2841,3426,0": 17042, "2841,3434,0": 17062}),
        (G + "YanilleGrapple", [(17047, "grapple"), (17048, "jump")], [2556, 3073, 0],
         [[2556, 3072, 0], [2552, 3070, 0], [2556, 3075, 0], [2560, 3077, 0], [2561, 3072, 0], [2556, 3074, 1], [2556, 3073, 1]],
         {"16": 11, "4": 19, "2": 37}, {}),
    ]
    for cls, handlers, loc, stands, needs, objects in GRAPPLES:
        add(state(), [op("listener_define", **{"class": cls})])
        for id, option in handlers:
            for at in stands:
                for gear in GEAR if option == "grapple" else [[]]:
                    for levels in ([needs] + [{k: v - 1 if k == short else v for k, v in needs.items()} for short in needs]
                                   if gear == [9419, 9185] and option == "grapple" else [needs]):
                        for declared in [objects, {}] if objects and gear == [9419, 9185] else [objects]:
                            for tab in [None, 548] if gear == [9419, 9185] and not objects else [None]:
                                st = state(at=at)
                                st.update(equipped=gear, levels=levels, objects=declared, single_tab=tab)
                                ops = [op("listener_define", **{"class": cls}),
                                       op("listener_on", id=id, loc=loc, option=option, rot=0)]
                                ops += [op("script", k=0, stage=s) for s in range(17)]
                                add(st, ops)
        # An option the class does not register, and its handler used again from the other side.
        add(state(at=stands[0]), [op("listener_define", **{"class": cls}),
                                  op("listener_on", id=handlers[0][0], loc=loc, option="x", rot=0),
                                  op("listener_on", id=1, loc=loc, option=handlers[0][1], rot=0)])
        st = state(at=stands[0])
        st.update(equipped=[9419, 9185], levels=needs, objects=objects)
        add(st, [op("listener_define", **{"class": cls}), op("listener_on", id=handlers[0][0], loc=loc, option="grapple", rot=0),
                 set_(at=stands[-1]), op("listener_on", id=handlers[0][0], loc=loc, option="grapple", rot=0)]
            + [op("script", k=k, stage=s) for k in (0, 1) for s in range(17)])
    # The Agility Pyramid: configure and the zone, each obstacle from its places at each rotation and level, failing
    # and not, with its pulses run out; the top and the way down by the varps; the rolling blocks and the moving
    # blocks through the zone's traps.
    add(state(), [op("configure", pyramid=True), op("zone_configure")])
    for id, option, loc, stands in PYRAMID:
        for at in stands:
            for level in [1, 50, 99] if id not in (16536,) else [29, 30]:
                for rot in [0, 1, 2, 3] if id in ROTATED else [0]:
                    for seed in [1, 2] if level == 50 else [1]:
                        st = state(at=at, level=level, seed=seed, durations={"3068": 2, "761": 3, "760": 2, "3056": 2, "3055": 2})
                        st.update(VARBIT_STATE)
                        ops = [op("extension", pyramid=True)] if seed == 1 else []
                        ops += [op("handle", pyramid=True, id=id, loc=loc, option=option, rot=rot)]
                        ops += pulses(0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 6) + [op("stop", k=k) for k in range(7)] + pulses(4, 5, 6)
                        ops += [op("logout", key="agility"), op("logout", key="forcewalk")]
                        add(st, ops)
        for at in stands + [[loc[0] + 4, loc[1], loc[2]], [loc[0] - 4, loc[1] + 1, loc[2]]]:
            add(state(at=at), [op("destination", pyramid=True, id=id, loc=loc, rot=1)])
    for varp in [0, 505, 515, 520]:
        for top in [False, True]:
            for id in [10851, 10855, 10856]:
                st = state(at=[3043, 4697, 3])
                st.update(VARBIT_STATE)
                st.update(varps={"640": varp}, top=top)
                add(st, [op("handle", pyramid=True, id=id, loc=[3042, 4697, 3], option="x"), op("pulse", k=0), op("pulse", k=0)])
    add(state(at=[3043, 4697, 3]), [op("handle", pyramid=True, id=10851, loc=[3042, 4697, 3], option="x"), op("pulse", k=0)])
    for value in [0, 1, 3, 7]:
        for start in [0, 1, 3]:
            for save in [False, True]:
                st = state()
                st.update(object_varbits={"10869": 1550, "10872": 1551}, start_bits={"1550": start, "1551": 2},
                          varbits={"1550": value % 2, "1551": 1}, varps={"640": 505})
                add(st, [op("add_config", id=10869, value=value, save=save), op("add_config", id=10872, value=value, save=save)])
    for loc in [[3354, 2841, 2], [3354, 2841, 1], [3300, 2841, 2], [3040, 4697, 2], [3040, 4697, 0], [3364, 2833, 3]]:
        add(state(), [op("transform_level", loc=loc)])
    st = state()
    st.update(VARBIT_STATE)
    add(st, [op("zone_enter")])
    # The rolling blocks: each set's tiles, entered from each side, the stone at each rotation, failing and not.
    for block, tiles in BLOCK_SETS:
        for tile in tiles[:2]:
            for dx, dy in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
                for rot in [0, 1, 2, 3]:
                    for level in [1, 99]:
                        for locked in [False, True] if rot == 0 and level == 99 and dx == 1 else [False]:
                            st = state(at=tile, level=level, seed=rot + 1, durations={})
                            st.update(VARBIT_STATE)
                            st.update(objects={",".join(map(str, block)): [10872, rot]}, locked=locked)
                            ops = [op("zone_move", loc=tile, dest=[tile[0] + dx, tile[1] + dy, tile[2]])]
                            ops += pulses(0, 1, 2, 0, 1, 2, 3) + [op("stop", k=k) for k in range(4)] + pulses(3)
                            ops += [op("logout", key="rolling-block"), op("logout", key="forcewalk")]
                            add(st, ops)
    add(state(at=[3360, 2840, 1]), [op("zone_move", loc=[3360, 2840, 1], dest=[3361, 2840, 1])])
    # The moving blocks: made and initialised, ticked at each world tick, the players under them hit, the traps.
    for id, spawn, tiles in MOVING_BLOCKS:
        for at in tiles[:4] + [tiles[5], spawn]:
            for local in [False, True]:
                for ticks in [0, 100]:
                    st = state(at=at, ticks=ticks, durations={})
                    st.update(local=local)
                    ops = [op("block_npc", id=id, loc=spawn), op("zone_move", loc=tiles[0], dest=tiles[1]),
                           op("npc_tick", k=0), op("zone_move", loc=tiles[0], dest=tiles[1])]
                    ops += pulses(0, 1, 0, 0, 0, 0, 2, 3) + [op("check_block", k=0)] + pulses(4, 5)
                    ops += [set_(attributes={"block-move": 103}, ticks=100), op("check_block", k=0), op("npc_tick", k=0),
                            set_(npc_at=[spawn[0] + 2, spawn[1], spawn[2]]), op("check_block", k=0)] + pulses(6, 7)
                    add(st, ops)
    add(state(), [op("block_npc", id=3126, loc=[3366, 2845, 3])])
    # The Brimhaven arena: the course's configure, each obstacle from its places at each rotation and level, failing
    # and not, with and without the Karamja gloves, its pulses run out; the plank's broken charge.
    add(state(), [op("configure", brim=True)])
    run_out = pulses(0, 1, 0, 1, 1, 1, 1, 1, 1, 2, 3, 4, 5, 6, 7, 8) + [op("stop", k=k) for k in range(9)] + pulses(9, 10, 11)
    run_out += [op("logout", key=key) for key in ["brimcourse", "agility", "forcewalk"]]
    for id, option, loc, stands in BRIM:
        for at in stands:
            for level in ([19, 20, 99] if id == 3583 else [1, 50, 99]):
                for rot in range(4):
                    for seed in ([1, 2, 3] if level == 50 else [1]):
                        for glove in ([-1, 1, 2] if level == 99 and rot == 0 else [-1]):
                            for charge in ([1000, 500] if id in (3570, 3571, 3572) and seed == 1 else [1000]):
                                st = state(at=at, level=level, seed=seed, durations={"1119": 2, "1123": 3, "764": 2, "768": 2})
                                st.update(glove=glove, charges={",".join(map(str, loc)): charge})
                                add(st, [op("handle", brim=True, id=id, loc=loc, option=option, rot=rot)] + run_out)
        for at in stands + [[loc[0] + 3, loc[1], loc[2]]]:
            for rot in range(4):
                add(state(at=at), [op("destination", brim=True, id=id, loc=loc, rot=rot)])
    # The arena zone: configure, enter and leave with the tag attributes, the pillars and the climb.
    add(state(), [op("arena_configure")])
    for attrs in [{}, {"brim-tagged": True, "brim-tag": 5, "brim-icon": 3}, {"brim-tagged": False, "brim-tag": 23, "brim-icon": -1}]:
        for rz in [[5], [23], [0]]:
            for configured in [False, True]:
                st = state(at=[2780, 9570, 3])
                st.update(attributes=attrs, rz=rz, icon=2)
                add(st, ([op("arena_configure")] if configured else []) + [op("arena_enter")])
        for logout in [False, True]:
            st = state()
            st.update(attributes=attrs)
            add(st, [op("arena_leave", logout=logout)])
    for id in [3608, 3581, 3610, 3609]:
        for tag in [0, 5, 23, 24]:
            for tagged in [False, True]:
                for count in [0, 1, 4]:
                    for added in [True, False] if count == 1 and not tagged else [True]:
                        for configured in [True, False] if tag == 0 and count == 0 else [True]:
                            st = state(at=[2783, 9560, 3])
                            st.update(attributes={"brim-tag": tag, "brim-tagged": tagged, "brim-tagcount": count}, add=added)
                            ops = ([op("arena_configure")] if configured else [])
                            ops += [op("arena_interact", id=id, loc=[2761 + 11 * (tag // 5 % 5), 9546 + 11 * (tag % 5), 3], rot=0)]
                            add(st, ops)
    add(state(), [op("arena_interact")])
    # The traps: each trap's tiles entered from each side, the saw blades still and turning, failing and not, with
    # the pulses run out; the location update over a trap.
    for at, kind in BRIM_TRAPS:
        for dx, dy in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
            for level in [1, 50, 99]:
                for seed in ([1, 2] if level == 50 else [1]):
                    for locked in [False, True] if dx == 1 and level == 99 else [False]:
                        for active in [False, True] if kind == "blade" else [False]:
                            st = state(at=at, level=level, seed=seed, ticks=3, durations={})
                            st.update(locked=locked, rz=[1], objects=TRAP_OBJECTS, active=active)
                            ops = [op("arena_configure")]
                            if active:
                                ops += [op("pulse", k=0)]
                            ops += [op("arena_move", loc=at, dest=[at[0] + dx, at[1] + dy, at[2]])]
                            ops += pulses(1, 2, 1, 1, 1, 1, 3, 4) + [op("stop", k=k) for k in range(1, 5)] + pulses(5)
                            ops += [op("logout", key=k) for k in ["floor-spikes", "spin-blades", "blade-trap", "dart-trap", "pressure-pad", "agility", "forcewalk"]]
                            add(st, ops)
        for moving in [False, True]:
            st = state(at=at, level=99, durations={})
            st.update(moving=moving, facing="EAST", objects=TRAP_OBJECTS)
            add(st, [op("arena_configure"), op("arena_update")])
    for locked in [False, True]:
        st = state(at=[2780, 9570, 3])
        st.update(locked=locked)
        add(st, [op("arena_configure"), op("arena_update"), op("arena_move", loc=[2780, 9570, 3], dest=[2781, 9570, 3])])
    st = state(at=[2800, 9568, 3])
    add(st, [op("arena_move", loc=[2800, 9568, 3], dest=[2801, 9568, 3])])
    # The arena's pulse: the region asleep, the dispensers and the planks every hundred ticks, the saw blades every
    # third tick.
    for active in [False, True]:
        for ticks in [99, 100, 102, 300, 301]:
            for planes in [[], [3]]:
                for objects in [PLANK_OBJECTS, {}] if ticks == 300 else [PLANK_OBJECTS]:
                    for rz in [[0, 2, 1], [1, 0, 2, 2], [2, 1]]:
                        st = state(ticks=ticks)
                        st.update(active=active, planes=planes, objects=objects, rz=rz)
                        add(st, [op("arena_configure"), op("pulse", k=0), set_(ticks=ticks + 3), op("pulse", k=0), op("pulse", k=0)])
    # The ticket exchange: every button with each count of tickets, the gloves and the removal refused.
    add(state(), [op("ticket_configure")])
    for button in [21, 22, 23, 24, 25, 8, 9, 10, 1]:
        for tickets in [0, 1, 3, 10, 25, 100, 800, 1000]:
            for glove in [-1, 0, 1, 2]:
                for removed in [True, False] if glove == -1 else [True]:
                    st = state()
                    st.update(tickets=tickets, glove=glove, remove=removed, names=NAMES)
                    add(st, [op("ticket_handle", button=button)])
    werewolf(add)
    brimhaven_dungeon(add)
    yanille_dungeon(add)
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


WW = "content.region.morytania.werewolfagility.AgilityCourse"
SB = "content.region.morytania.werewolfagility.SkullballCourse"
SBB = "content.region.morytania.werewolfagility.SkullballBehavior"
STONES = [[3538, 9873, 0], [3538, 9875, 0], [3538, 9877, 0], [3540, 9877, 0], [3540, 9879, 0], [3540, 9881, 0], [3540, 9882, 0]]
# NPCs around the course: the trainers (1663 the agility trainer, 1661 the boss, 1662 the skullball trainer) and others,
# at distances that the comparator's truncation ranks as equal.
LOCALS = [[1665, 3543, 3463, 0], [1663, 3541, 9902, 0], [1663, 3530, 9909, 0], [1661, 3538, 9870, 0],
          [1662, 3560, 9880, 0], [1662, 3561, 9880, 0], [1659, 3555, 9871, 0]]
GOALS = [[3555, 9870], [3556, 9883], [3558, 9891], [3557, 9900], [3558, 9906], [3563, 9911], [3575, 9905], [3574, 9888],
         [3575, 9878], [3568, 9864], [3563, 9866]]


def werewolf(add):
    """The werewolf agility course (AgilityCourse.kt) and the skullball course (SkullballCourse.kt)."""
    def ww(level=60, at=(3543, 3462, 0), **more):
        st = state(at=at, level=level)
        st.update(tlrSeed=7, durations={"1605": 4}, **more)
        return st
    define = [op("listener_define", **{"class": WW})]
    add(ww(), define)
    add(ww(), define + [op("listener_overrides")])
    add(ww(), define + [op("listener_define", **{"class": WW}), op("listener_overrides")])
    # The trapdoor and the ladder, with and without the ring (either kind).
    for equipped in [[], [4202], [6465], [4202, 6465]]:
        add(ww(equipped=equipped), define + [op("listener_on", id=5132, loc=[3543, 3462, 0], option="climb-down", rot=0)])
    for oid, option in [(5131, "open"), (5132, "close"), (5130, "climb-up"), (5131, "climb-down"), (5130, "x")]:
        add(ww(), define + [op("listener_on", id=oid, loc=[3543, 3462, 0], option=option, rot=1)])
    add(ww(), [op("listener_on", id=5131, loc=[3543, 3462, 0], option="open", rot=0)])
    # The stepping stones: each stone (the first has no stone before it), a stone not in the list, the level, the
    # stick held, the boss there or not.
    for i, stone in enumerate(STONES + [[3539, 9873, 0]]):
        for level in [59, 60]:
            add(ww(level=level, at=STONES[max(i - 1, 0)]),
                define + [op("listener_overrides"), op("listener_dest", id=35996, loc=stone, option="jump-to", rot=0),
                          op("listener_on", id=35996, loc=stone, option="jump-to", rot=0)])
    for held in [0, 1]:
        for locals_ in [[], LOCALS, LOCALS[:3], [[1661, 3540, 9870, 0], [1661, 3530, 9880, 0]]]:
            for seed in [7, 11]:
                st = ww(at=STONES[0], held={"4179": held}, locals=locals_)
                st["tlrSeed"] = seed
                add(st, define + [op("listener_on", id=35996, loc=STONES[1], option="jump-to", rot=0)])
    # The hurdles, the pipe and the skull slope: from either side, at each level.
    for oid, option, loc, stands in [(5133, "jump", [3538, 9893, 0], [[3538, 9892, 0], [3538, 9893, 0], [3538, 9895, 0]]),
                                     (5134, "jump", [3539, 9893, 0], [[3539, 9892, 0]]),
                                     (5135, "jump", [3540, 9893, 0], [[3540, 9894, 0]]),
                                     (5152, "squeeze-through", [3540, 9899, 0], [[3540, 9898, 0], [3540, 9899, 0], [3540, 9900, 0]]),
                                     (5136, "climb-up", [3533, 9910, 0], [[3534, 9910, 0], [3533, 9910, 0], [3532, 9910, 0]])]:
        for at in stands:
            for level in [59, 60, 99]:
                for locals_ in [LOCALS, []] if level == 60 else [LOCALS]:
                    add(ww(level=level, at=at, locals=locals_), define + [op("listener_on", id=oid, loc=loc, option=option, rot=0)])
    for seed in range(1, 9):
        st = ww(at=[3540, 9898, 0], locals=LOCALS)
        st["tlrSeed"] = seed
        add(st, define + [op("listener_on", id=5152, loc=[3540, 9899, 0], option="squeeze-through", rot=0)])
    # The zip line: the level, the never-fail rule (Agility and Strength 80, 2 kg or less), each success chance band,
    # the roll on either side of it, and every stage of the queued script.
    zip_ops = define + [op("listener_on", id=5139, loc=[3528, 9911, 0], option="teeth-grip", rot=0)] + \
        [op("script", k=0, stage=s) for s in range(5)]
    for oid in [5139, 5140, 5141]:
        add(ww(level=59, at=[3528, 9910, 0]), define + [op("listener_on", id=oid, loc=[3528, 9911, 0], option="teeth-grip", rot=0)])
    for levels in [{"16": 80, "2": 80}, {"16": 80, "2": 79}, {"16": 79, "2": 99}, {"16": 60, "2": 1}, {"16": 99, "2": 99}]:
        for weight in [-3.5, 0.0, 2.0, 2.5, 30.0, 79.9, 80.0, 120.0]:
            for rd in [[0.0], [5.0], [19.99], [25.0], [39.0], [45.0], [60.0], [99.99]]:
                for seed in [7, 3] if rd == [99.99] else [7]:
                    st = ww(level=60, at=[3528, 9910, 0], levels=levels, weight=weight, rd=rd, locals=LOCALS)
                    st["tlrSeed"] = seed
                    add(st, zip_ops)
    for count, seed in [(40, 1), (75, 2), (140, 3)]:
        crowd = [[1600 + (i * 7) % 13, 3527 + ((i * 37) % 41) - 20, 9909 + ((i * 53) % 29) - 14, 0] for i in range(count)]
        add(ww(at=[3528, 9910, 0], levels={"16": 99, "2": 99}, locals=crowd, rd=[seed]),
            define + [op("listener_on", id=5139, loc=[3528, 9911, 0], option="teeth-grip", rot=0)])
    add(ww(at=[3528, 9910, 0]), define + [op("area_borders", **{"class": WW})])
    for logout in [False, True]:
        add(ww(at=[3528, 9890, 0]), [op("area_leave", logout=logout, **{"class": WW})])

    # The skullball course: the goal areas and the region, the ball made once, cleared, and the four NPC options.
    def sb(at=(3554, 9862, 0), **more):
        st = state(at=at, level=60)
        st.update(tlrSeed=5, durations={"1605": 4}, **more)
        return st
    add(sb(), [op("area_borders", **{"class": SB}), op("area_borders", **{"class": SBB})])
    for seed in range(1, 6):
        st = sb()
        st["tlrSeed"] = seed
        add(st, [op("skull_start"), op("skull_start")])
    add(sb(), [op("skull_clear")])
    add(sb(), [op("skull_start"), op("skull_clear"), op("skull_clear"), op("skull_start")])
    add(sb(store={"skullball-currentgoal": 3}), [op("skull_start"), op("skull_started", ago=1500), op("skull_clear")])
    # Kicks: each strength, from each side, against walls and into the goals; another player's ball.
    kicks = [("tap", 1), ("kick", 4), ("shoot", 9), ("show-goal", 0), ("x", 0)]
    blocked_sets = [[], ["3554,9866,0"], ["3554,9864,0", "3554,9861,0"], ["3555,9864,0"]]
    for option, _ in kicks:
        for at in [[3554, 9861, 0], [3554, 9863, 0], [3553, 9862, 0], [3555, 9862, 0], [3553, 9861, 0]]:
            for blocked in blocked_sets if option in ("kick", "shoot") else [[]]:
                objects = {",".join(map(str, g)) + ",0": 5146 for g in GOALS[:10]}
                objects["3554,9865,0"] = 5146
                st = sb(at=at, blocked=blocked, objects=objects)
                add(st, [op("skull_start"), op("npc_place", k=0, loc=[3554, 9862, 0]), op("skull_define"),
                         op("listener_on", type="NPC", id=1659, npc=0, option=option)])
    for username in ["p", "q"]:
        st = sb(username=username, locals=[[1659, 3554, 9862, 0]])
        add(st, [op("skull_define"), op("listener_on", type="NPC", id=1659, npc=0, option="kick"),
                 op("skull_show", entity=0)])
    # The final goal tunnel: a kick that reaches it stops there.
    for blocked in [[], ["3563,9868,0"], ["3563,9862,0"]]:
        st = sb(at=[3563, 9872, 0], blocked=blocked)
        add(st, [op("skull_start"), op("npc_place", k=0, loc=[3563, 9871, 0]), op("skull_define"),
                 op("listener_on", type="NPC", id=1659, npc=0, option="shoot")])
    # show-goal at each goal number.
    for goal in [0, 4, 5, 9, 10, 11]:
        st = sb(store={"skullball-currentgoal": goal}, objects={",".join(map(str, g)) + ",0": 5146 for g in GOALS[:10]})
        add(st, [op("skull_start"), op("skull_show", entity=0)])
    st = sb(store={"skullball-currentgoal": 3})
    add(st, [op("skull_start"), op("skull_show", entity=0)])
    # A ball leaving a goal tile: the goal beside it (each side), the right goal or another, the first goal's timer,
    # the hint at the next goal, the trainers' cheer; the ball of nobody; the player leaving.
    for g, goal in enumerate(GOALS[:10]):
        for current in sorted({g, max(g - 1, 0), 9}):
            for side in [(1, 0), (0, 1), (-1, 0), (0, -1)] if g in (0, 9) else [(0, 1)]:
                ball = [goal[0] - side[0], goal[1] - side[1], 0]
                objects = {",".join(map(str, x)) + ",0": 5146 for x in GOALS[:10]}
                st = sb(at=[3560, 9880, 0], store={"skullball-currentgoal": current}, objects=objects, locals=LOCALS)
                b = len(LOCALS)
                add(st, [op("skull_start"), op("npc_place", k=b, loc=ball), op("area_leave", entity=b, **{"class": SB})])
    objects = {"3556,9870,0": 5146}
    add(sb(objects=objects), [op("skull_start"), op("npc_place", k=0, loc=[3555, 9870, 0]), op("area_leave", entity=0, **{"class": SB})])
    add(sb(objects={"3555,9870,0": 5145}), [op("skull_start"), op("npc_place", k=0, loc=[3554, 9870, 0]), op("area_leave", entity=0, **{"class": SB})])
    add(sb(locals=[[1659, 3554, 9870, 0]], objects={"3555,9870,0": 5146}), [op("area_leave", entity=0, **{"class": SB})])
    add(sb(store={"skullball-currentgoal": 0}, objects={"3555,9870,0": 5146}),
        [op("skull_start"), op("skull_started", ago=9500), op("npc_place", k=0, loc=[3554, 9870, 0]), op("area_leave", entity=0, **{"class": SB})])
    for logout in [False, True]:
        add(sb(), [op("skull_start"), op("area_leave", entity="p", logout=logout, **{"class": SBB}),
                   op("area_leave", entity="p", logout=logout, **{"class": SBB})])
    add(sb(), [op("area_leave", entity="p", **{"class": SB})])
    # The ball's tick: away from the tunnel, in it without every goal, in it with all ten (each sex, each time band),
    # the eight-minute expiry, and the finish's queued script.
    for goal in [0, 9, 10]:
        for male in [True, False]:
            for ago in [None, 500, 65500, 239500, 241500, 300500, 2490500, 2500500]:
                if goal != 10 and ago not in (None, 500):
                    continue
                st = sb(store={"skullball-currentgoal": goal}, male=male, locals=LOCALS)
                b = len(LOCALS)
                ops = [op("skull_start"), op("skull_tick", entity=b), op("npc_place", k=b, loc=[3563, 9866, 0])]
                if ago is not None:
                    ops.append(op("skull_started", ago=ago))
                ops += [op("skull_tick", entity=b), op("skull_tick", entity=b), op("script", k=0, stage=0),
                        op("script", k=0, stage=1), op("script", k=0, stage=2)]
                add(st, ops)
    for value in [799, 800, 801]:
        add(sb(store={"skullball-currentgoal": 2}),
            [op("skull_start"), op("skull_clear_time", value=value), op("skull_tick", entity=0), op("skull_tick", entity=0),
             op("skull_removal", entity=0), op("skull_tick", entity=0)])
    add(sb(locals=[[1659, 3563, 9866, 0]]), [op("skull_tick", entity=0)])
    for ago in [None, 500, 59500, 60500, 239500, 242500, 3000500]:
        ops = [] if ago is None else [op("skull_started", ago=ago)]
        add(sb(), ops + [op("calc")])


BD = "content.region.karamja.brimhaven.handlers.BrimhavenDungeonListeners"


def brimhaven_dungeon(add):
    """BrimhavenDungeonListeners and BrimhavenUtils: every registration, each lambda on either side of its checks, the
    stepping stones' and the vines' pulses to their ends, the stones' stop and logout listener."""
    def bd(at=(2745, 3153, 0), level=50, **more):
        st = state(at=at, level=level)
        st.update(**more)
        return st
    define = [op("listener_define", **{"class": BD})]
    add(bd(), define)
    # The entrance: paid or not, the Karamja diary complete or not, the fee used up by a first entry.
    for paid in [None, True, False]:
        for diary in [False, True]:
            st = bd(diary_all=diary)
            if paid is not None:
                st["store"] = {"saniboch:paid": paid}
            add(st, define + [op("listener_on", id=5083, loc=[2743, 3153, 0], option="enter", rot=0)] * 2)
    add(bd(), define + [op("listener_on", id=5083, loc=[2743, 3153, 0], option="x", rot=0)])
    add(bd(at=(2713, 9564, 0)), define + [op("listener_on", id=5084, loc=[2713, 9563, 0], option="leave", rot=0)])
    # The stairs, by either option, and a stair id with no case.
    for oid in [5094, 5096, 5097, 5098]:
        for option in ["walk-up", "walk-down"]:
            add(bd(at=(2643, 9593, 0)), define + [op("listener_on", id=oid, loc=[2643, 9594, 0], option=option, rot=0)])
    # Saniboch's "pay" (his dialogue at stage 10).
    add(bd(locals=[[1595, 2745, 3151, 0]]), define + [op("listener_on", type="NPC", id=1595, npc=0, option="pay")])
    # The stepping stones: the level, then the stone in each direction from the player, the pulse to its end, its
    # stop and the logout listener.
    stones = [op("pulse", k=1) for _ in range(8)]
    for oid in [5110, 5111]:
        for level in [11, 12]:
            add(bd(at=(2649, 9562, 0), level=level),
                define + [op("listener_on", id=oid, loc=[2649, 9561, 0], option="jump-from", rot=0)])
    for stone in [[2649, 9563, 0], [2649, 9561, 0], [2650, 9562, 0], [2648, 9562, 0], [2650, 9563, 0],
                  [2648, 9561, 0], [2649, 9562, 0]]:
        add(bd(at=(2649, 9562, 0), level=12),
            define + [op("listener_on", id=5110, loc=stone, option="jump-from", rot=0)] + stones
            + [op("stop", k=1), op("logout", key="steppingstone")])
    add(bd(at=(2649, 9562, 0), level=99),
        define + [op("listener_on", id=5111, loc=[2649, 9563, 0], option="jump-from", rot=0),
                  op("logout", key="steppingstone"), op("stop", k=1), op("logout", key="steppingstone")])
    # The vines: each vine's level on either side, no axe, then the chop from each side at each rotation.
    for oid in [5103, 5104, 5105, 5106, 5107]:
        need = 10 + (oid - 5103) * 6
        for level in [need - 1, need]:
            for hatchet in [None, 879]:
                st = bd(at=(2689, 9563, 0), level=level)
                if hatchet is not None:
                    st["hatchet"] = hatchet
                add(st, define + [op("listener_on", id=oid, loc=[2689, 9564, 0], option="chop-down", rot=0)])
    for rot in [0, 1, 2, 3]:
        for at in [(2689, 9563, 0), (2689, 9565, 0), (2688, 9564, 0), (2690, 9564, 0)]:
            add(bd(at=at, level=99, hatchet=2846),
                define + [op("listener_on", id=5105, loc=[2689, 9564, 0], option="chop-down", rot=rot),
                          op("pulse", k=0)])
    # The logs: the level, from the log's start and from elsewhere (the walk's approach).
    for oid, start in [(5088, [2682, 9506, 0]), (5090, [2687, 9506, 0])]:
        for level in [29, 30]:
            for at in [start, [2680, 9500, 0]]:
                add(bd(at=at, level=level, queue=5),
                    define + [op("listener_on", id=oid, loc=start, option="walk-across", rot=0)])


YA = "content.region.kandarin.yanille.handlers.YanilleAgilityDungeonListeners"


def yanille_dungeon(add):
    """YanilleAgilityDungeonListeners: its zone's configure, every registration, the ladders, the rubble at either level,
    the balancing ledges from either side (passed and failed, the failure's pulse and the walk's end) and the sinister
    chest locked, full, refused and opened, then searched and shut. SalarinTwistedNPC is compiled, not driven."""
    define = [op("listener_define", **{"class": YA})]
    add(state(at=(2620, 9496, 0)), define)
    for oid, option, loc in [(1728, "climb-down", [2620, 9497, 0]), (1729, "climb-up", [2620, 9562, 0]),
                             (2316, "climb-up", [2578, 9585, 0]), (1728, "climb-up", [2620, 9497, 0])]:
        add(state(at=(2620, 9496, 0)), define + [op("listener_on", id=oid, loc=loc, option=option, rot=2)])
    for oid, loc in [(2317, [2616, 9572, 0]), (2318, [2615, 9504, 0])]:
        for option in ["climb-up", "climb-down"]:
            for level in [66, 67]:
                add(state(at=(2616, 9571, 0), level=level),
                    define + [op("listener_on", id=oid, loc=loc, option=option, rot=2)])
    # The ledges: below the level, then from the south (y 9512) and the north at the level (passing and failing by
    # the case's seed), with the failure's pulse and the walk's pulse run.
    for oid, loc, at in [(2303, [2580, 9513, 0], (2580, 9512, 0)), (35969, [2580, 9519, 0], (2580, 9520, 0))]:
        add(state(at=at, level=39), define + [op("listener_on", id=oid, loc=loc, option="walk-across", rot=2)])
        for level in [40, 41, 99]:
            for seed in [1, 2, 3, 4, 5, 6]:
                for rf in [1, 3]:
                    st = state(at=at, level=level, seed=seed, queue=7)
                    st["rf"] = rf
                    add(st, define + [op("listener_on", id=oid, loc=loc, option="walk-across", rot=2),
                                      op("pulse", k=0), op("pulse", k=1), op("pulse", k=2)])
        # Away from the ledge: the walk's approach first.
        add(state(at=(2575, 9510, 0), level=99, seed=2),
            define + [op("listener_on", id=oid, loc=loc, option="walk-across", rot=2)])
    # The sinister chest: no key, a full pack, the key not removed, then opened (and the empty chest).
    chest = [op("listener_on", id=377, loc=[2561, 9507, 0], option="open", rot=1)]
    for tickets, free, remove in [(0, 28, True), (1, 0, True), (1, 1, False), (1, 1, True), (2, 28, True)]:
        st = state(at=(2562, 9507, 0))
        st.update(tickets=tickets, free=free, remove=remove)
        add(st, define + chest)
    for option in ["search", "shut", "open"]:
        add(state(at=(2562, 9507, 0)), define + [op("listener_on", id=378, loc=[2561, 9507, 0], option=option, rot=1)])
