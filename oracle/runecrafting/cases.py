"""Designed runecrafting corpus: the data tables, RunecraftingPlugin's registrations and handle, EssenceTeleport."""

# The essence mine portal, the abyss's squeeze-through gaps, the Ourania ladders, the altars, portals and ruins.
OBJECTS = sorted({0, -1, 1, 268, 2491, 2492, 607, 608, 612, 618, 619, 620, 7103, 7104, 7105, 7125, 7126, 7129, 7130,
                  7139, 7141, 17010, 26844, 26845, 26847, 26849, 26850, 30529, 30530, 30624, 65535}
                 | set(range(2465, 2490)))
ITEMS = sorted({-1, 0, 1436, 7936, 5516, 13649, 13655, 13642, 13629, 5525, 9106, 1460, 5551}
               | set(range(1437, 1464)) | set(range(5526, 5551)) | set(range(13629, 13643)) | set(range(553, 568)) | {9075})
NPCS = [-1, 0, 300, 462, 553, 844, 2328, 9999]


def state(**changes):
    base = dict(questComplete=True, admin=False, location=[3253, 3401, 0], varps={}, inventory=[None] * 28, abyss=[],
                teleporter=553, draws=[], doubles=[], mathRandom=[], requirements={}, complete={}, equipment={}, attr={},
                names={}, stackable=[], level=1, ticks=100, entrana=True, diary=False, fogBonus=0, amuletCharge=1000)
    base.update(changes)
    return base


def change(**values):
    return dict(op="set", state=values)


def handle(node, option):
    return dict(op="handle", node=node, option=option)


def pulse(i=0):
    return dict(op="pulse", pulse=i)


def scenery(id, x=3000, y=3000, z=0):
    return ["scenery", id, x, y, z]


