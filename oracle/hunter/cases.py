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
    "OptionHandler, UseWithHandler, NodeUsageEvent, ChanceItem, DeathTask, the zone monitor, WeightBasedTable (keeps each table's entries in order with the clue "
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
    "designed so that no outcome depends on them (a failed catch and an opened ImplingNode jar are not covered). "
    "HunterPitfall.kt (PitfallListeners, PitfallNPC) and the tracking classes (HunterTracking, TrailDefinition, "
    "CommonKebbitEast, PolarKebbitHunting) are compiled unchanged; ForceMovement, CombatStyle, the diary manager, the "
    "dialogue interpreter and ContentAPI's varps are recording adapters, the pitfalls' System.currentTimeMillis() "
    "stamps are compared only far from the wall clock, and the tracking classes' Kotlin Collection.random() is a "
    "same-package adapter answering the case's declared draws (Random.Default is unseeded in the original). "
    "Falconry (FalconryActivityPlugin with FalconryPlugin and its equipment plugin, FalconCatch, FalconryCatchPulse "
    "with its return pulse, FalconryZone and PiscFalconryListener) is compiled unchanged; ActivityPlugin, "
    "ActivityManager, MapZone, ZoneBorders, MapArea, Projectile, HintIconManager and Repository are recording "
    "adapters, and RandomFunction.getRandom's Math.random() answers the case's declared mdraws (unseeded in the "
    "original). The driver calls the activity's register, start, enter, leave, teleport and interact, the "
    "plugin's handle and isWalk, the equipment plugin's fireEvent, the catch pulse's update and stop, the "
    "return pulse's update and PiscFalconryListener's areaLeave; no stile, login plugin or zone dispatch is run. "
    "The impling classes (ImplingController, ImplingBehavior, ImplingSpawnerBehavior, ImplingData with ImplingClipper), "
    "Modern, TickListener, Privilege and TickUtils are compiled unchanged; NPCBehavior (its id map and the hooks the "
    "implings override), Commands (define is recorded), ChunkFlags and SpellBookManager are adapters with pinned text, "
    "WeightedTable is the pinned text with Kotlin's shuffled() answering the case's declared swap indices (unseeded in "
    "the original), and RegionManager.getClippingFlag, poofClear, sendChat, getWorldTicks and the NPC's transform, "
    "visibility, walking and respawn setters are recording adapters. The driver calls the controller's tick, "
    "clearSomeImplings, generateSpawnersAt and deregister and the behaviours' hooks; no NPC tick, walking, "
    "respawn or death runs. "
    "ImpBoxListener.kt (with ImpBoxRefusal and ImpBoxDialogueFile), Lamps, LightSource, IfaceSettingsBuilder, "
    "FacialExpression and IronmanMode are compiled unchanged; InterfaceListener and onUseAnyWith keep the handlers, "
    "DialogueLabeller records addConversation's calls and keeps the exec callbacks, PlayerMonitor.log, "
    "ItemConfigParser.BANKABLE (pinned text), the item's examine and configuration, unnote, the bank add and removal, "
    "the inventory slots, teleblock, combat, ironman mode and skull level are recording adapters answering the case's "
    "state. The driver calls the listeners' handlers, setText, getRefusal and the conversation's execs; no dialogue "
    "paging, interface packet or bank container is established."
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
    # Pitfalls (group 6): HunterPitfall.kt's PitfallListeners and PitfallNPC.
    G = [2766, 3010, 0]  # a graahk pit (vertical: jump spots north and south)
    L = [2565, 2888, 0]  # a larupia pit (horizontal: jump spots east and west)
    K = [2700, 3795, 0]  # a kyatt pit (horizontal)
    names = {"5103": "Sabre-toothed kyatt", "5104": "Spined larupia", "5105": "Horned graahk",
             "5106": "Horned graahk", "7497": "Sabre-toothed kyatt", "5079": "Grey chinchompa"}
    def pit(**changes):
        base = state(levels={"21": 99}, inv={"946": 1, "1511": 2, "10029": 1}, npcNames=names, doubles=[],
                     now=1700000000000)
        base.update(changes)
        return base
    beast = lambda i, at: dict(id=i, loc=at, spawn=at)
    cases.append(dict(state=pit(), ops=[op("pitDefine")]))
    D = op("pitDefine")
    # setDest: the nearest jump spot (HashMap order on ties), an unknown pit's "Unimplemented" message.
    for where, obj in [([2766, 3005, 0], 19227), ([2770, 3011, 0], 19228), ([2766, 3010, 0], 19228),
                       ([2767, 3016, 0], 19231), ([2560, 2890, 0], 19232), ([2566, 2888, 0], 19228),
                       ([2701, 3797, 0], 19233), ([2600, 2900, 0], 19227), ([2767, 3010, 0], 19227),
                       ([2564, 2888, 0], 19228)]:
        at = G if where[1] > 2950 and where[0] > 2750 else L if where[0] < 2590 else K if where[1] > 3700 else [2601, 2901, 0]
        for option in ["trap", "jump", "dismantle"]:
            cases.append(dict(state=pit(loc=where, objects=[dict(id=obj, loc=at, rot=0)]),
                              ops=[D, op("pitDest", object=0, option=option)]))
    # "trap": the level, the limit, the knife and logs, no manager, and the collapse pulse.
    trap = lambda: [D, op("login"), op("pitOn", object=0, option="trap")]
    for levels, inv in [({"21": 30}, {"946": 1, "1511": 1}), ({"21": 31}, {"946": 1, "1511": 1}),
                        ({"21": 31}, {"1511": 1}), ({"21": 31}, {"946": 1}), ({"21": 99}, {"946": 1, "1511": 2})]:
        cases.append(dict(state=pit(levels=levels, inv=inv, objects=[dict(id=19227, loc=G, rot=0)]),
                          ops=trap() + [op("pitOn", object=0, option="trap"), op("pulses", n=201)]))
    cases.append(dict(state=pit(objects=[dict(id=19227, loc=G, rot=0)]),
                      ops=[D, op("pitOn", object=0, option="trap")]))
    for count, level in [(1, 31), (2, 40), (4, 80), (5, 80)]:
        cases.append(dict(state=pit(levels={"21": level}, objects=[dict(id=19227, loc=L, rot=0)]), ops=[
            D, op("login"), op("attr", key="pitfall:count", value=count, kind="int"),
            op("pitOn", object=0, option="trap")]))
    cases.append(dict(state=pit(objects=[dict(id=19227, loc=K, rot=0)]), ops=trap() + [
        op("attr", key="pitfall:timestamp:2700:3795", value=0, kind="long"), op("pulses", n=200), op("pulses", n=1)]))
    cases.append(dict(state=pit(objects=[dict(id=19227, loc=K, rot=0)]), ops=trap() + [
        op("attr", key="pitfall:timestamp:2700:3795", value=1699999880000, kind="long"), op("pulses", n=201)]))
    # System.currentTimeMillis() is the oracle's wall clock (the replay's is the state's "now"):
    # only stamps far from both are compared, one long past and one in the year 2100.
    cases.append(dict(state=pit(objects=[dict(id=19227, loc=K, rot=0)]), ops=trap() + [
        op("attr", key="pitfall:timestamp:2700:3795", value=4102444800000, kind="long"), op("pulses", n=201)]))
    # "tease": the level, the stick, an unknown name, the beast's attack.
    for n, levels, inv in [(5105, {"21": 40}, {"10029": 1}), (5105, {"21": 41}, {}), (5105, {"21": 41}, {"10029": 1}),
                           (5104, {"21": 31}, {"10029": 1}), (5103, {"21": 54}, {"10029": 1}),
                           (7497, {"21": 55}, {"10029": 1}), (5079, {"21": 99}, {"10029": 1})]:
        cases.append(dict(state=pit(levels=levels, inv=inv, npcs=[beast(n, [2766, 3014, 0])]),
                          ops=[D, op("tease", npc=0)]))
    # "jump": from each spot, off the spots, without a teased beast, a far beast, the same pit twice, a catch and a
    # miss (the miss's landing tile), and an unknown pit.
    spiked = lambda at: [dict(id=19228, loc=at, rot=0)]
    for where in [[2766, 3009, 0], [2767, 3009, 0], [2766, 3012, 0], [2767, 3012, 0], [2766, 3008, 0]]:
        cases.append(dict(state=pit(loc=where, objects=spiked(G)), ops=[D, op("pitOn", object=0, option="jump")]))
    for where in [[2564, 2888, 0], [2564, 2889, 0], [2567, 2888, 0], [2567, 2889, 0]]:
        for d in [0.0, 99.99]:
            cases.append(dict(state=pit(loc=where, objects=spiked(L), npcs=[beast(5104, where)], doubles=[d]), ops=[
                D, op("login"), op("tease", npc=0), op("pitOn", object=0, option="jump"), op("pitOn", object=0, option="jump")]))
    for where in [[2766, 3009, 0], [2766, 3012, 0]]:
        for d, level in [(0.0, 41), (37.5, 41), (60.0, 41), (99.0, 99), (99.7, 99)]:
            cases.append(dict(state=pit(levels={"21": level}, loc=where, objects=spiked(G), doubles=[d],
                                        npcs=[beast(5105, [where[0] + 1, where[1] + 1, 0])]), ops=[
                D, op("login"), op("tease", npc=0), op("pitOn", object=0, option="jump")]))
    cases.append(dict(state=pit(loc=[2766, 3009, 0], objects=spiked(G), npcs=[beast(5105, [2766, 3006, 0])]), ops=[
        D, op("tease", npc=0), op("pitOn", object=0, option="jump"), op("place", npc=0, to=[2766, 3007, 0]),
        op("pitOn", object=0, option="jump")]))
    cases.append(dict(state=pit(loc=[2766, 3009, 0], objects=spiked(G), npcs=[beast(5105, [2766, 3008, 0])]), ops=[
        D, op("tease", npc=0), op("npcAttr", npc=0, key="last_pit_loc", value=G), op("pitOn", object=0, option="jump")]))
    cases.append(dict(state=pit(loc=[2600, 2900, 0], objects=spiked([2601, 2900, 0])),
                      ops=[D, op("pitOn", object=0, option="jump")]))
    # "dismantle": a spiked pit, and the caught beasts' corpses (fur or tatty fur, the space, the diary task).
    cases.append(dict(state=pit(objects=spiked(G)), ops=[D, op("pitOn", object=0, option="dismantle")]))
    for obj, at in [(19231, G), (19232, L), (19233, K)]:
        for d, free, level in [(0.0, 28, 99), (99.9, 28, 99), (0.0, 1, 99), (40.0, 2, 41)]:
            cases.append(dict(state=pit(levels={"21": level}, objects=[dict(id=obj, loc=at, rot=0)], doubles=[d],
                                        free=free), ops=[D, op("pitOn", object=0, option="dismantle")]))
    # PitfallNPC.
    for i in [5103, 5104, 5105, 5108, 7497]:
        cases.append(dict(state=pit(), ops=[op("pitNpc", id=i, at=G)]))
    # Kebbit tracking (group 7): HunterTracking with CommonKebbitEast and PolarKebbitHunting. A scenery stands on
    # every trail location; the cases inspect them all in rounds (tracks, nothing of interest, the end), then
    # attack them all and run the reward pulses. Kotlin's random() draws "kdraws".
    common_locs = sorted({(2354, 3595), (2354, 3594), (2361, 3611), (2360, 3612), (2360, 3602), (2355, 3601),
                          (2349, 3604), (2357, 3607), (2354, 3609), (2355, 3608), (2351, 3608), (2358, 3599),
                          (2352, 3603), (2358, 3603)})
    polar_locs = sorted({(2712, 3831), (2718, 3832), (2716, 3827), (2713, 3827), (2708, 3819), (2708, 3825),
                         (2718, 3820), (2712, 3815), (2715, 3820), (2721, 3827), (2714, 3821), (2718, 3829),
                         (2711, 3819), (2711, 3819)})
    holes = {(2354, 3595): 19439, (2354, 3594): 19439, (2361, 3611): 19440, (2360, 3612): 19440,
             (2712, 3831): 19640, (2718, 3820): 19641}
    def tracking(kind, locs, z, **changes):
        objects = [dict(id=holes.get(l, 19428 if kind == "common" else 19435), loc=[l[0], l[1], z], rot=0) for l in locs]
        base = state(levels={"21": 1}, equipment=[10150], inv={}, durations={"5259": 4, "5256": 3}, draws=[0] * 4,
                     objects=objects, loc=[locs[0][0], locs[0][1], z])
        base.update(changes)
        return base
    for kind, locs, z in [("common", common_locs, 0), ("polar", polar_locs, 1)]:
        n = len(locs)
        define = op("trackDefine", kind=kind)
        trail = op("trail", kind=kind)
        inspect_all = [op("track", kind=kind, object=i, option="inspect") for i in range(n)]
        attack_all = [op("track", kind=kind, object=i, option="attack") for i in range(n)]
        start_objects = [i for i, l in enumerate(locs) if l in holes]
        cases.append(dict(state=tracking(kind, locs, z, kdraws=[1]), ops=[define, trail]))
        # Inspecting with no trail: an object that starts none, and the level check.
        other = next(i for i, l in enumerate(locs) if l not in holes)
        cases.append(dict(state=tracking(kind, locs, z, kdraws=[0]), ops=[
            define, op("track", kind=kind, object=other, option="inspect"),
            op("track", kind=kind, object=other, option="attack"), trail]))
        cases.append(dict(state=tracking(kind, locs, z, kdraws=[0], levels={"21": 0}), ops=[
            define, op("track", kind=kind, object=start_objects[0], option="inspect"), trail]))
        # Whole trails from each start, with several draws.
        for start in start_objects:
            for draws in ([0, 0, 0, 0, 0, 0, 0, 0], [0, 1, 0, 1, 0, 1, 0, 1], [0, 2, 1, 0, 1, 0, 1, 0],
                          [0, 1, 1, 1, 1, 1, 1, 1], [0, 2, 0, 0, 0, 0, 0, 0]):
                cases.append(dict(state=tracking(kind, locs, z, kdraws=list(draws)), ops=[
                    define, op("track", kind=kind, object=start, option="inspect"), trail] + inspect_all + [trail]
                    + inspect_all + inspect_all + [trail] + attack_all + [op("pulses", n=4), trail]))
        # The noose wand in the inventory, none, and a full inventory.
        for changes in [dict(equipment=[], inv={"10150": 1}), dict(equipment=[]), dict(full=True)]:
            cases.append(dict(state=tracking(kind, locs, z, kdraws=[0] * 8, **changes), ops=[
                define, op("track", kind=kind, object=start_objects[0], option="inspect")] + inspect_all * 3
                + attack_all + [op("pulses", n=4), trail]))
    cases.extend(falconry_cases())
    cases.extend(impling_cases())
    cases.extend(puro_cases())
    cases.extend(imp_box_cases())
    for i, c in enumerate(cases):
        c["id"] = i
    return cases


