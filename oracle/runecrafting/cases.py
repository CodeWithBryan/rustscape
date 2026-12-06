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
    return cases


def census(out):
    return dict(cases=len(out), operations=sum(len(c["ops"]) for c in out))