def requests():
    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables"),
                                      dict(op="lookups", objects=OBJECTS, items=ITEMS, npcs=NPCS)])]
    # The quest gate: not complete and not an administrator, for every kind of node the plugin is given.
    gate = [handle(scenery(2492), "use"), handle(["npc", 553], "teleport"), handle(scenery(2478), "craft-rune"),
            handle(["item", 1438], "locate"), handle(scenery(26844), "squeeze-through"), handle(scenery(26849), "climb")]
    cases.append(dict(state=state(questComplete=False), ops=gate))
    # An administrator passes the gate without the quest.
    cases.append(dict(state=state(questComplete=False, admin=True, draws=[3]), ops=[handle(["npc", 553], "teleport"), pulse(), pulse(), pulse(), pulse()]))
    # The teleport for each wizard (and ids that are not one), every location the draw can pick.
    for n, npc in enumerate([553, 2328, 844, 300, 462, 1]):
        draw = n % 7
        ops = [dict(op="teleport", npc=npc), pulse(), pulse(), pulse(), pulse()]
        cases.append(dict(state=state(draws=[draw]), ops=ops))
    for draw in range(7):
        cases.append(dict(state=state(draws=[draw], location=[3100 + draw, 3200, draw % 4]),
                          ops=[handle(["npc", 2328], "teleport"), pulse(), pulse(), pulse()]))
    # The plugin's teleport option on an NPC id it names through a node that is not an NPC throws (the cast).
    cases.append(dict(state=state(), ops=[handle(scenery(553), "teleport"), handle(["item", 2328], "teleport"),
                                          handle(scenery(844), "use")]))
    # The scrying orb: the stage, the orb, its charge and the wizards it has already absorbed.
    orb = lambda charge, slot=3: [None] * slot + [[5519, 1, charge]] + [None] * (27 - slot)
    for varp in [0, 1, 2, 3]:
        for charge in [1000, 1001, 1002, 999, 1003]:
            for abyss in [[], [0], [1, 3], [0, 1, 2, 3]]:
                for npc in [553, 300, 844]:
                    if varp != 2 and (charge != 1000 or abyss or npc != 553):
                        continue
                    cases.append(dict(state=state(varps={"492": varp}, inventory=orb(charge), abyss=abyss, draws=[1]),
                                      ops=[dict(op="teleport", npc=npc), pulse(), pulse(), pulse()]))
    cases.append(dict(state=state(varps={"492": 2}, inventory=[[1436, 1, 1000]] * 27 + [[5519, 1, 1002]], draws=[2]),
                      ops=[dict(op="teleport", npc=553), pulse(), pulse(), pulse()]))
    cases.append(dict(state=state(varps={"492": 2}, draws=[2]), ops=[dict(op="teleport", npc=553), pulse(), pulse(), pulse()]))
    # A full orb absorbed for the last wizard: the charged orb replaces it.
    cases.append(dict(state=state(varps={"492": 2}, inventory=orb(1002, 0), abyss=[0, 1], draws=[5]),
                      ops=[dict(op="teleport", npc=2328), pulse(), pulse(), pulse()]))
    # Home through the portal, back to the wizard the player last came with (and ones that are no wizard).
    for teleporter in [553, 300, 462, 2328, 844, 0, 1]:
        cases.append(dict(state=state(teleporter=teleporter, location=[2911, 4832, 0]),
                          ops=[handle(scenery(2492, 2905, 4838), "use"), pulse(), pulse(), pulse()]))
    cases.append(dict(state=state(location=[2930, 4850, 0]), ops=[dict(op="home", node=scenery(2492, 2933, 4852)), pulse(), pulse()]))
    # The portal by every option: the id wins over the option.
    cases.append(dict(state=state(), ops=[handle(scenery(2492), o) for o in ["use", "climb", "craft-rune", "locate", ""]]))
    # The squeeze-through gaps.
    for gap in [26844, 26845]:
        cases.append(dict(state=state(), ops=[handle(scenery(gap), "squeeze-through"), pulse()]))
    # The altar portals' "use": the ruin outside, none for an altar with no ruin; any option with an altar id.
    ids = sorted({2465, 2466, 2467, 2468, 2469, 2470, 2471, 2472, 2473, 2474, 2475, 2476, 2477, 2478, 7139, 7141, 17010,
                  26847, 30624, 0, 1, 7103})
    cases.append(dict(state=state(), ops=[handle(scenery(i), "use") for i in ids]))
    cases.append(dict(state=state(), ops=[handle(scenery(2465), o) for o in ["Use", "use ", "enter", "climb", "squeeze-through"]]))
    # Astral runes are not crafted at the altar at 3151,3484 (any id there); the item and NPC casts.
    cases.append(dict(state=state(), ops=[handle(scenery(17010, 3151, 3484, 0), "craft-rune"), handle(scenery(1, 3151, 3484, 0), "craft-rune"),
                                          handle(scenery(1, 3151, 3484, 1), "craft-rune"), handle(scenery(7, 3000, 3000), "craft-rune"),
                                          handle(["item", 1438], "craft-rune"), handle(["npc", 1], "use")]))
    # Astral without Lunar Diplomacy refuses before the pulse.
    cases.append(dict(state=state(requirements={}), ops=[handle(scenery(17010, 2156, 3864), "craft-rune")]))
    # Locate: every talisman from every side of its ruins, the elemental and omni talismans.
    from itertools import product
    bases = {1438: (2983, 3292), 1448: (2980, 3514), 1444: (3183, 3163), 1440: (3304, 3475), 1442: (3312, 3253),
             1446: (3051, 3443), 1454: (2406, 4375), 1458: (2857, 3379), 1462: (2869, 3021), 1452: (3058, 3589),
             1456: (1862, 4639), 1450: (3561, 9779)}
    for item, (x, y) in bases.items():
        ops = []
        for dx, dy in product([-5, -1, 0, 1, 2, 5], [-3, -1, 0, 1, 3]):
            ops += [change(location=[x + dx, y + dy, 0]), handle(["item", item], "locate")]
        cases.append(dict(state=state(), ops=ops))
    cases.append(dict(state=state(), ops=[handle(["item", i], "locate") for i in [5516, 13649, 1460, 1, 1436]]))
    cases.append(dict(state=state(), ops=[handle(scenery(1438), "locate"), handle(["npc", 1438], "locate")]))
    # The Ourania ladders and the other climb ids.
    cases.append(dict(state=state(), ops=[handle(scenery(i), "climb") for i in [26849, 26850, 268, 1]]))
    cases += crafting()
    cases += combining()
    cases += ruins()
    cases += enchanting()
    cases += pouches()
    cases += abyss_cases()
    return cases


# Item names the content reads ("rune" and "talisman" in them, the bind message).
NAMES = {"556": "Air rune", "558": "Mind rune", "555": "Water rune", "557": "Earth rune", "554": "Fire rune",
         "559": "Body rune", "564": "Cosmic rune", "562": "Chaos rune", "9075": "Astral rune", "561": "Nature rune",
         "563": "Law rune", "560": "Death rune", "565": "Blood rune", "566": "Soul rune",
         "1438": "Air talisman", "1444": "Water talisman", "1440": "Earth talisman", "1442": "Fire talisman",
         "1448": "Mind talisman", "5516": "Elemental talisman", "13649": "Omni talisman",
         "4695": "Mist rune", "4696": "Dust rune", "4698": "Mud rune", "4697": "Smoke rune", "4694": "Steam rune",
         "4699": "Lava rune", "1436": "Rune essence", "7936": "Pure essence"}