FALCON_NAMES = {"5093": "Matthias", "5094": "Gyr Falcon", "5098": "Spotted kebbit", "5099": "Dark kebbit",
                "5100": "Dashing kebbit"}
MATTHIAS = dict(id=5093, loc=[2375, 3607, 0], spawn=[2375, 3607, 0])


def kebbit(i=5098, at=(2376, 3582, 0)):
    return dict(id=i, loc=list(at), spawn=list(at))


def falconry(**changes):
    """Group 8: falconry. Matthias is NPC 0, a kebbit NPC 1; the falcon (10024) is worn in the weapon slot."""
    base = state(name="falconer", levels={"21": 60}, equipment=[10024], weapon=10024, weaponItems=[10023, 10024],
                 inv={}, free=28, loc=[2376, 3586, 0], npcs=[dict(MATTHIAS), kebbit()], npcNames=FALCON_NAMES,
                 mdraws=[], draws=[])
    base.update(changes)
    return base


def falconry_cases():
    cases = []
    REG = op("falconryRegister")
    # FalconCatch, the registrations, the activity's start (login or not, unregistered), enter, leave, teleport,
    # interact and spawn location.
    cases.append(dict(state=falconry(), ops=[op("falconTable"), REG]))
    cases.append(dict(state=falconry(), ops=[op("falconryStart"), REG, op("falconryStart"),
                                             op("falconryStart", login=True), op("falconryEnter"),
                                             op("falconryEnter", npc=1), op("falconrySpawn"), op("falconryInteract")]))
    for inv, equipment, weapon in [({}, [10024], 10024), ({"10023": 1, "10024": 2}, [10023], 10023),
                                   ({"10023": 3}, [], None), ({}, [1323], 1323)]:
        for logout in [False, True]:
            st = falconry(inv=dict(inv), equipment=list(equipment), weapon=weapon)
            cases.append(dict(state=st, ops=[REG, op("falconryStart"), op("falconryLeave", logout=logout)]))
        cases.append(dict(state=falconry(inv=dict(inv), equipment=list(equipment), weapon=weapon),
                          ops=[REG, op("falconryTeleport", type=0), op("falconryTeleport", type=1)]))
    cases.append(dict(state=falconry(), ops=[REG, op("falconryLeave", npc=1), op("falconryLeave", npc=1, logout=True)]))
    # FalconryPlugin: "quick-falconry", the walk answers, an unknown option, the equipment plugin's events.
    cases.append(dict(state=falconry(), ops=[op("falconryOption", npc=0, option="quick-falconry"),
                                             op("falconryOption", npc=0, option="talk-to")]))
    falcon = dict(id=5094, loc=[2376, 3583, 0], spawn=[2376, 3583, 0])
    cases.append(dict(state=falconry(npcs=[dict(MATTHIAS), kebbit(), falcon]),
                      ops=[op("falconryWalk", npc=0), op("falconryWalk", npc=1), op("falconryWalk", npc=2)]))
    for zone in ["falconry", None]:
        cases.append(dict(state=falconry(zone=zone), ops=[
            REG, op("falconryEquipment", event="unequip", item=10024), op("falconryEquipment", event="equip", item=10024),
            op("falconryEquipment", event="unequip", item=10023)]))
    # FalconryCatchPulse: each refusal (too far, the level, hands or shield worn, no weapon, another weapon).
    catch = op("falconryOption", npc=1, option="catch")
    for changes in [dict(loc=[2376, 3598, 0]), dict(loc=[2391, 3582, 0]), dict(loc=[2376, 3597, 0]),
                    dict(levels={"21": 42}), dict(slots={"9": 1059}), dict(slots={"5": 1171}),
                    dict(equipment=[10024], weapon=None), dict(equipment=[], weapon=1323), dict(equipment=[])]:
        cases.append(dict(state=falconry(**changes), ops=[REG, catch, UPDATE, UPDATE]))
    for n, level in [(5099, 56), (5099, 57), (5100, 68), (5100, 69)]:
        cases.append(dict(state=falconry(levels={"21": level}, npcs=[dict(MATTHIAS), kebbit(n)]),
                          ops=[REG, catch, UPDATE]))
    # Catches at several distances (getDistance and the locks), a success and a miss on the Math.random() draw,
    # each level against each kebbit; a success's falcon, its hint icon, the swoop sound, and the falcon's return
    # after 100 ticks (the projectile to Matthias); the falcon's pulse without Matthias.
    world100 = [WORLD] * 100
    for at in [[2376, 3582, 0], [2376, 3583, 0], [2376, 3586, 0], [2380, 3590, 0], [2376, 3597, 0]]:
        for draw in [0, 3]:
            cases.append(dict(state=falconry(loc=at, mdraws=[draw]), ops=[REG, catch] + [UPDATE] * 8 + [WORLD]))
    for n in [5098, 5099, 5100]:
        for level, draw in [(69, 1), (69, 2), (99, 1), (60, 2), (99, 0)]:
            cases.append(dict(state=falconry(levels={"21": level}, npcs=[dict(MATTHIAS), kebbit(n)], mdraws=[draw]),
                              ops=[REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE]))
    cases.append(dict(state=falconry(mdraws=[3]), ops=[REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE] + world100 + [WORLD]))
    cases.append(dict(state=falconry(mdraws=[3], npcs=[kebbit()]), ops=[
        REG, op("falconryOption", npc=0, option="catch"), UPDATE, UPDATE, UPDATE, UPDATE, UPDATE] + world100))
    # The kebbit moved since the pulse began: RandomFunction.random(1, 3) == 2.
    for draw in [0, 1]:
        cases.append(dict(state=falconry(draws=[draw]), ops=[REG, catch, op("npcMove", npc=1, to=[2377, 3582, 0]),
                                                             UPDATE, UPDATE, UPDATE, UPDATE, UPDATE]))
    # A miss puts the falcon back; a stop unlocks the player.
    cases.append(dict(state=falconry(mdraws=[0]), ops=[REG, catch, UPDATE, op("stop"), UPDATE, UPDATE]))
    # "retrieve": another player's falcon, a full inventory, the glove worn or carried, no catch attribute.
    retrieve = op("falconryOption", npc=2, option="retrieve")
    for changes in [dict(), dict(free=0), dict(full=True)]:
        cases.append(dict(state=falconry(mdraws=[3], **changes), ops=[REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, retrieve,
                                                                      retrieve] + world100))
    cases.append(dict(state=falconry(mdraws=[3]), ops=[
        REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, op("falconryLeave"), retrieve]))
    cases.append(dict(state=falconry(mdraws=[3]), ops=[
        REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, op("falconryLeave"), op("falconryEquipment", event="unequip", item=10024),
        retrieve]))
    cases.append(dict(state=falconry(mdraws=[3], inv={"10023": 1}), ops=[
        REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, op("piscLeave"), retrieve]))
    cases.append(dict(state=falconry(npcs=[dict(MATTHIAS), kebbit(), falcon]), ops=[retrieve]))
    cases.append(dict(state=falconry(name="other", mdraws=[3]), ops=[REG, catch, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE, UPDATE,
                                                                     op("rename", to="falconer"), retrieve]))
    # PiscFalconryListener: its borders, a player leaving (not at logout), an NPC, and before registration.
    for logout in [False, True]:
        cases.append(dict(state=falconry(inv={"10023": 2, "10024": 1}), ops=[REG, op("piscBorders"),
                                                                             op("piscLeave", logout=logout)]))
    cases.append(dict(state=falconry(), ops=[REG, op("piscLeave", npc=1)]))
    cases.append(dict(state=falconry(), ops=[op("piscLeave")]))
    return cases


