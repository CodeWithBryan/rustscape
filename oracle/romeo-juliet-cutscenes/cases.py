"""The Romeo & Juliet cutscenes corpus: both cutscenes' overrides, Romeo's and Juliet's dialogues at every quest stage
walked through every option, each dialogue stage with and without its cutscene (the pulses run past their ends), both
cutscenes start to finish, the open's arguments, RomeoQuestPlugin's bushes, JulietNPC.isHidden and RomeoNPC.init."""

ROMEO_BASE = [2304, 4608, 0]
JULIET_BASE = [3136, 3392, 0]


def state(which, **changes):
    base = dict(stage=0, base=ROMEO_BASE if which == "romeo" else JULIET_BASE, loc=[2334, 4646, 0],
                regionId=9288 + 7 if which == "romeo" else 12597 + 3, npcLoc=[3211, 3423, 0], name="Zezima",
                inv=[], bank=[], found=[3325, 3324], foundLoc=[3160, 3430, 1], door=11616, deathAnim=836)
    base.update(changes)
    return base


def op(name, **fields):
    return dict(op=name, **fields)


def pulses(n, count):
    return [op("pulse", n=n)] * count


def handle(button=0):
    return op("handle", button=button)


STARTED = [op("proto"), op("register"), op("instance"), op("configure"), op("start"), op("open")]
CUTSCENE = STARTED + [op("dialogue"), op("dOpen", arg="cutscene")]
TALK = [op("dialogue"), op("dOpen", arg="npc")]

ROMEO_STAGES = ([-1, 0, 1, 50, 999] + list(range(10, 21)) + list(range(100, 107)) + [200, 201, 230, 231, 255]
                + list(range(300, 311)) + list(range(400, 432)) + list(range(500, 505)) + list(range(530, 535))
                + list(range(560, 564)) + [580, 800] + list(range(236, 246)) + list(range(326, 332))
                + [350, 351, 352] + list(range(71, 77)) + [456, 457] + list(range(740, 752)))
JULIET_STAGES = ([-1, 0, 1, 10, 20, 21, 22, 999] + list(range(2000, 2015)) + list(range(30, 35))
                 + list(range(100, 109)) + list(range(700, 708)) + list(range(900, 908)) + [236, 237]
                 + list(range(656, 664)) + list(range(950, 980)) + [1002])
PULSED = {742: [(0, 2)], 744: [(0, 2)], 2003: [(0, 5)], 2004: [(0, 5)]}


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(which, ops, **extra):
        cases.append(dict(which=which, state=state(which, **extra), ops=ops))

    for which in ["romeo", "juliet"]:
        # The cutscene's overrides.
        for extra in [{}, dict(base=None), dict(opens=False), dict(starts=False), dict(door=None), dict(removes=False),
                      dict(base=[64, 64, 3]), dict(regionId=7), dict(loc=[3211, 3424, 0])]:
            add(which, [op("proto"), op("register"), op("instance"), op("spawn"), op("startLoc"), op("configure"),
                        op("start"), op("open"), op("fade"), op("phil"), op("open"), op("fade")], **extra)
        # Use before an instance: the prototype has no player and no base.
        add(which, [op("proto"), op("instance"), op("start", login=True), op("open"), op("fade")])
        add(which, [op("proto"), op("instance"), op("start"), op("open"), op("fade")], base=None)

        # Talking at every quest stage, walked through every option.
        stages = [0, 10, 20, 30, 40, 50, 60, 70, 100, 5, 61, 99]
        for quest in stages:
            for inv in [[], [755], [756], [755, 756]]:
                for bank in [[], [755]]:
                    if bank and quest != 20:
                        continue
                    for button in [1, 2, 3, 4]:
                        for full in [False, True]:
                            if full and quest not in (10, 20):
                                continue
                            add(which, TALK + [handle(button)] * 45 + pulses(0, 3) + [op("dEnd")], stage=quest,
                                inv=list(inv), bank=list(bank), full=full)

        # Every dialogue stage, with and without the cutscene, each pulse run past its end.
        for s in ROMEO_STAGES if which == "romeo" else JULIET_STAGES:
            for opened in [CUTSCENE, TALK]:
                for button in [1, 2, 3]:
                    run = []
                    for n, count in PULSED.get(s, []):
                        run += pulses(n, count)
                    for inv in [[], [755, 756]]:
                        add(which, opened + [op("stage", stage=s), handle(button)] + run + [handle(button)],
                            stage=60, inv=list(inv))
        # The stage-60 Juliet and stage-70 Romeo walks that start the cutscenes, then the cutscenes to the end.
        if which == "romeo":
            walk = CUTSCENE + [handle()] * 3 + pulses(0, 2) + [handle()] * 2 + pulses(1, 2) + [handle()] * 8 + [op("phil")]
            for extra in [{}, dict(stage=100), dict(base=[6400, 3200, 2]), dict(loc=[100, 200, 0])]:
                add(which, walk, **dict(dict(stage=70), **extra))
            add(which, TALK + [handle()] * 7, stage=70)
        else:
            walk = CUTSCENE + [handle()] * 4 + pulses(0, 4) + [handle()] + pulses(1, 4) + [handle()] * 11 \
                + [op("phil")]
            for extra in [{}, dict(inv=[756]), dict(inv=[756, 756]), dict(base=[6400, 3200, 2]),
                          dict(loc=[100, 200, 0], inv=[756])]:
                add(which, walk, **dict(dict(stage=60), **extra))
            add(which, TALK + [handle()] * 16, stage=60, inv=[756])

        # The open's arguments; a missing base and cutscene NPCs.
        for arg in ["none", "other", "null", "npc", "npcOther", "npcNull", "cutscene"]:
            for extra in [{}, dict(base=None), dict(stage=20, inv=[755]), dict(stage=100)]:
                for prefix in [[op("proto"), op("instance")], STARTED, []]:
                    add(which, prefix + [op("dialogue"), op("dOpen", arg=arg), handle(1), handle(2), handle(1),
                                         op("dEnd")], **extra)
        # Handled before it was opened: no NPC, no cutscene.
        for s in [0, 10, 33, 742, 744, 747, 2001, 2011, 2012, 2014]:
            for found in [[], [3325, 3324]]:
                add(which, [op("dialogue"), op("stage", stage=s), handle(1), op("dEnd")] + pulses(0, 3), found=found)

    # RomeoQuestPlugin: the bushes, the counter shared by every bush, a full inventory, the picked bush.
    picks = [op("bush", id=23625, at=[3277, 3374, 0])] * 4 + [op("bush", id=23626, at=[3268, 3369, 0])] * 3
    for extra in [{}, dict(full=True)]:
        cases.append(dict(which="romeo", state=state("romeo", **extra), ops=[op("bushes")] + picks
                          + [op("bush", id=23627, at=[3277, 3374, 0]), op("set", state=dict(full=True))] + picks
                          + [op("set", state=dict(full=False))] + picks))
    # JulietNPC.isHidden and RomeoNPC.init.
    for quest in [0, 59, 60, 61, 70, 99, 100, 101, -1]:
        cases.append(dict(which="juliet", state=state("juliet", stage=quest), ops=[op("hidden"), op("romeoNpc")]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