ALTARS = {"AIR": 2478, "MIND": 2479, "WATER": 2480, "EARTH": 2481, "FIRE": 2482, "BODY": 2483, "COSMIC": 2484,
          "CHAOS": 2487, "ASTRAL": 17010, "NATURE": 2486, "LAW": 2485, "DEATH": 2488, "BLOOD": 30624, "OURANIA": 26847}
RUNE_LEVELS = {"AIR": 1, "MIND": 2, "WATER": 5, "EARTH": 9, "FIRE": 14, "BODY": 20, "COSMIC": 27, "CHAOS": 35,
               "ASTRAL": 40, "NATURE": 44, "LAW": 54, "DEATH": 65, "BLOOD": 77, "SOUL": 90}


def stacks(*items):
    """Inventory slots: (id, amount) pairs, one per slot, then empty slots."""
    slots = [[i, n, 1000] for i, n in items]
    return slots + [None] * (28 - len(slots))


def update(i=0):
    return dict(op="update", pulse=i)


def craft_state(**changes):
    base = dict(names=NAMES, requirements={"Lunar Diplomacy": True, "Mourning's End Part II": True,
                                           "Legacy of Seergaze": True}, draws=[5] * 40, doubles=[0.5] * 40,
                mathRandom=[0.5] * 40)
    base.update(changes)
    return state(**base)


def crafting():
    cases = []
    # Every altar at its rune's level and one below, with rune essence, pure essence, both and none.
    for name, obj in ALTARS.items():
        level = RUNE_LEVELS.get(name, 1)
        for lvl in sorted({max(level - 1, 0), level, 99}):
            for inv in [stacks((1436, 1), (1436, 1)), stacks((7936, 1), (7936, 1), (7936, 1)),
                        stacks((1436, 1), (7936, 1)), stacks()]:
                cases.append(dict(state=craft_state(level=lvl, inventory=inv),
                                  ops=[handle(scenery(obj, 2841, 4830), "craft-rune"), update(), update(), dict(op="running", pulse=0)]))
    # The quest requirements of Astral (away from the Grand Exchange), Death and Blood, refused in the pulse.
    for name in ["ASTRAL", "DEATH", "BLOOD"]:
        cases.append(dict(state=craft_state(level=99, requirements={"Lunar Diplomacy": name != "ASTRAL"}, inventory=stacks((7936, 1))),
                          ops=[handle(scenery(ALTARS[name], 2841, 4830), "craft-rune")] + ([] if name == "ASTRAL" else [update()])))
    # Ourania: every table row, the rolls at each edge.
    for lvl in [1, 9, 10, 19, 35, 55, 89, 98, 99, 100, 110]:
        for roll in [0, 1, 2, 899, 4999, 9998, 9999]:
            cases.append(dict(state=craft_state(level=lvl, inventory=stacks((7936, 1), (7936, 1)), draws=[roll, 9999 - roll]),
                              ops=[handle(scenery(26847, 2841, 4830), "craft-rune"), update()]))
    cases.append(dict(state=craft_state(level=50, inventory=stacks((1436, 1))), ops=[handle(scenery(26847, 2841, 4830), "craft-rune"), update()]))
    # The diaries: nature runes, 196 air runes at once, a water rune at the water altar; the lumbridge diary's extra rune.
    cases.append(dict(state=craft_state(level=99, inventory=stacks(*[(7936, 1)] * 3)),
                      ops=[handle(scenery(ALTARS["NATURE"], 2400, 4840), "craft-rune"), update()]))
    cases.append(dict(state=craft_state(level=99, inventory=stacks(*[(1436, 1)] * 28)),
                      ops=[handle(scenery(ALTARS["AIR"], 2841, 4830), "craft-rune"), update()]))
    cases.append(dict(state=craft_state(level=10, inventory=stacks(*[(1436, 1)] * 19)),
                      ops=[handle(scenery(ALTARS["AIR"], 2841, 4830), "craft-rune"), update()]))
    cases.append(dict(state=craft_state(level=5, inventory=stacks((1436, 1))),
                      ops=[handle(scenery(ALTARS["WATER"], 2841, 4830), "craft-rune"), update()]))
    for draws in [[0.0] * 4, [0.95] * 4, [0.05, 0.5, 0.0, 0.99]]:
        cases.append(dict(state=craft_state(level=30, diary=True, mathRandom=draws, inventory=stacks(*[(1436, 1)] * 4)),
                          ops=[handle(scenery(ALTARS["FIRE"], 2841, 4830), "craft-rune"), update()]))
    # The formula revisions: the chance of the next multiple.
    for rev in [530, 572, 573, 580, 581]:
        for d in [0.0, 0.3, 0.99]:
            cases.append(dict(state=craft_state(level=17, revision=rev, doubles=[d] * 5, inventory=stacks(*[(1436, 1)] * 5)),
                              ops=[handle(scenery(ALTARS["AIR"], 2841, 4830), "craft-rune"), update()]))
    # The Fist of Guthix gloves at the air, water and earth altars; other gloves.
    for name, gloves in [("AIR", 12863), ("WATER", 12864), ("EARTH", 12865), ("FIRE", 12863), ("AIR", 12864)]:
        for bonus in [0, 1, 3]:
            cases.append(dict(state=craft_state(level=50, equipment={"HANDS": gloves}, fogBonus=bonus, inventory=stacks(*[(1436, 1)] * 3)),
                              ops=[handle(scenery(ALTARS[name], 2841, 4830), "craft-rune"), update()]))
    # The pulse's first update with the essence gone, and a level drained after the start.
    cases.append(dict(state=craft_state(level=10, inventory=stacks((1436, 1))),
                      ops=[handle(scenery(ALTARS["AIR"], 2841, 4830), "craft-rune"), change(inventory=stacks()), update()]))
    cases.append(dict(state=craft_state(level=10, inventory=stacks((1436, 1))),
                      ops=[handle(scenery(ALTARS["MIND"], 2841, 4830), "craft-rune"), change(level=1), update()]))
    # getMultiplier for every rune at many levels, revisions and the diary.
    runes = list(RUNE_LEVELS)
    for rune in runes:
        ops = []
        for lvl in [0, 1, 2, 10, 11, 14, 22, 26, 35, 46, 50, 59, 74, 82, 91, 98, 99, 110, 120, 200]:
            for rev in [530, 573, 581]:
                for diary in [False, True]:
                    ops.append(dict(op="multiplier", level=lvl, rune=rune, revision=rev, diary=diary))
        cases.append(dict(state=craft_state(doubles=[0.1, 0.6, 0.99, 0.0] * 400, mathRandom=[0.01, 0.5, 0.09, 0.95] * 400), ops=ops))
    return cases


