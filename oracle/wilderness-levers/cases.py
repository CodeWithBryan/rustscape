"""Designed corpus for the Wilderness levers."""
LEVER = "content.region.kandarin.ardougne.handlers.WildernessLeverPlugin"
WILDERNESS = "content.region.wilderness.handlers.WildernessPlugin"
KBD = "content.region.wilderness.handlers.WildernessPlugin$KBDPlugin"
GATE = "content.region.wilderness.handlers.WildernessGateHandler"
SKIP = "/save:skip-deep-wilderness-warning"
# Each lever's id, its tile and the set's index.
LEVERS = [
    (1814, (3153, 3923, 0)),
    (1815, (2561, 3311, 0)),
    (5959, (3090, 3956, 0)),
    (5960, (2539, 4712, 0)),
    (9706, (3104, 3956, 0)),
    (9707, (3104, 3951, 0)),
]
GATE_AT = (3224, 3904, 0)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(player=(3153, 3922, 0), timers=(), attributes=None, **flags):
    return dict(player=list(player), timers=list(timers), attributes=dict(attributes or {}), **flags)


def reg(cls):
    return dict(op="register", **{"class": cls})


def handle(cls, node, option, at, rotation=0):
    return dict(op="handle", node=node, option=option, at=list(at), rotation=rotation, **{"class": cls})


def destination(cls, node, at):
    return dict(op="destination", node=node, at=list(at), **{"class": cls})


def pulse(index=0):
    return dict(op="pulse", index=index)


def dialogue(set_name, id):
    return dict(op="dialogue", set=set_name, id=id)


def talk(button, component=228):
    return dict(op="talk", component=component, button=button)


def file(button, component=0):
    return dict(op="file", component=component, button=button)


def define():
    return dict(op="define", **{"class": GATE})


def interact(node, option, at=GATE_AT):
    return dict(op="interact", node=node, option=option, at=list(at), rotation=0)


