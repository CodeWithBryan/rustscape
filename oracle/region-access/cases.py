"""Designed corpus for the region access handlers."""
TAVERLEY = "content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin"
SUIT = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC"
SUIT_SPOTS = ["2887,9829,0", "2887,9832,0"]
GATES = {2143: (2889, 9830, 0), 2144: (2889, 9831, 0)}
WEST = [2888, 9830, 0]
GNOME = "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin"
GATE = (2459, 3383, 0)
LADDERS = "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener"
EAST = [2890, 9830, 0]


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(objects=None, player=None, attributes=None, attacking=None, in_combat=None, levels=None, locks=()):
    out = dict(objects=dict(objects or {}), player=list(player or WEST), attributes=dict(attributes or {}),
               attacking=list(attacking or []), inCombat=list(in_combat or []), levels=dict(levels or {}))
    for lock in locks:
        out[lock] = True
    return out


def reg(cls):
    return dict(op="register", **{"class": cls})


def handle(cls, node, option, at, player=None, rotation=0):
    op = dict(op="handle", node=node, option=option, at=list(at), rotation=rotation, **{"class": cls})
    if player is not None:
        op["player"] = list(player)
    return op


def gate(node=2143, player=None, option="open"):
    return handle(TAVERLEY, node, option, GATES.get(node, (2889, 9830, 0)), player)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    suits = {SUIT_SPOTS[0]: 818, SUIT_SPOTS[1]: 818}
    both = [reg(TAVERLEY), reg(SUIT)]
    case("register", both)
    # The gate from the west: the suits come to life, then the second open walks through.
    for node in GATES:
        case(f"taverley-{node}-west", both + [gate(node), gate(node)], objects=suits)
        case(f"taverley-{node}-east", both + [gate(node, EAST)], objects=suits)
        case(f"taverley-{node}-same-x", both + [gate(node, [2889, 9829, 0])], objects=suits)
        case(f"taverley-{node}-spawned", both + [gate(node)], objects=suits, attributes={"spawned_suits": True})
        case(f"taverley-{node}-spawned-false", both + [gate(node)], objects=suits,
             attributes={"spawned_suits": False})
    # Suits that are alive stay; one that is gone is made again.
    case("taverley-alive", both + [gate(), gate(), gate(), gate()], objects=suits)
    # NPC 0 is ArmourSuitNPC's registered prototype; the suits are 1 and 2.
    for index in [1, 2]:
        case(f"taverley-one-gone-{index}", both + [gate(), gate(), dict(op="deactivate", index=index), gate(), gate()],
             objects=suits)
    case("taverley-both-gone", both + [gate(), dict(op="deactivate", index=1), dict(op="deactivate", index=2), gate(),
                                       gate()], objects=suits)
    case("taverley-no-suit-objects", both + [gate(), gate()])
    case("taverley-one-suit-object", both + [gate()], objects={SUIT_SPOTS[1]: 818})
    case("taverley-other-suit-ids", both + [gate()], objects={SUIT_SPOTS[0]: 1, SUIT_SPOTS[1]: 819})
    case("taverley-east-then-west", both + [gate(2144, EAST), gate(2144, WEST), gate(2144, EAST)], objects=suits)
    case("taverley-unregistered-npc", [reg(TAVERLEY), gate(), gate()], objects=suits)
    case("taverley-other-option", both + [gate(2143, option="close")], objects=suits)
    case("taverley-unknown", both + [handle(TAVERLEY, 1234, "open", (2889, 9830, 0))], objects=suits)
    # ArmourSuitNPC's pulse body: cleared only when neither attacking nor in combat.
    for attacking in [False, True]:
        for in_combat in [False, True]:
            case(f"suit-pulse-{attacking}-{in_combat}", both + [gate(), dict(op="pulse", index=0),
                                                                 dict(op="pulse", index=1)],
                 objects=suits, attacking=[False, attacking, False], in_combat=[False, in_combat, True])
    # The death path's clear puts the suit's scenery back.
    case("suit-clear", both + [gate(), dict(op="clear", index=2), dict(op="clear", index=1), gate(), gate()],
         objects=suits)
    case("suit-pulse-then-gate", both + [gate(), dict(op="pulse", index=0), gate(), gate()], objects=suits)
    # A plain NPC 453 (ArmourSuitNPC not registered) is cleared without the scenery.
    case("plain-clear", [reg(TAVERLEY), gate(), dict(op="clear", index=0)], objects=suits)
    # GnomeStrongholdPlugin: the main gate 190 (from the south and the north, its charge while it is open).
    gnome = [reg(GNOME)]

    def gnome_op(node, at, player, rotation=0, option="open"):
        return handle(GNOME, node, option, at, player, rotation)

    def dest(node, at, player, cls=GNOME):
        return dict(op="destination", node=node, at=list(at), player=list(player), **{"class": cls})

    south, north = [2461, 3382, 0], [2461, 3385, 0]
    case("gnome-register", gnome)
    for name, player in [("south", south), ("north", north), ("level", [2461, 3383, 0])]:
        case(f"gnome-gate-{name}", gnome + [gnome_op(190, GATE, player, 2), gnome_op(190, GATE, player, 2),
                                           dict(op="pulse", index=0), gnome_op(190, GATE, player, 2)])
    case("gnome-gate-destination", gnome + [dest(190, GATE, south), dest(190, GATE, north),
                                            dest(190, GATE, [2461, 3383, 0]), dest(1967, (2464, 3492, 0), south),
                                            dest(9316, (2487, 3515, 0), south)])
    # The tree doors (1967, 1968): below or above 3491, twice (charge 88), then after the pulse.
    for node, at in [(1967, (2464, 3492, 0)), (1968, (2466, 3492, 0))]:
        for player in [[2464, 3491, 0], [2464, 3493, 0], [2464, 3490, 0]]:
            case(f"gnome-tree-{node}-{player[1]}", gnome + [gnome_op(node, at, player), gnome_op(node, at, player),
                                                           dict(op="pulse", index=0), gnome_op(node, at, player)])
    # The rocks (9316, 9317): Agility 37, climbing up or down.
    for node, at in [(9316, (2487, 3515, 0)), (9317, (2489, 3520, 0))]:
        for level in [36, 37, 99]:
            for player in [[at[0], at[1] - 1, 0], [at[0], at[1], 0], [at[0], at[1] + 1, 0]]:
                case(f"gnome-rocks-{node}-{level}-{player[1]}", gnome + [gnome_op(node, at, player, option="climb")],
                     levels={"16": level})
    case("gnome-unknown", gnome + [gnome_op(1234, GATE, south)])
    # GnomeStrongholdLadderListener (PluginInteraction 1747, 1746): only the two ladders at 2408,3435 (the lower
    # 1747 climbs up, the upper 1746 down); any other tile or pairing answers false; locked players are refused.
    ladders = [reg(LADDERS)]

    def climb(node, at, player=(2408, 3434, 0)):
        return dict(op="interact", node=node, at=list(at), player=list(player), **{"class": LADDERS})

    case("ladder-register", ladders)
    for name, node, at in [("up", 1747, (2408, 3435, 0)), ("down", 1746, (2408, 3435, 1)),
                           ("up-wrong-plane", 1747, (2408, 3435, 1)), ("down-wrong-plane", 1746, (2408, 3435, 0)),
                           ("elsewhere", 1747, (3229, 3214, 0)), ("other-id", 1748, (2408, 3435, 0))]:
        pulse = [dict(op="pulse", index=0)] if name in ("up", "down") else []
        case(f"ladder-{name}", ladders + [climb(node, at)] + pulse)
    for locks in [("interactionLocked",), ("movementLocked",), ("interactionLocked", "movementLocked")]:
        case(f"ladder-locked-{'-'.join(locks)}", ladders + [climb(1747, (2408, 3435, 0))], locks=locks)
    return cases