def combining():
    cases = []
    used = [1438, 1444, 1440, 1442, 555, 557, 556, 554, 1448, 5516]
    # Every combination item on every elemental altar (and one that is no altar), at level 23 with everything at hand.
    talismans = [(1438, 1), (1444, 1), (1440, 1), (1442, 1)]
    for item in used:
        for name in ["AIR", "WATER", "EARTH", "FIRE", "MIND"]:
            inv = stacks(*talismans, (556, 5), (555, 5), (557, 5), (554, 5), (7936, 1), (7936, 1), (7936, 1))
            cases.append(dict(state=craft_state(level=23, inventory=inv, stackable=[556, 555, 557, 554, 4695, 4696, 4697, 4698, 4694, 4699],
                                                draws=[0, 1, 0, 1, 1, 0] * 4),
                              ops=[dict(op="combine", used=item, **{"with": ALTARS[name]}), update(), update()]))
    cases.append(dict(state=craft_state(level=23), ops=[dict(op="combine", used=556, **{"with": 1})]))
    # The checks: level, no pure essence, no talisman for a rune, the imbue, the binding necklace and its charges.
    base = dict(level=23, stackable=[556, 555, 557, 554, 4695, 4696, 4697, 4698, 4694, 4699], draws=[1, 0, 1, 0, 1, 1] * 4)
    inv = stacks((1438, 1), (555, 3), (7936, 1), (7936, 1), (7936, 1), (7936, 1))
    for changes in [dict(level=5), dict(inventory=stacks((1438, 1), (555, 3))), dict(inventory=stacks((555, 3), (7936, 1))),
                    dict(attr={"spell:imbue": 150}), dict(attr={"spell:imbue": 100}),
                    dict(attr={"spell:imbue": 150}, inventory=stacks((555, 3), (7936, 1), (7936, 1))),
                    dict(equipment={"NECK": 5521}), dict(equipment={"NECK": 5521}, amuletCharge=986),
                    dict(equipment={"NECK": 5521}, amuletCharge=987), dict(equipment={"NECK": 5521}, amuletCharge=1),
                    dict(inventory=stacks((1438, 1), (555, 1), (7936, 1), (7936, 1))),
                    dict(inventory=stacks((1438, 1), (555, 3)) [:0] + stacks((1438, 1), (555, 5), (7936, 1)))]:
        merged = dict(base, inventory=inv)
        merged.update(changes)
        for item in [1438, 555]:
            cases.append(dict(state=craft_state(**merged), ops=[dict(op="combine", used=item, **{"with": ALTARS["WATER"]}), update(), update()]))
    return cases