IMPLING_NAMES = {"1024": "Impling", "1028": "Baby impling", "6055": "Baby impling", "6065": "Impling"}
CLIP = 0x200000 | 0x40000 | 0x100 | 0x80000


def implings(**changes):
    """Group 9: implings. The class scan registered ImplingBehavior and ImplingSpawnerBehavior before the case's
    NPCs were made (their behaviour is NPCBehavior.forId(id) at construction)."""
    base = state(implings=True, ticks=1000, clip=CLIP, draws=[], doubles=[], sdraws=[], npcNames=IMPLING_NAMES)
    base.update(changes)
    return base


def imp(i, at=(2348, 3610, 0), **extra):
    n = dict(id=i, loc=list(at), spawn=list(at))
    n.update(extra)
    return n


def standard_draws(rolls, pick):
    """Shuffle and weight draws for `rolls` Standard table rolls (four entries: three swaps, one double)."""
    sdraws, doubles = [], []
    for r in range(rolls):
        k = pick(r)
        sdraws += [k % 4, k % 3, k % 2]
        doubles += [[0.05, 0.2, 0.5, 0.9, 0.999][k % 5]]
    return sdraws, doubles


def impling_cases():
    cases = []
    hook = lambda h, n=0, **kw: op("implHook", hook=h, npc=n, **kw)
    cases.append(dict(state=implings(), ops=[op("implTables")]))
    cases.append(dict(state=state(), ops=[op("implRegister")]))
    # ImplingController.tick: the first tick makes every spawner (31 standard sites, three rolls each; nine low-tier
    # sites, one spawner each), then counts down.
    rolls = 31 * 3
    for pick in [lambda r: r, lambda r: r * 7 + 3, lambda r: 4]:
        sdraws, doubles = standard_draws(rolls, pick)
        cases.append(dict(state=implings(sdraws=sdraws, doubles=doubles), ops=[op("implTick"), op("implTick")]))
    # The clearing countdown: seven spawners, five then two poofed, then a new generation.
    sdraws, doubles = standard_draws(rolls, lambda r: r * 3)
    low = op("implGenerateAt", at=[2277, 3186, 0], type="LowTierOnly")
    cases.append(dict(state=implings(sdraws=sdraws, doubles=doubles), ops=[low] * 7 + [
        op("implCycle", n=4), op("implTick"), op("implTick"), op("implTick"), op("implTick"), op("implTick")]))
    # Each spawn type's table: the Standard rolls with each shuffle and weight.
    for k in range(10):
        sdraws, doubles = standard_draws(3, lambda r: k * 3 + r)
        cases.append(dict(state=implings(sdraws=sdraws, doubles=doubles), ops=[
            op("implGenerateAt", at=[2204, 3232, 0], type="Standard")]))
    for t in ["MidTierOnly", "HighTierOnly", "HighPuroTierOnly"]:
        cases.append(dict(state=implings(), ops=[op("implGenerateAt", at=[3094, 3237, 0], type=t)]))
    # A roll at the boundaries of the weights (no swaps: each draw is its own index).
    for d in [0.0, 0.14, 0.21, 0.25, 0.2500001, 0.75, 0.9999999]:
        cases.append(dict(state=implings(sdraws=[3, 2, 1] * 3, doubles=[d, d, d]), ops=[
            op("implGenerateAt", at=[2204, 3232, 0], type="Standard")]))
    # deregister: graceful or not, listed or not.
    for graceful in [False, True]:
        cases.append(dict(state=implings(), ops=[low, low, op("implDeregister", npc=0, graceful=graceful),
                                                op("implDeregister", npc=1, graceful=graceful)]))
    cases.append(dict(state=implings(npcs=[imp(1028)]), ops=[op("implDeregister", npc=0)]))
    cases.append(dict(state=implings(), ops=[op("implClear", n=1)]))
    # ImplingSpawnerBehavior: onCreation (overworld, Puro Puro), tick before, at and after the transform time,
    # the transform for each table entry, a spawner without a table (-1), onRespawn, the clipper.
    six = lambda k: [k % 6, k % 5, k % 4, k % 3, k % 2]
    for sid, at in [(1024, (2348, 3610, 0)), (6065, (2592, 4333, 0)), (1025, (2204, 3232, 0)), (6066, (2601, 4334, 0))]:
        for k in range(3):
            cases.append(dict(state=implings(npcs=[imp(sid, at)], sdraws=six(k) + six(k + 1), doubles=[0.1 + 0.3 * k],
                                             draws=[1, 0, 3]),
                              ops=[hook("init"), op("implTicks", n=1299), hook("tick"), op("implTicks", n=1200),
                                   hook("tick"), op("implTicks", n=1300), hook("tick"), hook("tick"), hook("clip")]))
    for sid in [1026, 6067]:
        cases.append(dict(state=implings(npcs=[imp(sid)], sdraws=[1, 2, 0], doubles=[0.6], draws=[2]),
                          ops=[hook("init"), op("implTicks", n=2000), hook("tick"), hook("tick")]))
    cases.append(dict(state=implings(npcs=[imp(-1)]), ops=[hook("init"), op("implTicks", n=2000), hook("tick")]))
    cases.append(dict(state=implings(npcs=[imp(1024)]), ops=[hook("tick"), hook("respawn"), hook("clip")]))
    cases.append(dict(state=implings(npcs=[imp(6066)], draws=[1]), ops=[hook("respawn"), hook("tick")]))
    # The controller's spawner transforms and is deregistered when caught.
    cases.append(dict(state=implings(sdraws=[0, 0, 0, 0, 0], doubles=[0.5]), ops=[
        low, op("implTicks", n=1300), hook("tick"), hook("death"), hook("drops")]))
    # ImplingBehavior: onCreation, tick's chat roll, onRespawn (the teleport graphic, a null teleport location),
    # canBeAttackedBy, onDeathFinished (overworld, Puro Puro, a transformed Puro spawner), the drops, the clipper.
    for i in [1028, 6055, 6064, 1035]:
        cases.append(dict(state=implings(npcs=[imp(i, teleport=[2349, 3611, 0])], draws=[1, 0, 5]), ops=[
            hook("init"), hook("tick"), hook("tick"), hook("tick"), hook("respawn"), hook("drops"), hook("clip"),
            hook("death")]))
    cases.append(dict(state=implings(npcs=[imp(1028)]), ops=[hook("respawn")]))
    attack = lambda style, message=True, **kw: hook("attack", style=style, message=message, **kw)
    cases.append(dict(state=implings(npcs=[imp(1028), imp(1029)]), ops=[
        attack("MELEE"), attack("MELEE", False), attack("RANGE"), attack("MAGIC"), attack("MAGIC", by=1)]))
    for book in [193, 430]:
        for message in [True, False]:
            cases.append(dict(state=implings(npcs=[imp(1028)], book=book, spell=12), ops=[attack("MAGIC", message)]))
    for spell in [12, 30, 56, 1, 11]:
        for message in [True, False]:
            cases.append(dict(state=implings(npcs=[imp(6056)], spell=spell), ops=[attack("MAGIC", message)]))
    cases.append(dict(state=implings(npcs=[imp(6065, (2592, 4333, 0))], sdraws=[0, 0, 0, 0, 0], doubles=[0.5], draws=[1]), ops=[
        hook("init"), op("implTicks", n=1300), hook("tick"), hook("death"), hook("tick"), hook("death")]))
    return cases


