"""Designed corpus for the region access handlers."""
TAVERLEY = "content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin"
SUIT = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC"
SUIT_SPOTS = ["2887,9829,0", "2887,9832,0"]
GATES = {2143: (2889, 9830, 0), 2144: (2889, 9831, 0)}
WEST = [2888, 9830, 0]
GNOME = "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin"
GATE = (2459, 3383, 0)
LADDERS = "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener"
DITCH = "content.region.wilderness.handlers.WildernessDitchPlugin"
DITCH_AT = (3087, 3520, 0)
KELDAGRIM = "content.region.misc.keldagrim.handlers.KeldagrimOptionHandlers"
EAST = [2890, 9830, 0]
SHANTAY = "content.region.desert.handlers.ShantayPassPlugin"
SHANTAY_OPTION = "content.region.desert.handlers.ShantayOptionPlugin"
GATES_AT = {35542: (3302, 3116, 0), 35543: (3304, 3116, 0), 35544: (3306, 3116, 0), 35400: (3303, 3116, 0)}


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(objects=None, player=None, attributes=None, attacking=None, in_combat=None, levels=None, locks=(), items=None,
          found=None):
    out = dict(objects=dict(objects or {}), player=list(player or WEST), attributes=dict(attributes or {}),
               attacking=list(attacking or []), inCombat=list(in_combat or []), levels=dict(levels or {}))
    if items is not None:
        out["items"] = {str(k): v for k, v in items.items()}
    for lock in locks:
        out[lock] = True
    if found is not None:
        out["found"] = list(found)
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
    # WildernessDitchPlugin (23271 "cross"): near (distance < 3) it jumps at once, else a MovementPulse whose pulse()
    # jumps; each rotation from either side. WildernessInterfacePlugin (382) defined by the same registration.
    ditch = [reg(DITCH)]

    def cross(player, rotation, at=DITCH_AT):
        return handle(DITCH, 23271, "cross", at, player, rotation)

    case("ditch-register", ditch)
    x, y, _ = DITCH_AT
    for rotation in range(4):
        for name, player in [("south", [x, y - 1, 0]), ("on", [x, y, 0]), ("north", [x, y + 2, 0]),
                             ("west", [x - 1, y, 0]), ("east", [x + 2, y, 0]), ("diagonal", [x + 2, y + 2, 0]),
                             ("upper-plane", [x, y - 1, 1])]:
            case(f"ditch-{rotation}-{name}", ditch + [cross(player, rotation)])
        for name, player in [("far-south", [x, y - 3, 0]), ("far-east", [x + 3, y, 0]), ("far-diagonal", [x + 3, y + 3, 0])]:
            case(f"ditch-{rotation}-{name}", ditch + [cross(player, rotation), dict(op="pulse", index=0)])

    def button(number, player=(x, y - 1, 0), opcode=155):
        return dict(op="button", component=382, button=number, opcode=opcode, player=list(player))

    def attribute(key, node, at, rotation=0):
        return dict(op="attribute", key=key, node=node, at=list(at), rotation=rotation)

    for rotation in (0, 1):
        case(f"warning-ditch-{rotation}", ditch + [attribute("wildy_ditch", 23271, DITCH_AT, rotation), button(18),
                                                     button(18)])
    case("warning-other-button", ditch + [attribute("wildy_ditch", 23271, DITCH_AT), button(17), button(18)])
    case("warning-gate", ditch + [attribute("wildy_gate", 1596, (3008, 3849, 0)), button(18), button(18)])
    case("warning-both", ditch + [attribute("wildy_ditch", 23271, DITCH_AT), attribute("wildy_gate", 1596, (3008, 3849, 0)),
                                  button(18), button(18)])
    case("warning-none", ditch + [button(18)])
    # KeldagrimOptionHandlers: each registered key, each id under another option, an unknown id.
    keld = [reg(KELDAGRIM)]
    case("keldagrim-register", keld)
    for node, option in [(5973, "go-through"), (5998, "go-through"), (9084, "climb-down"), (9138, "climb-up"),
                         (28094, "open"), (5014, "enter"), (5973, "enter"), (5014, "go-through"), (28094, "close"),
                         (5998, "open"), (1234, "go-through")]:
        case(f"keldagrim-{node}-{option}", keld + [handle(KELDAGRIM, node, option, (2730, 3713, 0), (2730, 3714, 0))])
    # ShantayPassPlugin: every gate's options from each side, the jail door, the chest, the guard's bribe, an unknown
    # option; its component 565; getDestination. ShantayOptionPlugin: Shantay's buy-pass.
    shantay = [reg(SHANTAY)]
    case("shantay-register", shantay)
    case("shantay-option-register", [reg(SHANTAY_OPTION)])
    north, south, line = (3304, 3117, 0), (3304, 3115, 0), (3304, 3116, 0)
    for node, at in GATES_AT.items():
        case(f"shantay-{node}-look-at", shantay + [handle(SHANTAY, node, "look-at", at, north)])
        for side, player in [("north", north), ("south", south), ("line", line)]:
            case(f"shantay-{node}-go-through-{side}", shantay + [handle(SHANTAY, node, "go-through", at, player)])
    for side, player in [("north", north), ("south", south), ("line", line), ("far-north", (3304, 3120, 0))]:
        for name, items in [("none", {}), ("pass", {1854: 1}), ("passes", {1854: 2})]:
            case(f"shantay-quick-pass-{side}-{name}", shantay + [handle(SHANTAY, 35543, "quick-pass", GATES_AT[35543], player),
                                                               handle(SHANTAY, 35543, "quick-pass", GATES_AT[35543], player)],
                 items=items)
    case("shantay-chest", shantay + [handle(SHANTAY, 2693, "open", (3308, 3120, 0), (3308, 3119, 0))])
    jail = (3300, 3123, 0)
    for name, player, attributes in [("free", (3299, 3123, 0), {}), ("jailed-inside", (3299, 3123, 0), {"shantay-jail": True}),
                                     ("jailed-outside", (3300, 3123, 0), {"shantay-jail": True}),
                                     ("not-jailed-outside", (3301, 3123, 0), {"shantay-jail": False})]:
        case(f"shantay-jail-door-{name}", shantay + [handle(SHANTAY, 35401, "open", jail, player),
                                                     handle(SHANTAY, 35401, "open", jail, player)], attributes=attributes)
    case("shantay-gate-open", shantay + [handle(SHANTAY, 35543, "open", GATES_AT[35543], north)])
    case("shantay-unknown-option", shantay + [handle(SHANTAY, 35543, "talk-to", GATES_AT[35543], north)])
    case("shantay-bribe", shantay + [dict(op="npcHandle", node=838, option="bribe", at=[3304, 3118, 0], player=list(north),
                                          **{"class": SHANTAY})])
    case("shantay-npc-quick-pass", shantay + [dict(op="npcHandle", node=838, option="quick-pass", at=[3304, 3118, 0],
                                                   player=list(north), **{"class": SHANTAY})], items={1854: 1})
    for name, items in [("none", {}), ("four", {995: 4}), ("five", {995: 5}), ("ten", {995: 10}), ("with-pass", {995: 5, 1854: 1})]:
        case(f"shantay-buy-pass-{name}", [reg(SHANTAY_OPTION),
                                          dict(op="npcHandle", node=836, option="buy-pass", at=[3304, 3123, 0], player=[3304, 3122, 0],
                                               **{"class": SHANTAY_OPTION}),
                                          dict(op="npcHandle", node=836, option="buy-pass", at=[3304, 3123, 0], player=[3304, 3122, 0],
                                               **{"class": SHANTAY_OPTION})], items=items)

    def shantay_button(number, opcode=155):
        return dict(op="button", component=565, button=number, opcode=opcode, player=list(north))

    for name, items in [("none", {}), ("pass", {1854: 1})]:
        case(f"shantay-component-{name}", shantay + [shantay_button(17), shantay_button(18), shantay_button(16),
                                                     shantay_button(0)], items=items)
    for node, at in list(GATES_AT.items()) + [(35401, jail), (2693, (3308, 3120, 0))]:
        for side, player in [("north", north), ("south", south), ("line", line)]:
            case(f"shantay-destination-{node}-{side}", shantay + [dict(op="destination", node=node, at=list(at), player=list(player),
                                                                       **{"class": SHANTAY})])
    shantay_dialogues(case)
    keldagrim_leftovers(case)
    return cases