def ruins():
    cases = []
    listen = dict(op="ruinListeners")
    ruin_ids = [607, 7103, 7104, 608, 7105, 7106, 609, 7107, 610, 7109, 611, 7111, 612, 7113, 613, 7115, 614, 7117, 615,
                7119, 616, 7121, 617, 7123, 619, 30529, 1, 7139]
    talismans = [1438, 1448, 1444, 1440, 1442, 1446, 1454, 1458, 1462, 1452, 1456, 1450, 5516, 13649, 1436]
    # Every talisman on every ruin with every requirement met, then the scripts it queued.
    for t in talismans:
        ops = [listen]
        for r in ruin_ids:
            ops.append(dict(op="useWith", used=t, **{"with": r}))
        cases.append(dict(state=craft_state(complete={"Rune Mysteries": True, "Lost City": True}), ops=ops))
    # The requirements: the quest, Entrana's, Lost City's and the quests of Astral, Death and Blood.
    for complete in [{}, {"Rune Mysteries": True}]:
        for entrana in [True, False]:
            ops = [listen] + [dict(op="useWith", used=t, **{"with": r}) for t, r in
                              [(1458, 7117), (1454, 7115), (1456, 7123), (1450, 30529), (1438, 7103)]]
            ops += [dict(op="on", id=r, option="enter") for r in [7117, 7115, 7123, 30529]]
            cases.append(dict(state=craft_state(complete=complete, entrana=entrana, requirements={}), ops=ops))
    # The teleport scripts (the earth altar's diary task).
    for t, r in [(1438, 7103), (1440, 7109), (5516, 7109), (13649, 7121)]:
        cases.append(dict(state=craft_state(complete={"Rune Mysteries": True}),
                          ops=[listen, dict(op="useWith", used=t, **{"with": r}), dict(op="script", script=0, stage=0)]))
    # Enter with tiaras and staves worn (matching, other, omni, none).
    for head, weapon in [(None, None), (5527, None), (5529, None), (13655, None), (None, 13630), (None, 13642),
                         (None, 13631), (5529, 13631), (5527, 13631), (1265, 1265), (5525, None)]:
        equipment = {}
        if head:
            equipment["HEAD"] = head
        if weapon:
            equipment["WEAPON"] = weapon
        ops = [listen] + [dict(op="on", id=r, option="enter") for r in [7103, 7104, 607, 7105, 7109, 30529, 1]]
        ops.append(dict(op="script", script=0, stage=0))
        cases.append(dict(state=craft_state(complete={"Rune Mysteries": True}, equipment=equipment), ops=ops))
    # Equipping and unequipping: the queued script recalculates the altar varp and varbits.
    for head, weapon in [(None, None), (5527, None), (5527, 13631), (13655, 13631), (5527, 13642), (None, 13632),
                         (5525, None), (5551, None), (1265, 13633), (5549, 13640)]:
        equipment = {}
        if head:
            equipment["HEAD"] = head
        if weapon:
            equipment["WEAPON"] = weapon
        ops = [listen, dict(op="equip", id=5527, equip=True), dict(op="equip", id=13631, equip=False),
               dict(op="equip", id=1265, equip=True), dict(op="script", script=0, stage=0), dict(op="script", script=1, stage=0)]
        cases.append(dict(state=craft_state(equipment=equipment), ops=ops))
    return cases


TALISMAN_ITEMS = {"AIR": 1438, "MIND": 1448, "WATER": 1444, "EARTH": 1440, "FIRE": 1442, "BODY": 1446,
                  "COSMIC": 1454, "CHAOS": 1452, "NATURE": 1462,
                  "LAW": 1458, "DEATH": 1456, "BLOOD": 1450}


