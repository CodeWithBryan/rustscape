"""The FluffyCutscene corpus: the cutscene's overrides and both dialogue walks, every stage at every quest stage, and
the failures a missing field or service answer gives."""

BASE = [2880, 5248, 0]
LOC = [2926, 5298, 1]


def state(**changes):
    base = dict(stage=10, base=BASE, loc=LOC, regionId=11573 + 256, familiar=False, held={})
    base.update(changes)
    return base


def op(name, **fields):
    return dict(op=name, **fields)


def pulses(n, count):
    return [op("pulse", n=n)] * count


START = [op("proto"), op("instance"), op("dialogue"), op("current", set=True)]


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []
    # FluffyCutscene's overrides.
    for extra in [{}, dict(base=None), dict(familiar=True), dict(opens=False), dict(base=[64, 64, 3]), dict(regionId=7)]:
        cases.append(dict(state=state(**extra), ops=[op("proto"), op("register"), op("instance"), op("spawn"),
                                                    op("startLoc"), op("configure"), op("open"), op("end")]))
    for current in [True, False]:
        cases.append(dict(state=state(), ops=[op("proto"), op("instance"), op("dialogue"), op("current", set=current),
                                             op("open"), op("end"), op("end")]))
    # Use before an instance: the prototype has no player.
    cases.append(dict(state=state(), ops=[op("proto"), op("configure"), op("open"), op("end")]))

    # The first cutscene (stage 10), start to finish.
    first = START + [op("dOpen", arg="cutscene"), op("handle")] + pulses(0, 6) + [op("handle")] * 4 + pulses(1, 7) \
        + [op("handle")] * 2 + pulses(2, 9) + [op("handle")] * 2 + pulses(3, 2)
    for extra in [{}, dict(familiar=True), dict(loc=[100, 200, 0]), dict(base=[6400, 3200, 2])]:
        cases.append(dict(state=state(**extra), ops=first))
    # The second (stage 50), start to finish: the wolf summoned before the howl.
    second = START + [op("dOpen", arg="cutscene")] + [op("handle")] * 7 + [op("set", state=dict(familiar=True)),
                                                                           op("handle")] + pulses(0, 5) \
        + [op("handle")] + pulses(1, 13) + [op("handle")] * 3
    for extra in [dict(held={"12425": 1}), dict(held={"12425": 3}), dict(held={}), dict(held={"12425": 1}, loc=[5, 6, 3])]:
        cases.append(dict(state=state(stage=50, **extra), ops=second))
    # No wolf at the growl: the pulse fails on its first run.
    cases.append(dict(state=state(stage=50), ops=START + [op("dOpen", arg="cutscene"), op("stage", stage=6), op("handle")]
                      + pulses(0, 5)))
    # The interpreter holds no dialogue when the howl resets the stage.
    cases.append(dict(state=state(stage=50, familiar=True, held={"12425": 1}),
                      ops=[op("proto"), op("instance"), op("dialogue"), op("dOpen", arg="cutscene"), op("stage", stage=7),
                           op("handle")] + pulses(0, 13)))
    # Every dialogue stage at every quest stage, with the pulse it submits run past its end.
    for quest in [0, 10, 20, 50, 60, 100]:
        for s in [-6, -5, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]:
            for extra in [dict(familiar=True, held={"12425": 1}), dict()]:
                cases.append(dict(state=state(stage=quest, **extra),
                                  ops=START + [op("dOpen", arg="cutscene"), op("stage", stage=s), op("handle")] + pulses(0, 14)))
    # The open's arguments, a missing base, the quest stages without a line.
    for arg in ["none", "other", "cutscene"]:
        for extra in [{}, dict(base=None), dict(stage=0), dict(stage=50), dict(stage=60)]:
            cases.append(dict(state=state(**extra), ops=START + [op("dOpen", arg=arg), op("handle"), op("dEnd")]))
    # Handled before it was opened: no cutscene, no wolpertinger.
    for quest in [10, 50]:
        for s in [0, 2, 4, 6, 7, 8, 9, 10]:
            cases.append(dict(state=state(stage=quest, familiar=True, held={"12425": 1}),
                              ops=START + [op("stage", stage=s), op("handle")] + pulses(0, 13)))
    # The end with and without a familiar.
    for familiar in [True, False]:
        cases.append(dict(state=state(familiar=familiar), ops=START + [op("dEnd"), op("dEnd")]))
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