SHANTAY_DIALOGUE = "content.region.desert.dialogue.ShantayDialogue"
SHANTAY_GUARD = "content.region.desert.dialogue.ShantayGuard"


def shantay_dialogues(case):
    """ShantayDialogue (836) and ShantayGuard (837, 838): every stage and button, opened as Talk-to (the NPC), as the
    jail door and the 565 "proceed" open them ((null, true)), with a null or other first argument, and with none."""
    def opened(cls, args, player=(3304, 3122, 0)):
        return dict(op="dialogue", args=list(args), player=list(player), **{"class": cls})

    def talk(*buttons, player=None):
        out = []
        for b in buttons:
            op = dict(op="talk", button=b)
            if player is not None:
                op["player"] = list(player)
            out.append(op)
        return out

    def pulse(player=None):
        op = dict(op="pulse", index=0)
        if player is not None:
            op["player"] = list(player)
        return op

    for cls in (SHANTAY_DIALOGUE, SHANTAY_GUARD):
        name = cls.rsplit(".", 1)[1]
        case(f"{name}-ids", [dict(op="ids", **{"class": cls})])
        case(f"{name}-no-args", [opened(cls, [])])
    # ShantayDialogue from Talk-to: the greeting, the four options (and a fifth button), each branch to its end.
    s = SHANTAY_DIALOGUE
    greet = [opened(s, ["npc:836"])] + talk(1, 1, 1)
    case("shantay-talk-options-5", greet + talk(5, 1))
    case("shantay-talk-place-outlaw-no-pulse", greet + talk(1, 1, 1, 1, 1, 1, 1, 1))
    for coins in (0, 5, 10):
        case(f"shantay-talk-outlaw-jail-pay-{coins}", greet + talk(1, 1, 1, 1, 1, 1, 1, 1) + [pulse()] + talk(1, 1, 1, 1, 1),
             items={995: coins} if coins else {})
        case(f"shantay-talk-outlaw-refuse-then-pay-{coins}",
             greet + talk(1, 1, 1, 1, 1, 1, 1, 1) + [pulse()] + talk(1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1),
             items={995: coins} if coins else {})
    case("shantay-talk-outlaw-prison", greet + talk(1, 1, 1, 1, 1, 1, 1, 1) + [pulse()] + talk(1, 2, 1, 1, 1, 2, 1, 1, 1))
    case("shantay-talk-outlaw-other-buttons", greet + talk(1, 1, 1, 1, 1, 1, 1, 1) + [pulse()] + talk(1, 3, 1, 1) + talk(1, 2, 1, 1, 1, 4))
    case("shantay-talk-place-other-button", greet + talk(1, 1, 1, 4, 1))
    case("shantay-talk-inexperienced", greet + talk(1, 1, 1, 1, 2, 1, 1, 1, 1))
    case("shantay-talk-adventurer", greet + talk(1, 1, 1, 1, 3, 1, 1, 1, 1, 1, 1))
    case("shantay-talk-shop", greet + talk(2, 1, 1, 1))
    case("shantay-talk-going", greet + talk(3, 1, 1, 1))
    for coins in (0, 4, 5, 10):
        case(f"shantay-talk-pass-{coins}", greet + talk(4, 1, 1, 1), items={995: coins} if coins else {})
    case("shantay-talk-pass-with-pass", greet + talk(4, 1, 1), items={995: 5, 1854: 1})
    # A null first argument: the shop's npc.openShop throws; true as the first argument.
    case("shantay-null-npc-shop", [opened(s, [None])] + talk(1, 1, 1, 2, 1, 1))
    case("shantay-other-arg", [opened(s, [True])] + talk(1, 1, 1, 3, 1))
    # The jail door's (null, true): the fine.
    jail = (3299, 3123, 0)
    for coins in (0, 5):
        case(f"shantay-jail-pay-{coins}", [opened(s, [None, True], jail)] + talk(1, 1, 1, 1), items={995: coins} if coins else {},
             attributes={"shantay-jail": True})
        case(f"shantay-jail-refuse-pay-{coins}", [opened(s, [None, True], jail)] + talk(1, 2, 1, 1, 1, 1, 1, 1, 1, 1),
             items={995: coins} if coins else {}, attributes={"shantay-jail": True})
    case("shantay-jail-prison", [opened(s, [None, True], jail)] + talk(1, 2, 1, 1, 1, 2, 1, 1, 1),
         attributes={"shantay-jail": True})
    case("shantay-two-npc-args", [opened(s, ["npc:836", True])] + talk(1, 1, 1))
    # ShantayGuard: the guard 838 (Hello), the gate guard 837 and a null NPC (go talk to Shantay), (null, true).
    g = SHANTAY_GUARD
    north = (3304, 3117, 0)
    for npc in ("npc:837", None, True):
        case(f"guard-busy-{npc}", [opened(g, [npc], north)] + talk(1, 1, 1))
    case("guard-nothing", [opened(g, ["npc:838"], north)] + talk(1, 1, 2, 1))
    case("guard-other-button", [opened(g, ["npc:838"], north)] + talk(1, 1, 3, 1))
    for found in ([838], []):
        case(f"guard-no-pass-found-{len(found)}", [opened(g, ["npc:838"], north)] + talk(1, 1, 1, 1, 1, 1),
             found=found)
    for name, player, dest in [("west", (3303, 3119, 0), (3303, 3117, 0)), ("y-3304", (3305, 3304, 0), (3305, 3117, 0))]:
        case(f"guard-pass-{name}", [opened(g, ["npc:838"], player)] + talk(1, 1, 1, 1, 1, 1, 1) + talk(1, player=player)
             + [pulse(player), pulse(dest), pulse((dest[0], dest[1] + 1, 0))], items={1854: 1})
    case("guard-pass-taken-before", [opened(g, ["npc:838"], north)] + talk(1, 1, 1, 1) + [dict(op="talk", button=1)]
         + talk(1, 1, 1), items={1854: 1})
    for name, items in [("pass", {1854: 1}), ("none", {})]:
        case(f"guard-proceed-{name}", [opened(g, [None, True], north)] + talk(1, 1, 1, 1), items=items)
    case("guard-proceed-south", [opened(g, [None, True], (3303, 3115, 0))] + talk(1, 1, 1) + [pulse((3303, 3117, 0))],
         items={1854: 1})