def enchanting():
    """TalismanEnchantingListener: its registrations, each altar with the tiara, the staff and the talisman (both
    buttons and a third), the requirements and the queued script's stages."""
    cases = []
    listen = dict(op="enchantListeners")
    cases.append(dict(state=craft_state(), ops=[listen]))
    stages = [dict(op="script", script=0, stage=n) for n in (0, 1, 2)]
    for name, altar in ALTARS.items():
        talisman = TALISMAN_ITEMS.get(name)
        if not talisman:
            # Astral and Ourania have no talisman and register nothing: the air talisman finds no handler.
            talisman = 1438
        full = stacks((talisman, 1), (5525, 1), (13629, 1))
        for used in [5525, 13629]:
            cases.append(dict(state=craft_state(inventory=full),
                              ops=[listen, dict(op="useWith", used=used, **{"with": altar})] + stages))
        cases.append(dict(state=craft_state(inventory=full),
                          ops=[listen, dict(op="useWith", used=talisman, **{"with": altar}),
                               dict(op="action", action=0, button=2)] + stages))
        cases.append(dict(state=craft_state(inventory=full),
                          ops=[listen, dict(op="useWith", used=talisman, **{"with": altar}),
                               dict(op="action", action=0, button=3), dict(op="action", action=0, button=4)] + stages))
    # The requirements: no talisman, no tiara, no staff; an item that is not registered; the items gone between stages.
    for inv in [stacks((5525, 1), (13629, 1)), stacks((1438, 1)), stacks((1438, 1), (5525, 1)), stacks((1438, 1), (13629, 1))]:
        for used in [5525, 13629, 1438, 1436]:
            cases.append(dict(state=craft_state(inventory=inv),
                              ops=[listen, dict(op="useWith", used=used, **{"with": ALTARS["AIR"]})] + stages))
    for name in ["AIR", "EARTH"]:
        cases.append(dict(state=craft_state(inventory=stacks((TALISMAN_ITEMS[name], 1), (5525, 1))),
                          ops=[listen, dict(op="useWith", used=5525, **{"with": ALTARS[name]}), stages[0],
                               dict(op="set", state=dict(inventory=stacks((5525, 1)))), stages[1], stages[2]]))
    return cases


def saved_pouches(*rows):
    """PouchManager.save rows: (id, charges, currentCap, [(item, amount), ...])."""
    return [dict(id=str(i), charges=str(c), currentCap=str(cap),
                 container=[dict(itemId=str(x), amount=str(n)) for x, n in items]) for i, c, cap, items in rows]


def essence(rune=0, pure=0, other=()):
    return stacks(*([(1436, 1)] * rune + [(7936, 1)] * pure + list(other)))


def pouch(i, option):
    return dict(op="pouch", id=i, option=option)


DUMP = dict(op="pouches")


def pouches():
    """RunePouchPlugin over the unmodified PouchManager: every pouch id at each level boundary with every essence mix,
    mixing kinds, a full pouch, decay of each pouch (a decayed pouch's essence is lost), degrading completely (with
    and without the pouch in the inventory), the small pouch's zero charges, emptying into a full or nearly full
    inventory, drop and an unknown option, and repair of one or every pouch."""
    cases = []
    mixes = [dict(rune=10), dict(pure=10), dict(rune=4, pure=6), dict(rune=3, pure=3), dict()]
    for i in range(5508, 5517):
        for level in [1, 25, 49, 50, 74, 75]:
            for mix in mixes:
                cases.append(dict(state=craft_state(level=level, inventory=essence(**mix)),
                                  ops=[pouch(i, "fill"), DUMP, pouch(i, "check"), pouch(i, "fill"), pouch(i, "empty"), DUMP,
                                       pouch(i, "empty")]))
    # A pouch of pure essence filled with rune essence; a full pouch filled again.
    for i in [5509, 5510, 5512, 5514]:
        cases.append(dict(state=craft_state(level=99, inventory=essence(rune=5),
                                            pouches=saved_pouches((i, 50, {5509: 3, 5510: 6, 5512: 9, 5514: 12}[i], [(7936, 2)]))),
                          ops=[pouch(i, "fill"), DUMP, pouch(i, "empty"), DUMP]))
    cases.append(dict(state=craft_state(level=99, inventory=essence(rune=5), pouches=saved_pouches((5509, 3, 3, [(1436, 3)]))),
                      ops=[pouch(5509, "fill"), DUMP, pouch(5509, "check")]))
    # Decay: the charges run out during the fill.
    for i, cap in [(5510, 6), (5512, 9), (5514, 12), (5511, 5), (5513, 7), (5515, 9)]:
        for charges in [1, 3, 6, 40]:
            for stored in [[], [(1436, 2)]]:
                cases.append(dict(state=craft_state(level=99, inventory=essence(rune=8, other=[(i, 1)]),
                                                    pouches=saved_pouches((i - (i % 2 == 1), charges, cap, stored))),
                                  ops=[pouch(i, "fill"), DUMP, pouch(i, "check"), pouch(i + (i % 2 == 0), "fill"), DUMP]))
    # Degrading completely: the last capacity of each decayed pouch, the pouch held or not.
    for i, base, cap in [(5511, 5510, 1), (5513, 5512, 2), (5515, 5514, 3), (5510, 5510, 1)]:
        for held in [True, False]:
            cases.append(dict(state=craft_state(level=99, inventory=essence(pure=4, other=[(i, 1)] if held else []),
                                                pouches=saved_pouches((base, 1, cap, [(7936, 1)]))),
                              ops=[pouch(i, "fill"), DUMP, pouch(i - 1 if i != 5510 else i, "fill"), DUMP]))
    # The small pouch with no charges left (parsed): it never loses capacity but is renamed.
    cases.append(dict(state=craft_state(level=99, inventory=essence(rune=2, other=[(5509, 1)]), pouches=saved_pouches((5509, 0, 3, []))),
                      ops=[pouch(5509, "fill"), DUMP]))
    # Emptying into a full or nearly full inventory.
    for free in [0, 1, 2, 5]:
        inv = essence(rune=28 - free)
        cases.append(dict(state=craft_state(level=99, inventory=inv, pouches=saved_pouches((5514, 100, 12, [(7936, 4)]))),
                          ops=[pouch(5514, "empty"), DUMP, pouch(5515, "empty"), DUMP, pouch(5514, "check")]))
    # Drop and an option the plugin does not know; the stored essence decides nothing there.
    for option in ["drop", "use", "check"]:
        for i in [5509, 5511, 5515]:
            cases.append(dict(state=craft_state(level=99, inventory=essence(rune=1, pure=2)), ops=[pouch(i, option), DUMP]))
    # Repair: nothing to repair, one pouch by either id, an unknown id and every pouch, keeping the stored essence.
    damaged = saved_pouches((5509, 3, 3, [(1436, 1)]), (5510, 20, 4, [(1436, 3)]), (5512, 186, 9, []),
                            (5514, 9, 1, [(7936, 1)]))
    for target in [None, 5509, 5510, 5511, 5512, 5515, 5508]:
        cases.append(dict(state=craft_state(level=99, inventory=essence(other=[(5511, 1), (5515, 1)]), pouches=damaged),
                          ops=[dict(op="repair", target=target), DUMP, dict(op="repair", target=target), pouch(5510, "check")]))
    cases.append(dict(state=craft_state(level=99, inventory=essence()), ops=[dict(op="repair", target=None), DUMP]))
    return cases


