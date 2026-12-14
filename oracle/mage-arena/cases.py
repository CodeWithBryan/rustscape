"""Designed Mage Arena corpus: each case a declared state and a list of operations."""

SARA_CAPE, GUTHIX_CAPE, ZAM_CAPE = 2412, 2413, 2414
SARA_STAFF, GUTHIX_STAFF, ZAM_STAFF = 2415, 2416, 2417
SARA_STATUE, ZAM_STATUE, GUTHIX_STATUE = 2873, 2874, 2875
POOL_ARENA, POOL_BANK = 2878, 2879
STATUES = {SARA_STATUE: (2513, 4715, 0), ZAM_STATUE: (2509, 4719, 0), GUTHIX_STATUE: (2505, 4715, 0)}


def player(name="a", location=(3105, 3934, 0), stage=0, boss=0, magic=75, inventory=(), equipment=(), bank=(),
           space=True, active=True, in_arena=True, attributes=None):
    return dict(name=name, location=list(location), kolodionStage=stage, kolodionBoss=boss, magic=magic,
                inventory=list(inventory), equipment=list(equipment), bank=list(bank), space=space, active=active,
                inArena=in_arena, attributes=attributes or {})


def state(players=None, rolls=(), roll_default=0, ground=()):
    return dict(players=players or [player()], rolls=list(rolls), rollDefault=roll_default,
                ground=[list(g) for g in ground], serverName="2009Scape")


BOOT = dict(op="boot")


def scenery(id, at=(0, 0, 0)):
    return dict(kind="scenery", id=id, at=list(at))


def ground(id, at=(2513, 4714, 0)):
    return dict(kind="ground", id=id, at=list(at))


def item(id):
    return dict(kind="item", id=id)


def handle(node, option, p=0):
    return dict(op="handle", node=node, option=option, player=p)


def pulse(index=0):
    return dict(op="pulse", index=index)


def pulses(index, n):
    return [pulse(index) for _ in range(n)]


def P(i=0):
    return dict(player=i)


