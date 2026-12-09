"""Designed corpus for the combat familiar classes: construction, the special move against every kind of target and
answer, and the pulses each special submits."""
import copy

CLASSES = [
    ("SpiritWolfNPC", 6829), ("ThornySnailNPC", 6806), ("ArcticBearNPC", 6839), ("SpiritJellyNPC", 6992),
    ("SpiritLarupiaNPC", 7337), ("BronzeMinotaurNPC", 6853), ("IronMinotaurNPC", 6855), ("SteelMinotaurNPC", 6857),
    ("MithrilMinotaurNPC", 6859), ("AdamantMinotaurNPC", 6861), ("RuneMinotaurNPC", 6863),
]
F, P = [3200, 3200, 0], [3201, 3200, 0]
# Target tiles around the familiar: east, west, north, south, diagonal, far, the same tile.
TILES = [[3204, 3201, 0], [3195, 3199, 0], [3201, 3206, 0], [3200, 3193, 0], [3203, 3203, 0], [3210, 3200, 0], [3200, 3200, 0]]


def base(**changes):
    state = dict(locations=dict(f=F, p=P, t=TILES[0]), target="npc", targetId=1, walkRadius=6, canCombatSpecial=True,
                 canAttack=True, accurate=True, draws=[3, 7, 5, 2], level=40, cutscene=False, wolfDial=False)
    state.update(changes)
    return state


def case(name, ident, state, specials=1, pulses=0, construct_only=False):
    ops = [dict(op="construct")]
    if not construct_only:
        ops += [dict(op="special")] * specials + [dict(op="pulse")] * pulses
    return {"class": name, "id": ident, "state": state, "ops": ops}


def at(tile, **changes):
    state = base(**changes)
    state["locations"] = dict(state["locations"], t=tile)
    return state


def requests():
    out = []
    for name, ident in CLASSES:
        out.append(case(name, ident, base(), construct_only=True))
        out.append(case(name, ident + 1, base(), construct_only=True))
        out.append(case(name, ident, base(canCombatSpecial=False, canAttack=False)))
        for kind in ["player", "other", None]:
            out.append(case(name, ident, base(target=kind), pulses=0))
        out.append(case(name, ident, base(target="player"), pulses=1))
        for tile in TILES:
            for accurate in [True, False]:
                out.append(case(name, ident, at(tile, accurate=accurate), pulses=1))
        for draws in [[0, 0], [9, 5], [9, 6], [20, 9], [1, 3]]:
            out.append(case(name, ident, base(draws=draws + [4, 4]), pulses=1))
        out.append(case(name, ident, base(), specials=2, pulses=2))
        for level in [0, 1, 3, 99]:
            out.append(case(name, ident, base(level=level)))
        if name == "SpiritWolfNPC":
            for radius in [0, 20, 21, 100]:
                out.append(case(name, ident, base(walkRadius=radius), pulses=1))
            for target in [6990, 1]:
                for dial in [False, True]:
                    for attack in [True, False]:
                        out.append(case(name, ident, base(cutscene=True, wolfDial=dial, targetId=target, canAttack=attack), pulses=1))
            out.append(case(name, ident, base(cutscene=True, target="player")))
            out.append(case(name, ident, base(cutscene=True), construct_only=True))
            for tile in TILES:
                out.append(case(name, ident, at(tile, canAttack=False), pulses=1))
        # A pulse with nothing submitted: the driver's list is empty.
        out.append(case(name, ident, base(canCombatSpecial=False, canAttack=False), pulses=1))
    return (out + skilling_requests() + other_requests() + support_requests() + combat_requests() + drop_requests()
            + item_requests() + kotlin_requests() + use_requests() + option_requests() + firemake_requests()
            + handler_requests() + scenery_requests())


SKILLING = [
    ("AlbinoRatNPC", [6847, 6848]), ("GraniteCrabNPC", [6796, 6797]), ("GraniteLobsterNPC", [6849, 6850]),
    ("IbisNPC", [6991]), ("MagpieNPC", [6824]), ("EvilTurnipNPC", [6833, 6834]), ("SpiritKyattNPC", [7365, 7366]),
]
FORAGERS = {"AlbinoRatNPC", "GraniteCrabNPC", "GraniteLobsterNPC", "IbisNPC", "MagpieNPC", "EvilTurnipNPC"}
# Passive draws per class: the chance draw, then the item index (out-of-range indices included).
PASSIVE = {
    "GraniteCrabNPC": [[1, 0], [1, 1], [1, 2], [1, 3], [1, 4], [1, -1], [0], [2], [3], [4]],
    "GraniteLobsterNPC": [[1, 0], [1, 1], [1, 2], [0], [2], [39]],
    "IbisNPC": [[3, 0], [3, 1], [0, 1], [3, 2], [4], [14]],
}
# Objects around the owner (3201, 3200) for the ibis's drop tiles.
OBJECTS = [[], [[3201, 3200, 0]], [[3202, 3201, 0]], [[3201, 3200, 0], [3202, 3200, 0], [3201, 3201, 0], [3202, 3201, 0]]]


def skilling(name, ident, state, ops):
    return {"class": name, "id": ident, "state": state,
            "ops": [dict(op="construct")] + [o if isinstance(o, dict) else dict(op=o) for o in ops]}


