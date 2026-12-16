"""Designed RockCrabNPC corpus: each case a declared state and a list of operations."""

ROCKS = [1266, 1268, 2453, 2890]
SHORE = (2706, 3718, 0)


def mob(name, at=SHORE):
    return dict(name=name, at=list(at) if at is not None else None)


def state(mobs=None, rolls=(), roll_default=0):
    return dict(mobs=mobs if mobs is not None else [mob("p", (2707, 3718, 0))], rolls=list(rolls), rollDefault=roll_default)


def new(id=1266, at=SHORE):
    return dict(op="new", id=id, at=list(at))


def flags(who, **f):
    return dict(op="flags", who=who, flags=f)


def move(who, at):
    return dict(op="move", who=who, at=list(at))


ATTACK = dict(op="attack", target="p")
TICK = dict(op="tick")


def impact(hit):
    return dict(op="impact", hit=hit)


def select(entity="crab", target="p"):
    return dict(op="select", entity=entity, target=target)


def case(name, st, ops):
    return dict(name=name, state=st, ops=ops)


def requests():
    out = []
    for id in ROCKS:
        out.append(case(f"construct-{id}", state(), [new(id), dict(op="ignore")]))
        out.append(case(f"proto-{id}", state(), [dict(op="proto", id=id, at=list(SHORE))]))
        out.append(case(f"attack-{id}", state(), [new(id), ATTACK, ATTACK, TICK]))
    # canSelectTarget: the base answer first, then the distance (3, Euclidean, same plane).
    for (dx, dy, dz) in [(0, 0, 0), (1, 1, 0), (2, 2, 0), (3, 0, 0), (2, 3, 0), (0, 4, 0), (1, 0, 1), (-3, 0, 0), (-2, -2, 0)]:
        for base in [True, False]:
            at = (SHORE[0] + dx, SHORE[1] + dy, SHORE[2] + dz)
            out.append(case(f"select-{dx}-{dy}-{dz}-{base}", state([mob("p", at)]),
                            [new(), flags("p", select=base), select()]))
    out.append(case("select-null-target-location", state([mob("p", None)]), [new(), flags("p", select=True), select()]))
    out.append(case("select-other-entity", state([mob("p"), mob("q", (2710, 3718, 0))]),
                    [new(), flags("p", select=True), select("q", "p"), flags("q", select=True), select("p", "q")]))
    # handleTickActions: the leash (> 12, Euclidean), combat, invisibility.
    for (dx, dy) in [(12, 0), (13, 0), (9, 8), (9, 9), (0, -12), (-8, -10), (100, 100)]:
        for combat in [False, True]:
            out.append(case(f"leash-{dx}-{dy}-{combat}", state(),
                            [new(), ATTACK, flags("crab", inCombat=combat),
                             move("p", (SHORE[0] + dx, SHORE[1] + dy, 0)), TICK, TICK]))
    out.append(case("leash-other-plane", state(), [new(), ATTACK, move("p", (SHORE[0] + 2, SHORE[1], 3)), TICK]))
    out.append(case("leash-crab-moved", state(), [new(), ATTACK, move("crab", (SHORE[0] + 20, SHORE[1], 0)), TICK]))
    out.append(case("tick-idle", state(), [new(), TICK, flags("crab", invisible=True), TICK]))
    out.append(case("tick-invisible-aggressor", state(), [new(), ATTACK, flags("crab", invisible=True), TICK, TICK]))
    out.append(case("tick-invisible-in-combat", state(), [new(), ATTACK, flags("crab", inCombat=True, invisible=True), TICK]))
    out.append(case("attack-null-target", state(), [new(), dict(op="attack", target=None), TICK]))
    out.append(case("attack-null-target-in-combat", state(), [new(), dict(op="attack", target=None),
                                                              flags("crab", inCombat=True), TICK]))
    out.append(case("target-without-location", state([mob("p", (2707, 3718, 0))]),
                    [new(), ATTACK, dict(op="move", who="p", at=None), TICK]))
    out.append(case("reattack-after-leash", state(), [new(), ATTACK, move("p", (2730, 3718, 0)), TICK, ATTACK, TICK]))
    out.append(case("switch-target", state([mob("p", (2707, 3718, 0)), mob("q", (2709, 3718, 0))]),
                    [new(), ATTACK, dict(op="attack", target="q"), move("q", (2740, 3718, 0)), TICK]))
    # sendImpact: hits of 3 or more, then of 2, kept only when random(30) draws 5.
    for hit in [-1, 0, 1, 2, 3, 4, 10]:
        for rolls in [[0], [5], [5, 5], [5, 0], [29, 5]]:
            out.append(case(f"impact-{hit}-{rolls}", state(rolls=rolls), [new(), impact(hit)]))
    out.append(case("impact-sequence", state(rolls=[1, 5, 5, 2, 5]), [new(), impact(3), impact(2), impact(2), impact(7), impact(2)]))
    return out


def census(out):
    kinds = {}
    for c in out:
        for op, result in zip(c["ops"], c["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
