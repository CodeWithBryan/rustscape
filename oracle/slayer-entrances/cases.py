"""Designed corpus for SlayerTowerPlugin and SlayerPlugin."""
TOWER = "content.global.skill.slayer.SlayerTowerPlugin"
SLAYER = "content.global.skill.slayer.SlayerPlugin"
STATUES = ["3430,3534,0", "3426,3534,0"]
TOWER_IDS = [4490, 4487, 4492, 10527, 10529]
SLAYER_IDS = [8785, 23158, 23157, 15767, 15811, 15812]


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(objects=None, requirement=False):
    return dict(objects=dict(objects or {}), requirement=requirement)


def reg(cls):
    return dict(op="register", **{"class": cls})


def handle(cls, node, option, at=(3428, 3535, 0)):
    return dict(op="handle", node=node, option=option, at=list(at), **{"class": cls})


def destination(cls, node, at=(2700, 3700, 0)):
    return dict(op="destination", node=node, at=list(at), **{"class": cls})


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register", [reg(TOWER), reg(SLAYER)])
    # The tower's doors over each statue state, twice in a row (the replacements are seen by the second).
    statue_states = {
        "both-open": {STATUES[0]: 5117, STATUES[1]: 5117},
        "both-closed": {STATUES[0]: 5116, STATUES[1]: 5116},
        "mixed": {STATUES[0]: 5117, STATUES[1]: 5116},
        "one-missing": {STATUES[1]: 5117},
        "none": {},
        "other-ids": {STATUES[0]: 5118, STATUES[1]: 0},
    }
    for name, objects in statue_states.items():
        for node in TOWER_IDS:
            option = "close" if node == 4492 else "open"
            case(f"tower-{node}-{name}", [reg(TOWER), handle(TOWER, node, option), handle(TOWER, node, option)],
                 objects=objects)
    case("tower-unknown", [reg(TOWER), handle(TOWER, 1234, "open"), handle(TOWER, 4490, "close")],
         objects=statue_states["both-open"])
    case("tower-destination", [reg(TOWER)] + [destination(TOWER, n) for n in TOWER_IDS])
    # SlayerPlugin's exits and entrance, with and without Cabin Fever's requirement.
    for requirement in [False, True]:
        for node in SLAYER_IDS + [1234]:
            case(f"slayer-{node}-{requirement}", [reg(SLAYER), handle(SLAYER, node, "exit")], requirement=requirement)
    case("slayer-destination", [reg(SLAYER)] + [destination(SLAYER, n) for n in SLAYER_IDS + [0, 1234]])
    # The eight Bryne dig actions.
    case("slayer-digs", [reg(SLAYER)] + [dict(op="dig", index=i) for i in range(8)])
    return cases