def skilling_requests():
    out = []
    for name, ids in SKILLING:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), []))
        out.append(skilling(name, ident, base(), ["visualize"]))
        out.append(skilling(name, ident, base(target=None), ["visualize"]))
        if name in FORAGERS:
            out.append(skilling(name, ident, base(), ["random"]))
            for produce in [True, False]:
                for draws in [[0], [1], [3], [5], [-1]]:
                    out.append(skilling(name, ident, base(produce=produce, draws=draws + [0, 0]), ["produce"]))
            out.append(skilling(name, ident, base(draws=[0]), ["passive"]))
        for draws in PASSIVE.get(name, []):
            for produce in [True, False]:
                out.append(skilling(name, ident, base(produce=produce, draws=draws + [0, 0, 0]), ["passive"]))
        for produce in [True, False]:
            for attackable in [True, False]:
                for combat in [True, False]:
                    out.append(skilling(name, ident, base(produce=produce, ownerAttackable=attackable, canCombatSpecial=combat),
                                        ["special"]))
        for kind in ["player", "other", None]:
            out.append(skilling(name, ident, base(target=kind, produce=True, ownerAttackable=True), ["special"]))
        for tile in TILES:
            out.append(skilling(name, ident, at(tile, produce=True, ownerAttackable=True), ["special"]))
        out.append(skilling(name, ident, base(produce=True, ownerAttackable=True), ["special", "special", "visualize"]))
        if name == "IbisNPC":
            for objects in OBJECTS:
                for draws in [[0, 0, 0, 1, 1, 2], [1, 1, 3, 0, 1, 0], [1, 0, 2, 0, 0, 3], [0, 0, 4, 1, 1, 0]]:
                    out.append(skilling(name, ident, base(objects=objects, draws=draws), ["special", "pulse"]))
            out.append(skilling(name, ident, base(draws=[0, 0]), ["special", "pulse"]))
    return out


OTHER = [
    ("AbyssalLurkerNPC", [6820, 6821]), ("AbyssalParasiteNPC", [6818, 6819]), ("BarkerToadNPC", [6889, 6890]),
    ("BullAntNPC", [6867, 6868]), ("SpiritTerrorbirdNPC", [6794, 6795]), ("WarTortoiseNPC", [6815, 6816]),
    ("SpiritKalphiteNPC", [6994, 6995]), ("KaramthulhuOverlordNPC", [6809, 6810]), ("LavaTitanNPC", [7341, 7342]),
    ("PrayingMantisNPC", [6798, 6799]), ("SpiritDagannothNPC", [6804, 6805]), ("SwampTitanNPC", [7329, 7330]),
    ("TalonBeastNPC", [7347, 7348]), ("GiantEntNPC", [6800, 6801]), ("ObsidianGolemNPC", [7345, 7346]),
    ("WolpertingerNPC", [6869, 6870]), ("FireTitanNPC", [7355, 7356]), ("IceTitanNPC", [7359, 7360]),
    ("MossTitanNPC", [7357, 7358]), ("GeyserTitanNPC", [7339, 7340]), ("HoneyBadgerNPC", [6845, 6846]),
    ("VampireBatNPC", [6835, 6836]), ("SpiritMosquitoNPC", [7331, 7332]), ("DesertWyrmNPC", [6831, 6832]),
    ("StrangerPlantNPC", [6827, 6828]), ("SpiritCockatrice", [6875, 6876]), ("SpiritGuthatrice", [6877, 6878]),
    ("SpiritZamatrice", [6881, 6882]), ("SpiritPengatrice", [6883, 6884]), ("SpiritCoraxatrice", [6885, 6886]),
    ("SpiritVulatrice", [6887, 6888]), ("SpiritSaratrice", [6879, 6880]),
]
BURDENS = {"AbyssalLurkerNPC", "AbyssalParasiteNPC", "BullAntNPC", "SpiritTerrorbirdNPC", "WarTortoiseNPC", "SpiritKalphiteNPC"}
# Extra draws per class (the specials' random draws), each case's draws.
OTHER_DRAWS = {
    "AbyssalParasiteNPC": [[1], [2], [3], []],
    "VampireBatNPC": [[0, 5], [3, 12], [4, 0], [9, 7], [2]],
    "StrangerPlantNPC": [[1], [0], [2], []],
    "GeyserTitanNPC": [[0], [3], [25], []],
}
GEYSER_BONUSES = [[0] * 15, [10] * 15, [50] * 15, [300] * 15, [-100] * 15, [0, 0, 0, 0, 0, 40, 40, 0, 0, 0, 0], [1, 2, 3]]
TITAN_HP = [(10, 10, 10), (18, 10, 10), (15, 10, 10), (1, 99, 99), (17, 10, 3), (40, 32, 50)]


