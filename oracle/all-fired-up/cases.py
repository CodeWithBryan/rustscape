"""Designed All Fired Up corpus: each case a declared state and a list of operations."""

LOGS, OAK, WILLOW, MAPLE, YEW, MAGIC = 1511, 1521, 1519, 1517, 1515, 1513
TINDERBOX, HAMMER, NEEDLE, PLANK, IRON_BAR, JUTE = 590, 2347, 1733, 960, 2351, 5931
NAILS = {"bronze": 4819, "iron": 4820, "steel": 1539, "mithril": 4822, "adamant": 4823, "rune": 4824}
RING, GLOVES, ADZE = 13659, 13660, 13661
FIREMAKING, PRAYER, CRAFTING, SMITHING, CONSTRUCTION, SUMMONING = 11, 5, 12, 13, 22, 23
NAMES = {"960": "Plank", "2351": "Iron bar", "5931": "Jute fibre"}
# Quests ordinals (content/data/Quests.kt).
ALL_FIRED_UP, LOST_TRIBE, PRIEST_IN_PERIL, SHIELD_OF_ARRAV = 143, 70, 85, 16

# (name, varbit, location, keeper) of the fourteen beacons.
BEACONS = [
    ("RIVER_SALVE", 5146, (3396, 3464, 0), 8065), ("RAG_AND_BONE", 5147, (3343, 3510, 0), 8066),
    ("JOLLY_BOAR", 5148, (3278, 3525, 0), 8067), ("NORTH_VARROCK_CASTLE", 5149, (3236, 3527, 0), 8068),
    ("GRAND_EXCHANGE", 5150, (3170, 3536, 0), 8069), ("EDGEVILLE", 5151, (3087, 3516, 0), 8070),
    ("MONASTERY", 5152, (3034, 3518, 0), 8071), ("GOBLIN_VILLAGE", 5153, (2968, 3516, 0), 8072),
    ("BURTHORPE", 5154, (2940, 3565, 0), 8073), ("DEATH_PLATEAU", 5155, (2944, 3622, 0), 8074),
    ("TROLLHEIM", 5156, (2939, 3680, 0), 8075), ("GWD", 5157, (2937, 3773, 0), 8076),
    ("TEMPLE", 5158, (2946, 3836, 0), 0), ("PLATEAU", 5159, (2964, 3931, 0), 0),
]
BEACON_ID = 38450


def player(name="a", at=(3222, 3218, 0), levels=None, inventory=None, bank=None, equipment=None, attributes=None,
           varbits=None, quests=None, requirements=()):
    return dict(name=name, at=list(at), levels={str(k): v for k, v in (levels or {}).items()},
                inventory={str(k): v for k, v in (inventory or {}).items()},
                bank={str(k): v for k, v in (bank or {}).items()},
                equipment={str(k): v for k, v in (equipment or {}).items()},
                attributes=attributes or {}, varbits={str(k): v for k, v in (varbits or {}).items()},
                quests={str(k): v for k, v in (quests or {}).items()}, requirements=list(requirements))


DURATIONS = {"9136": 4, "7307": 3}


def state(players=None, inventory_full=False, durations=DURATIONS):
    return dict(players=players or [player()], names=NAMES, inventoryFull=inventory_full, durations=durations)


BOOT = dict(op="boot")


def interact(id, option, at, p=0, type="SCENERY"):
    return dict(op="interact", id=id, type=type, option=option, at=list(at), player=p)


def script(stage, p=0):
    return dict(op="script", stage=stage, player=p)


def talk(npc, p=0):
    return dict(op="talk", npc=npc, player=p)


def handle(button=1, p=0, component=0):
    return dict(op="handle", button=button, component=component, player=p)


def P(p=0):
    return dict(op="player", player=p)


def T(p=0):
    return dict(op="timer", player=p)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


DONE = {ALL_FIRED_UP: 100}
TIMER_OPS = [dict(op="timerRun")]


def at_beacon(name):
    return next(b for b in BEACONS if b[0] == name)


