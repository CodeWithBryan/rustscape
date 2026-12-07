"""Designed hunter corpus (trap framework, bird snares, box and net traps, netting, releases and impling jars)."""

SCOPE = (
    "Complete unchanged Traps, TrapSetting, TrapNode, BoxTrapNode, NetTrapNode, MagicBoxSetting, DeadfallSetting, "
    "NetTrapSetting, TrapWrapper, TrapHook, HunterManager, HunterGear, TrapCreatePulse, TrapDismantlePulse, HunterNPC, "
    "HunterPlugin (with HuntingItemUseWithHandler, HunterItemPlugin and HunterNetPlugin), BNetTypes, BNetNode, "
    "ImplingNode, BNetPulse, ImplingJarListener (with ImplingLoot), WeightedItem, IntType, Container, Log, SkillPulse, Pulse, Direction, Point and Animation, compiled with Kotlin 1.8.20/JDK 11. RandomFunction "
    "(random, roll, getRandomElement, randomize), the Location pieces, Animator.Priority and the Skills constants are "
    "pinned text spliced into adapter shells; RandomFunction.RANDOM returns the case's declared draws. Player (name, "
    "location, levels, inventory, equipment, attributes, hooks, messages, animator, locks, walking queue, pulse "
    "manager, audio, positioned graphics), NPC (id, location, invisibility, spawn, attributes, finalizeDeath, "
    "the base getMovementDestination, handleDrops and checkImpact, teleport), Scenery and SceneryBuilder, "
    "GroundItem and GroundItemManager, RegionManager.getObject, GameWorld (ticks, dev mode, Pulser.submit), "
    "AnimationDefinition durations, the item, scenery and NPC names, the definitions' handler maps, ClassScanner, "
    "OptionHandler, UseWithHandler, NodeUsageEvent, ChanceItem, DeathTask, the zone monitor and FalconryActivityPlugin "
    "(a stand-in that only answers newInstance), WeightBasedTable (keeps each table's entries in order with the clue "
    "slot last; excluding and roll are recorded and roll answers the case's declared loot: positions, weights and slots "
    "are the drop-tables corpus's), InteractionListener (keeps the registered handler), TreasureTrailManager.hasClue, "
    "ContentAPI removeItem and addItemOrDrop are recording adapters whose results come from "
    "declared case state; they are service inputs, not ports. The driver calls the traps' create, dismantle and "
    "investigate, the wrappers' smoke and bait, HuntingItemUseWithHandler's getIds and handle, HunterNetPlugin's and HunterItemPlugin's newInstance and handle, "
    "ImplingJarListener's defineListeners and its handler, the manager's login, logout and tick process, the pulses' update "
    "and stop, the submitted catch pulses' update and HunterNPC's updateLocation, getMovementDestination, "
    "handleDrops, tick and checkImpact; no pulse runner, option dispatch, NPC walking, live world, scenery or "
    "ground item behaviour is established by this corpus. BNetPulse.isSuccessful and ImplingNode.isBroken divide by an "
    "unseeded new Random() draw and RandomFunction.getChanceItem shuffles with Collections.shuffle: the cases are "
    "designed so that no outcome depends on them (a failed catch and an opened ImplingNode jar are not covered)."
)

ITEM_NAMES = {"10006": "Bird snare", "10008": "Box trap", "10025": "Magic box", "10031": "Rabbit snare"}
SCENERY_NAMES = {"19205": "Young tree", "28935": "Young tree", "19679": "Young tree"}
DURATIONS = {"5208": 2, "5207": 2, "9726": 2, "5215": 2}


def state(**changes):
    base = dict(ticks=1000, draws=[], dev=False, name="hunter", levels={"21": 1, "23": 1}, equipment=[],
                inv={"10006": 1}, free=20, loc=[2600, 2900, 0], durations=DURATIONS, itemNames=ITEM_NAMES,
                sceneryNames=SCENERY_NAMES, npcs=[], objects=[])
    base.update(changes)
    return base


