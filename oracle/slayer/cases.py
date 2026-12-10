"""Designed slayer corpus: the data tables, the flags, the save hooks, the kill hook and task assignment."""
import json
import random

MASTERS = ["TURAEL", "MAZCHNA", "VANNAKA", "CHAELDAR", "SUMONA", "DURADEL"]
# Names a task's first NPC gets in these cases (NPCDefinition.getName); every other id is "Monster".
NAMES = {"*": "Monster", "100": "Goblin", "41": "Chicken", "1612": "Banshee", "412": "Bat", "106": "Black bear",
         "4381": "Ankou", "1832": "Cave bug", "1615": "Abyssal demon", "1613": "Nechryael", "1648": "Crawling Hand"}
SLAYER = "18"


def state(**changes):
    base = dict(levels={SLAYER: 1}, combat=3, equipment=[], quests=[], npcNames=dict(NAMES), npcLifepoints=5,
                spellBook=192, draws=[])
    base.update(changes)
    return base


def op(kind, **args):
    return dict(op=kind, **args)


def flag(call, arg=None):
    return dict(op="flag", call=call, arg=arg)


LOGIN = op("login")
STATE = op("state")
SAVE = op("save")


def task_flags(master, task, amount, earn=False):
    return master | (task << 4) | (amount << 11) | ((1 << 20) if earn else 0)


# Ordinals of the tasks these cases name (Tasks.java declaration order).
GOBLINS, BIRDS, BANSHEE, BLACK_DRAGONS, BLUE_DRAGONS = 37, 7, 3, 9, 11


def slayer(**values):
    return {"slayer": values}


