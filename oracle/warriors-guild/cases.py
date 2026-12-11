"""Designed corpus for the Warriors' Guild."""

TOKEN = 8851
SHIELD = 8856
TARGET = [2842, 3545, 1]
SETS = [
    (4278, [1155, 1117, 1075]), (4279, [1153, 1115, 1067]), (4280, [1157, 1119, 1069]), (4281, [1165, 1125, 1077]),
    (4282, [1159, 1121, 1071]), (4283, [1161, 1123, 1073]), (4284, [1163, 1127, 1079]),
]
DUMMIES = [
    [15629, 2857, 3549, 0, 10, 2], [15625, 2858, 3554, 0, 10, 0], [15628, 2859, 3549, 0, 10, 2],
    [15627, 2855, 3552, 0, 10, 3], [15630, 2855, 3550, 0, 10, 3], [15626, 2860, 3553, 0, 10, 1],
    [15624, 2856, 3554, 0, 10, 0],
]
DEFENDERS = [8844, 8845, 8846, 8847, 8848, 8849, 8850]


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def player(**over):
    base = dict(tokens=0, held={}, equipment={}, energy=100.0, location=[2855, 3545, 0], movementLocked=False,
                active=True, space=True, wields=True, style=[0, 0], attackAnim=422, levels={"0": 99, "2": 99})
    base.update(over)
    return base


