"""Designed cases for the Pest Control game corpus (see generate.py and adapters/oracle/W.java for the world).

Region 0's base is (6400, 2560); a game started with five players makes the portals n0 to n3, the squire n4, the
Void Knight n5, then the pests in spawn order.
"""

BASE = (6400, 2560)
# [id, local x, local y, type, rotation]: barricades and gates on OBJECT_OFFSETS, a phantom, a turret tower.
OBJECTS = [
    [14227, 42, 18, 0, 1], [14228, 43, 18, 9, 1], [14229, 44, 18, 9, 1], [14230, 45, 18, 0, 1],
    [14231, 32, 15, 0, 1], [14232, 33, 15, 0, 1],
    [14233, 46, 33, 0, 0], [14235, 46, 32, 0, 0],
    [14234, 32, 25, 0, 1], [14236, 33, 25, 0, 1],
    [14241, 19, 32, 0, 2], [14243, 19, 33, 0, 2],
    [14237, 49, 33, 0, 3], [14239, 49, 32, 0, 3],
    [25636, 52, 27, 10, 0], [14227, 52, 27, 0, 0],
    [14296, 45, 41, 10, 0], [14296, 42, 26, 10, 0], [14296, 20, 41, 10, 0], [14296, 23, 26, 10, 1],
    [1, 10, 10, 10, 0],
]


def player(name, **kw):
    d = dict(name=name)
    d.update(kw)
    return d


def team(n, combat=60):
    return [player(f"p{i}", combat=combat + i) for i in range(n)]


def at(x, y):
    return [BASE[0] + x, BASE[1] + y, 0]


def start_ops(n=5, boat=0):
    ops = [dict(op="boot")]
    ops += [dict(op="start", player=f"p{i}", boat=boat) for i in range(n)]
    ops += [dict(op="set", activityTicks=[boat, 499]), dict(op="tick", n=1)]
    return ops


def game(name, ops, n=5, boat=0, state=None, **extra):
    s = dict(players=team(n), objects=OBJECTS, ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0], bools=[True])
    s.update(state or {})
    s.update(extra)
    return dict(name=name, state=s, ops=start_ops(n, boat) + ops)