LISTENERS = "content.region.misc.keldagrim.handlers.KeldagrimListeners"
TRAPDOOR = "content.region.misc.keldagrim.handlers.GETrapdoorDialogue"


def keldagrim_leftovers(case):
    """KeldagrimListeners (the doorways 23286/23287 "enter"), GETrapdoorDialogue (visited or not, each option and stage)
    and KeldagrimCartMethods' two rides: refused without The Giant Dwarf, else every tick of each pulse."""
    listen = [dict(op="listen", **{"class": LISTENERS})]
    case("keldagrim-listeners-define", listen)
    case("keldagrim-listeners-define-twice", listen + listen)
    for index, door, at in [(0, 23286, (2768, 10162, 0)), (1, 23287, (2940, 10178, 0)), (1, 23286, (2768, 10162, 0))]:
        case(f"keldagrim-listener-{index}-{door}", listen + [dict(op="listener", index=index, node=door, at=list(at),
                                                                    player=[at[0], at[1] + 1, at[2]])])

    def opened(player=(3140, 3504, 0)):
        return dict(op="dialogue", args=[], player=list(player), **{"class": TRAPDOOR})

    def talk(*buttons):
        return [dict(op="talk", button=b) for b in buttons]

    def ticks(n, player=None):
        out = []
        for _ in range(n):
            op = dict(op="pulse", index=0)
            if player is not None:
                op["player"] = list(player)
            out.append(op)
        return out

    case("trapdoor-ids", [dict(op="ids", **{"class": TRAPDOOR})])
    case("trapdoor-not-visited", [opened()] + talk(1, 1))
    case("trapdoor-visited-false", [opened()] + talk(2), attributes={"keldagrim-visited": False})
    visited = {"keldagrim-visited": True}
    case("trapdoor-nevermind", [opened()] + talk(2, 2), attributes=visited)
    case("trapdoor-other-button", [opened()] + talk(3, 1, 0), attributes=visited)
    case("trapdoor-travel-no-quest", [opened()] + talk(1), attributes=visited)
    case("trapdoor-travel", [opened()] + talk(1) + ticks(35, (2915, 10175, 0)), attributes=visited, locks=("requirement",))
    case("trapdoor-travel-twice", [opened()] + talk(1, 1) + ticks(3), attributes=visited, locks=("requirement",))
    case("cart-to-no-quest", [dict(op="cart")])
    case("cart-to", [dict(op="cart", player=[3140, 3504, 0])] + ticks(20) + ticks(15, (2916, 10175, 0)),
         locks=("requirement",))
    for dest in [(3140, 3507, 0), (2875, 9871, 0), (2997, 9837, 0)]:
        case(f"cart-from-{dest[0]}", [dict(op="cart", dest=list(dest), player=[2908, 10170, 0])] + ticks(28),
             locks=("requirement",))
    case("cart-from-no-quest", [dict(op="cart", dest=[3140, 3507, 0])])