def other_requests():
    out = []
    for name, ids in OTHER:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), []))
        out.append(skilling(name, ident, base(), ["text", "text"]))
        out.append(skilling(name, ident, base(), ["visualize"]))
        for charged in [False, True]:
            out.append(skilling(name, ident, base(charged=charged), ["charged", "special", "charged", "special"]))
        if name in BURDENS:
            for item in [1436, 7936, 1437, 995]:
                for allowed in [True, False]:
                    out.append(skilling(name, ident, base(allowed=allowed), [dict(op="allowed", item=item)]))
        for combat in [True, False]:
            for attack in [True, False]:
                out.append(skilling(name, ident, base(canCombatSpecial=combat, canAttack=attack, attackAnim=7260), ["special", "pulse"]))
        for kind in ["player", "other", None]:
            out.append(skilling(name, ident, base(target=kind, attackAnim=7260), ["special", "pulse"]))
        for tile in TILES[:3]:
            out.append(skilling(name, ident, at(tile, attackAnim=7260), ["special"]))
        for draws in OTHER_DRAWS.get(name, []):
            for bonuses in (GEYSER_BONUSES if name == "GeyserTitanNPC" else [None]):
                state = base(draws=list(draws), bonuses=bonuses) if bonuses else base(draws=list(draws))
                out.append(skilling(name, ident, state, ["special"]))
        if name == "BullAntNPC" or name == "SpiritTerrorbirdNPC":
            for energy in [100, 101, 99, 0]:
                for level in [1, 50, 99]:
                    out.append(skilling(name, ident, base(runEnergy=energy, level=level), ["special"]))
        if name in ("FireTitanNPC", "IceTitanNPC", "MossTitanNPC"):
            for hp, max_hp, dynamic in TITAN_HP:
                for level in [1, 40, 99]:
                    out.append(skilling(name, ident, base(hp=hp, maxHp=max_hp, dynamic=dynamic, level=level), ["special"]))
        if name in ("WarTortoiseNPC", "WolpertingerNPC"):
            for level in [0, 1, 99, 2147483647]:
                out.append(skilling(name, ident, base(level=level), ["special"]))
        out.append(skilling(name, ident, base(attackAnim=7260), ["special", "special", "pulse", "pulse", "visualize"]))
    return out


SUPPORT = [("BloatedLeechNPC", [6843, 6844]), ("UnicornStallionNPC", [6822, 6823]), ("SpiritTzKihNPC", [7361, 7362]),
           ("SmokeDevilNPC", [6865, 6866])]
LEECH_LEVELS = [(40, None), (40, [i * 2 for i in range(24)]), (1, [0] * 24), (99, [99] * 24), (7, [7, 6, 8, 0, -1, 7] * 4),
                (5, [4] * 24), (2147483647, [0] * 24)]
LOCALS = [[], ["t"], ["t", "a"], ["a", "t", "b"], ["p", "f"], ["f", "a"], ["p"], ["a", "b"], ["p", "t", "a"], ["f", "p", "t", "a"],
          ["p", "p", "a"], ["f", "f"], ["a", "a", "b"]]
COMBATABLE = [None, ["a"], ["t"], ["t", "a", "b"], []]


def support_requests():
    out = []
    for name, ids in SUPPORT:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), []))
        out.append(skilling(name, ident, base(), ["text", "visualize"]))
        for kind in ["npc", "player", "other", None]:
            out.append(skilling(name, ident, base(target=kind, ownerAttackable=True), ["special", "special"]))
        if name == "BloatedLeechNPC":
            for level, dynamic in LEECH_LEVELS:
                for draws in [[1], [5], [3, 2]]:
                    out.append(skilling(name, ident, base(level=level, dynamicLevels=dynamic, draws=draws), ["special"]))
            out.append(skilling(name, ident, base(dynamicLevels=[0] * 24, draws=[]), ["special"]))
        if name == "UnicornStallionNPC":
            for hp in [10, 99, 7, 6, 0, -5, 2147483647]:
                out.append(skilling(name, ident, base(target="player", maxHp=hp), ["special"]))
        if name in ("SpiritTzKihNPC", "SmokeDevilNPC"):
            for local in LOCALS:
                for combatable in COMBATABLE:
                    for attackable in ([True, False] if name == "SmokeDevilNPC" else [True]):
                        state = base(local=local, ownerAttackable=attackable, draws=[1, 5, 0, 6, 2, 3])
                        if combatable is not None:
                            state["combatable"] = combatable
                        out.append(skilling(name, ident, state, ["special"]))
            out.append(skilling(name, ident, base(local=["a", "b"], canCombatSpecial=False, ownerAttackable=True), ["special"]))
    return out


COMBAT = [("RavenousLocustNPC", [7372, 7373]), ("SpiritScorpionNPC", [6837, 6838]), ("GiantChinchompaNPC", [7353, 7354]),
          ("ForgeRegentNPC", [7335, 7336]), ("VoidRavagerNPC", [7370, 7371]), ("VoidShifterNPC", [7367, 7368]),
          ("VoidSpinnerNPC", [7333, 7334]), ("VoidTorcherNPC", [7351, 7352])]
LOCUST_INVENTORIES = [([], []), ([None, [379, 1]], [379]), ([[995, 1000], [379, 1]], [379]), ([[379, 1], [385, 2]], [379, 385]),
                      ([None, None], []), ([[385, 2], [379, 1]], [385])]
SCORPION_BATTLES = [
    dict(style="RANGE", weapon=[841, "Shortbow"], victim="t"), dict(style="MELEE", weapon=[841, "Shortbow"], victim="t"),
    dict(style=None, weapon=None, victim="t"), dict(style="RANGE", weapon=None, victim="t"),
    dict(style="RANGE", weapon=[806, "Bronze dart"], victim="t"), dict(style="RANGE", weapon=[806, "Bronze dart"], victim=None),
    dict(style="RANGE", weapon=[806, "nu"], victim="t"), dict(style="MAGIC", weapon=[806, "Bronze dart"], victim="t"),
]
SCORPION_NAMES = [{"812": "Bronze dart(p)"}, {"812": "Iron dart(p)"}, {}, {"847": "Shortbow (p)", "812": "Bronze dart"}]
FORGE_EQUIPMENT = [{}, {"3": [1291, 1]}, {"5": [1171, 1]}, {"3": [1291, 1], "5": [1171, 1]}]
FORGE_DRAWS = [[1], [0], [0, 0, 1], [1, 1, 0], [2, 0]]
SHIFTER = [(99, 9), (99, 8), (10, 0), (10, 1), (1, 0), (0, -1), (2147483647, 5)]


