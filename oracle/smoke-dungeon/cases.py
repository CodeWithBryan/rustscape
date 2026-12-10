"""Designed corpus for SmokeDungeon."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def player(face_mask=False, opened=False, chatbox=False, locked=False):
    return dict(faceMask=face_mask, opened=opened, chatbox=chatbox, movementLocked=locked, attributes={})


def state(players=None, random=(), ticks=100):
    return dict(players=players or {"a": player()}, random=list(random), ticks=ticks)


REG = dict(op="register")


def enter(p="a"):
    return dict(op="enter", player=p)


def leave(p="a", logout=False):
    return dict(op="leave", player=p, logout=logout)


PULSE = dict(op="pulse")


def ticks(value):
    return dict(op="ticks", value=value)


def set_(p, key, value):
    return dict(op="set", player=p, key=key, value=value)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register", [REG])
    # The well and the rope, with each option string, and an id the handler does not name.
    case("climb", [REG, dict(op="handle", node=36002, option="climb-down"), dict(op="handle", node=6439, option="climb-up"),
                   dict(op="handle", node=6439, option="climb-down"), dict(op="handle", node=1, option="climb-up")])
    # Enter, leave, enter again (the pulse restarted only when it is not running).
    case("enter-leave", [REG, enter(), leave(), enter(), leave("a", True)])
    case("enter-twice", [REG, enter(), enter(), leave(), leave()])
    # The smoke: before the delay, after it (no chat, chat), protected, each blocker.
    case("before-delay", [REG, enter(), PULSE, ticks(119), PULSE, ticks(120), PULSE])
    case("smoke-no-chat", [REG, enter(), ticks(121), PULSE, PULSE, ticks(141), PULSE], random=[0, 2, 1])
    case("smoke-chat", [REG, enter(), ticks(121), PULSE, ticks(142), PULSE], random=[1, 0, 1, 1])
    case("face-mask", [REG, enter(), ticks(500), PULSE], players={"a": player(face_mask=True)})
    for blocker in ["opened", "chatbox", "locked"]:
        case(f"blocked-{blocker}", [REG, enter(), ticks(500), PULSE, set_("a", "movementLocked" if blocker == "locked" else blocker, False), PULSE],
             players={"a": player(**{blocker: True})}, random=[0])
    # Two players: one masked, one not; the pulse stops once both have left.
    case("two-players", [REG, enter("a"), ticks(110), enter("b"), ticks(125), PULSE, ticks(131), PULSE, leave("a"), PULSE,
                         leave("b"), PULSE, PULSE],
         players={"a": player(), "b": player(face_mask=True)}, random=[0])
    # The pulse on an empty list stops at once; entering again restarts it.
    case("empty-pulse", [REG, PULSE, enter(), PULSE, leave(), PULSE, enter(), ticks(1000), PULSE], random=[1, 1])
    # Leaving without entering.
    case("leave-unknown", [REG, leave("a", True), PULSE])
    return cases
