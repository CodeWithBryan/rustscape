"""Designed corpus for DesertZone."""

NAMES = {"1937": "Jug of water", "1929": "Bucket of water", "1921": "Bowl of water", "227": "Vial of water",
         "4458": "Cup of water"}
COMPLETE = {"tutorial:complete": True}


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def player(inventory=None, equipment=None, attributes=None, at=(3300, 3000, 0), opened=False, chatbox=False,
           locked=False):
    return dict(inventory={str(k): v for k, v in (inventory or {}).items()},
                equipment={str(k): v for k, v in (equipment or {}).items()},
                attributes=dict(COMPLETE if attributes is None else attributes), at=list(at), opened=opened,
                chatbox=chatbox, movementLocked=locked)


def state(players=None, random=(), ticks=100):
    return dict(players=players or {"a": player()}, random=list(random), ticks=ticks, names=NAMES)


REG = dict(op="register")
PULSE = dict(op="pulse")


def enter(p="a"):
    return dict(op="enter", player=p)


def leave(p="a", logout=False):
    return dict(op="leave", player=p, logout=logout)


def ticks(value):
    return dict(op="ticks", value=value)


def set_(p, key, value):
    return dict(op="set", player=p, key=key, value=value)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register", [REG])
    case("enter-leave", [REG, enter(), leave(), enter(), leave("a", True)])
    case("enter-twice", [REG, enter(), enter(), leave(), leave()])
    # Past tutorial stage 71 the player is let in without the heat (no delay, not in the list).
    for stage in [71, 72, 100]:
        case(f"enter-stage-{stage}", [REG, enter(), PULSE],
             players={"a": player(attributes={"tutorial:complete": True, "tutorial:stage": stage})})
    # The delay: the base, each robe piece, all three.
    for name, worn in [("shirt", [1833]), ("robe", [1835]), ("boots", [1837]), ("all", [1833, 1835, 1837])]:
        case(f"delay-{name}", [REG, enter()], players={"a": player(equipment={i: 1 for i in worn})})
    # Before the delay, at it, after it: no water, an empty skin, the advice; the hit's bound by y.
    case("before-delay", [REG, enter(), PULSE, ticks(216), PULSE], random=[])
    case("thirst-north", [REG, enter(), ticks(217), PULSE, PULSE], random=[7])
    case("thirst-south", [REG, enter(), ticks(217), PULSE], random=[11], players={"a": player(at=(3300, 2989, 0))})
    case("thirst-empty-skin", [REG, enter(), ticks(217), PULSE], random=[1], players={"a": player(inventory={1831: 1})})
    # Drinking: each skin, the fullest first; two skins; the next effect after the new delay.
    for skin in [1823, 1825, 1827, 1829]:
        case(f"drink-{skin}", [REG, enter(), ticks(217), PULSE], players={"a": player(inventory={skin: 1})})
    case("drink-two", [REG, enter(), ticks(217), PULSE, ticks(334), PULSE, ticks(500), PULSE],
         players={"a": player(inventory={1827: 1, 1823: 1})})
    case("drink-stack", [REG, enter(), ticks(217), PULSE], players={"a": player(inventory={1829: 3})})
    # Evaporation: every vessel, several of one, with and without a skin.
    case("evaporate-all", [REG, enter(), ticks(217), PULSE], random=[3],
         players={"a": player(inventory={1937: 1, 1929: 1, 1921: 1, 227: 1, 4458: 1})})
    case("evaporate-stack-drink", [REG, enter(), ticks(217), PULSE],
         players={"a": player(inventory={227: 3, 1823: 1})})
    case("evaporate-direct", [dict(op="evaporate", player="a"), dict(op="drink", player="a"), dict(op="drink", player="a")],
         players={"a": player(inventory={1929: 2, 1829: 1})})
    # The blockers: not complete, an interface, a chatbox, locked; then cleared.
    for blocker, attrs in [("incomplete", {}), ("opened", None), ("chatbox", None), ("locked", None)]:
        kw = {} if blocker == "incomplete" else {"movementLocked" if blocker == "locked" else blocker: True}
        p = player(attributes=attrs, **({"locked": True} if blocker == "locked" else {k: v for k, v in kw.items() if k != "movementLocked"}))
        fix = set_("a", "attributes", {"tutorial:complete": True, "desert-delay": 0}) if blocker == "incomplete" else \
            set_("a", "movementLocked" if blocker == "locked" else blocker, False)
        case(f"blocked-{blocker}", [REG, enter(), ticks(500), PULSE, fix, PULSE], random=[2], players={"a": p})
    # Two players; the pulse stops once both have left; entering again restarts it.
    case("two-players", [REG, enter("a"), ticks(150), enter("b"), ticks(217), PULSE, ticks(300), PULSE, leave("a"), PULSE,
                         leave("b"), PULSE, PULSE],
         players={"a": player(), "b": player(inventory={1823: 1})}, random=[4, 5])
    case("empty-pulse", [REG, PULSE, enter(), PULSE, leave(), PULSE, enter(), ticks(1000), PULSE], random=[1])
    case("leave-unknown", [REG, leave("a", True), PULSE])
    return cases