def combat_requests():
    out = []
    for name, ids in COMBAT:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), []))
        out.append(skilling(name, ident, base(), ["text", "visualize", "charged"]))
        for kind in ["npc", "player", "other", None]:
            for combat in [True, False]:
                out.append(skilling(name, ident, base(target=kind, canCombatSpecial=combat, ownerAttackable=True, local=["a"],
                                                      attackAnim=7260), ["special", "pulse", "again", "again", "again"]))
        if name == "RavenousLocustNPC":
            for inventory, consumables in LOCUST_INVENTORIES:
                for fails in [False, True]:
                    out.append(skilling(name, ident, base(target="player", inventories={"t": inventory}, consumables=consumables,
                                                          removeFails=fails, attackAnim=7260), ["special"]))
        if name == "SpiritScorpionNPC":
            for charged in [False, True]:
                out.append(skilling(name, ident, base(charged=charged), ["special", "special", "charged"]))
                for battle in SCORPION_BATTLES:
                    for names in SCORPION_NAMES:
                        out.append(skilling(name, ident, base(charged=charged, battle=battle, names=names), ["adjust", "adjust"]))
            out.append(skilling(name, ident, base(battle=SCORPION_BATTLES[4], names=SCORPION_NAMES[0]), ["special", "adjust", "adjust"]))
        if name == "GiantChinchompaNPC":
            for local in LOCALS:
                for combatable in COMBATABLE:
                    for attackable in [True, False]:
                        state = base(local=local, ownerAttackable=attackable, draws=[1, 13, 0, 6, 2, 3])
                        if combatable is not None:
                            state["combatable"] = combatable
                        out.append(skilling(name, ident, state, ["special", "pulse"]))
            for draws in [[10], [3], [20], [0], []]:
                for execute in [True, False]:
                    out.append(skilling(name, ident, base(draws=draws, execute=execute), ["attack"]))
                    out.append(skilling(name, ident, base(target=None, draws=draws, execute=execute), ["attack"]))
        if name == "ForgeRegentNPC":
            for equipment in FORGE_EQUIPMENT:
                for draws in FORGE_DRAWS:
                    for slots in [0, 1, 28]:
                        out.append(skilling(name, ident, base(target="player", equipment={"t": equipment}, draws=list(draws),
                                                              freeSlots=slots), ["special"]))
            for fails in ["removeFails", "addFails"]:
                out.append(skilling(name, ident, base(target="player", equipment={"t": FORGE_EQUIPMENT[3]}, draws=[1],
                                                      **{fails: True}), ["special"]))
        if name.startswith("Void"):
            out.append(skilling(name, ident, base(), ["special", "special", "pulse", "pulse", "again", "again", "again", "again"]))
            out.append(skilling(name, ident, base(), ["again"]))
        if name == "VoidRavagerNPC":
            out.append(skilling(name, ident, base(), ["random"]))
            for produce in [True, False]:
                for draws in [[0], [4], [5], [-1]]:
                    out.append(skilling(name, ident, base(produce=produce, draws=draws), ["produce", "passive"]))
        if name == "VoidShifterNPC":
            for level, hp in SHIFTER:
                out.append(skilling(name, ident, base(level=level, hp=hp, battle=dict(style="MELEE")), ["adjust"]))
        if name == "VoidSpinnerNPC":
            for ticks in [0, 1, 5, 100, -1]:
                out.append(skilling(name, ident, base(ticks=ticks), ["tick", "tick", "tick"]))
    return out


DROPS = [("SpiritSpiderNPC", [6841, 6842]), ("MacawNPC", [6851, 6852]), ("FruitBatNPC", [6817])]
# The egg tile draws: (x sign, x, y sign, y) per egg.
SPIDER_EGGS = [[3], [0], [2, 1, 1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 1, 1], [1, 0, 1, 0, 0, 0, 0, 0], [2, 0, 1, 0, 1, 0, 1, 0, 0],
               [8] + [0, 1, 1, 1] * 8, [4, 1, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 1]]
FRUIT_DRAWS = [[0, 50, 5, 2, 0, 0, 0], [9, 50, 0, 0], [8, 2, 7, 3, 1, 4, 1, 16, 1, 9, 1, 12, 1, 14, 1, 1, 1, 6, 1],
               [8, 3, 1, 1, 0, 1], [8, 3, 4, 3, 0, 1, 17, 1, 8, 1], [8, 0, 7, 3, 1, 4, 1, 16, 1, 9, 1, 12, 1, 14, 1, 1, 1],
               [8, 1, 7, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1], [], [8]]


def drop_requests():
    out = []
    for name, ids in DROPS:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(ticks=7), []))
        out.append(skilling(name, ident, base(), ["text", "visualize", "random"]))
        if name == "SpiritSpiderNPC":
            for draws in SPIDER_EGGS:
                for objects, blocked in [([], []), ([[3201, 3201, 0]], [[3200, 3199, 0]]), ([[3202, 3200, 0]], [[3202, 3201, 0]])]:
                    out.append(skilling(name, ident, base(draws=list(draws), objects=objects, blocked=blocked), ["special"]))
            for ticks in [0, 499, 500, 501, 2000]:
                for chance in [[5], [4], [25]]:
                    out.append(skilling(name, ident, base(ticks=ticks, draws=chance + [1, 0, 1, 0, 1] + chance + [0]),
                                        ["tick", "tick"]))
        if name == "MacawNPC":
            for ticks in [0, 1, 100]:
                for draws in [[0], [14], [7], [15], [-1], []]:
                    out.append(skilling(name, ident, base(ticks=ticks, draws=list(draws)), ["special", "pulse", "special"]))
            out.append(skilling(name, ident, base(draws=[3]), ["produce", "passive"]))
        if name == "FruitBatNPC":
            for draws in FRUIT_DRAWS:
                for seed in [0, 1, 12345]:
                    for attribute in [None, 0, 5, 6]:
                        state = base(draws=list(draws), shuffleSeed=seed, ticks=5)
                        if attribute is not None:
                            state["fruitBat"] = attribute
                        out.append(skilling(name, ident, state, ["special", "pulse", "special"]))
    return out


