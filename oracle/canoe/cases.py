"""Designed corpus for CanoeListener: the station options, their scripts, the two interfaces and the two pulses."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


# A tile in each station's region (CanoeStationLocations order) and one in no station's region.
STATIONS = [[3241, 3235, 0], [3202, 3341, 0], [3110, 3409, 0], [3130, 3508, 0], [3142, 3795, 0]]
NOWHERE = [2000, 2000, 0]
VARBITS = [1839, 1840, 1841, 1842, 0]
TREE, FALLEN, SHAPED, FLOATING = 12144, 12146, 12147, 12155
STATION_IDS = list(range(12144, 12163))
AXES = ["BRONZE_AXE", "IRON_AXE", "STEEL_AXE", "BLACK_AXE", "MITHRIL_AXE", "ADAMANT_AXE", "RUNE_AXE",
        "DRAGON_AXE", "INFERNO_ADZE", "HATCHET_CLASS1", "HATCHET_CLASS5"]
TRAVEL = [9890, 9889, 9888, 9887, 9906, 9893, 9892, 9891, 9904, 9905, 9895, 9894, 9901, 9902, 9903, 9896,
          9897, 9898, 9899, 9900]
DURATIONS = {"879": 3, "877": 3, "2846": 2, "867": 4, "3304": 4, "3301": 2, "170": 2,
             **{str(a): 4 for a in TRAVEL}}


def o(op, **kw):
    return dict(op=op, **kw)


INIT = o("init")


def state(at=None, static=99, dynamic=None, boost=0, hatchet="BRONZE_AXE", config=None, attrs=None,
          familiar=False, durations=None, seed=1):
    levels = {"static": {"8": static}, "dynamic": {"8": static if dynamic is None else dynamic}, "boost": {"8": boost}}
    s = dict(at=list(at or STATIONS[0]), levels=levels, attrs=dict(attrs or {}), familiar=familiar,
             durations=DURATIONS if durations is None else durations, tlrSeed=seed)
    if hatchet is not None:
        s["hatchet"] = hatchet
    if config is not None:
        s["config_files"] = {str(k): v for k, v in config.items()}
    return s


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("init", [INIT])
    # Unregistered keys: another id, an option the class does not name, an interface it does not listen to.
    case("unregistered", [INIT, o("handle", id=12143, option="chop-down", at=STATIONS[0]),
                          o("handle", id=TREE, option="cut", at=STATIONS[0]),
                          o("dest", id=TREE, option="paddle log", at=STATIONS[0]),
                          o("iface.open", id=758), o("iface.button", id=758, opcode=155, button=1),
                          o("script", k=0, stage=0), o("pulse", k=0)])

    # The destination overrides at every station and outside them.
    for n, at in enumerate(STATIONS + [NOWHERE]):
        ops = [INIT]
        for option in ["chop-down", "shape-canoe", "float canoe", "float log", "float waka"]:
            for sid in [TREE, 12150, 12162]:
                ops.append(o("dest", id=sid, option=option, at=at))
        case(f"dest-{n}", ops)

    # Chop-down: no axe, below level 12, at level, each station (and none), with and without a configFile, the script
    # run through each stage and past them.
    script = [o("script", k=0, stage=s) for s in range(4)]
    for n, at in enumerate(STATIONS + [NOWHERE]):
        for static in [11, 12, 99]:
            for hatchet in [None, "BRONZE_AXE", "DRAGON_AXE"]:
                config = {TREE: VARBITS[n] if n < 4 else 1839}
                case(f"chop-{n}-{static}-{hatchet}", [INIT, o("handle", id=TREE, option="chop-down", at=at)] + script,
                     at=at, static=static, hatchet=hatchet, config=config)
    for hatchet in AXES:
        case(f"chop-axe-{hatchet}", [INIT, o("handle", id=TREE, option="chop-down", at=STATIONS[1])] + script,
             at=STATIONS[1], hatchet=hatchet, config={TREE: 1840})
    case("chop-no-config", [INIT, o("handle", id=TREE, option="chop-down", at=STATIONS[0])] + script,
         config={12145: 1839})
    case("chop-other-child", [INIT, o("handle", id=12158, option="chop-down", at=STATIONS[2])] + script,
         at=STATIONS[2], config={12158: 1841}, durations={})

    # Shape-canoe at each station and outside them, then the interface's onOpen at the Woodcutting levels around each
    # canoe's.
    for n, at in enumerate(STATIONS + [NOWHERE]):
        case(f"shape-{n}", [INIT, o("handle", id=FALLEN, option="shape-canoe", at=at), o("iface.open", id=52)], at=at)
    for static in [1, 11, 12, 26, 27, 41, 42, 56, 57, 99]:
        case(f"shape-open-{static}", [INIT, o("iface.open", id=52)], static=static)

    # The shaping buttons: each canoe and an unknown button, no axe, each axe, the success roll over seeds, levels and
    # familiar boosts, the pulse run until it succeeds.
    pulses = [o("pulse", k=0) for _ in range(8)]
    for button in [30, 31, 32, 33, 29, 34]:
        for hatchet in [None, "BRONZE_AXE", "BLACK_AXE"]:
            case(f"button-{button}-{hatchet}", [INIT, o("iface.button", id=52, opcode=155, button=button)] + pulses,
                 hatchet=hatchet, attrs={"canoeStationVarbit": 1841}, static=60, dynamic=60)
    for hatchet in AXES:
        for button in [30, 33]:
            for seed in [1, 7]:
                case(f"shape-roll-{hatchet}-{button}-{seed}",
                     [INIT, o("iface.button", id=52, opcode=155, button=button)] + pulses,
                     hatchet=hatchet, seed=seed, static=57, dynamic=57)
    for dynamic in [1, 12, 30, 57, 99, 120]:
        for boost in [0, 3]:
            for seed in [2, 3, 4]:
                case(f"shape-level-{dynamic}-{boost}-{seed}",
                     [INIT, o("iface.button", id=52, opcode=155, button=32)] + pulses,
                     dynamic=dynamic, boost=boost, seed=seed, hatchet="RUNE_AXE")
    # The whole build: shape, open, choose, then the default station varbit when no shape-canoe ran.
    case("shape-flow", [INIT, o("handle", id=FALLEN, option="shape-canoe", at=STATIONS[3]), o("iface.open", id=52),
                        o("iface.button", id=52, opcode=155, button=31)] + pulses, at=STATIONS[3], seed=5)

    # Float: each canoe at each station, an unknown canoe, the script's stages.
    for n, at in enumerate(STATIONS + [NOWHERE]):
        for selected in [0, 1, 2, 3, -1, 4]:
            for option in ["float canoe", "float log"]:
                case(f"float-{n}-{selected}-{option}",
                     [INIT, o("handle", id=SHAPED, option=option, at=at)] + script,
                     at=at, attrs={"canoeSelected": selected})
    case("float-unset", [INIT, o("handle", id=12150, option="float waka", at=STATIONS[0])] + script)

    # Paddle, then the station map's onOpen for each canoe at each station (and outside them).
    for n, at in enumerate(STATIONS + [NOWHERE]):
        for selected in [0, 1, 2, 3, 5]:
            case(f"map-{n}-{selected}",
                 [INIT, o("handle", id=FLOATING, option="paddle log", at=at), o("iface.open", id=53)],
                 at=at, attrs={"canoeSelected": selected})
    case("map-moved", [INIT, o("handle", id=FLOATING, option="paddle canoe", at=STATIONS[0]),
                       o("move", at=STATIONS[2]), o("iface.open", id=53)], attrs={"canoeSelected": 1})

    # The map's buttons: every destination from every origin (and an unknown button), with a follower, the ride run
    # tick by tick past its end, with declared durations, the defaults and a fade of no ticks.
    ride = [o("pulse", k=0) for _ in range(12)]
    for n, at in enumerate(STATIONS + [NOWHERE]):
        for button in [47, 48, 3, 6, 49, 50]:
            case(f"travel-{n}-{button}", [INIT, o("iface.button", id=53, opcode=155, button=button)] + ride, at=at)
    case("travel-familiar", [INIT, o("iface.button", id=53, opcode=155, button=48)] + ride, familiar=True)
    case("travel-defaults", [INIT, o("iface.button", id=53, opcode=155, button=6)] + ride,
         at=STATIONS[2], durations={})
    case("travel-no-fade", [INIT, o("iface.button", id=53, opcode=155, button=49)] + ride,
         at=STATIONS[3], durations={"9896": 3, "170": 0})
    case("travel-zero", [INIT, o("iface.button", id=53, opcode=155, button=47)] + ride,
         durations={"0": 0, "170": 1})
    return cases