PURO_ITEMS = {"10012": "Butterfly jar", "11260": "Impling jar"}
PURO_DURATIONS = {"6599": 2, "6596": 3, "6628": 2}
MAZE = [2591, 4320, 0]


def puro(**changes):
    base = state(puro=True, loc=MAZE, levels={"21": 17, "17": 1}, inv={}, itemNames=PURO_ITEMS,
                 durations=PURO_DURATIONS, kdraws=[], tdoubles=[])
    base.update(changes)
    return base


def defender(at=(2603, 4306, 0)):
    return dict(id=6074, loc=list(at), spawn=list(at))


def puro_cases():
    """Group 10: Puro-Puro (PuroPuroPlugin with PuroOptionHandler, CropCircleController, ImpDefenderBehavior)."""
    cases = []
    define = op("puroDefine")
    wheat = op("puroWheat")
    world = op("puroWorld")
    ticks = lambda n: op("implTicks", n=n)
    # newInstance: PULSE stopped, the uid, region 10307, the 35 sets, the four plugins defined (the option
    # handler's five keys); configure() again adds 35 more sets to the static list.
    cases.append(dict(state=puro(), ops=[define, wheat]))
    cases.append(dict(state=puro(), ops=[define, op("puroConfigure"), wheat]))
    # enter: the minimap state, then (PULSE stopped) every set's init with its next wilt, PULSE submitted; a
    # second enter only sends the minimap state. An NPC's enter spawns the wheat without a packet.
    first = [k * 7 % 260 for k in range(35)]
    cases.append(dict(state=puro(draws=list(first)), ops=[define, op("puroEnter"), wheat, op("puroEnter"), world, wheat]))
    cases.append(dict(state=puro(npcs=[defender()], draws=list(first)), ops=[define, op("puroEnter", npc=0), wheat]))
    # Entered before newInstance: PULSE still runs (class initialisation), so nothing spawns.
    cases.append(dict(state=puro(), ops=[op("puroNew"), op("puroEnter"), op("puroEnter")]))
    # The wilt: every set's next wilt passed, two wilt pulses per set (animation, its duration, the removal),
    # the busy ticks, then the regrowth (the object added back at once, its animation pulse).
    rounds = [0] * 35 + [5] * 35 + [9] * 35
    cases.append(dict(state=puro(draws=list(rounds)), ops=[
        define, op("puroEnter"), ticks(1041), world, wheat, world, ticks(1043), world, world, world, wheat,
        ticks(1046), world, ticks(1047), world, wheat, ticks(1086), world, world, world, world, world, wheat]))
    # Only some sets due: varied first draws.
    cases.append(dict(state=puro(draws=list(first) + [3] * 35), ops=[
        define, op("puroEnter"), ticks(1100), world, wheat, ticks(1200), world, wheat]))
    # leave: a player not logging out closes the interface and overlay and resets the minimap; logout and an NPC
    # only reach the base.
    cases.append(dict(state=puro(npcs=[defender()]), ops=[
        define, op("puroLeave"), op("puroLeave", logout=True), op("puroLeave", npc=0), op("puroLeave", npc=0, logout=True)]))
    # interact (pushThrough): a wheat id from each side, the level, each imp box, an object in the way, the two
    # messages; other ids and an NPC's interact are the base's false; an item of a wheat id fails its cast.
    W = [2591, 4325, 0]
    for at, draws in [([2590, 4325, 0], [0]), ([2592, 4325, 0], [1]), ([2591, 4324, 0], [0]), ([2591, 4326, 0], [1]),
                      ([2588, 4327, 0], [0]), ([2591, 4329, 0], [1])]:
        for wid in [25021, 25016]:
            cases.append(dict(state=puro(loc=at, draws=draws, objects=[dict(id=wid, loc=W, rot=0)]),
                              ops=[define, op("puroInteract", object=0)]))
    for levels, inv in [({"21": 16}, {}), ({"21": 17}, {"10025": 1}), ({"21": 99}, {"10027": 1}),
                        ({"21": 99}, {"10028": 2}), ({"21": 16}, {"10025": 1})]:
        cases.append(dict(state=puro(loc=[2590, 4325, 0], levels=levels, inv=inv,
                                     objects=[dict(id=25029, loc=W, rot=0)]), ops=[define, op("puroInteract", object=0)]))
    cases.append(dict(state=puro(loc=[2590, 4325, 0], objects=[dict(id=25019, loc=W, rot=0), dict(id=1, loc=[2592, 4325, 0], rot=0)]),
                      ops=[define, op("puroInteract", object=0)]))
    for wid in [25018, 25020]:
        cases.append(dict(state=puro(loc=[2591, 4324, 0], draws=[1], objects=[dict(id=wid, loc=W, rot=1)]),
                          ops=[define, op("puroInteract", object=0)]))
    cases.append(dict(state=puro(objects=[dict(id=25022, loc=W, rot=0)], npcs=[defender()]), ops=[
        define, op("puroInteract", object=0), op("puroInteract", object=0, by=0), op("puroInteract", target=0),
        op("puroInteract", item=25016), op("puroInteract", item=11258)]))
    # PuroOptionHandler: the jar generator's jars (charges 100 down to none), "check", an unknown option; the
    # scroll outside and inside the maze, with and without an overlay; Elnock's trade.
    gen = lambda option, charge: op("puroOption", item=11258, charge=charge, option=option)
    cases.append(dict(state=puro(inv={"11258": 1}), ops=[
        define, gen("butterfly-jar", 1000), gen("impling-jar", 1000), gen("check", 1000), gen("check", 950),
        gen("butterfly-jar", 901), gen("impling-jar", 903), gen("impling-jar", 902), gen("butterfly-jar", 900),
        gen("check", 0), gen("drop", 1000), gen("impling-jar", 65535)]))
    scroll = op("puroOption", item=11273, option="toggle-view")
    cases.append(dict(state=puro(), ops=[define, scroll]))
    cases.append(dict(state=puro(zone="puro puro"), ops=[define, scroll, scroll, scroll]))
    cases.append(dict(state=puro(zone="puro puro", overlay=True), ops=[define, scroll, scroll]))
    cases.append(dict(state=puro(npcs=[dict(id=6070, loc=[2589, 4313, 0], spawn=[2589, 4313, 0])]), ops=[
        define, op("puroOption", npc=0, option="trade"), op("puroOption", npc=0, option="talk-to")]))
    cases.append(dict(state=puro(objects=[dict(id=25021, loc=W, rot=0)]), ops=[define, op("puroOption", object=0, option="push")]))
    # CropCircleController: the first tick at each site (the centre, the eight pieces with their rotations, the
    # news), a tick before the next circle, the next circle replacing the old; login before and after.
    for k in range(8):
        cases.append(dict(state=puro(kdraws=[k, (k + 3) % 8]), ops=[
            op("cropLogin"), op("cropTick"), op("cropLogin"), ticks(2499), op("cropTick"), ticks(2500), op("cropTick"),
            op("cropLogin")]))
    # Its listeners: "enter" on the centre (an imp box refuses; otherwise the teleport and the saved exit), the
    # exit's "leave" and "quick-leave" with and without a saved exit.
    centre = dict(id=24991, loc=[3160, 3296, 0], rot=0)
    exit_ = dict(id=25014, loc=[2591, 4318, 0], rot=0)
    cases.append(dict(state=puro(), ops=[op("cropDefine")]))
    cases.append(dict(state=puro(loc=[3160, 3297, 0], objects=[centre, exit_]), ops=[
        op("cropDefine"), op("cropInteract", object=1, option="leave"), op("cropInteract", object=0, option="enter"),
        op("cropInteract", object=1, option="quick-leave"), op("cropInteract", object=1, option="leave")]))
    for box in ["10025", "10027", "10028"]:
        cases.append(dict(state=puro(loc=[3160, 3297, 0], inv={box: 1}, objects=[centre]), ops=[
            op("cropDefine"), op("cropInteract", object=0, option="enter")]))
    # ImpDefenderBehavior: onCreation; tick's roll(10), the capture tick, the players near, the lowest impling jar
    # held (BNetTypes.getImpling), the capture and the next capture tick; TryReleasePulse's face and animation, then
    # the roll against the Thieving chance (with and without the imp repellent): freed (the chat, the animation,
    # the jar removed, an empty jar on the ground) or kept; a second tick before the next capture tick.
    hook = lambda h: op("defHook", hook=h, npc=0)
    upd = op("puroUpdate")
    cases.append(dict(state=puro(npcs=[defender()]), ops=[hook("create")]))
    for d in [[0], [2], [9]]:
        cases.append(dict(state=puro(npcs=[defender()], draws=d), ops=[hook("tick")]))
    cases.append(dict(state=puro(npcs=[defender()], draws=[1]), ops=[hook("tick")]))
    cases.append(dict(state=puro(npcs=[defender()], draws=[1], near=True, inv={"10012": 1}), ops=[hook("tick")]))
    jars = [("11238", 1, 99.0, {}), ("11250", 1, 5.0, {}), ("11246", 99, 99.0, {}), ("11238", 60, 50.0, {"11262": 1}),
            ("11256", 1, 14.0, {"11262": 1}), ("11242", 40, 99.9, {"11240": 1})]
    for jar, thieving, roll, extra in jars:
        inv = {jar: 1}
        inv.update(extra)
        cases.append(dict(state=puro(npcs=[defender()], draws=[1, 30, 1, 1, 40], near=True, inv=inv, tdoubles=[roll],
                                     levels={"21": 17, "17": thieving}, randomLoc=[2604, 4305, 0]), ops=[
            hook("tick"), upd, upd, upd, upd, ticks(1010), hook("tick"), ticks(1056), hook("tick")]))
    return cases