ITEM_CLASSES = [("SpiritCobraNPC", [6802, 6803]), ("PackYakNPC", [6873, 6874]), ("BunyipNPC", [6813, 6814]),
                ("PyreLordNPC", [7377, 7378])]
COBRA_EGGS = [1944, 5077, 5076, 5078, 11964, 12483, 11965]


def item_special(item, amount=1, slot=0):
    return dict(op="itemspecial", item=[item, amount, slot])


def item_requests():
    out = []
    for name, ids in ITEM_CLASSES:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(ticks=9), []))
        out.append(skilling(name, ident, base(), ["text", "visualize"]))
        # The tab's special button (the owner as the node), an NPC node and null.
        for target in ["player", "npc", None]:
            out.append(skilling(name, ident, base(target=target), ["special"]))
        if name == "SpiritCobraNPC":
            for egg in COBRA_EGGS + [1945, 12109, -1]:
                for slot in [0, 13, 27]:
                    out.append(skilling(name, ident, base(), [item_special(egg, 1, slot), item_special(egg, 3, slot)]))
        if name == "PackYakNPC":
            for item in [1511, 12435, 995, 1512]:
                for state in [{}, dict(unbankable=[item]), dict(noted={"1512": 1511}), dict(bankAddFails=True),
                              dict(apiRemoveFails=["INVENTORY"]), dict(apiRemoveFails=["INVENTORY", "BANK"]),
                              dict(noted={"1512": 1511}, apiRemoveFails=["INVENTORY"])]:
                    out.append(skilling(name, ident, base(**state), [item_special(item, 5, 4)]))
        if name == "BunyipNPC":
            for item in [317, 335, 383, 1511, 2132]:
                for state in [dict(consumables=[item + 2], cookLevels={str(item): 15}, level=40, health=3),
                              dict(consumables=[item + 2], cookLevels={str(item): 15}, level=14, health=3),
                              dict(consumables=[item + 2], cookLevels={str(item): 15}, level=15, health=0),
                              dict(consumables=[item + 2], cookLevels={str(item): 15}, level=99, health=-2),
                              dict(consumables=[item + 2], cookLevels={str(item): 15}, level=99, health=5, removeFails=True),
                              dict(consumables=[item + 2], nullConsumable=True, cookLevels={str(item): 15}),
                              dict(consumables=[], cookLevels={str(item): 15}),
                              dict(consumables=[item + 2], cookLevels={}, level=40)]:
                    out.append(skilling(name, ident, base(**state), [item_special(item, 1, 2)]))
            for start in [0, 100]:
                ops = []
                for at in [start, start + 24, start + 25, start + 26, start + 26, start + 50, start + 52]:
                    ops += [dict(op="ticks", ticks=at), "npctick"]
                out.append(skilling(name, ident, base(ticks=start), ops))
        if name == "PyreLordNPC":
            for item in [2357, 2358, 2359, 1511]:
                for slot in [0, 27]:
                    out.append(skilling(name, ident, base(), [item_special(item, 1, slot)]))
    return out


KOTLIN = [("AbyssalTitanNPC", [7349, 7350]), ("SpiritGraahkNPC", [7363, 7364])]
# (inventory rune, inventory pure, beast rune, beast pure) essence amounts for the titan's Essence Shipment.
ESSENCE = [(0, 0, 0, 0), (5, 0, 0, 0), (0, 7, 0, 0), (0, 0, 3, 0), (0, 0, 0, 2), (5, 7, 3, 2), (28, 0, 0, 7), (1, 1, 1, 1)]


def essence(amounts, **changes):
    rune, pure, beast_rune, beast_pure = amounts
    state = base(amounts=dict(inventory={"1436": rune, "7936": pure}, burden={"1436": beast_rune, "7936": beast_pure}))
    state.update(changes)
    return state


SCENERY = [("BeaverNPC", [6808]), ("CompostMoundNPC", [6871, 6872]), ("HydraNPC", [6811, 6812])]
TREES = ["Tree", "Oak", "Hollow", "Willow", "Arctic pine", "Eucalyptus", "Maple", "Yew", "Magic", "Cursed magic", "Teak",
         "Mahogany", "tree", "Compost Bin", ""]
# Multichop's draws: the seven chances (counters 4..10), each followed by a log index when below 4, then the
# eleventh's index when no log came.
CHOP_DRAWS = [[5] * 7 + [3], [0, 2] + [5] * 6, [3, 10, 3, 0] + [11] * 5, [0, 11], [4] * 7 + [11], [4] * 7 + [-1],
              [1, 0, 2, 1, 3, 2, 0, 3, 1, 4, 2, 5, 3, 6], [5, 5, 5, 5, 5, 5, 11, 0]]
