"""Designed corpus for NechryaelBehavior and DeathspawnBehavior."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def nech(attributes=None, direction="NORTH", location=(3430, 3560, 2), victim=None):
    return dict(kind="npc", id=1613, behavior="nechryael", location=list(location) if location else None, direction=direction,
                victim=victim, attributes=attributes or {})


def spawn(target="p", parent="n", attributes=None, behavior="deathspawn", **extra):
    attrs = {}
    if target is not None:
        attrs["target"] = "@" + target
    if parent is not None:
        attrs["parent"] = "@" + parent
    attrs.update(attributes or {})
    return dict(kind="npc", id=1614, behavior=behavior, location=[3430, 3561, 2], attributes=attrs, **extra)


def player(**extra):
    return dict(kind="player", location=[3430, 3558, 2], **extra)


def npc(**extra):
    return dict(kind="npc", id=1, behavior="default", location=[3431, 3558, 2], **extra)


def requests():
    cases = []

    def case(name, nodes, ops, ticks=100, rolls=()):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=dict(nodes=nodes, ticks=ticks, rolls=list(rolls)), ops=ops))

    base = {"n": nech(), "p": player()}
    hit = lambda attacker="p": dict(op="afterDamage", self="n", attacker=attacker)
    # afterDamageReceived: a player attacker, the spawn timer and the roll.
    case("hit-spawns", dict(base), [hit()], rolls=[True])
    case("hit-roll-fails", dict(base), [hit()], rolls=[False])
    case("hit-by-npc", {**base, "o": npc()}, [hit("o")])
    case("hit-before-next", {"n": nech({"deathSpawnNextTick": 150}), "p": player()}, [hit()])
    case("hit-at-next", {"n": nech({"deathSpawnNextTick": 100}), "p": player()}, [hit()], rolls=[True])
    case("hit-twice", dict(base), [hit(), dict(op="ticks", value=120), hit(), dict(op="ticks", value=150), hit(), hit()],
         rolls=[True, True, False])
    case("hit-full", {"n": nech({"deathSpawns": ["@a", "@b"]}), "a": spawn(), "b": spawn(), "p": player()}, [hit()])
    case("hit-one-alive", {"n": nech({"deathSpawns": ["@a"]}), "a": spawn(), "p": player()}, [hit()], rolls=[True])
    # spawnDeathSpawn: each direction, a null location or direction, wrapping coordinates.
    for d in ["NORTH", "SOUTH", "EAST", "WEST", "NORTH_EAST", "SOUTH_WEST"]:
        case(f"spawn-{d.lower()}", {"n": nech(direction=d), "p": player()}, [dict(op="spawn", self="n", player="p")])
    case("spawn-null-location", {"n": nech(location=None), "p": player()}, [dict(op="spawn", self="n", player="p")])
    case("spawn-null-direction", {"n": nech(direction=None), "p": player()}, [dict(op="spawn", self="n", player="p")])
    case("spawn-edge", {"n": nech(location=(2147483647, -2147483648, 3), direction="NORTH_EAST"), "p": player()},
         [dict(op="spawn", self="n", player="p")])
    # canSpawnDeathspawn.
    case("can-spawn", dict(base), [dict(op="canSpawn", self="n"), dict(op="ticks", value=-5), dict(op="canSpawn", self="n")])
    case("can-spawn-full", {"n": nech({"deathSpawns": ["@a", "@b", "@a"]}), "a": spawn(), "b": spawn(), "p": player()},
         [dict(op="canSpawn", self="n")])
    # shouldIgnoreMultiRestrictions of the nechryael.
    ig = lambda v: dict(op="nechryaelIgnores", self="n", victim=v)
    case("ignore-own-victim", {"n": nech(victim="p"), "p": player()}, [ig("p")])
    case("ignore-spawn-victim", {"n": nech({"deathSpawns": ["@a"]}), "a": spawn(), "p": player(victim="a"), "q": player(victim="n")},
         [ig("p"), ig("q")])
    case("ignore-no-victim", {"n": nech(), "p": player()}, [ig("p")])
    # DeathspawnBehavior: creation, removal, tick, the multi check and who may attack it.
    sp = {"n": nech({"deathSpawns": ["@s"]}), "s": spawn(), "p": player(), "q": player()}
    case("created", dict(sp), [dict(op="created", self="s")])
    case("created-no-target", {**sp, "s": spawn(target=None)}, [dict(op="created", self="s")])
    case("removed", dict(sp), [dict(op="removed", self="s")])
    case("removed-twice-listed", {**sp, "n": nech({"deathSpawns": ["@t", "@s", "@s"]}), "t": spawn()}, [dict(op="removed", self="s"),
                                                                                                          dict(op="removed", self="s")])
    case("removed-no-parent", {**sp, "s": spawn(parent=None)}, [dict(op="removed", self="s")])
    case("removed-other-parent", {**sp, "o": npc(), "s": spawn(parent="o")}, [dict(op="removed", self="s")])
    case("removed-empty-list", {**sp, "n": nech()}, [dict(op="removed", self="s")])
    tick = dict(op="tick", self="s")
    case("tick-alive", {**sp, "s": spawn(attributes={"despawn-time": 200})}, [tick, dict(op="ticks", value=199), tick,
                                                                             dict(op="ticks", value=200), tick])
    case("tick-no-time", dict(sp), [tick])
    case("tick-no-target", {**sp, "s": spawn(target=None)}, [tick])
    case("tick-target-inactive", {**sp, "s": spawn(attributes={"despawn-time": 900})},
         [tick, dict(op="set", node="p", field="active", value=False), tick])
    case("tick-target-dead", {**sp, "s": spawn(attributes={"despawn-time": 900})},
         [dict(op="set", node="p", field="dead", value=True), tick])
    case("life", dict(sp), [dict(op="created", self="s"), tick, dict(op="ticks", value=199), tick, dict(op="ticks", value=200),
                            tick, dict(op="removed", self="s")])
    di = lambda v: dict(op="deathspawnIgnores", self="s", victim=v)
    at = lambda v: dict(op="attackable", self="s", attacker=v)
    case("deathspawn-multi", {**sp, "o": npc()}, [di("p"), di("q"), di("o"), at("p"), at("q"), at("o")])
    case("deathspawn-no-target", {**sp, "s": spawn(target=None)}, [di("p"), at("p")])
    # The whole cycle: two hits make two spawns; a third is refused; one leaves and the timer allows another.
    case("cycle", dict(base), [hit(), dict(op="ticks", value=150), hit(), dict(op="ticks", value=300), hit(),
                               dict(op="removed", self="c0"), dict(op="ticks", value=351), hit(), dict(op="ticks", value=401), hit()],
         rolls=[True, True, True])
    return cases