BNET_ITEMS = {"10012": "Butterfly jar", "11260": "Impling jar", "10033": "Chinchompa", "10034": "Red chinchompa",
              "10092": "Ferret", "10149": "Swamp lizard", "11238": "Baby impling jar", "10020": "Ruby harvest"}
BNET_NPCS = {"5085": "Ruby harvest", "5084": "Sapphire glacialis", "5082": "Black warlock"}


def bnet(**changes):
    base = state(levels={"21": 50, "16": 1, "2": 1}, equipment=[10010], weapon=10010, inv={"10012": 1, "11260": 1},
                 durations={"6999": 3}, itemNames=BNET_ITEMS, npcNames=BNET_NPCS, loot=[], hasClue=False)
    base.update(changes)
    return base


def op(name, **kw):
    return dict(op=name, **kw)


UPDATE = op("update")
WRAPPERS = op("wrappers")
WORLD = op("world")
SWIFT = dict(id=5073, loc=[2602, 2900, 0], spawn=[2603, 2901, 0], base=[2604, 2902, 0], random=[2605, 2903, 0])


def npc(**changes):
    n = dict(SWIFT)
    n.update(changes)
    return n


# The snare laid from the inventory at the player's tile: the ground item is serial 0, the snare's
# scenery is serial 0 (no declared objects) and the trap's tile is the player's.
LAY = [op("login"), op("create", item=10006), UPDATE, UPDATE]
SNARE = 0
AT = [2600, 2900, 0]