BINS = [dict(finished=f, full=u, closed=c) for f in [False, True] for u in [False, True] for c in [False, True]]
# Farming levels for the mound's boost: (static, dynamic).
BOOST = [(40, 40), (40, 41), (40, 39), (1, 1), (99, 99), (50, 50), (49, 49), (0, 0), (40, 2147483647)]


def scenery_state(**changes):
    state = base(target="scenery", targetId=1276, sceneryName="Tree")
    state.update(changes)
    return state


def kotlin_requests():
    out = []
    for name, ids in KOTLIN:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), []))
        out.append(skilling(name, ident, base(), ["visualize"]))
        if name == "AbyssalTitanNPC":
            for item in [1436, 7936, 1437, 7937, 995]:
                for allowed in [True, False]:
                    out.append(skilling(name, ident, base(allowed=allowed), [dict(op="allowed", item=item)]))
            for amounts in ESSENCE:
                for state in [{}, dict(noSpace=True), dict(apiRemoveFails=["INVENTORY"]), dict(removeFails=True),
                              dict(bankAddFails=True)]:
                    out.append(skilling(name, ident, essence(amounts, **state), ["special"]))
            for kind in ["player", "other", None]:
                out.append(skilling(name, ident, essence(ESSENCE[5], target=kind), ["special"]))
            out.append(skilling(name, ident, essence(ESSENCE[5]), [item_special(1436, 1, 0)]))
        if name == "SpiritGraahkNPC":
            for draws in [[0, 1, 0], [1, 0, 1], [2, 0, 0]]:
                out.append(skilling(name, ident, base(draws=draws), ["text", "text"]))
            for kind in ["npc", "player", "other", None]:
                for combat in [True, False]:
                    out.append(skilling(name, ident, base(target=kind, canCombatSpecial=combat), ["special"]))
            out.append(skilling(name, ident, base(), [item_special(1436, 1, 0)]))
            out.append(skilling(name, ident, base(), ["special", "special", "visualize"]))
    return out


RUNE_NAMES = {"557": "Earth rune", "561": "Nature rune", "555": "Water rune"}
BUNYIP_FISH = [317, 327, 3150, 345, 321, 353, 335, 341, 349, 3379, 331, 5004, 359, 10138, 5001, 377, 363, 371, 2148, 7944,
               3142, 383, 395, 389, 401, 405, 407]


def use_with(item, amount=1, slot=0):
    return dict(op="usewith", item=[item, amount, slot])


def use_requests():
    """The configureFamiliar use-with handlers: the giant ent's pure essence and the bunyip's raw fish."""
    out = []
    ent, bunyip = ("GiantEntNPC", 6800), ("BunyipNPC", 6813)
    out.append(skilling(ent[0], ent[1], base(), ["configure"]))
    for draws in [[0], [3], [4], [8], [9]]:
        for state in [{}, dict(removeFails=True)]:
            for slot in [0, 27]:
                out.append(skilling(ent[0], ent[1], base(draws=list(draws), names=RUNE_NAMES, **state),
                                    ["configure", use_with(7936, 1, slot)]))
    out.append(skilling(ent[0], ent[1], base(draws=[0]), ["configure", use_with(7936, 1, 3)]))
    out.append(skilling(bunyip[0], bunyip[1], base(), ["configure"]))
    for fish in BUNYIP_FISH + [1511]:
        out.append(skilling(bunyip[0], bunyip[1], base(consumables=[fish + 2], health=7, draws=[4], names=RUNE_NAMES),
                            ["configure", use_with(fish, 1, 5)]))
    for state in [dict(consumables=[], health=7), dict(consumables=[319], nullConsumable=True, health=7),
                  dict(consumables=[319], health=7, removeFails=True), dict(consumables=[319], health=1),
                  dict(consumables=[319], health=0), dict(consumables=[319], health=-3), dict(consumables=[319], health=12)]:
        out.append(skilling(bunyip[0], bunyip[1], base(draws=[1, 2], names=RUNE_NAMES, **state),
                            ["configure", use_with(317, 1, 0)]))
    return out


def option(name, player="p"):
    return dict(op="option", option=name, player=player)


# Rocks around the owner (3201, 3200): (dx, dy, id, name). 2090 is COPPER_ORE_0 (ordinal 0, never picked), 2091
# COPPER_ORE_1, 2094 TIN_ORE_0, 2109 CLAY_0, 2092 IRON_ORE_0, 2101 SILVER_ORE_0, 2097 COAL_0, 1511 no mining node.
ROCKS = [
    [],
    [(0, 0, 2094, "Rocks")],
    [(0, 3, 2092, "Rocks")],
    [(6, 0, 2109, "Rocks"), (0, -6, 2091, "Rocks")],
    [(7, 0, 2092, "Rocks"), (0, 7, 2092, "Rocks"), (1, 1, 2092, "Rocks")],
    [(2, 0, 2090, "Rocks")],
    [(0, -2, 2101, "Rocks"), (-3, 0, 2097, "Rocks")],
    [(0, 2, 2092, "Rock"), (0, 4, 2094, "rocks")],
    [(0, 1, 1511, "Rocks")],
    [(-1, 0, 2094, "Rocks"), (1, 0, 2094, "Rocks"), (0, 5, 2109, "Rocks"), (0, -5, 2092, "Rocks")],
    [(3, 0, 2092, "Rocks"), (-3, 0, 2092, "Rocks")],
]


def rocks(placed, **changes):
    state = base(objects=[[3201 + dx, 3200 + dy, 0, ident, name] for dx, dy, ident, name in placed])
    state["locations"] = dict(state["locations"], q=[3190, 3190, 0])
    state.update(changes)
    return state


