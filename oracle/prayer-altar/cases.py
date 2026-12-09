"""Designed PrayerAltarListener corpus: each case a declared state and a list of operations."""

PRAYER, HITPOINTS = "5", "3"
MERLIN = "Merlin's Crystal"


def state(**changes):
    base = dict(levels={PRAYER: 43, HITPOINTS: 50}, prayerPoints=10.0, requirement=False, questStages={})
    base.update(changes)
    return base


DEFINE = dict(op="define")
QUEUED = dict(op="queued")


def act(id, option="pray"):
    return dict(op="interact", id=id, option=option)


def requests():
    out = []

    def case(name, ops, **st):
        out.append(dict(id=len(out), name=name, state=state(**st), ops=ops))

    case("registrations", [DEFINE])
    for option in ["pray", "pray-at", "Pray-at", "PRAY"]:
        case(f"altar 409 {option}", [DEFINE, act(409, option)])
    for points in [0.0, 42.0, 42.5, 43.0, 43.5, 45.0, 99.0]:
        case(f"altar 409 at {points} points", [DEFINE, act(409)], prayerPoints=points)
    for altar in [2640, 3521]:
        for points in [43.0, 44.0, 45.0]:
            case(f"boosted altar {altar} at {points}", [DEFINE, act(altar)], prayerPoints=points)
    for altar in [2478, 13199, 37990, 410, 4858, 37985, 39842]:
        case(f"altar {altar}", [DEFINE, act(altar, "pray-at")])
    case("level 1, 0 points", [DEFINE, act(409)], levels={PRAYER: 1}, prayerPoints=0.0)
    case("level 99", [DEFINE, act(409)], levels={PRAYER: 99}, prayerPoints=98.9)
    case("no prayer level given", [DEFINE, act(409)], levels={}, prayerPoints=0.0)
    # The tribal statue: the Tai Bwo Wannai Trio requirement first.
    case("tribal statue without the quest", [DEFINE, act(3863)])
    case("tribal statue with the quest", [DEFINE, act(3863)], requirement=True)
    case("tribal statue with the quest, full", [DEFINE, act(3863)], requirement=True, prayerPoints=43.0)
    # Elidinis' statuette heals whether or not the points were full.
    case("Elidinis' statuette", [DEFINE, act(10439)])
    case("Elidinis' statuette, full points", [DEFINE, act(10439)], prayerPoints=43.0)
    case("Elidinis' statuette, low hitpoints level", [DEFINE, act(10439)], levels={PRAYER: 43}, prayerPoints=50.0)
    # The chaos altar 412's trap: lock and queue after the recharge, the queued script's message and teleport.
    case("chaos altar 412", [DEFINE, act(412), QUEUED])
    case("chaos altar 412, full points", [DEFINE, act(412), QUEUED], prayerPoints=43.0)
    case("chaos altar 412 twice", [DEFINE, act(412), act(412), QUEUED, QUEUED])
    # The chaos altar 61's "check": Merlin's Crystal stage 70 reads the inscription and moves the quest to 80.
    for stage in [0, 1, 60, 69, 70, 71, 80, 100]:
        case(f"chaos altar 61 check at stage {stage}", [DEFINE, act(61, "check")], questStages={MERLIN: stage})
    case("chaos altar 61 check, no stage", [DEFINE, act(61, "check")])
    case("chaos altar 61 Check twice at 70", [DEFINE, act(61, "Check"), act(61, "check")], questStages={MERLIN: 70})
    case("chaos altar 61 pray", [DEFINE, act(61), act(61, "check")])
    case("chaos altar 411 check", [DEFINE, act(411, "check")])
    # Unregistered ids and options, before registration, nothing queued, defined twice.
    case("unregistered", [DEFINE, act(409, "check"), act(1, "pray"), act(409, "use"), QUEUED])
    case("before registration", [act(409), act(61, "check"), QUEUED])
    case("defined twice", [DEFINE, DEFINE, act(409), act(61, "check")], questStages={MERLIN: 70})
    return out


def census(out):
    counts = {}
    for case in out:
        for result in case["expected"]:
            for event in result["trace"]:
                counts[event[0]] = counts.get(event[0], 0) + 1
    return dict(sorted(counts.items()))