def requests():
    cases = [dict(state=state(), ops=[op("table")])]
    ids = sorted({10006, 10008, 10031, 10025, 19175, 19174, 19187, 19192, 19333, 19223, 19224, 28935, 19205,
                  28937, 19206, 19179, 19180, 19226, 19213, 19217, 28931, 19652, 19650, 19656, 19665, 19654,
                  19651, 28564, 19681, 19668, 0, -1, 1, 995, 19189, 19188, 28941})
    cases.append(dict(state=state(), ops=[op("forNode", item=i) for i in ids]))
    npcs = sorted({i for t in [5073, 5075, 5076, 5074, 5072, 7031, 5081, 6917, 7236, 7021, 7023, 5079, 5080, 7012, 7014,
                               7010, 7011, 708, 709, 1531, 5089, 5088, 5086, 7039, 5087, 5117, 5114, 6921, 7312,
                               5115, 5116] for i in (t - 1, t, t + 1)})
    cases.append(dict(state=state(), ops=[op("getNode", id=i) for i in npcs]))
    # The trap limit by level.
    cases.append(dict(state=state(), ops=[op("login")] + [x for lv in [1, 19, 20, 39, 40, 59, 60, 79, 80, 99, 0, -5]
                                                          for x in (op("set", state=dict(levels={"21": lv})), op("limit"))]))
    # Gear: every set, a partial set, two single pieces (the count carries over between types).
    for eq in [[], [10075], [10071], [10069], [10045, 10043, 10041], [10045, 10043], [12568, 10063, 10061],
               [10051, 10047, 10049], [10039, 10035, 10037], [10059, 10057], [10065, 10067], [10075, 10071],
               [10069, 10071], [10043, 10059], [10057, 10065], [10061, 10065, 10067], [10041, 10039]]:
        cases.append(dict(state=state(equipment=eq), ops=[op("gear")]))
    # Laying a snare, then the bird walking in and a catch: success and failure rolls.
    for roll, level in [(0, 1), (44, 1), (45, 1), (98, 1), (60, 5), (99, 99)]:
        cases.append(dict(state=state(npcs=[npc()], levels={"21": level}, draws=[roll]), ops=LAY + [
            WRAPPERS, op("move", npc=0, to=[2601, 2900, 0]), op("move", npc=0, to=AT), WRAPPERS,
            WORLD, WORLD, WRAPPERS, WORLD, WRAPPERS, WORLD, op("move", npc=0, to=AT),
            op("dismantle", object=5), UPDATE, UPDATE, UPDATE, op("dismantle", object=3), UPDATE, UPDATE, UPDATE, WRAPPERS, op("drops", npc=0),
            op("tick", n=7), op("drops", npc=0)]))
    # A caught bird checked at once, and the trap's other states.
    cases.append(dict(state=state(npcs=[npc()], draws=[10]), ops=LAY + [
        op("move", npc=0, to=AT), WORLD, WORLD, WORLD, WRAPPERS, op("investigate", object=5),
        op("dismantle", object=5), UPDATE, UPDATE, UPDATE, UPDATE, WRAPPERS]))
    # The catch with the dismantle pulse running, and a dismantle stopped mid-way.
    cases.append(dict(state=state(npcs=[npc()], draws=[10]), ops=LAY + [
        op("dismantle", object=1), op("move", npc=0, to=AT), WORLD, op("stop"), UPDATE, WRAPPERS]))
    # Who cannot be caught: too low a level, an invisible bird, the bird of the node that never catches,
    # a bird of another trap type, a busy or failed trap.
    for n, level in [(npc(id=5072), 1), (npc(invisible=True), 1), (npc(id=7031), 99), (npc(id=5081), 99),
                     (npc(id=5075), 4), (npc(id=5075), 5)]:
        cases.append(dict(state=state(npcs=[n], levels={"21": level, "23": 99}, draws=[0, 0]), ops=LAY + [
            op("move", npc=0, to=AT), WRAPPERS, WORLD, WORLD, WORLD, WRAPPERS]))
    cases.append(dict(state=state(npcs=[npc(), npc()], draws=[99, 0]), ops=LAY + [
        op("move", npc=0, to=AT), op("move", npc=1, to=AT), WORLD, op("move", npc=1, to=AT), WORLD, WORLD,
        op("move", npc=1, to=AT), WRAPPERS]))
    # Requirements: level, limit, an object on the tile, no manager, a box trap at level 1, two snares.
    cases.append(dict(state=state(levels={"21": 0}), ops=[op("login"), op("create", item=10006)]))
    cases.append(dict(state=state(levels={"21": 5}, inv={"10008": 1}), ops=[op("login"), op("create", item=10008)]))
    cases.append(dict(state=state(inv={"10006": 2}), ops=LAY + [op("create", item=10006), UPDATE, WRAPPERS]))
    cases.append(dict(state=state(inv={"10006": 3}, levels={"21": 20}), ops=LAY + [
        op("set", state=dict(loc=[2601, 2900, 0])), op("create", item=10006), UPDATE, UPDATE, WRAPPERS,
        op("set", state=dict(loc=[2602, 2900, 0])), op("create", item=10006)]))
    cases.append(dict(state=state(objects=[dict(id=1276, loc=AT, rot=0)]), ops=[op("login"), op("create", item=10006)]))
    cases.append(dict(state=state(), ops=[op("create", item=10006)]))
    cases.append(dict(state=state(), ops=[op("login"), op("create", item=10006), op("set", state=dict(loc=[2601, 2900, 0])),
                                          UPDATE, UPDATE]))
    cases.append(dict(state=state(inv={}), ops=[op("login"), op("create", item=10006), UPDATE, UPDATE, WRAPPERS]))
    cases.append(dict(state=state(), ops=[op("login"), op("create", item=10006), op("stop"), UPDATE]))
    for d in [0, 1, 3]:
        cases.append(dict(state=state(durations=dict(DURATIONS, **{"5208": d, "5207": d})),
                          ops=LAY + [UPDATE, UPDATE, op("dismantle", object=SNARE + 1), UPDATE, UPDATE, UPDATE, UPDATE]))
    # Laid from the ground.
    cases.append(dict(state=state(), ops=[op("login"), op("create", ground=10006, at=AT), UPDATE, UPDATE, WRAPPERS]))
    cases.append(dict(state=state(), ops=[op("login"), op("create", ground=10006, at=[2601, 2900, 0])]))
    # Time up, logout, process.
    cases.append(dict(state=state(), ops=LAY + [op("process"), op("tick", n=100), op("process"), op("tick", n=1),
                                                op("process"), WRAPPERS, op("process")]))
    cases.append(dict(state=state(npcs=[npc()], draws=[0]), ops=LAY + [
        op("move", npc=0, to=AT), WORLD, WORLD, op("tick", n=101), op("process"), WRAPPERS, op("tick", n=5),
        op("process"), WRAPPERS]))
    cases.append(dict(state=state(npcs=[npc()], draws=[90]), ops=LAY + [
        op("move", npc=0, to=AT), WORLD, WORLD, op("tick", n=105), op("process"), WRAPPERS]))
    cases.append(dict(state=state(), ops=LAY + [op("logout"), WRAPPERS, op("logout")]))
    cases.append(dict(state=state(), ops=[op("logout"), op("process")]))
    # Dismantling: another player's trap, no wrapper, no room.
    cases.append(dict(state=state(), ops=LAY + [op("set", state=dict(name="other")), op("dismantle", object=1),
                                                op("investigate", object=1)]))
    cases.append(dict(state=state(objects=[dict(id=19175, loc=[2610, 2900, 0], rot=0)]),
                      ops=[op("login"), op("dismantle", object=0), op("investigate", object=0)]))
    for free in [0, 1, 3, 4]:
        cases.append(dict(state=state(npcs=[npc()], draws=[0], free=free), ops=LAY + [
            op("dismantle", object=1), op("move", npc=0, to=AT), WORLD, WORLD, WORLD, op("dismantle", object=5),
            UPDATE, UPDATE, UPDATE]))
    # Smoke and bait.
    for level in [38, 39]:
        cases.append(dict(state=state(levels={"21": level}, inv={"10006": 1, "1963": 2}), ops=LAY + [
            op("investigate", object=1), op("smoke", object=1), op("smoke", object=1), op("investigate", object=1),
            op("bait", object=1, item=1963), op("bait", object=1, item=1963), WRAPPERS]))
    # The movement destination: no hooks, a lost roll, a hook roll and the chance roll.
    base = [op("login")]
    cases.append(dict(state=state(npcs=[npc()]), ops=base + [op("destination", npc=0)]))
    for draws, extra in [([6], {}), ([5, 0, 54, 0], {}), ([5, 0, 55, 0], {}), ([0, 0, 0, 0], {}),
                         ([5, 0, 99, 0], dict(dev=True)), ([5, 0, 56], dict(equipment=[10075])),
                         ([0, 0, 0, 0], dict(loc=[2650, 2900, 0])), ([0, 0, 0, 0], dict(levels={"21": 0})),
                         ([3, 0, 0, 0], dict(npcs=[npc(invisible=True)]))]:
        s = state(**dict(dict(npcs=[npc()]), **extra))
        s["draws"] = draws
        cases.append(dict(state=s, ops=LAY + [op("set", state=dict(levels=s["levels"])), op("destination", npc=0)]))
    cases.append(dict(state=state(npcs=[npc(id=5075)], draws=[0, 0, 0, 0]), ops=LAY + [op("destination", npc=0)]))
    # The imp rolls.
    for i in [708, 709, 1531, 5073]:
        cases.append(dict(state=state(npcs=[npc(id=i)], draws=[1, 2, 1, 0]),
                          ops=[op("npcTick", npc=0), op("npcTick", npc=0), op("npcImpact", npc=0), op("npcImpact", npc=0)]))
    # Box traps (group 2): a ferret walking in, success and failure, the Summoning checks, bait and smoke.
    box = [op("login"), op("create", item=10008), UPDATE, UPDATE]
    for roll, level in [(0, 27), (50, 27), (99, 27), (5, 99)]:
        cases.append(dict(state=state(npcs=[npc(id=5081)], levels={"21": level, "23": 1}, inv={"10008": 1},
                                      draws=[roll]), ops=box + [
            WRAPPERS, op("move", npc=0, to=AT), WRAPPERS, WORLD, WORLD, WRAPPERS, WORLD, WRAPPERS, WORLD,
            op("investigate", object=5), op("dismantle", object=5), UPDATE, UPDATE, UPDATE,
            op("dismantle", object=3), UPDATE, UPDATE, UPDATE, WRAPPERS, op("drops", npc=0)]))
    for n, levels in [(npc(id=6917), {"21": 99, "23": 9}), (npc(id=6917), {"21": 99, "23": 10}),
                      (npc(id=5079), {"21": 52, "23": 1}), (npc(id=5079), {"21": 53, "23": 1}),
                      (npc(id=7010), {"21": 99, "23": 1}), (npc(id=5073), {"21": 99, "23": 1})]:
        cases.append(dict(state=state(npcs=[n], levels=levels, inv={"10008": 1}, draws=[0, 0, 0, 0]), ops=box + [
            op("destination", npc=0), op("move", npc=0, to=AT), WRAPPERS, WORLD, WORLD, WORLD, WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 39}, inv={"10008": 1, "1963": 2, "12535": 1}), ops=box + [
        op("bait", object=1, item=1963), op("bait", object=1, item=12535), op("smoke", object=1),
        op("investigate", object=1), op("dismantle", object=1), UPDATE, UPDATE, UPDATE, WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 27}, inv={"10008": 1}), ops=box + [
        op("tick", n=101), op("process"), WRAPPERS]))
    # Net traps (group 2): a young tree, the net beside it, a swamp lizard, the items and the collapse.
    tree = [dict(id=19679, loc=[2601, 2900, 0], rot=0)]
    net = [op("login"), op("create", object=0), UPDATE, UPDATE, UPDATE]
    for roll, level in [(0, 29), (60, 29), (99, 29), (5, 99)]:
        cases.append(dict(state=state(npcs=[npc(id=5117)], objects=tree, levels={"21": level, "23": 1},
                                      inv={"303": 1, "954": 1}, draws=[roll]), ops=net + [
            WRAPPERS, op("move", npc=0, to=AT), WRAPPERS, WORLD, WORLD, WRAPPERS, WORLD, WRAPPERS, WORLD, WRAPPERS,
            op("investigate", object=10), op("dismantle", object=10), UPDATE, UPDATE, UPDATE, UPDATE,
            op("dismantle", object=8), UPDATE, UPDATE, UPDATE, UPDATE, WRAPPERS, op("drops", npc=0)]))
    for inv, levels, loc in [({}, {"21": 29}, None), ({"303": 1}, {"21": 29}, None),
                             ({"303": 1, "954": 1}, {"21": 28}, None),
                             ({"303": 1, "954": 1}, {"21": 29}, [2601, 2899, 0]),
                             ({"303": 1, "954": 1}, {"21": 29}, [2602, 2900, 0]),
                             ({"303": 1, "954": 1}, {"21": 29}, [2601, 2901, 0])]:
        st = state(objects=tree, levels=levels, inv=inv)
        if loc:
            st["loc"] = loc
        cases.append(dict(state=st, ops=net + [WRAPPERS, op("investigate", object=2), op("dismantle", object=2), UPDATE, UPDATE, UPDATE,
                                               UPDATE, WRAPPERS]))
    cases.append(dict(state=state(objects=tree, levels={"21": 29}, inv={"303": 1, "954": 1}), ops=net + [
        op("tick", n=101), op("process"), WRAPPERS, WORLD]))
    cases.append(dict(state=state(objects=tree, levels={"21": 29}, inv={"303": 1, "954": 1}), ops=net + [
        op("logout"), WRAPPERS]))
    # HuntingItemUseWithHandler: the use-with ids, and bait or a
    # torch used on a trap: the owner is refused, anyone else's trap and a missing manager fail.
    cases.append(dict(state=state(), ops=[op("useIds")]))
    for name, item in [("hunter", 1963), ("hunter", 594), ("hunter", 995)]:
        cases.append(dict(state=state(levels={"21": 39}, inv={"10008": 1, "1963": 2, "594": 1}), ops=box + [
            op("useWith", object=1, item=item), op("set", state=dict(name="other")),
            op("useWith", object=1, item=item), WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 39}, inv={"10008": 1, "1963": 2}), ops=box + [
        op("logout"), op("useWith", object=1, item=1963)]))
    cases.append(dict(state=state(objects=[dict(id=19187, loc=[2610, 2900, 0], rot=0)]), ops=[
        op("useWith", object=0, item=1963), op("login"), op("useWith", object=0, item=1963),
        op("set", state=dict(name="")), op("useWith", object=0, item=1963)]))
    # Butterfly and impling netting (BNetTypes, BNetPulse, HunterNetPlugin), HunterItemPlugin's release and loot,
    # and ImplingJarListener's loot. BNetPulse.isSuccessful and ImplingNode.isBroken divide by an unseeded
    # `new Random()` draw and getChanceItem shuffles with Collections.shuffle: every case is designed so that its
    # outcome holds for any of those draws (a catch succeeds at the largest divisor; no case reaches the shuffle).
    cases.append(dict(state=bnet(), ops=[op("bnetTable"), op("jarTables"), op("bnetInstall"), op("jarDefine")]))
    cases.append(dict(state=bnet(npcs=[npc(id=5073)]), ops=[op("catch", npc=0), UPDATE]))
    for changes, n in [(dict(levels={"21": 14}), 5085), (dict(weapon=1277, equipment=[1277, 10010]), 5085),
                       (dict(weapon=10010, equipment=[]), 5085), (dict(weapon=None, equipment=[]), 6055),
                       (dict(inv={}), 5085), (dict(inv={}), 6055), (dict(inv={}, levels={"21": 99}), 1035),
                       (dict(levels={"21": 16}), 1028), (dict(levels={"21": 99}, weapon=11259, equipment=[11259]), 5084)]:
        cases.append(dict(state=bnet(npcs=[npc(id=n)], **changes), ops=[op("catch", npc=0), UPDATE, UPDATE, UPDATE]))
    for flag in ["invisible", "dead"]:
        cases.append(dict(state=bnet(npcs=[npc(id=5085, **{flag: True})]), ops=[op("catch", npc=0), UPDATE]))
    # Catches that succeed for any unseeded draw: Hunter 99 and a high RANDOM draw.
    for n, changes in [(5085, {}), (7499, {}), (5083, {}), (5082, dict(weapon=11259, equipment=[11259])),
                       (6055, {}), (6055, dict(zone="puro puro")), (1033, dict(zone="puro puro")), (1032, {}),
                       (6064, dict(inv={"11260": 2, "10012": 3}))]:
        changes.setdefault("inv", {"10012": 3, "11260": 3})
        cases.append(dict(state=bnet(npcs=[npc(id=n)], levels={"21": 99}, draws=[98, 98], **changes), ops=[
            op("catch", npc=0), UPDATE, UPDATE, UPDATE, op("catch", npc=0), UPDATE, UPDATE, op("tick", n=11),
            op("catch", npc=0), UPDATE, UPDATE]))
    # Requirements lost mid-pulse, the NPC gone invisible, a stop.
    hit = dict(npcs=[npc(id=5085)], levels={"21": 99}, draws=[98])
    cases.append(dict(state=bnet(**hit), ops=[op("catch", npc=0), UPDATE, op("set", state=dict(weapon=1277)), UPDATE, UPDATE]))
    cases.append(dict(state=bnet(**hit), ops=[op("catch", npc=0), UPDATE, op("set", state=dict(inv={})), UPDATE, UPDATE]))
    cases.append(dict(state=bnet(**hit), ops=[op("catch", npc=0), UPDATE,
                                              op("set", state=dict(npcs=[npc(id=5085, invisible=True)])), UPDATE]))
    cases.append(dict(state=bnet(**hit), ops=[op("catch", npc=0), op("stop"), UPDATE]))
    # HunterItemPlugin: release and loot.
    for item, amount, inv in [(10033, 1, {"10033": 1}), (10033, 5, {"10033": 5}), (10034, 2, {}), (10092, 1, {"10092": 1}),
                              (10149, 1, {"10149": 1}), (10020, 1, {"10020": 1}), (10014, 1, {"10014": 1}),
                              (10016, 1, {}), (995, 1, {"995": 1}), (11238, 1, {"11238": 1})]:
        cases.append(dict(state=bnet(inv=inv), ops=[op("itemOption", item=item, amount=amount, option="release"),
                                                    op("itemOption", item=item, amount=amount, option="examine")]))
    for item, free in [(10014, 5), (995, 5), (11238, 0), (11256, 0)]:
        cases.append(dict(state=bnet(inv={str(item): 1}, free=free), ops=[op("itemOption", item=item, amount=1, option="loot")]))
    # ImplingJarListener: the declared roll, with and without a clue, an empty roll, a missing jar, two jars.
    for jar, clue, loot, inv, amount in [(11238, False, [[1755, 1]], {"11238": 1}, 1), (11238, True, [[1755, 1]], {"11238": 1}, 1),
                                         (11248, True, [[556, 40], [1, 1]], {"11248": 1}, 1), (11256, False, [], {"11256": 1}, 1),
                                         (11250, False, [[5100, 1]], {}, 1), (11254, False, [[811, 70]], {"11254": 2}, 2),
                                         (11252, False, [[0, 1]], {"11252": 1}, 1), (995, False, [[1, 1]], {"995": 1}, 1),
                                         (10014, True, [[1, 1]], {"10014": 1}, 1)]:
        cases.append(dict(state=bnet(hasClue=clue, loot=loot, inv=inv), ops=[op("jarDefine"), op("jarLoot", item=jar, amount=amount)]))
    cases.append(dict(state=bnet(loot=[[1, 1]], inv={"11238": 1}), ops=[op("jarLoot", item=11238, amount=1)]))
    # Deadfalls (group 4): a young tree's set-trap with a knife and logs, a kebbit walking in from either side
    # of each facing (DeadfallSetting.canCatch's faceLocation and kebbit-dir), the requirements and the limit.
    fall = [op("login"), op("create", object=0), UPDATE, UPDATE, UPDATE]
    for rot in [0, 1, 2, 3]:
        for side in [[1, -1], [1, 1], [0, 1], [0, -1], [-1, 1], [-1, 0], [1, 0]]:
            at = [2601 + side[0], 2900 + side[1], 0]
            cases.append(dict(state=state(npcs=[npc(id=5089)], objects=[dict(id=19205, loc=[2601, 2900, 0], rot=rot)],
                                          levels={"21": 23}, inv={"946": 1, "1511": 2}, draws=[0, 0, 0, 0]),
                              ops=fall + [WRAPPERS, op("move", npc=0, to=at), WRAPPERS, WORLD, WORLD, WORLD, WRAPPERS]))
    for inv, levels in [({"1511": 1}, {"21": 23}), ({"946": 1}, {"21": 23}), ({"946": 1, "1521": 1}, {"21": 22}),
                        ({"946": 1, "1519": 1}, {"21": 23})]:
        cases.append(dict(state=state(objects=[dict(id=28935, loc=[2601, 2900, 0], rot=0)], levels=levels, inv=inv),
                          ops=fall + [WRAPPERS]))
    # The caught kebbit checked (from either side), and an unsprung deadfall dismantled.
    for side, obj in [([1, -1], 6), ([1, 1], 6), (None, 2)]:
        moves = [op("move", npc=0, to=[2601 + side[0], 2900 + side[1], 0]), WORLD, WORLD, WORLD] if side else []
        cases.append(dict(state=state(npcs=[npc(id=5089)], objects=[dict(id=19205, loc=[2601, 2900, 0], rot=0)],
                                      levels={"21": 23}, inv={"946": 1, "1511": 2}, draws=[0, 0, 0, 0]),
                          ops=fall + moves + [op("investigate", object=obj), op("dismantle", object=obj), UPDATE,
                                              UPDATE, UPDATE, UPDATE, WRAPPERS, op("drops", npc=0)]))
    two = [dict(id=19205, loc=[2601, 2900, 0], rot=0), dict(id=19205, loc=[2601, 2902, 0], rot=0)]
    cases.append(dict(state=state(objects=two, levels={"21": 99}, inv={"946": 1, "1511": 2}),
                      ops=fall + [op("create", object=1), UPDATE, WRAPPERS, op("tick", n=101), op("process"), WRAPPERS]))
    # Rabbit snares (group 4): RABBIT_SNARE lists no nodes, so a snare is laid, investigated, dismantled or
    # falls over, and no NPC is caught (a bird walking onto it is not this trap's).
    rabbit = [op("login"), op("create", item=10031), UPDATE, UPDATE]
    for level in [26, 27]:
        cases.append(dict(state=state(levels={"21": level}, inv={"10031": 1}), ops=rabbit + [
            WRAPPERS, op("investigate", object=1), op("dismantle", object=1), UPDATE, UPDATE, UPDATE, UPDATE, WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 27}, inv={"10031": 1}, npcs=[npc()], draws=[0, 0, 0, 0]), ops=rabbit + [
        op("destination", npc=0), op("move", npc=0, to=AT), WORLD, WORLD, WRAPPERS, op("tick", n=101), op("process"),
        WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 27}, inv={"10031": 2}), ops=rabbit + [
        op("set", state=dict(loc=[2601, 2900, 0])), op("create", item=10031), UPDATE, UPDATE, WRAPPERS, op("logout"),
        WRAPPERS]))
    # A ground trap's "lay" (group 4): a box trap and a rabbit snare from the ground at the player's tile, a
    # snare below its level, and a snare whose ground item lies one tile away (nothing is laid).
    for item, levels in [(10008, {"21": 27}), (10031, {"21": 27}), (10006, {"21": 0}), (10025, {"21": 71})]:
        cases.append(dict(state=state(levels=levels, inv={}), ops=[
            op("login"), op("create", ground=item, at=AT), UPDATE, UPDATE, WRAPPERS]))
    cases.append(dict(state=state(levels={"21": 27}, inv={}), ops=[
        op("login"), op("create", ground=10008, at=[2600, 2901, 0]), UPDATE, WRAPPERS]))
    # Imp boxes (group 5): an imp walking into a magic box, MagicBoxSetting.handleCatch's positioned graphic on a
    # success and its moveStep, the check, the collapse, and addTool on a caught box.
    magic = [op("login"), op("create", item=10025), UPDATE, UPDATE]
    for n, roll, level in [(708, 0, 71), (709, 50, 71), (1531, 99, 71), (708, 5, 99)]:
        cases.append(dict(state=state(npcs=[npc(id=n)], levels={"21": level, "23": 1}, inv={"10025": 1},
                                      draws=[roll]), ops=magic + [
            WRAPPERS, op("move", npc=0, to=AT), WRAPPERS, WORLD, WORLD, WRAPPERS, WORLD, WRAPPERS, WORLD,
            op("investigate", object=3), op("dismantle", object=3), UPDATE, UPDATE, UPDATE, WRAPPERS,
            op("drops", npc=0)]))
    for level in [70, 71]:
        cases.append(dict(state=state(npcs=[npc(id=708)], levels={"21": level, "23": 1}, inv={"10025": 1},
                                      draws=[0, 0, 0, 0]), ops=magic + [op("destination", npc=0)]))
    cases.append(dict(state=state(levels={"21": 71}, inv={"10025": 1, "1470": 1}), ops=magic + [
        op("bait", object=1, item=1470), op("investigate", object=1), op("tick", n=101), op("process"), WRAPPERS]))
    cases.append(dict(state=state(npcs=[npc(id=708)], levels={"21": 99, "23": 1}, inv={"10025": 1, "1470": 1},
                                  draws=[0]), ops=magic + [
        op("move", npc=0, to=AT), WORLD, WORLD, WORLD, WRAPPERS, op("bait", object=3, item=1470), WRAPPERS]))
    for i, c in enumerate(cases):
        c["id"] = i
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
