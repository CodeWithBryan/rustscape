"""Designed Pest Control reward corpus: each case a declared state and a list of operations."""

SKILLS = [0, 2, 1, 4, 6, 3, 5]
REWARDS = ["ATTACK", "STRENGTH", "DEFENCE", "RANGE", "MAGIC", "HITPOINTS", "PRAYER", "HERB_PACK", "MINERAL_PACK",
           "SEED_PACK", "VOID_MACE", "VOID_TOP", "VOID_ROBES", "VOID_GLOVES", "VOID_MAGE_HELM", "VOID_RANGER_HELM",
           "VOID_MELEE_HELM", "VOID_KNIGHT_SEAL", "SPINNER_CHARM", "RAVAGER_CHARM", "TORCHER_CHARM", "SHIFTER_CHAR"]
VOID_SKILLS = [3, 0, 1, 2, 4, 6, 5]


def levels(value, **over):
    out = {str(s): value for s in range(24)}
    for k, v in over.items():
        out[k.lstrip("s")] = v
    return out


def state(points=0, static=None, current=None, free=28, adds=(), rolls=(), notes=None):
    s = dict(points=points, free=free, adds=list(adds), rolls=list(rolls))
    if static is not None:
        s["static"] = static
    if current is not None:
        s["levels"] = current
    if notes is not None:
        s["notes"] = notes
    return s


def button(b):
    return dict(op="button", button=b)


CONFIRM = button(96)
OPEN = dict(op="open")


def case(name, st, ops):
    return dict(name=name, state=st, ops=ops)