def N(serial):
    return dict(npc=serial)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    add("boot", state(), [BOOT])

    # The pools.
    for stage in [0, 1, 2, 3]:
        for pool in [POOL_ARENA, POOL_BANK]:
            add(f"pool {pool} at stage {stage}", state([player(stage=stage, location=(2542, 4719, 0))]),
                [BOOT, handle(scenery(pool, (2542, 4720, 0)), "step-into")]
                + ([dict(op="action", button=1), *pulses(0, 5)] if stage >= 2 else pulses(0, 1) + pulses(1, 1)))
    for at, attrs in [((2542, 4716, 0), {}), ((2542, 4722, 0), {}), ((2540, 4720, 0), {}), ((2545, 4720, 0), {}),
                      ((2541, 4719, 0), {}), ((2542, 4718, 0), {"mb-loc": [2540, 4720, 0], "mb-dir": "EAST"})]:
        add(f"pool destination from {at}", state([player(location=at, attributes=attrs)]),
            [BOOT, dict(op="destination", player=0, id=POOL_ARENA, at=[2542, 4720, 0]),
             handle(scenery(POOL_ARENA, (2542, 4720, 0)), "step-into"), pulse(0), pulse(1)])
    add("pool with remembered direction enters", state([player(stage=2, location=(2542, 4718, 0),
                                                              attributes={"mb-loc": [2542, 4718, 0], "mb-dir": "NORTH"})]),
        [BOOT, dict(op="destination", player=0, id=POOL_ARENA, at=[2542, 4720, 0]),
         handle(scenery(POOL_ARENA), "step-into"), dict(op="action", button=1), *pulses(0, 6)])
    add("bank pool has no destination", state([player(stage=2)]),
        [BOOT, dict(op="destination", player=0, id=POOL_BANK, at=[2509, 4688, 0]),
         dict(op="destination", player=0, id=1, at=[0, 0, 0])])
    add("pool action pending twice", state([player(stage=3)]),
        [BOOT, handle(scenery(POOL_BANK), "step-into"), handle(scenery(POOL_ARENA), "step-into"),
         dict(op="action", button=1), dict(op="action", button=2), *pulses(0, 4), *pulses(1, 4)])

    # The statues.
    for statue, at in STATUES.items():
        add(f"pray at {statue}", state([player()]),
            [BOOT, dict(op="destination", player=0, id=statue, at=list(at)), handle(scenery(statue, at), "pray at"),
             dict(op="action", button=1), pulse(0), dict(op="capes")])
        add(f"pray at {statue} with the cape there", state([player()], ground=[(2412 + [SARA_STATUE, GUTHIX_STATUE, ZAM_STATUE].index(statue), at[0], at[1] - 1, 0)]),
            [BOOT, handle(scenery(statue, at), "pray at"), dict(op="action", button=1), pulse(0)])
    for where in ["inventory", "equipment", "bank"]:
        add(f"pray with a cape in the {where}", state([player(**{where: [ZAM_CAPE]})]),
            [BOOT, handle(scenery(SARA_STATUE, STATUES[SARA_STATUE]), "Pray at"), dict(op="capes")])
    add("pray at a statue under another cape", state([player(equipment=[SARA_CAPE], inventory=[GUTHIX_CAPE])]),
        [BOOT, handle(scenery(GUTHIX_STATUE, STATUES[GUTHIX_STATUE]), "pray at"), dict(op="capes")])

    # The capes.
    for cape in [SARA_CAPE, GUTHIX_CAPE, ZAM_CAPE]:
        add(f"take {cape}", state([player()]), [BOOT, handle(ground(cape), "take"), dict(op="walk", node=ground(cape))])
        add(f"take {cape} holding one", state([player(inventory=[SARA_CAPE])]),
            [BOOT, handle(ground(cape), "Take")])
        add(f"drop {cape}", state([player(inventory=[cape])]),
            [BOOT, handle(item(cape), "drop"), dict(op="capes"), dict(op="walk", node=item(cape))])
    add("drop a cape not held", state([player()]), [BOOT, handle(item(ZAM_CAPE), "drop")])
    add("drop option on a ground cape", state([player(inventory=[GUTHIX_CAPE])]), [BOOT, handle(ground(GUTHIX_CAPE), "drop")])
    add("take an inventory cape", state([player()]), [BOOT, handle(item(SARA_CAPE), "take")])
    add("cape option on a scenery", state([player()]), [BOOT, handle(scenery(SARA_CAPE), "take"), handle(scenery(ZAM_CAPE), "drop")])
    add("other ids", state([player(inventory=[995])]),
        [BOOT, handle(ground(995), "take"), handle(item(995), "drop"), handle(scenery(1), "open"),
         handle(item(SARA_STAFF), "drop"), dict(op="walk", node=scenery(2878))])
    add("capes in each place", state([player(equipment=[GUTHIX_CAPE], inventory=[ZAM_CAPE])]), [dict(op="capes")])
    add("cape in the bank only", state([player(bank=[SARA_CAPE])]), [dict(op="capes")])

    # The zone.
    for logout in [False, True]:
        for in_arena in [False, True]:
            add(f"leave logout={logout} in arena={in_arena}", state([player(in_arena=in_arena)]),
                [BOOT, dict(op="create", player=0), dict(op="leave", player=0, logout=logout)]
                + ([] if logout else [pulse(0)]) + [dict(op="session", player=0)])
        add(f"leave logout={logout} without a session", state([player(in_arena=False)]),
            [BOOT, dict(op="leave", player=0, logout=logout)] + ([] if logout else [pulse(0)]))
    attack = []
    for style in ["MELEE", "RANGE", "MAGIC"]:
        attack += [dict(op="attack", attacker=P(1), target=P(0), style=style),
                   dict(op="attack", attacker=N(2), target=P(0), style=style),
                   dict(op="attack", attacker=N(3), target=P(0), style=style),
                   dict(op="attack", attacker=N(4), target=P(0), style=style),
                   dict(op="attack", attacker=P(0), target=N(2), style=style),
                   dict(op="attack", attacker=P(0), target=P(1), style=style)]
    add("continue attack", state([player(), player("b")]),
        [BOOT, dict(op="create", player=0), dict(op="kolodion", id=908, at=[3100, 3930, 0]),
         dict(op="mage", id=913, at=[3100, 3927, 0]), *attack, dict(op="close", session=0), *attack])

    # The session and Kolodion.
    add("first fight", state([player()], rolls=[2, 5, 1]),
        [BOOT, dict(op="create", player=0), dict(op="session", player=0), dict(op="start", session=0), *pulses(0, 9),
         dict(op="tick", npc=2), dict(op="npc", npc=2, attacking=True), dict(op="tick", npc=2),
         dict(op="impact", npc=2, victim=P(0)), dict(op="impact", npc=2, victim=P(0))])
    for boss in range(1, 7):
        add(f"continue against form {boss}", state([player(boss=boss)], rolls=[1]),
            [BOOT, dict(op="create", player=0), dict(op="start", session=0), dict(op="session", player=0)])
    add("negative boss", state([player(boss=-1)]), [BOOT, dict(op="create", player=0)])
    for boss in range(0, 5):
        ops = [BOOT, dict(op="create", player=0), dict(op="death", npc=2, killer=P(0))]
        ops += pulses(0, 7)
        add(f"kill form {boss}", state([player(boss=boss)]), ops + [dict(op="session", player=0)])
    add("killed by another", state([player(), player("b")]),
        [BOOT, dict(op="create", player=0), dict(op="death", npc=2, killer=P(1)),
         dict(op="plain", id=1, at=[3100, 3930, 0]), dict(op="death", npc=2, killer=N(3))])
    add("inactive player clears", state([player(active=False)]),
        [BOOT, dict(op="create", player=0), dict(op="tick", npc=2)])
    add("hooks", state([player(), player("b")], rolls=[9, 3, 0]),
        [BOOT, dict(op="create", player=0)]
        + [dict(op="attackable", npc=2, entity=e, style=s) for e in [P(0), P(1), N(2)] for s in ["MAGIC", "MELEE"]]
        + [dict(op="select", npc=2, target=t) for t in [P(0), P(1), N(2)]]
        + [dict(op="impact", npc=2, victim=P(1)), dict(op="impact", npc=2, victim=P(1)), dict(op="impact", npc=2, victim=P(1))])
    add("a second session replaces the first", state([player(boss=2)], rolls=[0, 1]),
        [BOOT, dict(op="create", player=0), dict(op="create", player=0), dict(op="session", player=0),
         dict(op="close", session=0), dict(op="session", player=0), dict(op="start", session=1),
         dict(op="close", session=1), dict(op="session", player=0), dict(op="tick", npc=2)])
    add("sessionless kolodion", state([player()], rolls=[2]),
        [BOOT, dict(op="kolodion", id=909, at=[3106, 3934, 0]), dict(op="init", npc=2), dict(op="tick", npc=2),
         dict(op="attackable", npc=2, entity=P(0), style="MAGIC"), dict(op="attackable", npc=2, entity=P(0), style="RANGE"),
         dict(op="select", npc=2, target=N(2)), dict(op="select", npc=2, target=P(0)),
         dict(op="death", npc=2, killer=P(0))])
    add("kolodion of another id", state([player()]),
        [BOOT, dict(op="kolodion", id=1, at=[3106, 3934, 0]), dict(op="init", npc=2)])
    add("the end form's death", state([player(boss=5)]),
        [BOOT, dict(op="create", player=0), dict(op="death", npc=2, killer=P(0))])
    add("a death mid transform", state([player(boss=1)]),
        [BOOT, dict(op="create", player=0), dict(op="death", npc=2, killer=P(0)), *pulses(0, 3),
         dict(op="death", npc=2, killer=P(0)), *pulses(0, 4), *pulses(1, 7)])

    # The battle mages.
    for mid in [912, 913, 914]:
        add(f"battle mage {mid}", state([player(equipment=[SARA_CAPE]), player("b"), player("c", in_arena=False)],
                                        rolls=[5, 6, 9, 10, 0]),
            [BOOT, dict(op="mage", id=mid, at=[3100, 3927, 0]), dict(op="init", npc=2), dict(op="tick", npc=2),
             dict(op="npc", npc=2, attacking=True), dict(op="tick", npc=2), dict(op="tick", npc=2),
             dict(op="npc", npc=2, inCombat=True), dict(op="tick", npc=2), dict(op="tick", npc=2),
             dict(op="npc", npc=2, attacking=True, inCombat=True), dict(op="tick", npc=2),
             dict(op="select", npc=2, target=P(0)), dict(op="select", npc=2, target=P(1)),
             dict(op="select", npc=2, target=P(2)), dict(op="select", npc=2, target=N(2)),
             dict(op="create", player=1), dict(op="create", player=2),
             dict(op="select", npc=2, target=P(1)), dict(op="select", npc=2, target=P(2))])
    add("battle mage of another id", state([player()], rolls=[0]),
        [BOOT, dict(op="mage", id=1, at=[3100, 3927, 0]), dict(op="tick", npc=2), dict(op="npc", npc=2, attacking=True),
         dict(op="tick", npc=2), dict(op="select", npc=2, target=N(2)), dict(op="select", npc=2, target=P(0)),
         dict(op="init", npc=2)])

    # The dialogues.
    def talk(key, buttons, st, npc_id=905):
        return [BOOT, dict(op="plain", id=npc_id, at=[3105, 3933, 0]), dict(op="open", player=0, key=key, npc=2)] + [
            dict(op="dialogue", player=0, button=b) for b in buttons]
    for stage in [0, 1, 2, 3]:
        for magic in [59, 60]:
            add(f"kolodion stage {stage} magic {magic} first", state([player(stage=stage, magic=magic)]), talk(905, [1] * 8, None))
    add("kolodion to the fight", state([player(magic=75)], rolls=[1]), talk(905, [1] * 16, None)
        + [dict(op="session", player=0), *pulses(0, 9)])
    for path in [[1, 2], [1, 1, 1, 2], [1, 1, 1, 1, 1, 1, 1, 1, 2], [1, 3, 1, 1], [1, 2, 1, 1, 1], [1, 4, 1]]:
        add(f"kolodion choices {path}", state([player(magic=99)]), talk(905, path, None))
    add("kolodion return fight", state([player(stage=1, boss=3)], rolls=[2]), talk(905, [1, 1], None) + [dict(op="session", player=0)])
    add("kolodion return fight past the end", state([player(stage=1, boss=6)]), talk(905, [1, 1], None))
    add("kolodion without an npc", state([player()]), [BOOT, dict(op="open", player=0, key=905)])
    add("dialogue before open", state([player()]), [BOOT, dict(op="dialogue", player=0, button=1)])
    for path in [[1, 1, 1, 1, 1], [1, 1, 2, 1, 1, 1, 1, 1], [1, 1, 3, 1]]:
        add(f"lundail {path}", state([player()]), talk(903, path, None, 903))
    add("lundail without an npc", state([player()]), [BOOT, dict(op="open", player=0, key=903)])
    for stage in [0, 1, 2, 3]:
        add(f"guardian stage {stage}", state([player(stage=stage)]), talk(904, [1, 1, 1, 1, 1], None, 904))
    add("guardian reward shop", state([player(stage=3)]), talk(904, [1, 1, 1], None, 904))
    add("guardian reward no thanks", state([player(stage=3)]), talk(904, [1, 1, 2, 1, 1, 1], None, 904))
    for where, extra in [("inventory", dict(inventory=[ZAM_CAPE])), ("equipment", dict(equipment=[GUTHIX_CAPE])),
                         ("bank", dict(bank=[SARA_CAPE])), ("no space", dict(inventory=[SARA_CAPE], space=False))]:
        add(f"guardian staff with the cape in {where}", state([player(stage=2, **extra)]),
            talk(904, [1, 1, 1, 1, 1, 1], None, 904))
    add("guardian cape gone before the staff", state([player(stage=2, inventory=[ZAM_CAPE])]),
        talk(904, [1, 1], None, 904) + [handle(item(ZAM_CAPE), "drop"), dict(op="dialogue", player=0, button=1)])
    add("guardian without an npc", state([player(stage=2)]), [BOOT, dict(op="open", player=0, key=904)])
    return cases
