"""Designed corpus for AncientCavern: the whirlpool's handler and destination, the warning file, the log ride, the skeleton piles and their pulses."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


WHIRLPOOL = 25274
LOG = 25216
PILE = 25362
WHIRL_AT = [2512, 3515, 0]
SHORE = [2512, 3516, 0]
LOG_AT = [1770, 5365, 1]
PILE_AT = [1780, 5370, 1]
PYRE = "/save:barbtraining:pyreship"
WARNED = "/save:barbtraining:whirlpool"


def o(op, **kw):
    return dict(op=op, **kw)


INIT = o("init")


def pulses(k, n):
    return [o("pulse", k=k) for _ in range(n)]


def state(at=SHORE, hp=99, familiar=False, free=28, attrs=None, seed=1, npc_active=True):
    return dict(at=list(at), hp=hp, familiar=familiar, free=free, attrs=dict(attrs or {}), seed=seed,
                npc_active=npc_active)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("init", [INIT])
    case("before-init", [o("dive", id=WHIRLPOOL, at=WHIRL_AT, option="dive in"), o("pulse", k=0)])

    # The destination: MovementPulse passes the mover first, so the player's x decides.
    for x in [2400, 2510, 2511, 2512, 2513, 2600]:
        for wx in [2511, 2512]:
            case(f"dest-{x}-{wx}", [INIT, o("dest", id=WHIRLPOOL, at=[wx, 3515, 0])], at=[x, 3516, 0])

    # The dive: a follower, the warning (pyre started, not warned), the cavern and the river bank, every tick.
    dive = o("dive", id=WHIRLPOOL, at=WHIRL_AT, option="dive in")
    case("dive-follower", [INIT, dive], familiar=True)
    case("dive-follower-pyre", [INIT, dive], familiar=True, attrs={PYRE: 1})
    for pyre in [0, 1, 2, 3, -1]:
        for warned in [False, True]:
            for hp in [1, 8, 9, 10, 50, 99, 0]:
                if pyre in (2, 3, -1) and hp not in (99,):
                    continue
                attrs = {PYRE: pyre, WARNED: warned}
                case(f"dive-pyre{pyre}-warned{int(warned)}-hp{hp}", [INIT, dive] + pulses(0, 10), attrs=attrs, hp=hp)
    case("dive-no-attrs", [INIT, dive] + pulses(0, 10))
    case("dive-north", [INIT, dive] + pulses(0, 9), at=[2400, 3600, 0])
    case("dive-high-plane", [INIT, dive] + pulses(0, 9), at=[2512, 3516, 3])

    # The warning file: lines, options, then yes (the attribute, end, the dive again) or no, or another button.
    for button in [1, 2, 3]:
        case(f"warning-{button}", [INIT, dive, o("file", button=0), o("file", button=0), o("file", button=button)]
             + pulses(0, 9), attrs={PYRE: 1})
    case("warning-yes-follower", [INIT, dive, o("file", button=0), o("file", button=0),
                                  o("set", state=dict(familiar=True)), o("file", button=1)], attrs={PYRE: 1})
    case("warning-after-end", [INIT, dive, o("file", button=0), o("file", button=0), o("file", button=2),
                               o("file", button=1)], attrs={PYRE: 1})

    # The zone's interact: other ids, the log ride (with its close event) and the skeleton piles.
    for other in [0, 25217, 25361, 25363, WHIRLPOOL]:
        case(f"interact-other-{other}", [INIT, o("interact", id=other, at=PILE_AT, option="search")])
    log = o("interact", id=LOG, at=LOG_AT, option="ride")
    case("log", [INIT, log] + pulses(0, 16))
    case("log-close-event", [INIT, log, o("close_overlay_event")] + pulses(0, 2) + [o("close_overlay_event")]
         + pulses(0, 13) + [o("close_overlay_event")])
    case("log-can-close-set", [INIT, log] + pulses(0, 3) + [o("close_overlay_event")], attrs={"canClose": True})
    case("log-twice", [INIT, log, log] + pulses(0, 3) + pulses(1, 3))
    pile = o("interact", id=PILE, at=PILE_AT, option="search")
    for seed in range(1, 41):
        for free in [28, 1, 0]:
            if free != 28 and seed > 12:
                continue
            case(f"pile-{seed}-free{free}", [INIT, pile, o("pulse", k=0)], seed=seed * 104729, free=free)
    # The skeleton's pulse after 200 ticks: the spawn still about or gone.
    for active in [True, False]:
        for seed in range(1, 9):
            case(f"pile-pulse-{int(active)}-{seed}", [INIT, pile, pile, pile, o("pulse", k=0), o("pulse", k=1)],
                 seed=seed * 7919, npc_active=active)
    return cases