IMP_EXAMINES = {"1511": "A number of wooden logs.", "995": "Lovely money!", "1512": "A number of wooden logs."}


def imp_box(**changes):
    base = state(inv={"10027": 1}, examines=IMP_EXAMINES)
    base.update(changes)
    return base


def imp_box_cases():
    """Group 11: ImpBoxListener (with ImpBoxRefusal and ImpBoxDialogueFile's conversation)."""
    cases = []
    define = op("impDefine")
    use = lambda item, amount=1, box=10027: op("impUse", item=item, amount=amount, **{"with": box})
    # The registrations: onUseAnyWith on both boxes, "bank" and "talk-to", the interface's onOpen and on.
    cases.append(dict(state=imp_box(), ops=[define]))
    # Before defineListeners nothing is registered.
    cases.append(dict(state=imp_box(), ops=[use(1511), op("impOption", item=10027, option="bank"), op("impOpen"),
                                             op("impIface", opcode=155, button=14, slot=0)]))
    # bank, talk-to and an unregistered option on each box; the interface's settings on open.
    for box in [10027, 10028]:
        cases.append(dict(state=imp_box(inv={str(box): 1}), ops=[
            define, op("impOption", item=box, option="bank"), op("impOption", item=box, option="talk-to"),
            op("impOption", item=box, option="drop"), op("impOpen")]))
    # setText: each box, self-banking.
    for box in [10027, 10028, 10025]:
        for self_ in [False, True]:
            cases.append(dict(state=imp_box(), ops=[op("impText", box=box, self=self_)]))
    # A box used on a box; the banking: the two-charge box becomes the one-charge, the one-charge the magic box;
    # a noted item is banked unnoted; a stack; no box left; the bank full; the removal refused (recovered from the
    # bank, or not).
    for box in [10027, 10028]:
        cases.append(dict(state=imp_box(inv={str(box): 1}), ops=[define, use(10027, box=box), use(10028, box=box)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, draws=[0]), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10028": 1, "1511": 1}, draws=[0]), ops=[define, use(1511, box=10028)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "1512": 5}, notes={"1512": 1511}, draws=[0]), ops=[define, use(1512, 5)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "10028": 1, "995": 100}, draws=[0, 0]), ops=[
        define, use(995, 50), use(995, 50, box=10028)]))
    cases.append(dict(state=imp_box(inv={"1511": 1}, draws=[0]), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, draws=[0], bankFull=True), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10027": 1}, draws=[0]), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10027": 1}, draws=[0], bankKeeps=True), ops=[define, use(1511)]))
    # The checks in order: a refusal, unbankable, ultimate ironman (and the other modes), in combat, the roll and
    # the Wilderness level.
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, unbankable=[1511]), ops=[define, use(1511)]))
    for mode in ["ULTIMATE", "HARDCORE", "STANDARD"]:
        cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, ironman=mode, draws=[0]), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, combat=True), ops=[define, use(1511)]))
    for draw in [1, 9]:
        cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, draws=[draw]), ops=[define, use(1511)]))
    for wildy in [20, 21]:
        cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, draws=[0], wildy=wildy), ops=[define, use(1511)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1}, teleblocked=True), ops=[define, use(1511)]))
    # ImpBoxRefusal over the ids each entry names, their edges and an ordinary item; teleblocked first.
    for item in [7687, 7688, 7720, 7755, 7756, 33, 32, 594, 4531, 4524, 4539, 4550, 4702, 9065, 5013, 36, 596, 5014,
                 2875, 11640, 4075, 751, 431, 3187, 4179, 2528, 12627, 13227, 4447, 11137, 11753, 11185, 14580, 14574,
                 14633, 14635, 4683, 1842, 1511]:
        cases.append(dict(state=imp_box(), ops=[op("impRefusal", item=item)]))
    cases.append(dict(state=imp_box(teleblocked=True), ops=[op("impRefusal", item=1511), op("impRefusal", item=2528)]))
    cases.append(dict(state=imp_box(inv={"10027": 1, "4524": 1}), ops=[define, use(4524)]))
    # The interface: deposit and examine on the clicked slot, an empty slot, another button and opcode; a deposit
    # of the box itself.
    slots = {"0": [1511, 1], "1": [10027, 1], "2": [995, 30]}
    cases.append(dict(state=imp_box(inv={"10027": 1, "1511": 1, "995": 30}, invSlots=slots, draws=[0, 0]), ops=[
        define, op("impIface", opcode=196, button=14, slot=0), op("impIface", opcode=155, button=14, slot=0),
        op("impIface", opcode=155, button=14, slot=1), op("impIface", opcode=155, button=13, slot=2),
        op("impIface", opcode=124, button=14, slot=2), op("impIface", opcode=155, button=14, slot=2),
        op("impIface", opcode=155, button=14, slot=5), op("impIface", opcode=196, button=13, slot=5)]))
    cases.append(dict(state=imp_box(invSlots={}), ops=[define, op("impIface", opcode=196, button=14, slot=3)]))
    # ImpBoxDialogueFile's conversation (its labeller calls, in order) for each box.
    # Its execs: the first picks the start label by the box; "ok2" and "ok1" open the interface with the text.
    for box in [10027, 10028, 10025]:
        cases.append(dict(state=imp_box(), ops=[op("impConversation", box=box), op("impExec", n=0), op("impExec", n=1),
                                                op("impExec", n=2)]))
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