def option_requests():
    """The configureFamiliar option handlers: the desert wyrm's burrow, the unicorn's cure, the smoke devil's flames and
    the void torcher's strike."""
    out = []
    wyrm = ("DesertWyrmNPC", 6831)
    out.append(skilling(wyrm[0], wyrm[1], base(), ["configure"]))
    out.append(skilling(wyrm[0], 6832, base(), ["configure"]))
    for placed in ROCKS:
        out.append(skilling(wyrm[0], wyrm[1], rocks(placed), ["configure", option("burrow")] + ["pulse"] + ["again"] * 8))
    for state in [dict(notOwner=True), dict(movementLocked=True)]:
        out.append(skilling(wyrm[0], wyrm[1], rocks(ROCKS[2], **state), ["configure", option("burrow")]))
    out.append(skilling(wyrm[0], wyrm[1], rocks(ROCKS[2]), ["configure", option("burrow", "q")]))
    out.append(skilling(wyrm[0], wyrm[1], rocks(ROCKS[0], movementLocked=True), ["configure", option("burrow")]))
    unicorn = ("UnicornStallionNPC", 6822)
    out.append(skilling(unicorn[0], unicorn[1], base(), ["configure"]))
    for level in [0, 1, 2, 99]:
        for poisoned in [True, False]:
            out.append(skilling(unicorn[0], unicorn[1], rocks([], level=level, poisoned=poisoned), ["configure", option("cure")]))
    for state in [dict(notOwner=True, poisoned=True), dict(poisoned=True)]:
        out.append(skilling(unicorn[0], 6823, rocks([], **state), ["configure", option("cure"), option("cure", "q")]))
    for name, ident, key in [("SmokeDevilNPC", 6865, "flames"), ("VoidTorcherNPC", 7351, "strike")]:
        out.append(skilling(name, ident, base(), ["configure"]))
        for state in [{}, dict(notOwner=True)]:
            out.append(skilling(name, ident, rocks([], **state), ["configure", option(key), option(key, "q")]))
    return out


LOGS = [1511, 2862, 1521, 1519, 6333, 10810, 1517, 6332, 12581, 1515, 1513, 13567, 10329, 10328, 7406, 7405, 7404]


def firemake(state_changes, ops):
    state = base(locations=dict(f=F, p=P, q=[3190, 3190, 0]), animTicks=2)
    state.update(state_changes)
    return state, ops


def firemake_requests():
    """ForgeRegentFiremake and PyreLordFiremake: logs used on the forge regent or the pyre lord."""
    out = []
    for name, ids in [("ForgeRegentNPC", [7335, 7336]), ("PyreLordNPC", [7377, 7378])]:
        ident = ids[0]
        out.append(skilling(name, ident, base(), ["configure"]))
        out.append(skilling(name, ids[1], base(), ["configure"]))
        for log in LOGS:
            state, ops = firemake({}, ["configure", use_with(log, 1, 4), "pulse"])
            out.append(skilling(name, ident, state, ops))
        for changes in [dict(notOwner=True), dict(objects=[F]), dict(zones=["bank"]), dict(objects=[F], zones=["bank"]),
                        dict(removeFails=True), dict(groundGone=True), dict(animTicks=5),
                        dict(locations=dict(f=[2725, 3485, 0], p=[2726, 3485, 0])),
                        dict(locations=dict(f=[2690, 3460, 1], p=[2690, 3459, 1]))]:
            state, ops = firemake(changes, ["configure", use_with(1521, 1, 0), "pulse", "again"])
            out.append(skilling(name, ident, state, ops))
        state, ops = firemake({}, ["configure", dict(use_with(1519, 1, 2), player="q"), "pulse"])
        out.append(skilling(name, ident, state, ops))
    return out



def handler_requests():
    """DreadfowlNPC, IronTitanNPC and SteelTitanNPC: the special move and the familiar's own combat handler's canSwing
    and swing."""
    out = []
    fowl = "DreadfowlNPC"
    out.append(skilling(fowl, 6825, base(), []))
    out.append(skilling(fowl, 6826, base(), []))
    fight = dict(attacking=True)
    for kind in ["npc", "player", "other", None]:
        for state in [dict(canAttack=False), {}, fight, dict(inCombat=True), dict(fight, nextAttack=5, ticks=4),
                      dict(fight, nextAttack=5, ticks=5), dict(fight, magicCanSwing="NO_INTERACT"),
                      dict(fight, magicCanSwing="MOVE_INTERACT")]:
            # The handler is never asked about a null victim (the combat pulse's victim): no canSwing or swing then.
            ops = ["special", "pulse"] + (["canswing", "swing", "canswing", "pulse"] if kind else [])
            out.append(skilling(fowl, 6825, base(target=kind, **state), ops))
    for accurate in [True, False]:
        for draws in [[0], [3], [2, 0]]:
            for tile in TILES:
                out.append(skilling(fowl, 6825, at(tile, accurate=accurate, draws=draws, **fight), ["special", "pulse"]))
    for draws in [[0, 1], [1, 0], [10, 3], [5]]:
        for state in [{}, fight, dict(fight, nextAttack=3)]:
            out.append(skilling(fowl, 6825, base(draws=draws, superSwing=4, superCanSwing="NO_INTERACT", **state),
                                ["canswing", "swing", "canswing", "swing", "pulse", "swing"]))
    out.append(skilling(fowl, 6825, base(), [dict(op="itemspecial", item=[1511, 1, 0])]))
    for name, ident in [("IronTitanNPC", 7375), ("SteelTitanNPC", 7343)]:
        out.append(skilling(name, ident, base(), []))
        out.append(skilling(name, ident + 1, base(), []))
        out.append(skilling(name, ident, base(), ["swing", "special", "special", "swing", "swing", "special"]))
        out.append(skilling(name, ident, base(), [dict(op="itemspecial", item=[1511, 1, 0]), "special"]))
        for accurate in [True, False]:
            for style in ["MELEE", "RANGE", "MAGIC", None]:
                for max_hit, draws in [(5, [3, 0, 5, 1]), (0, [0, 0, 0]), (24, [24, 12, 7])]:
                    state = base(accurate=accurate, maxHit=max_hit, draws=draws, superSwing=5)
                    if style:
                        state["currentStyle"] = style
                    out.append(skilling(name, ident, state, ["special", "swing", "swing"]))
        out.append(skilling(name, ident, base(target=None), ["special"]))
    return out