def beacon_case(name, varbit_state=0, quests=DONE, levels=None, inventory=None, bank=None, equipment=None,
                attributes=None, varbits=None, requirements=()):
    b = at_beacon(name)
    v = {b[1]: varbit_state}
    v.update(varbits or {})
    lv = {FIREMAKING: 99, PRAYER: 99}
    lv.update(levels or {})
    return player(at=b[2], levels=lv, inventory=inventory, bank=bank, equipment=equipment, attributes=attributes,
                  varbits=v, quests=quests, requirements=requirements)


def use_beacon(name, option="add-logs", p=0):
    return interact(BEACON_ID, option, at_beacon(name)[2], p)


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    add("boot", state(), [BOOT])

    # The quest gate.
    for name, stage in [("JOLLY_BOAR", 0), ("JOLLY_BOAR", 90), ("RIVER_SALVE", 10), ("RIVER_SALVE", 20),
                        ("RIVER_SALVE", 50), ("RAG_AND_BONE", 40), ("RAG_AND_BONE", 50), ("RAG_AND_BONE", 20),
                        ("PLATEAU", 100), ("RIVER_SALVE", 100)]:
        for option in ["add-logs", "light"]:
            add(f"gate {name} stage {stage} {option}",
                state([beacon_case(name, quests={ALL_FIRED_UP: stage}, inventory={LOGS: 20})]),
                [BOOT, use_beacon(name, option), script(0), P()])
    add("an unknown beacon location", state([beacon_case("RIVER_SALVE", inventory={LOGS: 20})]),
        [BOOT, interact(BEACON_ID, "add-logs", (3000, 3000, 0)), script(0), P(),
         dict(op="beacon", at=[1, 2, 3]), dict(op="beacon", at=[3087, 3516, 0])])
    add("an option no listener has", state(), [BOOT, interact(BEACON_ID, "examine", (3396, 3464, 0))])

    # Filling: each beacon, levels, the logs.
    for b in BEACONS:
        name = b[0]
        extra = {}
        if name == "GOBLIN_VILLAGE":
            extra = {LOST_TRIBE: 100}
        quests = dict(DONE)
        quests.update(extra)
        varbits = {5163: 1} if name == "GWD" else {}
        add(f"fill {name}", state([beacon_case(name, quests=quests, inventory={LOGS: 25}, varbits=varbits)]),
            [BOOT, use_beacon(name), script(0), script(1), P()])
        add(f"fill {name} stage one first", state([beacon_case(name, quests=quests, inventory={YEW: 20}, varbits=varbits)]),
            [BOOT, use_beacon(name), script(1), script(2), P()])
        add(f"fill {name} low firemaking", state([beacon_case(name, quests=quests, inventory={LOGS: 20}, varbits=varbits,
                                                              levels={FIREMAKING: 42})]),
            [BOOT, use_beacon(name), script(0), P()])
    add("fill monastery low prayer", state([beacon_case("MONASTERY", inventory={LOGS: 20}, levels={PRAYER: 30})]),
        [BOOT, use_beacon("MONASTERY"), script(0), P()])
    add("fill monastery prayer 31", state([beacon_case("MONASTERY", inventory={LOGS: 20}, levels={PRAYER: 31})]),
        [BOOT, use_beacon("MONASTERY"), script(0), P()])
    add("fill gwd unrepaired", state([beacon_case("GWD", inventory={LOGS: 20})]),
        [BOOT, use_beacon("GWD"), script(0), P()])
    add("fill goblin village without lost tribe", state([beacon_case("GOBLIN_VILLAGE", inventory={LOGS: 20},
                                                                       quests={ALL_FIRED_UP: 100, LOST_TRIBE: 50})]),
        [BOOT, use_beacon("GOBLIN_VILLAGE"), script(0), P()])
    for inv in [{}, {LOGS: 19}, {LOGS: 19, OAK: 19}, {OAK: 20, LOGS: 20}, {MAGIC: 20, YEW: 21}, {WILLOW: 40},
                {MAPLE: 20}, {MAGIC: 20}, {1512: 20}]:
        add(f"fill with {inv}", state([beacon_case("JOLLY_BOAR", inventory=inv)]),
            [BOOT, use_beacon("JOLLY_BOAR"), script(0), P()])
    add("fill during the quest", state([beacon_case("RIVER_SALVE", quests={ALL_FIRED_UP: 20}, inventory={OAK: 20})]),
        [BOOT, use_beacon("RIVER_SALVE"), script(0), P()])
    add("fill no durations", state([beacon_case("JOLLY_BOAR", inventory={LOGS: 20})], durations={}),
        [BOOT, use_beacon("JOLLY_BOAR"), script(1), script(0), P()])

    # Lighting.
    for logs in [LOGS, OAK, WILLOW, MAPLE, YEW, MAGIC, None]:
        attrs = {"beacon:2:logsId": logs} if logs else {}
        add(f"light jolly boar logs {logs}", state([beacon_case("JOLLY_BOAR", 1, inventory={TINDERBOX: 1},
                                                                attributes=attrs)]),
            [BOOT, use_beacon("JOLLY_BOAR", "light"), script(1), script(0), P(), T(), dict(op="timerRun"), T()])
    add("light without a tinderbox", state([beacon_case("JOLLY_BOAR", 1)]),
        [BOOT, use_beacon("JOLLY_BOAR", "light"), script(0), P()])
    for stage, name in [(20, "RIVER_SALVE"), (50, "RAG_AND_BONE")]:
        add(f"light during the quest at {stage}",
            state([beacon_case(name, 1, quests={ALL_FIRED_UP: stage}, inventory={TINDERBOX: 1})]),
            [BOOT, use_beacon(name, "light"), script(0), P(), T()])
    # Several lit at once: the rewards at 6, 10 and 14.
    for lit, holding in [(5, {}), (9, {}), (13, {}), (5, {"inventory": {RING: 1}}), (9, {"bank": {GLOVES: 1}}),
                         (13, {"equipment": {ADZE: 1}}), (2, {})]:
        names = [b[0] for b in BEACONS[:lit]]
        target = BEACONS[lit][0]
        varbits = {b[1]: 2 for b in BEACONS[:lit]}
        ops = [BOOT, dict(op="timerParse", beacons=[600 if i < lit else 0 for i in range(14)])]
        ops += [use_beacon(target, "light"), script(0), P(), T()]
        quests = dict(DONE)
        quests[LOST_TRIBE] = 100
        add(f"light the beacon after {lit} lit {holding}",
            state([beacon_case(target, 1, quests=quests, inventory={TINDERBOX: 1, **holding.get("inventory", {})},
                               bank=holding.get("bank"), equipment=holding.get("equipment"),
                               varbits=varbits)]), ops)
    add("light an already counted beacon", state([beacon_case("EDGEVILLE", 1, inventory={TINDERBOX: 1})]),
        [BOOT, dict(op="timerParse", beacons=[0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0]),
         use_beacon("EDGEVILLE", "light"), script(0), P(), T()])

    # Restoring a dying beacon.
    for inv, attrs in [({LOGS: 5}, {}), ({MAPLE: 5}, {"beacon:2:backupLogsId": YEW}), ({LOGS: 4}, {}),
                       ({OAK: 4, WILLOW: 6}, {})]:
        add(f"restore with {inv} {attrs}", state([beacon_case("JOLLY_BOAR", 3, inventory=inv, attributes=attrs)]),
            [BOOT, dict(op="timerParse", beacons=[0, 0, 300] + [0] * 11), use_beacon("JOLLY_BOAR"), script(1),
             script(0), P(), T()])
    add("restore during the quest", state([beacon_case("RIVER_SALVE", 3, quests={ALL_FIRED_UP: 70},
                                                       inventory={LOGS: 5})]),
        [BOOT, use_beacon("RIVER_SALVE"), script(0), P(), T()])
    add("restore with no timer", state([beacon_case("JOLLY_BOAR", 3, inventory={LOGS: 5})]),
        [BOOT, use_beacon("JOLLY_BOAR"), script(0), P(), T()])
    for st in [2, 4, 5]:
        add(f"beacon state {st}", state([beacon_case("JOLLY_BOAR", st, inventory={LOGS: 20, TINDERBOX: 1})]),
            [BOOT, use_beacon("JOLLY_BOAR"), use_beacon("JOLLY_BOAR", "light"), P(),
             dict(op="beacon", at=list(at_beacon("JOLLY_BOAR")[2]))])
    add("a whole beacon", state([beacon_case("JOLLY_BOAR", 0, inventory={LOGS: 25, TINDERBOX: 1})]),
        [BOOT, use_beacon("JOLLY_BOAR"), script(0), use_beacon("JOLLY_BOAR", "light"), script(0), T(), P()])

    # The timer.
    for logs in [LOGS, OAK, WILLOW, MAPLE, YEW, MAGIC, 0, 1512]:
        add(f"timer add {logs}", state(), [dict(op="timerParse", beacons=[0] * 14),
                                           dict(op="timerAdd", index=3, logs=logs, num=20), T(),
                                           dict(op="timerAdd", index=3, logs=logs, num=5), T()])
    for lit in range(15):
        add(f"timer bonus {lit}", state(), [dict(op="timerParse", beacons=[5 if i < lit else 0 for i in range(14)]), T()])
    add("timer index out of range", state(), [dict(op="timerParse", beacons=[0] * 14),
                                              dict(op="timerAdd", index=14, logs=LOGS, num=20), T()])
    for ticks, attrs in [(301, {}), (301, {"beacon:4:backupLogsId": MAGIC}), (1, {"beacon:4:logsId": OAK}), (2, {}),
                         (0, {})]:
        add(f"timer run {ticks} {attrs}", state([player(attributes=attrs, varbits={5150: 2})]),
            [dict(op="timerParse", beacons=[0, 0, 0, 0, ticks] + [0] * 9), dict(op="timerRun"), T(), P(),
             dict(op="timerRun"), T(), P()])
    add("timer run several", state([player(varbits={5146: 2, 5159: 2})]),
        [dict(op="timerParse", beacons=[301] + [0] * 12 + [1]), dict(op="timerRun"), T(), P(), dict(op="timerRun"),
         T(), P()])
    add("timer run none", state(), [dict(op="timerRun")])

    # Repairs and climbs.
    DP_UP, DP_DOWN = (2949, 3623, 0), (2954, 3623, 0)
    BT_UP, BT_DOWN = (2941, 3563, 0), (2934, 3563, 0)
    TM_UP, TM_DOWN = (2949, 3835, 0), (2956, 3835, 0)
    far = (2930, 3775, 0)
    rp = lambda at, id=38480: interact(id, "repair", at)
    reqs = ("ALL_FIRED_UP",)
    add("repair without the requirement", state([player(at=DP_UP)]), [BOOT, rp(DP_UP), P()])
    for at, label in [(DP_UP, "up"), (DP_DOWN, "down"), ((2950, 3624, 0), "near")]:
        for lv, inv in [(41, {HAMMER: 1, PLANK: 2, NAILS["iron"]: 4}), (42, {PLANK: 2, NAILS["iron"]: 4}),
                        (42, {HAMMER: 1, PLANK: 1, NAILS["iron"]: 4}), (42, {HAMMER: 1, PLANK: 2, NAILS["iron"]: 3}),
                        (42, {HAMMER: 1, PLANK: 2, NAILS["iron"]: 4}),
                        (50, {HAMMER: 1, PLANK: 2, NAILS["bronze"]: 9, NAILS["rune"]: 4, NAILS["steel"]: 4})]:
            add(f"repair death plateau {label} {lv} {inv}",
                state([player(at=at, levels={CONSTRUCTION: lv}, inventory=inv, requirements=reqs)]),
                [BOOT, rp(at), P()])
    for lv, inv in [(55, {HAMMER: 1, IRON_BAR: 2}), (56, {IRON_BAR: 2}), (56, {HAMMER: 1, IRON_BAR: 1}),
                    (56, {HAMMER: 1, IRON_BAR: 2})]:
        add(f"repair burthorpe {lv} {inv}", state([player(at=BT_DOWN, levels={SMITHING: lv}, inventory=inv,
                                                          requirements=reqs)]), [BOOT, rp(BT_DOWN, 38470), P()])
    for lv, inv in [(59, {NEEDLE: 1, JUTE: 3}), (60, {JUTE: 3}), (60, {NEEDLE: 1, JUTE: 2}), (60, {NEEDLE: 1, JUTE: 3})]:
        add(f"repair gwd {lv} {inv}", state([player(at=far, levels={CRAFTING: lv}, inventory=inv, requirements=reqs)]),
            [BOOT, rp(far, 38494), P()])
    for levels, inv in [({}, {}), ({SMITHING: 70}, {}), ({CONSTRUCTION: 59}, {}), ({SMITHING: 70, CONSTRUCTION: 59}, {}),
                        ({SMITHING: 70}, {HAMMER: 1, IRON_BAR: 2}), ({SMITHING: 70}, {IRON_BAR: 2}),
                        ({CONSTRUCTION: 59}, {HAMMER: 1, PLANK: 2, NAILS["mithril"]: 4}),
                        ({CONSTRUCTION: 59}, {HAMMER: 1, PLANK: 2}),
                        ({SMITHING: 70, CONSTRUCTION: 59}, {HAMMER: 1, IRON_BAR: 1, PLANK: 2, NAILS["adamant"]: 5}),
                        ({SMITHING: 70, CONSTRUCTION: 59}, {HAMMER: 1, IRON_BAR: 2, PLANK: 2, NAILS["adamant"]: 5})]:
        add(f"repair temple {levels} {inv}", state([player(at=TM_DOWN, levels=levels, inventory=inv, requirements=reqs)]),
            [BOOT, rp(TM_DOWN), P()])
    for at, id in [(DP_UP, 38469), (DP_DOWN, 38471), (BT_UP, 38486), (BT_DOWN, 38481), (TM_UP, 38469),
                   (TM_DOWN, 38469), ((2952, 3623, 0), 38469), (far, 38469)]:
        add(f"climb {id} at {at}", state([player(at=at)]), [BOOT, interact(id, "climb", (at[0] + 1, at[1], 0)), P()])
    for b in BEACONS:
        add(f"repaired {b[0]}", state([player(varbits={5160: 1, 5161: 1, 5163: 0, 5164: 1})]),
            [dict(op="repaired", beacon=b[0])])

    # The beacon keepers.
    for b in BEACONS[2:12]:
        keeper = b[3]
        lit = {b[1]: 2}
        add(f"keeper {keeper} watches", state([player(levels={SUMMONING: 99, PRAYER: 99}, inventory={LOGS: 5},
                                                      varbits=lit)]),
            [BOOT, talk(keeper), handle(), handle(), handle(2), handle(), handle(), handle(), handle(), handle(), P()])
    add("keeper nevermind", state([player(inventory={LOGS: 5}, varbits={5148: 2})]),
        [BOOT, talk(8067), handle(), handle(), handle(3), handle(), handle(), P()])
    add("keeper no logs", state([player(inventory={LOGS: 4}, varbits={5148: 2})]),
        [BOOT, talk(8067), handle(), handle(), handle(2), handle(), handle(), handle(), handle(), P()])
    add("keeper oak logs", state([player(inventory={LOGS: 4, OAK: 7}, varbits={5148: 2})]),
        [BOOT, talk(8067), handle(), handle(), handle(2), handle(), handle(), handle(), handle(), handle(), P()])
    for st, attrs in [(0, {}), (1, {}), (3, {}), (2, {"beacon:2:backupLogsId": LOGS})]:
        add(f"keeper carry on {st} {attrs}", state([player(inventory={LOGS: 5}, varbits={5148: st}, attributes=attrs)]),
            [BOOT, talk(8067), handle(), handle(), handle(), handle(), P()])
    add("keeper option out of range", state([player(inventory={LOGS: 5}, varbits={5148: 2})]),
        [BOOT, talk(8067), handle(), handle(), handle(5), handle(), P()])
    add("nanuq low summoning", state([player(levels={SUMMONING: 80}, varbits={5157: 2})]),
        [BOOT, talk(8076), handle(), handle(), P()])
    add("monastery keeper low prayer", state([player(levels={PRAYER: 52}, varbits={5152: 2})]),
        [BOOT, talk(8071), handle(), handle(), P()])
    add("talk to a keeper with no plugin", state(), [BOOT, talk(8065), talk(8066), P()])

    # King Roald.
    for attrs in [{"afu-mini:ring": True}, {"afu-mini:gloves": True}, {"afu-mini:adze": True},
                  {"afu-mini:ring": True, "afu-mini:gloves": True, "afu-mini:adze": True}, {"afu-mini:ring": False}]:
        add(f"roald rewards {attrs}", state([player(attributes=attrs, quests={PRIEST_IN_PERIL: 100})]),
            [BOOT, talk(648), handle(), handle(), handle(), handle(), handle(), P()])
    add("roald rewards with a full inventory", state([player(attributes={"afu-mini:gloves": True})], inventory_full=True),
        [BOOT, talk(2590), handle(), handle(), handle(), handle(), P()])
    for q in [{PRIEST_IN_PERIL: 100}, {PRIEST_IN_PERIL: 100, ALL_FIRED_UP: 90}, {PRIEST_IN_PERIL: 100, ALL_FIRED_UP: 50},
              {PRIEST_IN_PERIL: 100, ALL_FIRED_UP: 100}, {}, {PRIEST_IN_PERIL: 60, SHIELD_OF_ARRAV: 10},
              {PRIEST_IN_PERIL: 100, ALL_FIRED_UP: 50, SHIELD_OF_ARRAV: 10},
              {PRIEST_IN_PERIL: 100, SHIELD_OF_ARRAV: 10}, {SHIELD_OF_ARRAV: 100}]:
        for button in [2, 3]:
            add(f"roald {q} button {button}", state([player(quests=q)]),
                [BOOT, talk(5838), handle(button), handle(), handle(), handle(), handle(), P()])
    # KingRoaldPIPDialogue: Priest in Peril's talk with the king at each stage band (the file is the only option,
    # so sendChoices loads it at once), the quest offered and taken (stage 10) or refused, the dog reported (stage
    # 13), and past 17 the abandoned file. Then a second talk, at the new stage.
    for stage, steps in [(5, 5), (10, 5), (11, 5), (12, 12), (13, 8), (14, 3), (15, 3), (16, 3), (17, 3), (18, 3),
                         (60, 3)]:
        add(f"roald pip {stage}", state([player(quests={PRIEST_IN_PERIL: stage})]),
            [BOOT, talk(648)] + [handle()] * steps + [P()])
    take = [BOOT, talk(648)] + [handle()] * 8
    add("roald pip 0 sure", state([player()]), take + [handle(2), handle(), handle(), P(), talk(648), handle(),
                                                       handle(), P()])
    add("roald pip 0 boring", state([player()]), take + [handle(3), handle(), handle(), P()])
    add("roald pip 0 no button", state([player()]), take + [handle(5), handle(), P()])
    add("roald pip 12 then 13", state([player(quests={PRIEST_IN_PERIL: 12})]),
        [BOOT, talk(648)] + [handle()] * 12 + [talk(648), handle(), handle(), P()])
    add("roald pip 0 with arrav", state([player(quests={SHIELD_OF_ARRAV: 10})]),
        [BOOT, talk(648), handle(2), handle(), handle(), handle(), P()])
    # KingRoaldArravDialogue: Shield of Arrav's reward (the only option with Priest in Peril and All Fired Up done,
    # so sendChoices loads it at once): a shield half held, half certificates (two of a gang) held, the whole
    # certificate handed over for 600 coins (dropped when the inventory is full), and nothing: the file abandoned.
    done = {PRIEST_IN_PERIL: 100, ALL_FIRED_UP: 100}
    for inv, steps in [({763: 1}, 6), ({765: 1}, 6), ({11173: 2}, 5), ({11174: 2}, 5), ({11173: 2, 11174: 2}, 5),
                       ({769: 1}, 8), ({11173: 1, 769: 1}, 8), ({763: 1, 769: 1}, 6), ({11173: 1}, 2), ({}, 2)]:
        add(f"roald arrav {sorted(inv.items())}", state([player(inventory=inv, quests=dict(done, **{str(SHIELD_OF_ARRAV): 70}))]),
            [BOOT, talk(648)] + [handle()] * steps + [P()])
    add("roald arrav reward, full", state([player(inventory={769: 1}, quests=dict(done, **{str(SHIELD_OF_ARRAV): 70}))],
                                          inventory_full=True),
        [BOOT, talk(648)] + [handle()] * 8 + [P()])
    add("roald arrav with the others", state([player(inventory={769: 1}, quests={SHIELD_OF_ARRAV: 70})]),
        [BOOT, talk(648), handle(3)] + [handle()] * 7 + [P()])
    return cases