def at(tile):
    return dict(op="at", at=list(tile))


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register-levers", [reg(LEVER)])
    case("register-wilderness", [reg(WILDERNESS)])
    case("define-gate", [define()])
    # Every lever, each answer of the pulse.
    for node, tile in LEVERS:
        for timers in [(), ("teleblock",)]:
            for kolodion in [False, True]:
                if node not in (9706, 9707) and kolodion:
                    continue
                case(f"lever-{node}-{'tb' if timers else 'free'}-{'k' if kolodion else 'n'}",
                     [reg(LEVER), handle(LEVER, node, "pull", tile), pulse()], timers=timers, kolodion=kolodion)
    case("lever-unknown-id", [reg(LEVER), handle(LEVER, 1817, "pull", (3153, 3923, 0)),
                              handle(LEVER, 1234, "pull", (3153, 3923, 0))])
    case("lever-other-option", [reg(LEVER), handle(LEVER, 5959, "look", (3090, 3956, 0)), pulse()])
    case("lever-twice", [reg(LEVER), handle(LEVER, 5960, "pull", (2539, 4712, 0)),
                         handle(LEVER, 5960, "pull", (2539, 4712, 0)), pulse(1), pulse(0)])
    case("lever-destination", [reg(LEVER)] + [destination(LEVER, n, t) for n, t in LEVERS])
    # LeverDialogue: the warning, the options, each button.
    for button in [1, 2, 3, 0]:
        for timers in [(), ("teleblock",)]:
            case(f"lever-dialogue-{button}-{'tb' if timers else 'free'}",
                 [reg(LEVER), handle(LEVER, 1814, "pull", (3153, 3923, 0)), dialogue("ARDY", 1814), talk(1),
                  talk(button), talk(button), pulse()], timers=timers)
    case("lever-dialogue-other-sets", [reg(LEVER), dialogue("MAGE_BANK", 5960), talk(0), talk(1), pulse(),
                                       dialogue("ARENA", 9706), talk(0), talk(1), pulse(),
                                       dialogue("ARDY", 1815), talk(0), talk(1), pulse()])
    case("lever-dialogue-stages", [reg(LEVER), dialogue("ARDY", 1814), talk(5), talk(5), talk(2), talk(1)])
    case("lever-dialogue-unregistered", [dialogue("ARDY", 1814)])
    # The enhanced deep wilderness: the gate dialogue, or the skip.
    for button in [2, 3, 4]:
        case(f"lever-enhanced-{button}", [reg(LEVER), handle(LEVER, 1814, "pull", (3153, 3923, 0)),
                                          dialogue("ARDY", 1814), file(0), file(1), file(1), file(1),
                                          file(button), file(1), pulse()], enhanced=True)
    case("lever-enhanced-skip", [reg(LEVER), dialogue("ARDY", 1814), file(0), talk(1), pulse()], enhanced=True,
         attributes={SKIP: True})
    case("lever-enhanced-other-skip", [reg(LEVER), dialogue("ARDY", 1814), file(0)], enhanced=True,
         attributes={SKIP: False})
    case("lever-enhanced-1815", [reg(LEVER), handle(LEVER, 1815, "pull", (2561, 3311, 0)), pulse()], enhanced=True)
    # KBDPlugin: the ladders at the lair and elsewhere, the levers near and far.
    kbd_ops = [
        ("down-lair", 1765, "climb-down", (3017, 3849, 0)),
        ("down-other", 1765, "climb-down", (3017, 3849, 1)),
        ("down-wrong-option", 1765, "climb-up", (3017, 3849, 0)),
        ("up-lair", 1766, "climb-up", (3069, 10256, 0)),
        ("up-other", 1766, "climb-up", (3000, 10256, 0)),
        ("up-wrong-id", 1765, "climb-up", (3069, 10256, 0)),
        ("down-wrong-id", 1766, "climb-down", (3017, 3849, 0)),
        ("pull-other-id", 1765, "pull", (3017, 3849, 0)),
        ("caps", 1816, "Pull", (3067, 10253, 0)),
        ("other-option", 1816, "look", (3067, 10253, 0)),
    ]
    for name, node, option, tile in kbd_ops:
        case(f"kbd-{name}", [reg(WILDERNESS), handle(KBD, node, option, tile)])
    for node, tiles in [(1816, [(3067, 10253, 0), (3076, 10265, 0), (3082, 10253, 0), (3083, 10253, 0),
                                (3067, 10253, 1), (2272, 4680, 0)]),
                        (1817, [(2272, 4680, 0), (2283, 4691, 0), (2287, 4680, 0), (2288, 4680, 0),
                                (2272, 4680, 1), (3067, 10253, 0)])]:
        for tile in tiles:
            case(f"kbd-{node}-{tile[0]}-{tile[1]}-{tile[2]}", [reg(WILDERNESS), handle(KBD, node, "pull", (0, 0, 0))],
                 player=tile)
    case("kbd-destination", [reg(WILDERNESS)] + [destination(KBD, n, (0, 0, 0)) for n in [1765, 1766, 1816, 1817]])
    # WildernessGateHandler: the y, the setting, the flag, combat; the dialogue to each end.
    for y in [3890, 3891]:
        for enhanced in [False, True]:
            for deep in [False, True]:
                for combat in [False, True]:
                    for node in [1597, 1596]:
                        case(f"gate-{node}-{y}-{int(enhanced)}{int(deep)}{int(combat)}",
                             [define(), interact(node, "open"), file(0)],
                             player=(3224, y, 0), enhanced=enhanced, deep=deep, combat=combat)
    for button in [2, 3, 4, 5, 1]:
        case(f"gate-dialogue-{button}", [define(), interact(1597, "open"), file(0), file(1), file(1), file(1),
                                         file(button), file(1), file(2)],
             player=(3224, 3905, 0), enhanced=True)
    case("gate-dialogue-skip", [define(), interact(1596, "open"), interact(1596, "open")], player=(3224, 3905, 0),
         enhanced=True, attributes={SKIP: True})
    case("gate-dialogue-remembers", [define(), interact(1597, "open"), file(0), file(1), file(1), file(1), file(3),
                                     interact(1597, "open"), file(0)],
         player=(3224, 3905, 0), enhanced=True)
    case("gate-unregistered", [define(), interact(1598, "open"), interact(1597, "close"), interact(1597, "OPEN")],
         player=(3224, 3891, 0))
    case("gate-before-define", [interact(1597, "open")])
    return cases