def all_classes():
    named = [(name, [ident]) for name, ident in CLASSES]
    handlers = [("DreadfowlNPC", [6825]), ("IronTitanNPC", [7375]), ("SteelTitanNPC", [7343])]
    return named + SKILLING + OTHER + SUPPORT + COMBAT + DROPS + ITEM_CLASSES + KOTLIN + handlers


def scenery_requests():
    out = []
    # Every earlier class's special on a scenery (a node that is not an entity).
    for name, ids in all_classes():
        out.append(skilling(name, ids[0], scenery_state(), ["special", "pulse"]))
    for name, ids in SCENERY:
        ident = ids[0]
        for other in ids:
            out.append(skilling(name, other, base(), ["text", "visualize", "random"]))
        for kind in ["npc", "player", "other", None]:
            out.append(skilling(name, ident, scenery_state(target=kind), ["special"]))
        out.append(skilling(name, ident, scenery_state(draws=[3]), ["produce", "passive"]))
        if name == "BeaverNPC":
            for tree in TREES:
                out.append(skilling(name, ident, scenery_state(sceneryName=tree), ["special", "pulse", "pulse"]))
            for slots in [0, 1, 28]:
                out.append(skilling(name, ident, scenery_state(freeSlots=slots), ["special"]))
            for tile in TILES + [[3205, 3200, 0], [3204, 3203, 0], [3196, 3196, 0], [3200, 3206, 1]]:
                state = scenery_state()
                state["locations"] = dict(state["locations"], t=tile)
                out.append(skilling(name, ident, state, ["special", "pulse", "follow"]))
            for draws in CHOP_DRAWS:
                for fails in [False, True]:
                    out.append(skilling(name, ident, scenery_state(draws=list(draws), addFails=fails),
                                        ["follow", "special", "follow", "pulse", "pulse"] + ["again"] * 10 + ["follow"]))
            out.append(skilling(name, ident, scenery_state(draws=[0, 1]), ["pulse"]))
        if name == "CompostMoundNPC":
            for bin_name in ["Compost Bin", "Compost bin", "Tree", ""]:
                out.append(skilling(name, ident, scenery_state(sceneryName=bin_name, bin=BINS[0], draws=[0]), ["special"]))
            for bin_state in BINS + [None]:
                for draws in [[0], [1], [9]]:
                    out.append(skilling(name, ident, scenery_state(sceneryName="Compost Bin", bin=bin_state, draws=draws),
                                        ["special"]))
            for owner in [True, False]:
                for slot in [0, 5, 27]:
                    out.append(skilling(name, ident, base(notOwner=not owner), [dict(op="bucket", slot=slot)]))
            out.append(skilling(name, ident, base(), [dict(op="bucket", slot=3, **{"with": "t"})]))
            # configureFamiliar: the bucket handler on both ids, then the dialogue unless 6872 has one.
            for other in ids:
                for registered in [False, True]:
                    out.append(skilling(name, other, base(dialogueRegistered=registered), ["configure"]))
            for state in [{}, dict(notOwner=True)]:
                out.append(skilling(name, ident, base(**state), ["configure", use_with(1925, 1, 7)]))
            out.append(skilling(name, ident, base(), ["configure", dict(use_with(1925, 1, 2), player="q")]))
            chat = ["dopen", dict(op="dhandle", button=1), dict(op="dhandle", button=1), dict(op="dhandle", button=1),
                    dict(op="dhandle", button=1)]
            out.append(skilling(name, ident, base(), chat))
            for missing in [False, True]:
                out.append(skilling(name, ident, base(noFamiliar=missing), ["dopen", dict(op="dhandle", button=2)]))
            for button in [0, 4, 9]:
                out.append(skilling(name, ident, base(), ["dopen", dict(op="dhandle", button=button)]))
            for static, dynamic in BOOST:
                out.append(skilling(name, ident, base(level=static, dynamic=dynamic),
                                    ["dopen", dict(op="dhandle", button=3), dict(op="dhandle", button=1),
                                     dict(op="dhandle", button=1), dict(op="dhandle", button=1)]))
        if name == "HydraNPC":
            for patch in [True, False]:
                for kind in ["scenery", "npc", "other", None]:
                    out.append(skilling(name, ident, scenery_state(target=kind, patch=patch), ["special"]))
    return out


def census(out):
    kinds = {}
    for row in out:
        kinds[row["class"]] = kinds.get(row["class"], 0) + 1
    return dict(sorted(kinds.items()))