def census(out):
    return dict(cases=len(out), operations=sum(len(c["ops"]) for c in out))


# The abyss (AbyssPlugin, AbyssLoc, AbyssalNPC).
ORIGIN = (3039, 4832)
RIFTS = [7129, 7130, 7131, 7132, 7133, 7134, 7135, 7136, 7137, 7138, 7139, 7140, 7141]


def abyss_on(type, id, option, at=(3039, 4809, 0)):
    return dict(op="abyssOn", type=type, id=id, option=option, at=list(at))


def ring(r0, r1):
    """Every tile whose distance from the abyss's centre is in [r0, r1)."""
    out = []
    for dx in range(-30, 31):
        for dy in range(-30, 31):
            if r0 * r0 <= dx * dx + dy * dy < r1 * r1:
                out.append([ORIGIN[0] + dx, ORIGIN[1] + dy, 0])
    return out


def abyss_cases():
    import math
    cases = []
    listen = dict(op="abyssListeners")
    cases.append(dict(state=state(), ops=[listen]))
    # AbyssLoc over a grid of radii and angles, some tiles refusing teleports or holding objects.
    angles = [k * math.pi / 12 for k in range(-12, 13)] + [k * math.pi / 12 + 0.01 for k in range(-12, 12)] + [
        0.2617993877991494, -0.2617993877991494, 1e-9, -1e-9, 3.0, -3.0, 6.5, -6.5, 100.0]
    for radius in [25.1, 25.0, 20.1, 7.5, 0.0, -3.0, 1e9, -1e9]:
        ops = [dict(op="abyssLoc", radius=radius, angle=a) for a in angles]
        cases.append(dict(state=state(blocked=ring(24.0, 26.0)[::3], objects=ring(19.0, 21.0)[::2]), ops=ops))
    # fromAbs and innerRing.
    points = [(ORIGIN[0] + dx, ORIGIN[1] + dy, 0) for dx in [-30, -23, -5, 0, 1, 7, 24] for dy in [-25, -8, 0, 3, 26]]
    cases.append(dict(state=state(), ops=[dict(op="abyssFromAbs", at=list(p)) for p in points]))
    for blocked, objects in [([], []), (ring(17.5, 18.5), []), (ring(16.0, 19.0), ring(14.0, 15.5)[::2])]:
        ops = [dict(op="innerRing", at=list(p)) for p in points if p[:2] != ORIGIN]
        cases.append(dict(state=state(blocked=blocked, objects=objects), ops=ops))
    # The Mage of Zamorak's teleport (Random.Default's draws come from the thread's seed), then its pulse.
    for seed, blocked, objects in [(1, [], []), (-7046029254386353131, [], []), (123456789, ring(24.5, 25.6), []),
                                   (987654321987, ring(23.0, 25.6)[::2], ring(23.0, 25.6)[1::2]), (0, [], ring(24.0, 26.0))]:
        ops = [listen, abyss_on("NPC", 2259, "teleport"), pulse(0), abyss_on("NPC", 2259, "teleport"), pulse(1)]
        cases.append(dict(state=state(tlrSeed=seed, blocked=blocked, objects=objects), ops=ops))
    # The NPCs' other options.
    cases.append(dict(state=state(), ops=[listen, abyss_on("NPC", 2262, "repair-pouches"), abyss_on("NPC", 2262, "talk-to"),
                                          abyss_on("NPC", 2259, "talk-to"), abyss_on("NPC", 2257, "teleport")]))
    # exit-through on every rift, the altars and other scenery, with and without the requirements.
    others = [2478, 2487, 0, 26847, 1, 7154, 7158]
    for complete, entrana, requirements in [({"Rune Mysteries": True, "Lost City": True}, True,
                                             {"Mourning's End Part II": True, "Legacy of Seergaze": True}),
                                            ({"Rune Mysteries": True}, False, {}), ({}, True, {})]:
        ops = [listen] + [abyss_on("SCENERY", i, "exit-through", (3040, 4840, 0)) for i in RIFTS + others]
        cases.append(dict(state=state(complete=complete, entrana=entrana, requirements=requirements, location=[3050, 4830, 0]),
                          ops=ops))
    # The passages.
    cases.append(dict(state=state(), ops=[listen] + [abyss_on("SCENERY", 7154, "go-through", p) for p in points[:12]]))
    # The obstacles: no tool, then each one through its script's stages, passing and failing.
    names = {"7158": "Rock", "7161": "Tendrils", "7165": "Boil", "7168": "Eyes", "7164": "Gap"}
    stages = [dict(op="script", script=0, stage=k) for k in range(9)]
    cases.append(dict(state=state(sceneryNames=names), ops=[listen, abyss_on("SCENERY", 7158, "mine"),
                                                           abyss_on("SCENERY", 7161, "chop"),
                                                           abyss_on("SCENERY", 7165, "burn-down"),
                                                           abyss_on("SCENERY", 7158, "chop"),
                                                           abyss_on("SCENERY", 7999, "mine")]))
    at = (3039, 4808, 0)
    for obstacle, option, extra in [(7158, "mine", dict(tool=625)), (7161, "chop", dict(tool=879)),
                                    (7165, "burn-down", dict(inventory=stacks((590, 1)))), (7164, "squeeze-through", {})]:
        for level, draw in [(1, 0), (1, 1), (50, 49), (50, 50), (99, 99), (120, 99)]:
            st = state(sceneryNames=names, level=level, draws=[draw], **extra)
            cases.append(dict(state=st, ops=[listen, abyss_on("SCENERY", obstacle, option, at)] + stages))
    for weapon, emote in [(None, 0), (None, 31), (13630, 5), (13642, 31), (1265, 12), (13643, 3)]:
        for level, draw in [(1, 1), (60, 30)]:
            equipment = {"WEAPON": weapon} if weapon else {}
            st = state(sceneryNames=names, level=level, draws=[emote, draw], equipment=equipment)
            cases.append(dict(state=st, ops=[listen, abyss_on("SCENERY", 7168, "distract", at)] + stages))
    # An obstacle script whose inner ring loops (the attracted tiles refused).
    st = state(level=99, draws=[0], blocked=ring(17.0, 19.0), objects=ring(15.0, 16.5))
    cases.append(dict(state=st, ops=[listen, abyss_on("SCENERY", 7164, "squeeze-through", at)] + stages))
    # AbyssalNPC's pouch drop: the roll, each pouch held or decayed, the medium pouch's attribute.
    for killer, draw, has, attr in [("npc", 0, [], {}), ("player", 12, [], {}), ("player", 749, [], {}),
                                    ("player", 0, [], {}), ("player", 11, [5509], {}),
                                    ("player", 11, [5509], {"/save:med-pouch-obtained": True}),
                                    ("player", 5, [5509, 5511], {}), ("player", 5, [5509, 5510, 5513], {}),
                                    ("player", 5, [5509, 5510, 5512, 5514], {}), ("player", 5, [5509, 5510, 5512, 5515], {}),
                                    ("player", 5, [5509, 5510, 5512], {})]:
        cases.append(dict(state=state(draws=[draw], has=has, attr=attr),
                          ops=[dict(op="abyssalDeath", npc=2264, killer=killer)]))
    return cases
