"""Designed corpus for RangingGuildPlugin: its registrations, dialogues, WarningInterface and the competition pulse."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(**world):
    base = dict(archeryTargets=0, archeryTotal=0, inventory={}, equipment={}, bank={}, levels={}, staticLevels={},
                attackSpeed=4, rangeStrength=0, prayerBonus=0.0, randoms=[], signs=[], localNpcs=[], names={},
                x=2670, y=3418, z=0)
    base.update(world)
    return base


REGISTER = dict(op="register")


def open_(key, npc=-1):
    """Talk-to: DialogueInterpreter.open(key, npc); npc None passes no NPC (the key alone)."""
    return dict(op="open", key=key, npc=key if npc == -1 else npc)


def buttons(*presses):
    return [dict(op="handle", button=b) for b in presses]


TARGET = [2681, 3425, 0]
JUDGE, DOORMAN, GUARD, LEATHER, ARMOUR, BOWS, TRIBAL = 693, 679, 678, 680, 682, 683, 692


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register", [REGISTER])
    case("unregistered-key", [REGISTER, open_(684), open_(694)])

    # The competition judge: the invitation and each answer.
    rich, broke = {"995": 1000}, {"995": 199}
    case("judge-enter", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1, 1), inventory=rich)
    case("judge-enter-exact", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1, 1), inventory={"995": 200})
    case("judge-enter-broke", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1, 1, 1, 1), inventory=broke)
    case("judge-no", [REGISTER, open_(JUDGE)] + buttons(1, 3, 1, 1))
    case("judge-no-such-button", [REGISTER, open_(JUDGE)] + buttons(1, 4, 0))
    case("judge-rules-enter", [REGISTER, open_(JUDGE)] + buttons(1, 2, 1, 1, 1, 1, 1, 1, 1), inventory=rich)
    case("judge-rules-no", [REGISTER, open_(JUDGE)] + buttons(1, 2, 1, 1, 1, 1, 3, 1))
    case("judge-rules-second-button", [REGISTER, open_(JUDGE)] + buttons(1, 2, 1, 1, 1, 1, 2, 2, 1))
    case("judge-no-npc", [REGISTER, open_(JUDGE, None)] + buttons(1, 3, 1))
    case("judge-continue-after-end", [REGISTER, open_(JUDGE)] + buttons(1, 3, 1, 1, 1))
    # Mid-competition: arrows held or worn, or none.
    for name, world in [("worn", dict(equipment={"882": 3})), ("held", dict(inventory={"882": 2})),
                        ("both", dict(inventory={"882": 1}, equipment={"882": 1}))]:
        case(f"judge-again-yes-{name}", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1, 1, 1, 1, 1),
             archeryTargets=4, archeryTotal=30, **world)
        case(f"judge-again-no-{name}", [REGISTER, open_(JUDGE)] + buttons(1, 2, 1, 1),
             archeryTargets=4, archeryTotal=30, **world)
    for total in [0, -10, 1, 80, 81, 1000]:
        case(f"judge-again-score-{total}", [REGISTER, open_(JUDGE)] + buttons(1, 3, 1, 1, 1),
             archeryTargets=2, archeryTotal=total, equipment={"882": 1})
    case("judge-again-no-such-button", [REGISTER, open_(JUDGE)] + buttons(1, 4, 0),
         archeryTargets=2, archeryTotal=20, equipment={"882": 1})
    for name, world in [("buy", dict(inventory={"995": 100})), ("broke", dict(inventory={"995": 99})),
                        ("rich", dict(inventory={"995": 5000}))]:
        case(f"judge-arrows-{name}", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1, 1, 1, 1),
             archeryTargets=7, archeryTotal=10, **world)
    case("judge-arrows-no", [REGISTER, open_(JUDGE)] + buttons(1, 1, 2, 1, 1), archeryTargets=7)
    case("judge-arrows-no-such-button", [REGISTER, open_(JUDGE)] + buttons(1, 1, 3, 0), archeryTargets=7)
    # The reward: the score's tickets, the inventory full (to the bank), every rounding.
    for total in [5, 10, 99, 100, 350, 1000]:
        case(f"judge-reward-{total}", [REGISTER, open_(JUDGE)] + buttons(1, 1), archeryTargets=0, archeryTotal=total)
    case("judge-reward-bank", [REGISTER, open_(JUDGE)] + buttons(1, 1), archeryTargets=-1, archeryTotal=250,
         inventoryAddFails=True)
    case("judge-reward-then-again", [REGISTER, open_(JUDGE)] + buttons(1) + [open_(JUDGE)] + buttons(1, 3, 1),
         archeryTargets=0, archeryTotal=120)
    # A thousand tickets: the diary task, then each branch of stage -1.
    tickets = {"1464": 1000}
    case("judge-tickets-invite", [REGISTER, open_(JUDGE)] + buttons(1, 1, 3, 1), inventory=tickets)
    case("judge-tickets-again", [REGISTER, open_(JUDGE)] + buttons(1, 1, 2, 1), inventory=tickets,
         archeryTargets=3, equipment={"882": 2})
    case("judge-tickets-reward", [REGISTER, open_(JUDGE)] + buttons(1, 1, 1), inventory=tickets, archeryTotal=470)
    case("judge-tickets-reward-bank", [REGISTER, open_(JUDGE)] + buttons(1, 1), inventory=tickets, archeryTotal=90,
         inventoryAddFails=True)
    case("judge-tickets-done", [REGISTER, open_(JUDGE)] + buttons(1, 3, 1), inventory=tickets, diaryDone=True)
    case("judge-tickets-999", [REGISTER, open_(JUDGE)] + buttons(1, 3, 1), inventory={"1464": 999})
    case("judge-tickets-twice", [REGISTER, open_(JUDGE)] + buttons(1, 3) + [open_(JUDGE)] + buttons(1, 3, 1),
         inventory=tickets)

    # The other NPCs of the guild.
    case("doorman", [REGISTER, open_(DOORMAN)] + buttons(1, 1, 1))
    case("doorman-no-npc", [REGISTER, open_(DOORMAN, None)])
    case("guard", [REGISTER, open_(GUARD)] + buttons(1, 1))
    case("guard-no-npc", [REGISTER, open_(GUARD, None)] + buttons(1, 1))
    case("leather-what", [REGISTER, open_(LEATHER)] + buttons(1, 1, 1, 1, 1, 1))
    case("leather-no", [REGISTER, open_(LEATHER)] + buttons(1, 2, 1, 1))
    case("leather-no-such-button", [REGISTER, open_(LEATHER)] + buttons(1, 3, 0))
    case("leather-no-npc", [REGISTER, open_(LEATHER, None)] + buttons(1, 2, 1))
    case("bows-yes", [REGISTER, open_(BOWS)] + buttons(1, 1, 1, 1))
    case("bows-no", [REGISTER, open_(BOWS)] + buttons(1, 1, 2))
    case("bows-no-npc", [REGISTER, open_(BOWS, None)])
    case("tribal-yes", [REGISTER, open_(TRIBAL)] + buttons(1, 1, 1, 1))
    case("tribal-no", [REGISTER, open_(TRIBAL)] + buttons(1, 1, 2, 1, 1))
    case("tribal-no-such-button", [REGISTER, open_(TRIBAL)] + buttons(1, 1, 3, 0))
    for master in [False, True]:
        tag = "master" if master else "plain"
        n = 1
        case(f"armour-what-armours-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 1, 1, 1, 1, 1), master=master)
        case(f"armour-what-accessories-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 1, 1, 2, 1, 1), master=master)
        case(f"armour-what-enough-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 1, 1, 3, 1, 1), master=master)
        case(f"armour-what-no-such-button-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 1, 1, 4, 0), master=master)
        case(f"armour-shop-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 2, 1, 1), master=master)
        case(f"armour-enough-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 4 if master else 3, 1, 1), master=master)
        case(f"armour-button-3-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 3, 1, 1, 1), master=master)
        case(f"armour-no-such-button-{tag}", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 5, 0), master=master)
    for purchase in [False, True]:
        case(f"armour-cape-{'bought' if purchase else 'refused'}",
             [REGISTER, open_(ARMOUR)] + buttons(1, 1, 3, 1, 1, 1, 1, 1), master=True, purchase=purchase)
    case("armour-cape-no", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 3, 1, 1, 2, 1), master=True)
    case("armour-cape-no-such-button", [REGISTER, open_(ARMOUR)] + buttons(1, 1, 3, 1, 1, 3, 0), master=True)
    case("armour-no-npc", [REGISTER, open_(ARMOUR, None)])

    # TowerAdvisor (never initialised): its open and the stage it does not leave.
    for level in [1, 49, 50, 59, 60, 69, 70, 99]:
        case(f"advisor-{level}", [dict(op="advisor", npc=684)] + buttons(1, 1, 1), levels={"4": level})

    # WarningInterface on 564: climbing (the advisors in view shout), leaving, any other button.
    advisors = [1, 684, 685, 686, 687, 688, 683, 687]
    case("warning-climb", [REGISTER, dict(op="component", iface=564, button=17)], localNpcs=advisors)
    case("warning-climb-alone", [REGISTER, dict(op="component", iface=564, button=17)])
    case("warning-close", [REGISTER, dict(op="component", iface=564, button=18)], localNpcs=advisors)
    case("warning-other", [REGISTER, dict(op="component", iface=564, button=16)])
    case("warning-unregistered", [dict(op="component", iface=564, button=17)])

    # ArcheryCompetitionPulse: no targets, no arrows, then shots over the hit formula.
    start = dict(op="startPulse", at=TARGET)
    pulse = dict(op="pulse")
    case("pulse-no-targets", [start, pulse], archeryTargets=0, equipment={"882": 5})
    case("pulse-negative-targets", [start, pulse], archeryTargets=-1, equipment={"882": 5})
    case("pulse-no-arrows", [start, pulse], archeryTargets=5)
    case("pulse-twice", [start, pulse, pulse], archeryTargets=5, equipment={"882": 5}, levels={"4": 40},
         randoms=[1, 2], signs=[True, False], attackSpeed=5)
    shots = []
    for level in [1, 10, 30, 50, 70, 90, 99, 120]:
        for bonus in [-64, 0, 7, 49, 100]:
            for prayer in [0.0, 0.05, 0.15]:
                for roll in [0, 2]:
                    for sign in [True, False]:
                        shots.append((level, bonus, prayer, roll, sign))
    for level, bonus, prayer, roll, sign in shots:
        case(f"shot-{level}-{bonus}-{prayer}-{roll}-{'p' if sign else 'm'}", [start, pulse], archeryTargets=3,
             archeryTotal=40, equipment={"882": 4}, levels={"4": level}, rangeStrength=bonus, prayerBonus=prayer,
             randoms=[roll], signs=[sign], attackSpeed=6)
    return cases