def requests():
    cases = []
    add = cases.append
    add(dict(name="boot", state={}, ops=[dict(op="boot")]))
    add(dict(name="no activities", state=dict(players=team(1)), ops=[
        dict(op="start", player="p0", boat=0), dict(op="leave", player="p0", boat=0)]))

    # Boarding: combat requirements, admins, the lander interface, the queue's order by priority.
    for boat in range(3):
        add(dict(name=f"board {boat}", state=dict(players=[
            player("low", combat=39), player("admin", combat=3, admin=True), player("ok", combat=100, points=17),
            player("mid", combat=70)]), ops=[dict(op="boot")] + [
            dict(op="start", player=p, boat=boat) for p in ["low", "admin", "ok", "mid"]]))
    prio = [player(f"p{i}", combat=100, attrs=dict(pc_prior=v)) for i, v in enumerate([0, 3, 1, 5, 2, 2, 4, 0, 1])]
    add(dict(name="priority queue", state=dict(players=prio), ops=[dict(op="boot")] + [
        dict(op="start", player=f"p{i}", boat=0) for i in range(9)] + [
        dict(op="leave", player="p3", boat=0), dict(op="leave", player="p0", boat=0, logout=True),
        dict(op="landerLeave", player="p1"), dict(op="landerLeave", player="p5", logout=True),
        dict(op="landerLeave", player="p5"),
        dict(op="landerInteract", player="p2", id=14314), dict(op="landerInteract", player="p2", id=14314),
        dict(op="landerInteract", player="p4", id=25629), dict(op="landerInteract", player="p4", id=1),
        dict(op="landerTeleport", player="p6", type=0), dict(op="landerTeleport", player="p6", type=-1),
        dict(op="landerTeleport", player="p2", type=1)]))

    # The activity pulse: the departure times, too few players, a full boat, the start.
    add(dict(name="pulse too few", state=dict(players=team(4)), ops=[dict(op="boot")] + [
        dict(op="start", player=f"p{i}", boat=0) for i in range(4)] + [
        dict(op="tick", n=101), dict(op="set", activityTicks=[0, 448]), dict(op="tick", n=3),
        dict(op="set", activityTicks=[0, 494]), dict(op="tick", n=7), dict(op="tick", n=99)]))
    add(dict(name="pulse full boat", state=dict(players=[player(f"p{i}", combat=100) for i in range(27)],
                                                ints=[1, 2, 0, 3, 1, 4, 2, 5, 3, 0] * 6, bools=[False]),
             ops=[dict(op="boot")] + [dict(op="start", player=f"p{i}", boat=1) for i in range(27)] + [
                 dict(op="tick", n=4)]))
    add(dict(name="pulse start veteran", state=dict(players=team(6, combat=110),
                                                    ints=[0, 0, 0] + [1, 2] * 6, bools=[False]),
             ops=[dict(op="boot")] + [dict(op="start", player=f"p{i}", boat=2) for i in range(6)] + [
                 dict(op="set", entity="p2", connected=False), dict(op="set", activityTicks=[2, 499]),
                 dict(op="tick", n=1), dict(op="tick", n=2)]))
    for boat in range(3):
        add(game(f"start {boat}", [dict(op="tick", n=1)], boat=boat, state=dict(players=team(5, combat=120))))

    # The session: its minutes, the shields, the end by time, the squire's death, an inactive region.
    add(game("session shields", [
        dict(op="set", sessionTicks=[0, 49]), dict(op="tick", n=1),
        dict(op="set", sessionTicks=[0, 99]), dict(op="update", session=0),
        dict(op="set", sessionTicks=[0, 149]), dict(op="update", session=0),
        dict(op="set", sessionTicks=[0, 199]), dict(op="update", session=0),
        dict(op="set", sessionTicks=[0, 300]), dict(op="update", session=0)]))
    add(game("session time out", [
        dict(op="zeal", session=0, player="p0", amount=60), dict(op="zeal", session=0, player="p1", amount=49),
        dict(op="zeal", session=0, player="p2", amount=400), dict(op="set", entity="p3", loc=[3000, 3000, 0]),
        dict(op="set", sessionTicks=[0, 1999]), dict(op="tick", n=1), dict(op="tick", n=1),
        dict(op="update", session=0)], state=dict(players=[
            player("p0", combat=60), player("p1", combat=61, adds=[False]), player("p2", combat=90, poisoned=True,
                                                                                   adds=[False]),
            player("p3", combat=63), player("p4", combat=64)])))
    add(game("session squire dies", [
        dict(op="set", entity="n4", active=False), dict(op="tick", n=1), dict(op="end", session=0, success=True)]))
    add(game("session region inactive", [dict(op="set", region=0, active=False), dict(op="tick", n=2)]))
    add(game("session messages", [
        dict(op="set", entity="p1", active=False), dict(op="message", session=0, text="hello"),
        dict(op="zeal", session=0, player="p0", amount=51), dict(op="zeal", session=0, player="p0", amount=300)]))
    add(game("session minutes", [dict(op="set", sessionTicks=[0, 100]), dict(op="update", session=0),
                                 dict(op="set", sessionTicks=[0, 1900]), dict(op="update", session=0)]))

    # Deaths in and out of the game.
    add(game("activity death", [
        dict(op="activityDeath", player="p0", boat=0), dict(op="set", entity="p1", loc=[2600, 2600, 0]),
        dict(op="activityDeath", player="p1", boat=0), dict(op="islandDeath", player="p2")]))
    add(dict(name="death outside", state=dict(players=team(1)), ops=[
        dict(op="boot"), dict(op="activityDeath", player="p0", boat=1),
        dict(op="set", entity="p0", loc=[2650, 2600, 0]), dict(op="activityDeath", player="p0", boat=0)]))

    # Portals: spawning by the session's ticks, every pest kind, the life points, the impacts, the deaths.
    for i, ints in enumerate([[0, 2, 1, 0, 2, 1, 3, 0, 4, 1], [3, 0, 3, 1, 3, 2, 6, 0, 6, 1],
                              [5, 2, 4, 3, 2, 0, 1, 5, 0, 1], [6, 2, 6, 1, 3, 2, 3, 1, 3, 0]]):
        add(game(f"portal spawn {i}", [
            dict(op="set", sessionTicks=[0, 40]), dict(op="npcTick", npc=f"n{i}"),
            dict(op="set", sessionTicks=[0, 5]), dict(op="npcTick", npc=f"n{i}"),
            dict(op="spawn", npc=f"n{i}"), dict(op="npcTick", npc=f"n{i}")],
            state=dict(ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0] + ints * 3)))
    add(game("portal spawn intermediate", [dict(op="set", sessionTicks=[0, 40]), dict(op="npcTick", npc="n2")],
             boat=1, state=dict(players=team(5, combat=100), ints=[0] * 13 + [3, 1, 4, 2, 2, 0, 5, 1, 6, 2] * 2)))
    add(game("portal life points", [
        dict(op="npcTick", npc="n0"), dict(op="set", sessionTicks=[0, 10]), dict(op="npcTick", npc="n0"),
        dict(op="npcTick", npc="n0"), dict(op="impact", npc="n0", by="p0", hits=[12, 3]),
        dict(op="set", entity="n0", lifepoints=40), dict(op="npcTick", npc="n0"),
        dict(op="impact", npc="n1", by="n5", hits=[5, 0]), dict(op="impact", npc="n1", by="p1", hits=None),
        dict(op="impact", npc="n1", by="p1", hits=[-1, 7]), dict(op="impact", npc="n4", by="p1", hits=[4, 4]),
        dict(op="npcTick", npc="n4"), dict(op="set", entity="n4", lifepoints=30), dict(op="npcTick", npc="n4"),
        dict(op="npcTick", npc="n5"), dict(op="impact", npc="n5", by="p0", hits=[1, 1])],
        lifepoints={"6142": 200, "6143": 200, "6144": 200, "6145": 200, "3782": 200, "3785": 200}))
    # The zeal is read from the state after super.onImpact (which neutralises a dead victim's hits).
    add(game("impact read after super", [
        dict(op="impact", npc="n0", by="p0", hits=[12, 3], superHits=[0, 0]),
        dict(op="impact", npc="n4", by="p1", hits=[4, 4], superHits=[2, -1]),
        dict(op="impact", npc="n5", by="p0", hits=[6, 0], superHits=[0, 0]),
        dict(op="impact", npc="n0", by="p1", hits=[9, 0])],
        lifepoints={"6142": 200, "6143": 200, "6144": 200, "6145": 200, "3782": 200, "3785": 200}))
    add(game("portal deaths", [
        dict(op="set", sessionTicks=[0, 5]), dict(op="npcTick", npc="n0"),
        dict(op="set", entity="n0", active=False), dict(op="finalize", npc="n0", killer="p0"),
        dict(op="npcTick", npc="n4"),
        dict(op="set", entity="n1", active=False), dict(op="finalize", npc="n1", killer="p1"),
        dict(op="set", entity="n2", active=False), dict(op="finalize", npc="n2", killer="p1"),
        dict(op="zeal", session=0, player="p0", amount=80),
        dict(op="set", entity="n3", active=False), dict(op="finalize", npc="n3", killer="p1"),
        dict(op="finalize", npc="n3", killer="p1"), dict(op="tick", n=2)],
        state=dict(ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0] + [3, 0, 3, 1, 3, 2, 3, 0, 3, 1])))
    add(game("squire attackable", [
        dict(op="attackable", npc="n4", by="p0"), dict(op="attackable", npc="n4", by="n6"),
        dict(op="set", entity="n4", dead=True), dict(op="attackable", npc="n4", by="n6"),
        dict(op="attackable", npc="n0", by="p0")] + [
        dict(op="stacking", npc=f"n{i}", mover=m) for i in range(7) for m in ["p0", "n5"]],
        state=dict(ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0])))

    # The pests, each class added directly to the session beside the squire.
    def pests(name, spawns, ops, **state):
        pre = []
        for i, (pid, x, y) in enumerate(spawns):
            pre.append(dict(op="addNpc", session=0, id=pid, loc=at(x, y)))
        return game(name, pre + ops, state=state or None)

    add(pests("defiler torcher brawler", [(3762, 30, 30), (3752, 31, 30), (3772, 29, 30)], [
        dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n7"), dict(op="npcTick", npc="n8"),
        dict(op="set", entity="n6", inCombat=True), dict(op="npcTick", npc="n6"),
        dict(op="set", entity="n7", attacking=True), dict(op="npcTick", npc="n7"),
        dict(op="impact", npc="n6", by="p0", hits=[30, 30]), dict(op="impact", npc="n8", by="p0", hits=[10, 0]),
        dict(op="finalize", npc="n7", killer="p0")]))
    add(pests("shifter", [(3732, 30, 30), (3740, 10, 10)], [
        dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n6"),
        dict(op="set", entity="n6", attacking=True, victim="p0"), dict(op="npcTick", npc="n6"),
        dict(op="set", entity="n6", loc=at(30, 52)), dict(op="npcTick", npc="n6"),
        dict(op="tick", n=1),
        dict(op="set", entity="n7", attacking=True, victim="n4"), dict(op="npcTick", npc="n7"),
        dict(op="shifterTeleport", npc="n7", session=0, dest=[100, 100, 0]),
        dict(op="shifterTeleport", npc="n7", session=0, dest=None),
        dict(op="shifterTeleport", npc="n7", session=None, dest=[100, 100, 0])],
        ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0, 1, 40, 7, 3, 11, 2, 9, 5, 4, 1, 0, 6, 2, 1, 3, 2, 0, 1,
              0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        bools=[True], blocked=[at(32, 54), at(28, 30), at(31, 51)]))
    add(pests("spinner", [(3747, 5, 30)], [
        dict(op="npcTick", npc="n6"), dict(op="set", entity="n0", lifepoints=50), dict(op="npcTick", npc="n6"),
        dict(op="npcTick", npc="n6"), dict(op="heal", npc="n6"), dict(op="set", entity="p0", loc=at(5, 31)),
        dict(op="explode", npc="n6"), dict(op="tick", n=1), dict(op="impact", npc="n6", by="p0", hits=[2, 0]),
        dict(op="set", entity="n0", active=False), dict(op="heal", npc="n6"), dict(op="npcTick", npc="n6")],
        ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0, 1, 0, 5, 1], bools=[True]))
    add(game("portal spinners", [
        dict(op="set", sessionTicks=[0, 5])] + [dict(op="spawn", npc="n0") for _ in range(3)] + [
        dict(op="set", entity="n0", lifepoints=60, active=False), dict(op="finalize", npc="n0", killer="p0"),
        dict(op="tick", n=1), dict(op="npcTick", npc="n6")],
        state=dict(ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0] + [3, 0] * 30)))
    add(pests("splatter", [(3727, 42, 19), (3729, 20, 20), (3730, 43, 17)], [
        dict(op="npcTick", npc="n7"), dict(op="set", entity="n6", attacking=True), dict(op="npcTick", npc="n6"),
        dict(op="set", entity="n6", attacking=False), dict(op="set", entity="p0", loc=at(42, 20)),
        dict(op="set", entity="n7", loc=at(42, 20)),
        dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n6"), dict(op="tick", n=1),
        dict(op="commence", npc="n8"), dict(op="tick", n=2), dict(op="finalize", npc="n8", killer="p0"),
        dict(op="commence", npc="n7"), dict(op="tick", n=1)],
        rolls=[3, 5, 1, 2, 4], combat={"3727": 22, "3729": 41, "3730": 54}))
    add(pests("ravager", [(3742, 40, 20), (3744, 30, 40), (3743, 10, 50)], [
        dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n6"), dict(op="set", ticks=100),
        dict(op="set", entity="n6", loc=at(42, 19)), dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n6"),
        dict(op="tick", n=1), dict(op="set", ticks=200), dict(op="npcTick", npc="n6"), dict(op="tick", n=1),
        dict(op="set", ticks=300), dict(op="npcTick", npc="n6"), dict(op="tick", n=1),
        dict(op="npcTick", npc="n6"), dict(op="npcTick", npc="n7"), dict(op="npcTick", npc="n7"),
        dict(op="npcTick", npc="n8"), dict(op="set", entity="n8", pulseRunning=True), dict(op="npcTick", npc="n8"),
        dict(op="set", entity="n7", attacking=True), dict(op="npcTick", npc="n7"),
        dict(op="set", region=0, active=False), dict(op="set", entity="n6", loc=at(43, 19)),
        dict(op="set", ticks=400), dict(op="npcTick", npc="n6"), dict(op="tick", n=1)],
        ints=[3, 1, 0, 2, 5, 1, 3, 0, 4, 3, 2, 1, 0, 1, 1, 9, 0, 1, 0, 1]))

    # The object handler: boarding, follower check, repairs, gates, turret towers.
    lander = dict(players=[player("a", combat=100), player("b", combat=100, artificial=True),
                           player("c", combat=100, familiar=True), player("d", combat=100, familiar=True, admin=True),
                           player("e", combat=20)])
    add(dict(name="cross", state=lander, ops=[dict(op="boot")] + [
        dict(op="object", player=p, object=[obj, x, y, 10, 0], option="cross")
        for p in ["b", "a", "a", "c", "d", "e"] for (obj, x, y) in [(14315, 2659, 2639), (25631, 2643, 2644),
                                                                    (25632, 2637, 2653)]] + [
        dict(op="object", player="a", object=[14227, 1, 1, 0, 0], option="repair"),
        dict(op="object", player="a", object=[1, 1, 1, 0, 0], option="cross")]))
    add(dict(name="cross bots spawned", state=dict(lander, noviceBots=True, intermediateBots=True), ops=[
        dict(op="boot"), dict(op="object", player="a", object=[14315, 2659, 2639, 10, 0], option="cross"),
        dict(op="object", player="a", object=[25631, 2643, 2644, 10, 0], option="cross")]))
    tools = [player("p0", combat=60, inventory={"2347": 1, "1511": 2}), player("p1", combat=61),
             player("p2", combat=62, inventory={"2347": 1}), player("p3", combat=63), player("p4", combat=64)]
    ops = [dict(op="object", player=p, region=0, object=o, option="repair") for p, o in [
        ("p1", [14227, 42, 18, 0, 1]), ("p2", [14227, 42, 18, 0, 1]), ("p0", [14227, 42, 18, 0, 1]),
        ("p0", [14230, 45, 18, 0, 1]), ("p0", [14231, 32, 15, 0, 1]), ("p0", [14228, 43, 18, 9, 1]),
        ("p0", [1, 10, 10, 10, 0]), ("p0", [14241, 19, 32, 0, 2])]]
    add(game("repair", ops, state=dict(players=tools)))
    gate_ops = []
    for o in [[14233, 46, 33, 0, 0], [14234, 47, 33, 0, 3], [14234, 32, 25, 0, 1], [14241, 19, 32, 0, 2],
              [14237, 49, 33, 0, 3], [14233, 46, 33, 0, 0], [14235, 46, 32, 0, 0]]:
        gate_ops.append(dict(op="object", player="p0", region=0, object=o, option="open"))
        gate_ops.append(dict(op="secondDoor", region=0, object=o))
    gate_ops.append(dict(op="object", player="p0", region=0, object=[14233, 46, 33, 0, 0], option="close"))
    add(game("gates", gate_ops))
    towers = []
    for (x, y), (px, py) in [((45, 41), (44, 41)), ((45, 41), (46, 41)), ((42, 26), (42, 27)), ((42, 26), (42, 24)),
                             ((23, 26), (23, 30)), ((20, 41), (21, 41)), ((20, 41), (19, 41)), ((10, 10), (1, 1))]:
        towers.append(dict(op="set", entity="p0", loc=at(px, py)))
        towers.append(dict(op="object", player="p0", region=0, object=[14296, x, y, 10, 0 if (x, y) != (23, 26) else 1],
                           option="climb"))
    add(game("turret towers", towers))
    add(dict(name="objects without session", state=dict(players=tools), ops=[
        dict(op="boot"), dict(op="object", player="p0", object=[14296, 1, 1, 10, 0], option="climb"),
        dict(op="object", player="p0", object=[14227, 1, 1, 0, 0], option="repair")]))

    # The squire's options, the void seal.
    add(game("squire options", [
        dict(op="squire", player="p0", npc="n5", option="talk-to"), dict(op="squire", player="p0", npc="n5", option="leave"),
        dict(op="squire", player="p0", npc="n5", option="exchange"),
        dict(op="squire", player="p1", npc=[2659, 2676, 0], option="talk-to"),
        dict(op="squire", player="p1", npc="n6", option="leave"),
        dict(op="squire", player="p1", npc="n6", option="other")], boat=2, state=dict(players=team(5, combat=110))))
    add(game("void seal", [
        dict(op="addNpc", session=0, id=3762, loc=at(33, 50)), dict(op="addNpc", session=0, id=3747, loc=at(33, 52)),
        dict(op="seal", player="p0", item=11666, slot=3, option="rub"),
        dict(op="seal", player="p0", item=11673, slot=4, option="operate"),
        dict(op="set", entity="p1", loc=[2650, 2600, 0]), dict(op="addNpc", session=0, id=3762, loc=[2651, 2600, 0]),
        dict(op="addNpc", session=0, id=3781, loc=[2650, 2601, 0]),
        dict(op="seal", player="p1", item=11670, slot=0, option="rub"),
        dict(op="seal", player="p1", item=11673, slot=5, option="operate")],
        state=dict(randomizes=[3, 5, 0, 2, 4])))
    return cases


def census(out):
    kinds = {}
    for c in out:
        for op, result in zip(c["ops"], c["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