def requests():
    cases = []

    def add(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    every_id = list(range(0, 200)) + [1612, 1615, 3201, 3202, 4381, 5363, 6497, 7804, 13481, 14000]
    add("data", [op("data"), op("forId", ids=every_id),
                 op("masterForId", ids=[70, 1596, 1597, 1598, 1599, 7780, 8273, 8274, 8275, 8649, 0, -1])])

    # Every flag member, including the wrapping of out-of-range writes.
    add("flags-basic", [LOGIN, flag("getMaster"), flag("getTask"), flag("getTaskAmount"), flag("hasTask"),
                        flag("setMaster", "DURADEL"), flag("getMaster"), flag("setTask", "BIRDS"), flag("getTask"),
                        flag("setTaskAmount", 37), flag("getTaskAmount"), flag("hasTask"),
                        flag("decrementTaskAmount", 5), flag("getTaskAmount"), flag("canEarnPoints"),
                        flag("flagCanEarnPoints"), flag("canEarnPoints"), STATE,
                        flag("isBroadsUnlocked"), flag("unlockBroads"), flag("isBroadsUnlocked"),
                        flag("isRingUnlocked"), flag("unlockRing"), flag("isRingUnlocked"),
                        flag("isHelmUnlocked"), flag("unlockHelm"), flag("isHelmUnlocked"),
                        flag("setPoints", 1234), flag("getPoints"), flag("incrementPoints", 66), flag("getPoints"),
                        STATE, flag("clearTask"), STATE, flag("fullClear"), STATE])
    add("flags-wrap", [LOGIN, flag("setTaskAmount", 300), flag("getTaskAmount"), flag("getMaster"), STATE,
                       flag("setTaskAmount", -1), flag("getTaskAmount"), STATE, flag("decrementTaskAmount", 1), STATE,
                       flag("setPoints", 70000), flag("getPoints"), STATE, flag("setPoints", -5), flag("getPoints"),
                       STATE, flag("incrementPoints", 2147483647), STATE])
    add("flags-bad-ordinals", [LOGIN, flag("setTaskFlags", 0xF), flag("getMaster"), flag("setMaster", "SUMONA"),
                               flag("getMaster"), flag("setTaskFlags", 120 << 4), flag("getTask"),
                               flag("setTask", "COWS"), flag("clearTask"), STATE, flag("setTaskFlags", 93 << 4),
                               flag("getTask"), flag("setTaskFlags", 92 << 4), flag("getTask"),
                               flag("setTaskFlags", -1), flag("getMaster"), flag("getTaskAmount"),
                               flag("canEarnPoints"), STATE])

    # The login listener and the save hook.
    add("save-new", [LOGIN, SAVE, op("hasStarted"), op("hasTask"), op("isCompleted"), op("amount"),
                     op("activeTask")])
    add("save-root", [LOGIN, op("save", root={"other": "x", "slayer": "old", "a": 1})])
    add("save-without-login", [SAVE, STATE])

    full = slayer(taskStreak="12", totalTasks="40", equipmentFlags=0, taskFlags=task_flags(2, BANSHEE, 30, True),
                  rewardFlags=(250 << 15) | 5, removedTasks=["3", "38", "3"])
    add("parse-full", [LOGIN, op("parse", data=full), STATE, SAVE, op("hasStarted"), op("activeTask"),
                       op("taskName"), op("amount"), flag("getPoints"), flag("isHelmUnlocked")])
    legacy = slayer(master="8274", taskId="38", taskAmount="44", points="12", taskStreak="3",
                    learned_rewards=[True, False, True, True], removedTasks=["7"], totalTasks="2")
    add("parse-legacy", [LOGIN, op("parse", data=legacy), STATE, flag("getMaster"), flag("getTask"),
                         flag("getTaskAmount"), flag("getPoints"), flag("isBroadsUnlocked"), flag("isRingUnlocked"),
                         flag("isHelmUnlocked"), SAVE])
    add("parse-four", [LOGIN, op("parse", data=slayer(totalTasks="4")), STATE, flag("canEarnPoints")])
    add("parse-numbers", [LOGIN, op("parse", data=slayer(totalTasks=7, taskFlags=task_flags(0, GOBLINS, 3),
                                                          rewardFlags=0, equipmentFlags=3, taskStreak=2)), STATE])
    malformed = [
        ("no-slayer", {}),
        ("slayer-text", {"slayer": "x"}),
        ("no-total", slayer(taskStreak="1")),
        ("total-null", slayer(totalTasks=None)),
        ("total-text", slayer(totalTasks="many")),
        ("total-double", slayer(totalTasks=2.0)),
        ("master-unknown", slayer(master="1", totalTasks="0")),
        ("master-null", slayer(master=None, totalTasks="0")),
        ("master-text", slayer(master="Turael", totalTasks="0")),
        ("task-range", slayer(taskId="93", totalTasks="0")),
        ("task-negative", slayer(taskId="-1", totalTasks="0")),
        ("task-after-bad-flags", slayer(taskFlags=120 << 4, taskId="2", totalTasks="0")),
        ("amount-large", slayer(taskAmount="999", totalTasks="0")),
        ("points-large", slayer(points="99999", totalTasks="0")),
        ("streak-bad", slayer(taskStreak="1.5", totalTasks="0")),
        ("learned-text", slayer(learned_rewards="yes", totalTasks="0")),
        ("learned-null-entry", slayer(learned_rewards=[True, None], totalTasks="0")),
        ("learned-number", slayer(learned_rewards=[1], totalTasks="0")),
        ("removed-text", slayer(removedTasks="3", totalTasks="0")),
        ("removed-null-entry", slayer(removedTasks=["3", None], totalTasks="0")),
        ("removed-number", slayer(removedTasks=[5, 6], totalTasks="0")),
        ("removed-range", slayer(removedTasks=["1", "200"], totalTasks="0")),
        ("equipment-null", slayer(totalTasks="0", equipmentFlags=None)),
        ("task-flags-double", slayer(totalTasks="0", taskFlags=1.0)),
        ("reward-flags-text", slayer(totalTasks="0", rewardFlags="17")),
        ("flags-overflow", slayer(totalTasks="0", taskFlags=2147483648)),
    ]
    for name, data in malformed:
        add(f"parse-{name}", [LOGIN, op("parse", data=data), STATE, SAVE])

    # The kill hook.
    def task_state(master, task, amount, completed=0, streak=0, points=0, earn=False):
        return [LOGIN, flag("setTaskFlags", task_flags(master, task, amount, earn)),
                flag("setRewardFlags", points << 15)] + \
               ([op("parse", data=slayer(totalTasks=str(completed), taskStreak=str(streak),
                                         taskFlags=task_flags(master, task, amount, earn),
                                         rewardFlags=points << 15))] if completed or streak else [])
    add("kill-no-task", [LOGIN, op("kill", npc=100), STATE])
    add("kill-off-task", task_state(0, GOBLINS, 3) + [op("kill", npc=41), STATE])
    add("kill-on-task", task_state(0, GOBLINS, 3) + [op("kill", npc=100), STATE, op("kill", npc=6497), STATE,
                                                       op("kill", npc=101), STATE, op("kill", npc=100), STATE,
                                                       op("hasTask"), op("isCompleted")], npcLifepoints=7)
    for master in range(6):
        for completed, streak, points, earn in [(0, 0, 0, False), (2, 2, 0, False), (3, 3, 0, False),
                                                (4, 4, 0, True), (8, 8, 10, True), (9, 9, 10, True),
                                                (49, 49, 0, True), (3, 9, 100, True), (100, 99, 63990, True),
                                                (100, 19, 64000, True), (5, 5, 0, False)]:
            add(f"kill-complete-{MASTERS[master]}-{completed}-{streak}-{points}",
                task_state(master, GOBLINS, 1, completed, streak, points, earn) + [op("kill", npc=100), STATE,
                                                                                    flag("getPoints"),
                                                                                    op("hasStarted")])
    add("kill-dragon-gloves", task_state(5, BLACK_DRAGONS, 2) + [op("kill", npc=54), STATE],
        equipment=[12862], npcLifepoints=190)
    add("kill-dragon-bare", task_state(5, BLACK_DRAGONS, 2) + [op("kill", npc=54), STATE], npcLifepoints=190)
    add("kill-gloves-no-dragon", task_state(0, GOBLINS, 2) + [op("kill", npc=100), STATE], equipment=[12862])
    add("kill-bad-master", [LOGIN, flag("setTaskFlags", task_flags(0xF, GOBLINS, 1)), op("kill", npc=100), STATE])
    add("kill-bad-task", [LOGIN, flag("setTaskFlags", task_flags(0, 120, 1)), op("kill", npc=100), STATE])
    add("kill-without-login", [op("kill", npc=100)])

    # Assignment.
    rng = random.Random(2009)
    for master in MASTERS:
        for combat, level, quests in [(3, 1, []), (40, 30, []), (70, 60, ["OLAFS_QUEST"]), (126, 99, None),
                                      (100, 50, ["CABIN_FEVER", "REGICIDE"]), (1, 1, [])]:
            for n in range(3):
                draws = [rng.randrange(-5, 1000000) for _ in range(80)]
                quest_list = quests if quests is not None else [
                    "OLAFS_QUEST", "CABIN_FEVER", "HORROR_FROM_THE_DEEP", "MOURNINGS_END_PART_II", "REGICIDE",
                    "FAIRYTALE_I_GROWING_PAINS", "LUNAR_DIPLOMACY", "ERNEST_THE_CHICKEN"]
                add(f"generate-{master}-{combat}-{level}-{n}",
                    [LOGIN, op("utilsGenerate", master=master), op("generate", master=master), STATE,
                     op("activeTask"), op("taskName"), op("amount"), op("hasSameTask", master=master),
                     op("hasRequirements", master=master)],
                    combat=combat, levels={SLAYER: level}, quests=quest_list, draws=draws)
    add("generate-none", [LOGIN, op("utilsGenerate", master="DURADEL"), op("generate", master="DURADEL"), STATE],
        combat=3, draws=[1])
    add("generate-removed", [LOGIN, op("parse", data=slayer(totalTasks="0", removedTasks=[
        str(i) for i in range(93) if i not in (BIRDS, GOBLINS)])), op("utilsGenerate", master="TURAEL"),
                             op("generate", master="TURAEL"), STATE],
        combat=3, draws=[4, 1, 7, 3, 9])
    add("generate-short-draws", [LOGIN, op("generate", master="TURAEL"), STATE], combat=3, draws=[1])
    add("generate-reroll", [LOGIN, op("generate", master="TURAEL"), op("generate", master="TURAEL"), STATE,
                            op("hasSameTask", master="TURAEL"), op("hasSameTask", master="DURADEL")],
        combat=50, levels={SLAYER: 40}, draws=[rng.randrange(1000) for _ in range(120)])
    for master in MASTERS:
        add(f"assign-{master}", [LOGIN] + [x for i in range(0, 40, 3) for x in (
            op("assign", master=master, index=i), STATE)], draws=[rng.randrange(1000) for _ in range(40)])
    add("assign-bad-task", [LOGIN, flag("setTaskFlags", 120 << 4), op("assign", master="TURAEL", index=0), STATE],
        draws=[3])

    # Queries.
    names = ["black bear", "cyclops", "guard dog", "dwarf", "elf warrior", "jelly", "nechryael", "turoth",
             "tzhaar-mej", "werewolf", "wolf", "kalphite worker", "scarab swarm", "goblin", "", "Wolf", "bats"]
    add("pluralise", [op("pluralise", text=t) for t in names])
    add("task-names", [LOGIN] + [x for t in ["GOBLINS", "BIRDS", "BANSHEE", "BEARS", "ANKOU", "CAVE_BUG", "NECHRYAELS",
                                             "CRAWLING_HAND", "COWS"]
                                  for x in (flag("setTask", t), op("taskName"))])
    add("task-name-null", [LOGIN, flag("setTask", "COWS"), op("taskName")], npcNames={})
    add("can-be-assigned", [LOGIN] + [op("canBeAssigned", task=t) for t in [
        "GOBLINS", "BANSHEE", "BRINE_RATS", "CAVE_HORRORS", "KILLERWATTS", "ELVES", "ABYSSAL_DEMONS"]] + [
        op("parse", data=slayer(totalTasks="0", removedTasks=["38"])), op("canBeAssigned", task="GOBLINS")],
        levels={SLAYER: 60}, quests=["CABIN_FEVER", "ERNEST_THE_CHICKEN"])
    for combat, level in [(2, 0), (3, 1), (19, 99), (20, 1), (40, 1), (70, 1), (85, 34), (85, 35), (100, 49),
                          (100, 50), (126, 99)]:
        add(f"requirements-{combat}-{level}", [op("hasRequirements", master=m) for m in MASTERS],
            combat=combat, levels={SLAYER: level})
    add("same-task", [LOGIN] + [x for t in ["GOBLINS", "ABYSSAL_DEMONS", "BANSHEE", "WATERFIENDS"]
                                for x in [flag("setTask", t)] + [op("hasSameTask", master=m) for m in MASTERS]] + [
        flag("setTaskFlags", 120 << 4), op("hasSameTask", master="TURAEL")])
    add("decrement", [LOGIN, flag("setTaskAmount", 2), op("decrement", amount=1), op("decrement", amount=5), STATE,
                      op("clear"), STATE, op("activeTask")])
    broads = [dict(), dict(weapon=4158), dict(weapon=13290), dict(weapon=1277), dict(ammo=4160), dict(ammo=13280),
              dict(ammo=882), dict(spell=31), dict(spell=30), dict(weapon=1277, ammo=4160)]
    add("broad-modern", [op("broad", **b) for b in broads], spellBook=192)
    add("broad-ancient", [op("broad", **b) for b in broads], spellBook=193)

    # SlayerEquipmentFlags: the head slot's chain, the icon and the shield, the cape perk.
    HAS = ["hasNosePeg", "hasEarmuffs", "hasFaceMask", "hasBlackMask", "hasSpinyHelmet", "hasWitchwoodIcon",
           "hasMirrorShield"]
    checks = [op("hasFlag", call=x) for x in HAS] + [op("bonus"), STATE]
    heads = [None, 13263, 4168, 4166, 4164, 8900, 8901, 8902, 8910, 8920, 8921, 8922, 4551, 1155, 9786]
    for head in heads:
        for neck, shield in [(None, None), (8923, 4156), (1704, None), (None, 1540)]:
            slots = {k: v for k, v in [("0", head), ("2", neck), ("5", shield)] if v is not None}
            add(f"equip-{head}-{neck}-{shield}", [LOGIN, op("equip")] + checks, slots=slots)
    for tott, stored in [(True, True), (True, False), (False, True)]:
        for head in [None, 13263, 8901]:
            slots = {"2": 8923} if head is None else {"0": head, "2": 8923}
            add(f"equip-tott-{tott}-{stored}-{head}", [LOGIN, op("equip")] + checks, slots=slots, tott=tott,
                attributes={"cape_perks:tott:helmet-stored": stored})
    add("equip-tott-unset", [LOGIN, op("equip")] + checks, slots={"0": 4166}, tott=True)
    add("equip-without-login", [op("equip")] + checks, slots={"0": 13263})
    add("is-slayer-eq", [op("isSlayerEq", ids=list(range(4150, 4170)) + list(range(4549, 4553))
                                     + list(range(8898, 8926)) + list(range(9784, 9790))
                                     + list(range(13260, 13266)) + [0, -1, 1155])])

    combat = dict(lp=40, ticks=100, nextAttack=100, levels={"0": 70, "1": 41, "2": 99, "4": 1, "6": 3, "5": 52,
                                                            "16": 9, "18": 60})

    # BansheeNPC: the scream (draws decide the stun), the earmuffs, an NPC victim; onImpact; isAttackable.
    for muffs in [False, True]:
        slots = {"0": 4166} if muffs else {"0": 1155}
        for draw, next_attack in [(0, 100), (3, 99), (4, 100), (9, 50), (2, 101)]:
            add(f"banshee-{muffs}-{draw}-{next_attack}",
                [LOGIN, op("equip"), op("banshee", hit=3, secondary=-1), op("banshee", hit=0, secondary=2)],
                slots=slots, **dict(combat, nextAttack=next_attack, draws=[draw, draw + 1]))
        add(f"banshee-on-impact-{muffs}",
            [LOGIN, op("equip")] + [op("bansheeOnImpact", attacker=a, hit=h, secondary=sec)
                                    for a in ["player", "npc", None] for h, sec in [(5, -1), (0, 0), (-1, 3), (0, -1)]],
            slots=slots, **combat)
    add("banshee-npc-victim", [op("banshee", victim="npc", hit=4)], **combat)
    add("banshee-without-login", [op("banshee", hit=4), op("bansheeOnImpact", attacker="player", hit=4)],
        **dict(combat, draws=[1]))
    add("banshee-attackable", [op("bansheeAttackable")])
    add("banshee-zero-levels", [op("banshee", hit=1)], **dict(combat, levels={}, draws=[7]))

    # Gargoyle, desert lizard and kurask checkImpact.
    hit_pairs = [(-1, -1), (0, -1), (5, -1), (9, -1), (10, -1), (11, -1), (5, 5), (5, 4), (9, 0), (-1, 10),
                 (20, 20), (0, 0), (3, 7), (7, 3)]
    for lp in [10, 2, 1, 0, -3]:
        add(f"gargoyle-{lp}", [op("checkImpact", **{"class": "gargoyle"}, npc=1610, hit=h, secondary=sec)
                               for h, sec in hit_pairs], **dict(combat, lp=lp))
        add(f"lizard-{lp}", [op("checkImpact", **{"class": "lizard"}, npc=2804, hit=h, secondary=sec)
                             for h, sec in hit_pairs], **dict(combat, lp=lp))
    kurask = [dict(), dict(weapon=4158), dict(weapon=13290), dict(weapon=1277), dict(ammo=4160), dict(ammo=13280),
              dict(spell=31), dict(spell=30)]
    for attacker in ["player", "npc", None]:
        for book in [192, 193]:
            add(f"kurask-{attacker}-{book}", [op("checkImpact", **{"class": "kurask"}, npc=1608, attacker=attacker,
                                                 hit=h, secondary=sec, **b)
                                              for b in kurask for h, sec in [(5, -1), (5, 6), (0, -1), (-1, 3)]],
                **dict(combat, spellBook=book))
            add(f"turoth-{attacker}-{book}", [op("turoth", attacker=attacker, hit=h, secondary=sec, **b)
                                              for b in kurask for h, sec in [(5, -1), (5, 6), (0, -1), (-1, 3)]],
                **dict(combat, spellBook=book))

    # RockSlug: the last lifepoint, the run and the salt.
    for lp in [10, 5, 4, 1, 0]:
        add(f"rockslug-{lp}", [x for h, sec in [(3, -1), (9, -1), (10, -1), (4, 6), (9, 1), (-1, -1), (0, 20)]
                               for x in [op("rockslugBefore", attacker="player", hit=h, secondary=sec),
                                         op("rockslugTick")]], **dict(combat, lp=lp))
        for removes in [True, False]:
            add(f"salt-{lp}-{removes}", [op("salt", used=4161), op("salt", used=4161, **{"with": "player"})],
                **dict(combat, lp=lp, removes=removes))
    add("rockslug-no-attacker", [op("rockslugBefore", hit=3)], **combat)
    add("rockslug-tick-set", [op("rockslugTick"), op("rockslugTick")],
        **dict(combat, attributes={"shouldRun": True}))

    # The rock hammer and the ice cooler.
    add("hammer-define", [op("hammerDefine")])
    add("ice-define", [op("iceDefine")])
    for lp in [11, 10, 3, 1, 0]:
        add(f"hammer-{lp}", [op("hammer")], **dict(combat, lp=lp))
        for slayer_level in [21, 22, 80]:
            for removes in [True, False]:
                add(f"ice-{lp}-{slayer_level}-{removes}", [op("ice")],
                    **dict(combat, lp=lp, removes=removes, levels={SLAYER: slayer_level}))
    rewards(add)
    monsters(add, combat)
    return cases


def monsters(add, combat):
    """AberrantSpectreNPC, MirrorShieldHandler with BasiliskNPC and CockatriceNPC, BugSwarmNPC, CaveHorrorNPC,
    DustDevilNPC and BuglanternPlugin."""
    add("monster-ids", [op("ids", **{"class": c}) for c in
                        ["aberrant", "basilisk", "cockatrice", "bugswarm", "cavehorror", "dustdevil", "abyssal"]])
    # AbyssalDemonNPC: random(8) <= 2 teleports, random(100) <= 50 picks the demon; each side of both bounds.
    for first in [0, 2, 3, 7]:
        for second in [0, 50, 51, 99]:
            if first > 2 and second:
                continue
            add(f"abyssal-swing-{first}-{second}", [op("monsterSwing", **{"class": "abyssal"}, victim="player")],
                draws=[first, second])
    for victim in ["npc", None]:
        add(f"abyssal-swing-{victim}", [op("monsterSwing", **{"class": "abyssal"}, victim=victim)], draws=[0, 0])
    add("mirror-same-handler", [op("sameHandler")])
    add("dust-devil-construct", [op("dustDevilConstruct")])
    hit_pairs = [(5, -1), (0, 0), (-1, 3), (0, -1), (7, 2), (-1, -1), (3, 0)]
    # Each head/shield/neck and what it protects from.
    gear = {"none": {}, "peg": {"0": 4168}, "mask": {"0": 4164}, "helmet": {"0": 13263}, "mirror": {"5": 4156},
            "icon": {"2": 8923}, "earmuffs": {"0": 4166}}
    for name, slots in gear.items():
        for c in ["aberrant", "basilisk", "cockatrice", "dustdevil", "bugswarm"]:
            add(f"check-{c}-{name}", [LOGIN, op("equip")] + [op("monsterCheckImpact", **{"class": c}, attacker=a,
                                                                hit=h, secondary=sec)
                                                             for a in ["player", "npc", None] for h, sec in hit_pairs],
                slots=slots, **combat)
        for c in ["aberrant", "basilisk", "cavehorror", "dustdevil"]:
            for draw in [0, 4, 5, 9]:
                if c != "cavehorror" and draw:
                    continue
                for lp in [99, 9, 40]:
                    if c != "cavehorror" and lp != 40:
                        continue
                    add(f"impact-{c}-{name}-{draw}-{lp}",
                        [LOGIN, op("equip"), op("monsterImpact", **{"class": c}, hit=3, secondary=-1),
                         op("monsterImpact", **{"class": c}, hit=0, secondary=2)],
                        slots=slots, **dict(combat, lp=lp, draws=[draw, draw + 3]))
    for c in ["aberrant", "basilisk", "cockatrice", "cavehorror", "dustdevil"]:
        add(f"impact-{c}-npc-victim", [op("monsterImpact", **{"class": c}, victim="npc", hit=4)],
            **dict(combat, draws=[1]))
        add(f"impact-{c}-without-login", [op("monsterImpact", **{"class": c}, hit=4)], **dict(combat, draws=[1]))
        add(f"impact-{c}-zero-levels", [op("monsterImpact", **{"class": c}, hit=1)],
            **dict(combat, levels={}, draws=[2]))
        add(f"attackable-{c}", [op("monsterAttackable", **{"class": c})])
    add("check-without-login", [op("monsterCheckImpact", **{"class": c}, attacker="player", hit=4, secondary=4)
                                for c in ["aberrant", "basilisk", "dustdevil", "bugswarm"]], **combat)
    # The lit bug lantern in the equipment (BugSwarmNPC reads the container, not the flags).
    for equipment in [[], [7053], [7051], [7053, 4168]]:
        add(f"bugswarm-lantern-{'-'.join(map(str, equipment)) or 'none'}",
            [op("monsterCheckImpact", **{"class": "bugswarm"}, attacker=a, hit=h, secondary=sec)
             for a in ["player", "npc"] for h, sec in hit_pairs], **dict(combat, equipment=equipment))
    # BuglanternPlugin.
    lantern = dict(removes=True, adds=True)
    add("lantern-define", [op("lanternDefine")])
    for level in [1, 32, 33, 99]:
        for slot in [0, 5, 27]:
            add(f"lantern-light-{level}-{slot}", [op("lanternLight", slot=slot)], levels={"11": level})
    for removes in [True, False]:
        for adds in [True, False]:
            add(f"lantern-extinguish-{removes}-{adds}", [op("lanternDefine"), op("lanternExtinguish"),
                                                         op("lanternWalk")], **dict(lantern, removes=removes,
                                                                                     adds=adds))


def rewards(add):
    """SlayerRewardPlugin: its registrations, the three tabs' buttons, the master option and the helm."""
    reward = dict(qp=0, admin=False, freeSlots=28, adds=True, removes=True, contains=True)

    def manager(points=0, task=(0, GOBLINS, 12), unlocked=0, removed=()):
        data = slayer(totalTasks="5", taskFlags=task_flags(*task), rewardFlags=unlocked | (points << 15),
                      removedTasks=[str(t) for t in removed])
        return [LOGIN, op("parse", data=data)]

    define = op("rewardsDefine")
    add("rewards-define", [define, op("rewardsOpen", component=161), op("rewardsOpen", component=163),
                           op("rewardsOpen", component=164), op("rewardsOpen", component=100)], **reward)
    add("rewards-open-unregistered", [op("rewardsOpen", component=164)], **reward)
    add("rewards-handle-unregistered", [op("rewardsHandle", component=161, button=26)], **reward)
    # Every button of every tab, with points to spare, none and a few, on each opened tab.
    buttons = {161: [14, 15, 23, 24, 26, 27, 36, 37, 38, 39, 0, 25, 40],
               163: [14, 15, 22, 23, 24, 29, 30, 31, 0, 16, 25],
               164: [16, 17, 24, 26, 28, 32, 33, 34, 35, 36, 37, 39, 0, 25, 38]}
    for component, ids in buttons.items():
        for points in [0, 34, 450]:
            for button in ids:
                for opened in [component, None, 164]:
                    add(f"rewards-{component}-{button}-{points}-{opened}",
                        [*manager(points=points), define, op("rewardsHandle", component=component, button=button),
                         STATE], **dict(reward, opened=opened))
    add("rewards-other-component", [*manager(points=500), define, op("rewardsHandle", component=100, button=24),
                                    STATE], **reward)
    # The assignment tab: no task, blocks with each quest-point gate, admins, four blocked, unblocking.
    for points in [29, 100, 400]:
        for qp in [0, 49, 50, 100, 150, 199, 200]:
            for admin in [False, True]:
                for blocked in range(5):
                    removed = [BIRDS, BANSHEE, BLACK_DRAGONS, BLUE_DRAGONS, GOBLINS][:blocked]
                    add(f"rewards-block-{points}-{qp}-{admin}-{blocked}",
                        [*manager(points=points, removed=removed), define,
                         op("rewardsHandle", component=161, button=24), STATE],
                        **dict(reward, qp=qp, admin=admin, opened=161))
    for task in [(0, GOBLINS, 0), (0, GOBLINS, 1), (0, 127, 3), (0, 100, 0)]:
        for button in [23, 24]:
            add(f"rewards-task-{task[1]}-{task[2]}-{button}",
                [*manager(points=200, task=task), define, op("rewardsHandle", component=161, button=button), STATE],
                **dict(reward, qp=300, opened=161))
    for blocked in range(5):
        removed = [GOBLINS, BIRDS, GOBLINS, BANSHEE][:blocked]
        for button in [36, 37, 38, 39]:
            add(f"rewards-unblock-{blocked}-{button}",
                [*manager(points=10, removed=removed), define, op("rewardsHandle", component=161, button=button),
                 op("rewardsHandle", component=161, button=button), STATE], **dict(reward, opened=161))
    # The learn tab over each unlock state.
    for unlocked in range(8):
        for button in [22, 23, 24, 29, 30, 31]:
            for points in [299, 300, 400, 1000]:
                add(f"rewards-learn-{unlocked}-{button}-{points}",
                    [*manager(points=points, unlocked=unlocked), define,
                     op("rewardsHandle", component=163, button=button), STATE], **dict(reward, opened=163))
    # The buy tab's ring with a full inventory, and every add refused (dropped).
    for slots in [0, 1]:
        for points in [74, 75]:
            for button in [26, 33, 28, 34, 35]:
                add(f"rewards-full-{slots}-{points}-{button}",
                    [*manager(points=points), define, op("rewardsHandle", component=164, button=button), STATE],
                    **dict(reward, freeSlots=slots, adds=False, opened=164))
    # Point-text padding over several widths, and a points value past the 16 bits.
    for points in [0, 1, 9, 10, 99, 100, 999, 1000, 9999, 10000, 65535]:
        add(f"rewards-padding-{points}", [*manager(points=points), define, op("rewardsOpen", component=161),
                                          op("rewardsOpen", component=163), op("rewardsOpen", component=164)],
            **reward)
    # The masters' "rewards" option: Smoking Kills or not.
    for npc in [70, 1596, 1597, 1598, 1599, 8273, 8274, 8275]:
        for met in [False, True]:
            add(f"rewards-option-{npc}-{met}", [*manager(points=20), define, op("rewardsOption", npc=npc), STATE],
                **dict(reward, quests=["SMOKING_KILLS"] if met else []))
    add("rewards-option-unregistered", [op("rewardsOption", npc=8273)], **reward)
    # The helm: Crafting, the unlock, the parts, each part's removal, then disassembling.
    for crafting in [54, 55, 99]:
        for unlocked in [0, 4]:
            for contains in [False, True]:
                for removes in [False, True]:
                    add(f"helm-{crafting}-{unlocked}-{contains}-{removes}",
                        [*manager(unlocked=unlocked), op("helmCraft", used=4168), STATE],
                        **dict(reward, levels={"12": crafting}, contains=contains, removes=removes))
    for fails in [4551, 4168, 4166, 4164, 8921]:
        add(f"helm-part-{fails}", [*manager(unlocked=4), op("helmCraft", used=8921)],
            **dict(reward, levels={"12": 60}, removeFails=[fails]))
    for slots in [3, 4, 28]:
        for removes in [False, True]:
            add(f"helm-disassemble-{slots}-{removes}", [define, op("helmDisassemble")],
                **dict(reward, freeSlots=slots, removes=removes))


def census(out):
    kinds = {}
    for case in out:
        for row in case["expected"]:
            key = "throws" if "throws" in row else "result"
            kinds[key] = kinds.get(key, 0) + 1
            for call in row["trace"]:
                kinds[f"call:{call[0]}"] = kinds.get(f"call:{call[0]}", 0) + 1
    return dict(sorted(kinds.items()))
