"""The DragonSlayerCutscene corpus: the cutscene's overrides and start pulse, the voyage walked start to finish, Ned's
dialogue on the Lady Lumbridge at every quest stage, every dialogue stage with the pulses it submits run past their
ends, and the failures a missing field or argument gives."""

BASE = [1856, 4864, 0]
LOC = [1894, 4869, 1]
NED = [3048, 3209, 1]


def state(**changes):
    base = dict(stage=30, base=BASE, loc=LOC, regionId=7500 + 512, repaired=False, ned=NED)
    base.update(changes)
    return base


def op(name, **fields):
    return dict(op=name, **fields)


def pulses(n, count):
    return [op("pulse", n=n)] * count


def handle(button=0):
    return op("handle", button=button)


# The instance started as ActivityManager.start would: configured, started, its start pulse run to its end.
STARTED = [op("proto"), op("register"), op("instance"), op("configure"), op("start"), op("startPulse")] + pulses(0, 3)
CUTSCENE = STARTED + [op("dialogue"), op("dOpen", arg="cutscene")]


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []
    # The cutscene's overrides.
    for extra in [{}, dict(base=None), dict(opens=False), dict(starts=False), dict(base=[64, 64, 3]), dict(regionId=7),
                  dict(loc=[3047, 3203, 0])]:
        cases.append(dict(state=state(**extra), ops=[op("proto"), op("register"), op("instance"), op("spawn"),
                                                    op("startLoc"), op("configure"), op("start"), op("startPulse")]
                          + pulses(0, 4) + [op("open"), op("end")] + pulses(1, 5) + [op("end"), op("open")]
                          + pulses(1, 4)))
    # Use before an instance: the prototype has no player and no base.
    cases.append(dict(state=state(), ops=[op("proto"), op("instance"), op("start", login=True), op("startPulse")]
                      + pulses(0, 3)))
    cases.append(dict(state=state(base=None), ops=[op("proto"), op("instance"), op("start"), op("open"), op("end")]))

    # The voyage, start to finish.
    voyage = CUTSCENE + pulses(1, 4) + [handle()] * 4 + pulses(2, 2) + [handle()] * 2 + pulses(3, 2) \
        + [handle()] * 3 + pulses(4, 2) + pulses(5, 3) + [handle()] + pulses(6, 12) + pulses(1, 7) + [handle()] * 3 \
        + pulses(5, 2) + pulses(1, 4) + [op("end")] + pulses(1, 4)
    for extra in [{}, dict(stage=40), dict(stage=40, repaired=True), dict(loc=[100, 200, 0]),
                  dict(base=[6400, 3200, 2])]:
        cases.append(dict(state=state(**extra), ops=voyage))

    # Ned on the ship, at every quest stage: ready or not, and the departure.
    for quest in [0, 20, 30, 40, 100]:
        for repaired in [False, True]:
            for button in [1, 2, 3]:
                cases.append(dict(state=state(stage=quest, repaired=repaired),
                                  ops=[op("dialogue"), op("dOpen", arg="npc"), handle(button), handle(button),
                                       handle(button)] + pulses(0, 3) + [op("dEnd")]))

    # Every dialogue stage at the quest's stages, with and without the cutscene, each pulse run past its end.
    stages = [-1, 0, 1, 2, 10, 20, 30, 99, 100] + list(range(500, 514))
    for quest in [0, 30, 40]:
        for s in stages:
            for button in [1, 2]:
                for opened in [CUTSCENE, [op("dialogue"), op("dOpen", arg="npc")]]:
                    run = pulses(1, 4)
                    if s in (10, 503, 505, 508, 509):
                        run = []
                        for n in range(8):
                            run += pulses(n, 12)
                    cases.append(dict(state=state(stage=quest), ops=opened + [op("stage", stage=s), handle(button)]
                                      + run))

    # The open's arguments; a missing base, quest stages without a line.
    for arg in ["none", "other", "npc", "npcOther", "cutscene"]:
        for extra in [{}, dict(base=None), dict(stage=40), dict(stage=40, repaired=True), dict(stage=100)]:
            for prefix in [[op("proto"), op("instance")], STARTED]:
                cases.append(dict(state=state(**extra), ops=prefix + [op("dialogue"), op("dOpen", arg=arg), handle(1),
                                                                    handle(1), op("dEnd")]))
    # Handled before it was opened: no quest, no cutscene, no Ned.
    for s in [0, 1, 10, 500, 503, 508, 512]:
        cases.append(dict(state=state(), ops=[op("dialogue"), op("stage", stage=s), handle(1), op("dEnd")]))
    # Opened by the cutscene before it was started: no NPCs (the open's NPC is made where "ned" says).
    cases.append(dict(state=state(), ops=[op("proto"), op("instance"), op("dialogue"), op("dOpen", arg="cutscene")]
                      + [handle()] * 14 + pulses(0, 12) + pulses(1, 12) + pulses(2, 12)))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