def requests():
    cases = []

    def case(name, classes, ops, draws=(), players=None, **state):
        base = dict(players=players or [player(), player(location=[2850, 3540, 0])], draws=dict(random=list(draws)))
        base.update(state)
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=base, ops=[dict(op="init", classes=classes)] + ops))

    def st(who=0, **fields):
        return dict(op="set", who=who, set={}, player=fields)

    def world(**fields):
        return dict(op="set", set=fields)

    tick = dict(op="tick")

    def ticks(n):
        return dict(op="tick", n=n)

    case("init-all", ["guild", "listeners", "dust", "dummy", "shot", "animation", "cyclopes", "barrel", "catapult"], [])

    # ClaimTokenDialogue and WarriorsGuild's NPC options.
    handle = dict(op="handle", button=1)
    for tokens, space in [(0, True), (1, True), (25, True), (25, False), (-3, True)]:
        case(f"claim-{tokens}-{space}", ["guild"], [dict(op="claimOpen", npc=4288)] + [handle] * 4,
             players=[player(tokens=tokens, space=space)])
    case("claim-twice", ["guild"], [dict(op="claimOpen", npc=4286), handle, handle, handle,
                                    dict(op="claimOpen", npc=4286), handle, handle, handle],
         players=[player(tokens=7, held={str(TOKEN): 3})])
    for npc, option in [(4287, "claim-shield"), (4288, "claim-tokens"), (4286, "claim-tokens"), (4287, "talk-to")]:
        case(f"npc-{npc}-{option}", ["guild"], [dict(op="npcOption", npc=npc, option=option)])

    # WGuildListeners.
    case("shield-equip", ["listeners"], [dict(op="equip"), dict(op="unequip")], players=[player(location=TARGET)])
    case("shield-equip-away", ["listeners"], [dict(op="equip"), st(location=[2842, 3545, 0]), dict(op="equip"),
                                              st(location=[2843, 3545, 1]), dict(op="equip")])
    case("shield-equip-weapon", ["listeners"], [dict(op="equip"), dict(op="unequip")],
         players=[player(location=TARGET, equipment={"3": 1277})])
    case("shield-equip-gloves", ["listeners"], [dict(op="equip")],
         players=[player(location=TARGET, equipment={"9": 1059, "5": 1171})])

    # DustHandListeners.
    for name, at in [("north", [2861, 3553, 1]), ("north-edge", [2862, 3553, 1]), ("diagonal", [2862, 3554, 1]),
                     ("south", [2860, 3547, 1]), ("far", [2855, 3550, 1]), ("ground-floor", [2861, 3553, 0])]:
        case(f"dust-{name}", ["dust"], [dict(op="dust"), dict(op="dust")],
             players=[player(location=at, held={"8865": 1})])
    case("dust-none", ["dust"], [dict(op="dust")], players=[player(location=[2861, 3547, 1])])
    case("dust-stack", ["dust"], [dict(op="dust", amount=3), dict(op="dust", amount=2)],
         players=[player(location=[2861, 3547, 1], held={"8865": 4})])

    # DummyRoom: the pulse, then the hits.
    objects = [list(d) for d in DUMMIES] + [[15627, 2860, 3551, 0, 10, 1]]
    for i in range(7):
        case(f"dummy-cycle-{i}", ["dummy"], [ticks(9), tick, ticks(3), tick, ticks(10), ticks(4)],
             draws=[i, (i + 3) % 7], objects=objects, worldTicks=1000 + i)
    case("dummy-no-objects", ["dummy"], [ticks(10), ticks(4)], draws=[3], worldTicks=5)
    case("dummy-controlled-twice", ["dummy"], [ticks(10), ticks(4), ticks(10), ticks(4)], draws=[3, 3],
         objects=objects, worldTicks=8)

    def hit(i, who=0):
        d = DUMMIES[i]
        return dict(op="scenery", who=who, id=d[0], at=d[1:4], type=d[4], rotation=d[5], option="hit")

    view = dict(op="scenery", id=15656, at=[2856, 3552, 0], option="view")
    case("dummy-before-pulse", ["dummy"], [hit(0), view])
    # (style, bonus) of the player: the stab dummy wants bonus 0, the controlled one style 2.
    for i, style in [(0, [1, 0]), (0, [0, 1]), (1, [3, 1]), (2, [0, 2]), (2, [2, 1]), (3, [2, 0]), (3, [1, 1]),
                     (4, [3, 2]), (5, [1, 2]), (6, [0, 0]), (6, [1, 0])]:
        case(f"dummy-hit-{i}-{style[0]}-{style[1]}", ["dummy"],
             [ticks(10), hit(i), hit(i), hit((i + 1) % 7), ticks(4), hit(i), ticks(10), hit(i), view],
             draws=[i, i], objects=objects, worldTicks=300,
             players=[player(style=style, attackAnim=390 + i)])
    case("dummy-two-players", ["dummy"], [ticks(10), hit(6), hit(6, who=1), world(worldTicks=310), ticks(14),
                                          hit(6), hit(6, who=1)],
         draws=[6, 6], objects=objects, worldTicks=300)

    # ShotPutRoom and the shot put dialogue.
    def throw(pile, who=0):
        return dict(op="scenery", who=who, id=pile, at=[2862, 3548, 1], option="throw")

    at_throw = [2861, 3547, 1]
    case("shot-hands", ["shot"], [throw(15664)], players=[player(location=at_throw, equipment={"3": 1277})])
    case("shot-shield", ["shot"], [throw(15665)], players=[player(location=at_throw, equipment={"5": 1171})])
    case("shot-gloves", ["shot"], [throw(15665)], players=[player(location=at_throw, equipment={"9": 1059})])
    case("shot-tired", ["shot"], [throw(15664), st(energy=10.0), throw(15664)],
         players=[player(location=at_throw, energy=9.75)])
    case("shot-take", ["shot"], [dict(op="item", id=8858, option="take", ground=True, at=[2865, 3547, 1]),
                                 dict(op="item", id=8859, option="take", ground=True, at=[2865, 3553, 1])])
    case("shot-destination", ["shot"], [dict(op="destination", id=15664, at=[2862, 3548, 1]),
                                        dict(op="destination", id=15665, at=[2862, 3554, 1])])
    case("shot-face", ["shot"], [throw(15664), tick, tick, tick, throw(15665), ticks(2)],
         players=[player(location=at_throw)])

    def shot(name, low, button, draws, energy=100.0, dust=False, n=12):
        attrs = [st(location=at_throw)]
        ops = attrs + [dict(op="shotOpen", low=low), dict(op="handle", button=button)] + [tick] * n
        if dust:
            ops = [dict(op="dust")] + ops
        case(f"shot-{name}", ["shot", "dust"], ops, draws=draws,
             players=[player(location=[2861, 3547, 1], energy=energy, held={"8865": 1})])

    for button in [1, 2, 3]:
        shot(f"low-{button}", True, button, [5, 3, 7])
        shot(f"heavy-{button}", False, button, [5, 11, 0])
    shot("fumble-low", True, 1, [0])
    shot("fumble-heavy", False, 2, [0])
    shot("one-yard", True, 3, [4, 5, 0], energy=40.0)
    shot("two-yards", False, 1, [9, 4, 1], energy=55.5)
    shot("far", True, 1, [1, 0, 11], energy=0.0)
    shot("tired", False, 3, [12, 11, 6], energy=12.25)
    shot("dusted", False, 1, [3, 8], dust=True)
    shot("dusted-fumble", True, 2, [0], dust=True)
    shot("button-4", True, 4, [])
    case("shot-inactive", ["shot"], [st(location=at_throw), dict(op="shotOpen", low=True),
                                     dict(op="handle", button=2), tick, st(active=False), tick, tick, tick],
         draws=[3, 2, 5])

    # AnimationRoom and AnimatedArmour.
    animator = [2851, 3536, 0]

    def use(item, who=0):
        return dict(op="use", who=who, item=item, id=15621, at=animator)

    def spawned(s, **extra):
        return [use(SETS[s][1][1]), ticks(5), ticks(4), tick]

    full = {str(i): 1 for i in SETS[0][1]}
    case("animate-missing", ["animation"], [use(1155), use(1)], players=[player(held={"1155": 1, "1117": 1})])
    for s in range(7):
        held = {str(i): 1 for i in SETS[s][1]}
        case(f"animate-set-{s}", ["animation"], spawned(s) + [use(SETS[s][1][0]), dict(op="armourTick")],
             players=[player(location=[2851, 3537, 0], held=held)])
    case("animate-gone", ["animation"], [use(1155), st(held={"1155": 1, "1117": 1}), ticks(5), ticks(5)],
         players=[player(held=full)])
    case("animate-inactive", ["animation"], [use(1075), tick, st(active=False), ticks(5)], players=[player(held=full)])
    case("animate-logout", ["animation"], [use(1117), ticks(5), dict(op="logout"), ticks(4), tick],
         players=[player(held=full)])
    base = spawned(0)
    case("armour-tick", ["animation"], base + [dict(op="armourTick"), dict(op="armourImpact", by=0),
                                               dict(op="armourTick")], players=[player(held=full)])
    for life, draws in [([5, 60], [1]), ([5, 60], [2, 5]), ([6, 60], []), ([0, 9], [0]), ([3, 40], [1, 7])]:
        case(f"armour-impact-{life[0]}-{life[1]}-{draws}", ["animation"],
             base + [world(npcLife=life), dict(op="armourImpact", by=0), dict(op="armourImpact", by=1),
                     dict(op="armourTick")], draws=draws, players=[player(held=full), player()])
    case("armour-attackable", ["animation"], base + [dict(op="armourAttackable", by=1), dict(op="armourAttackable", by=0),
                                                     world(attackable=False), dict(op="armourAttackable", by=0)],
         players=[player(held=full), player()])
    for draws in [[0], [1, 0], [1, 1], [1, 2], [179], [2]]:
        for s in [0, 6]:
            held = {str(i): 1 for i in SETS[s][1]}
            case(f"armour-death-{s}-{draws}", ["animation"],
                 spawned(s) + [dict(op="armourDeath", killer=0), use(SETS[s][1][2])],
                 draws=draws, players=[player(held=held)])
    case("armour-death-null", ["animation"], base + [dict(op="armourDeath"), use(1155)], players=[player(held=full)])
    case("armour-leave", ["animation"], base + [dict(op="zone", zone="animation", event="leave"),
                                                dict(op="zone", zone="animation", event="leave"), use(1155)],
         players=[player(held=full)])
    case("animation-leave-empty", ["animation"], [dict(op="zone", zone="animation", event="leave", logout=True)])

    # CyclopesRoom and KamfreenaDial.
    door_out = [2847, 3541, 2]

    def door(who=0, id=15641):
        return dict(op="scenery", who=who, id=id, at=door_out, option="open")

    case("cyclopes-poor", ["cyclopes"], [door(), door(id=15644)],
         players=[player(location=[2846, 3541, 2], held={str(TOKEN): 99})])
    for name, extra in [("none", {}), ("held", dict(held={str(TOKEN): 150, "8847": 1})),
                        ("worn", dict(equipment={"5": 8850})), ("both", dict(held={str(TOKEN): 150, "8844": 1},
                                                                             equipment={"5": 8846}))]:
        fields = dict(location=[2846, 3541, 2], held={str(TOKEN): 150})
        fields.update(extra)
        case(f"cyclopes-entry-{name}", ["cyclopes"], [door(), door(), door()], players=[player(**fields)])
    for index in [-1, 0, 3, 5, 6]:
        case(f"kamfreena-{index}", ["cyclopes"], [dict(op="kamOpen", index=index), handle, handle, handle])
    rich = player(location=[2846, 3541, 2], held={str(TOKEN): 125})
    case("cyclopes-room", ["cyclopes"],
         [dict(op="kamOpen", index=-1), handle, door(), ticks(5), ticks(90), ticks(5), ticks(100), st(held={str(TOKEN): 9}), ticks(100),
          ticks(5), st(movementLocked=True), ticks(5), world(objects=[[15641, 2847, 3541, 2, 0, 1]]), ticks(5),
          st(location=door_out), ticks(5), ticks(5)],
         players=[rich])
    case("cyclopes-room-locked-elsewhere", ["cyclopes"],
         [dict(op="kamOpen", index=-1), handle, door(), st(held={}, movementLocked=True), ticks(100), ticks(5)],
         players=[rich], objects=[[15641, 2847, 3541, 2, 0, 1]])
    case("cyclopes-leave-door", ["cyclopes"],
         [dict(op="kamOpen", index=-1), handle, door(), st(location=[2848, 3541, 2]), door(), ticks(5), ticks(5)],
         players=[rich])
    case("cyclopes-two", ["cyclopes"],
         [dict(op="kamOpen", index=-1), handle, door(), dict(op="kamOpen", who=1, index=-1), handle, door(who=1),
          ticks(100), dict(op="zone", zone="cyclopes", event="leave", logout=True), ticks(100),
          dict(op="logout", who=1)],
         players=[rich, player(location=[2846, 3541, 2], held={str(TOKEN): 100})])
    for npc in [4291, 4292, 4290]:
        for draw in [10, 9]:
            case(f"cyclopes-death-{npc}-{draw}", ["cyclopes"],
                 [dict(op="zone", zone="cyclopes", event="death", npc=npc, at=[2860, 3550, 2])], draws=[draw])
    for name, fields in [("bronze", dict(held={"8844": 1})), ("rune", dict(equipment={"5": 8850})),
                         ("dragon-held", dict(held={"8849": 1}))]:
        case(f"cyclopes-death-{name}", ["cyclopes"],
             [dict(op="zone", zone="cyclopes", event="death", npc=4292, at=[2861, 3551, 2])], draws=[10],
             players=[player(**fields)])

    # BarrelRoom.
    pile = dict(op="scenery", id=15668, at=[2866, 3540, 0], option="pick-up")
    case("barrel-tired", ["barrel"], [pile], players=[player(energy=4.5)])
    case("barrel-hands", ["barrel"], [pile], players=[player(equipment={"3": 1277})])
    case("barrel-helm", ["barrel"], [pile], players=[player(equipment={"0": 1153})])
    for draws in [[50], [97, 98, 99], [3, 3, 3, 3, 3, 3]]:
        case(f"barrel-{len(draws)}", ["barrel"],
             [pile, ticks(3), ticks(5), pile, ticks(3)] + [ticks(5)] * (len(draws) - 1),
             draws=draws, players=[player(energy=100.0)])
    case("barrel-stack", ["barrel"],
         [pile, ticks(3)] + [pile, ticks(3)] * 5 + [ticks(5), ticks(5)], draws=[0] * 5 + [101] + [0] * 5,
         players=[player(energy=100.0)])
    case("barrel-locked", ["barrel"], [pile, ticks(3), st(movementLocked=True), ticks(5), st(movementLocked=False),
                                       ticks(5), dict(op="zone", zone="barrel", event="leave"), ticks(5)],
         draws=[1], players=[player(energy=60.0)])
    case("barrel-leave", ["barrel"], [dict(op="zone", zone="barrel", event="leave"), pile, ticks(3),
                                      dict(op="zone", zone="barrel", event="leave"), ticks(5), pile, ticks(3)])
    case("barrel-inactive", ["barrel"], [pile, tick, st(active=False), ticks(3)])
    case("barrel-two", ["barrel"], [pile, dict(op="scenery", who=1, id=15668, at=[2866, 3540, 0], option="pick-up"),
                                    ticks(3), ticks(5), ticks(5)], draws=[100, 2, 0, 0],
         players=[player(energy=100.0), player(energy=30.0)])

    # CatapultRoom.
    enter = dict(op="zone", zone="catapult", event="enter")
    obj = [[15616, 2840, 3552, 1, 10, 2]]
    case("catapult-buttons", ["catapult"], [dict(op="component", button=b) for b in [0, 1, 2, 3, 4, 8, 9, 10, 11, 12, 13, -1]])
    case("catapult-wield", ["catapult"], [dict(op="item", id=SHIELD, option="wield"), st(location=TARGET),
                                          dict(op="item", id=SHIELD, option="wield")],
         players=[player(location=[2842, 3546, 1])])
    case("catapult-wield-weapon", ["catapult"], [dict(op="item", id=SHIELD, option="wield")],
         players=[player(location=TARGET, equipment={"3": 1277})])
    case("catapult-wield-refused", ["catapult"], [dict(op="item", id=SHIELD, option="wield")],
         players=[player(location=TARGET, wields=False)])
    case("catapult-view", ["catapult"], [dict(op="scenery", id=15657, at=[2843, 3549, 1], option="view")])
    for attack in range(4):
        for defence in [None, attack, (attack + 1) % 4]:
            ops = [enter]
            if defence is not None:
                ops.append(dict(op="component", button=defence if defence < 2 else defence + 9))
            ops += [ticks(10), ticks(7), ticks(3)]
            case(f"catapult-{attack}-{defence}", ["catapult"], ops, draws=[attack, 1], objects=obj,
                 players=[player(location=TARGET, equipment={"5": SHIELD})])
    case("catapult-no-shield", ["catapult"], [enter, ticks(17)], draws=[2], players=[player(location=TARGET)])
    case("catapult-off-target", ["catapult"], [enter, ticks(17)], draws=[3],
         players=[player(location=[2843, 3545, 1], equipment={"5": SHIELD})])
    case("catapult-ground-floor", ["catapult"], [enter, ticks(10)], players=[player(location=[2842, 3545, 0])])
    case("catapult-inactive", ["catapult"], [enter, ticks(10), st(active=False), ticks(7)], draws=[0],
         players=[player(location=TARGET, equipment={"5": SHIELD})])
    case("catapult-twice", ["catapult"], [enter, enter, ticks(10), dict(op="zone", zone="catapult", event="leave"),
                                          ticks(10), dict(op="zone", zone="catapult", event="leave"), ticks(10),
                                          ticks(10), enter, ticks(10)],
         draws=[0, 1, 2, 3], objects=obj, players=[player(location=TARGET, equipment={"5": SHIELD})])
    case("catapult-leave-shield", ["catapult"], [dict(op="zone", zone="catapult", event="leave"),
                                                 st(equipment={"5": 1171}), dict(op="zone", zone="catapult", event="leave")],
         players=[player(location=TARGET, equipment={"5": SHIELD})])
    case("catapult-moved", ["catapult"], [dict(op="zone", zone="catapult", event="moved", last=[2842, 3546, 1]),
                                          dict(op="zone", zone="catapult", event="moved", last=TARGET),
                                          dict(op="zone", zone="catapult", event="moved", last=TARGET)],
         players=[player(location=[2842, 3546, 1], equipment={"5": SHIELD})])
    return cases