def requests():
    out = []
    out.append(case("boot", state(), [dict(op="boot")]))
    for option in ["exchange", "talk-to", "EXCHANGE"]:
        out.append(case(f"island-{option}", state(points=40, static=levels(60)), [dict(op="exchange", option=option)]))
    # The interface opened at several point totals and levels (clear's thresholds, the skill conditions).
    for points in [0, 1, 2, 9, 10, 14, 15, 29, 30, 149, 150, 199, 200, 249, 250, 1000]:
        out.append(case(f"open-{points}", state(points=points, static=levels(60)), [OPEN]))
    for lvl in [1, 24, 25, 26, 42, 60, 70, 85, 99]:
        out.append(case(f"open-level-{lvl}", state(points=5, static=levels(lvl)), [OPEN]))
    out.append(case("open-mixed-levels", state(points=50, static=levels(40, s0=24, s2=25, s6=99, s5=10)), [OPEN]))
    # calculateExperience: every skill (prayer 18, magic and range 32, melee and hitpoints 35, others 0), the bonus
    # steps and big totals.
    for skill in list(range(8)) + [15, 23]:
        for lvl in [1, 24, 25, 50, 70, 99]:
            for points in [0, 1, 9, 10, 99, 100, 1000]:
                out.append(case(f"calc-{skill}-{lvl}-{points}", state(static=levels(lvl)),
                                [dict(op="calc", skill=skill, points=points)]))
    out.append(case("calc-overflow", state(static=levels(99)), [dict(op="calc", skill=0, points=200000)]))
    out.append(case("calc-negative", state(static=levels(99)), [dict(op="calc", skill=0, points=-5)]))
    for skill in SKILLS + [7]:
        for lvl in [24, 25, 99]:
            out.append(case(f"condition-{skill}-{lvl}", state(static=levels(lvl)), [dict(op="condition", skill=skill)]))
    # forButton over the whole range and beyond.
    for b in list(range(0, 100)):
        out.append(case(f"forButton-{b}", state(), [dict(op="forButton", button=b)]))
    # Every button with no points, with points: select, confirm.
    for b in list(range(30, 90)) + [96, 97, 0]:
        out.append(case(f"button-nopoints-{b}", state(points=0, static=levels(99)), [OPEN, button(b)]))
        out.append(case(f"button-{b}", state(points=1000, static=levels(99)), [OPEN, button(b), CONFIRM]))
    # Skill rewards: each option with exact, short and plenty of points; low levels refused.
    for skill_index, reward in enumerate(REWARDS[:7]):
        base = 34 + skill_index
        for opt, b in enumerate([base, base + 15, base + 22], start=1):
            need = [1, 10, 100][opt - 1]
            for points in [need - 1, need, need + 7]:
                out.append(case(f"skill-{reward}-{opt}-{points}", state(points=points, static=levels(70)),
                                [OPEN, button(b), CONFIRM]))
            out.append(case(f"skill-{reward}-{opt}-low", state(points=500, static=levels(70), current=levels(24)),
                            [OPEN, button(b), CONFIRM]))
    # Switching selections: a skill then another option, then an item, then a charm; deselect strings.
    out.append(case("switch", state(points=500, static=levels(70)),
                    [OPEN, button(34), button(49), button(41), button(75), button(36), CONFIRM]))
    out.append(case("switch-charm-options", state(points=500, static=levels(70)),
                    [OPEN, button(75), button(76), button(77), button(81), CONFIRM]))
    out.append(case("reselect-same", state(points=500, static=levels(70)), [OPEN, button(34), button(34), CONFIRM]))
    # Confirm without a choice; confirm twice; confirm after open again (the attribute removed).
    out.append(case("confirm-nothing", state(points=500), [OPEN, CONFIRM]))
    out.append(case("confirm-twice", state(points=12, static=levels(70)), [OPEN, button(49), CONFIRM, CONFIRM]))
    out.append(case("reopen-clears", state(points=50, static=levels(70)), [OPEN, button(34), OPEN, CONFIRM]))
    # Items: packs (rolls, notes, failed adds), void equipment (each void skill short), seal, charms.
    out.append(case("herb-pack", state(points=30, static=levels(70), rolls=[18, 5, 5, 5, 1, 1, 1, 1, 1]),
                    [OPEN, button(45), CONFIRM]))
    out.append(case("herb-pack-short-build", state(points=30, static=levels(70), rolls=[13, 5, 5, 4, 5]),
                    [OPEN, button(45), CONFIRM]))
    out.append(case("herb-pack-low", state(points=30, static=levels(70), current=levels(70, s15=24)),
                    [OPEN, button(45), CONFIRM]))
    out.append(case("herb-pack-full", state(points=30, static=levels(70), adds=[False, True, False],
                                            rolls=[15, 2, 3, 4, 1, 1, 1, 1, 1]),
                    [OPEN, button(45), CONFIRM]))
    out.append(case("mineral-pack", state(points=15, static=levels(70), rolls=[40, 25, 25], notes={"453": 454, "440": 441}),
                    [OPEN, button(46), CONFIRM]))
    out.append(case("mineral-pack-header", state(points=15, static=levels(70), rolls=[38, 16, 16]),
                    [OPEN, button(47), CONFIRM]))
    out.append(case("mineral-pack-low", state(points=15, static=levels(70), current=levels(70, s14=1)),
                    [OPEN, button(46), CONFIRM]))
    out.append(case("seed-pack", state(points=15, static=levels(70), rolls=[16, 5, 5, 5]),
                    [OPEN, button(48), CONFIRM]))
    out.append(case("seed-pack-low", state(points=15, static=levels(70), current=levels(70, s19=24)),
                    [OPEN, button(48), CONFIRM]))
    for b in [41, 42, 43, 44, 67, 68, 69, 70]:
        out.append(case(f"void-{b}", state(points=250, static=levels(42)), [OPEN, button(b), CONFIRM]))
        out.append(case(f"void-{b}-full", state(points=250, static=levels(42), free=0), [OPEN, button(b), CONFIRM]))
        out.append(case(f"void-{b}-dropped", state(points=250, static=levels(42), adds=[False]),
                        [OPEN, button(b), CONFIRM]))
        for skill in VOID_SKILLS:
            need = 22 if skill == 5 else 42
            out.append(case(f"void-{b}-short-{skill}", state(points=250, static=levels(99),
                                                               current=levels(99, **{f"s{skill}": need - 1})),
                            [OPEN, button(b), CONFIRM]))
    # The reward attribute set again between the choice and the confirm.
    out.append(case("void-confirm-drained", state(points=250, static=levels(42)),
                    [OPEN, button(41), dict(op="attr", reward="VOID_MACE"), CONFIRM]))
    for (b, opts) in [(71, [75, 76, 77]), (72, [81, 82, 83]), (74, [78, 79, 80]), (73, [84, 85, 86])]:
        for o in opts:
            for points in [1, 2, 28, 56, 60]:
                out.append(case(f"charm-{o}-{points}", state(points=points, static=levels(70)),
                                [OPEN, button(o), CONFIRM]))
        out.append(case(f"charm-header-{b}", state(points=100), [OPEN, button(b)]))
        out.append(case(f"charm-{opts[2]}-adds-fail", state(points=60, adds=[True, False] * 20),
                        [OPEN, button(opts[2]), CONFIRM]))
    # Attributes set directly: an option the reward does not have.
    for reward in REWARDS:
        for option in [0, 1, 2, 3, 4, -1]:
            out.append(case(f"attr-{reward}-{option}", state(points=1000, static=levels(99)),
                            [dict(op="attr", reward=reward), dict(op="attr", option=option), CONFIRM]))
    # constructPack's draws.
    for reward in ["HERB_PACK", "SEED_PACK", "MINERAL_PACK", "VOID_TOP"]:
        for rolls in [[], [18, 5, 5, 5, 5, 5], [13, 1, 1, 1, 1, 1, 1, 1, 1], [43, 25, 25], [0, 3, 3], [10, -2, 4, 6, 7]]:
            out.append(case(f"pack-{reward}-{'-'.join(map(str, rolls))}", state(rolls=rolls),
                            [dict(op="pack", reward=reward)]))
    return out


def census(out):
    kinds = {}
    for c in out:
        for op, result in zip(c["ops"], c["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
