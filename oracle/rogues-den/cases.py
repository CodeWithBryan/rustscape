"""Designed Rogues' Den corpus: ThievingGuidePlugin's registrations, its options and the safe's pulses."""
import math

SAFE, TRAP, DOOR, CRACKED = 7236, 7227, 7256, 7238


def state(**changes):
    base = dict(level=99, freeSlots=5, stethoscope=False, addFits=True, playerActive=True, shuffleSeed=0, draws=[])
    base.update(changes)
    return base


def handle(node, option):
    return dict(op="handle", node=node, option=option)


def change(**values):
    return dict(op="set", state=values)


TICK = dict(op="tick")
# Shuffle seeds spread over the int range: small consecutive seeds give java.util.Random's first nextInt(2) the
# same answer.
SEEDS = [(i * 2654435761) % 2**31 for i in range(24)]


def chance(level, stethoscope):
    mod = 8 if stethoscope else 17
    return math.ceil((level * 50 - 50 * mod) / 50 / 3 * 4)


def requests():
    cases = []

    def case(ops, **world):
        cases.append(dict(state=state(**world), ops=ops))

    case([dict(op="registrations")])
    # Every option on every Rogues' Den id and one other: only the switch's names do anything.
    for node in [SAFE, TRAP, DOOR, CRACKED, 1]:
        for option in ["open", "crack", "disarm", "search", "Crack", ""]:
            if option == "crack":
                continue
            case([handle(node, option), TICK])
    # The safe's checks, in order: the level, then the free slots.
    for level in [1, 49, 50, 51]:
        for free in [0, 1, 28]:
            case([handle(SAFE, "crack")] + [TICK] * 4, level=level, freeSlots=free,
                 draws=[0, 1, 0], shuffleSeed=3)
    # The success roll around the chance, with and without the stethoscope.
    for level in [50, 51, 60, 74, 75, 99]:
        for steth in [False, True]:
            limit = chance(level, steth)
            for roll in sorted({0, max(0, limit - 1), min(98, max(0, limit)), min(98, limit + 1), 98}):
                # A success draws the table and the roll; a failure the trap (and its hit).
                case([handle(SAFE, "crack")] + [TICK] * 5, level=level, stethoscope=steth,
                     draws=[roll, 1, 50, 4], shuffleSeed=7)
    # A failure's trap: not triggered, triggered with each hit.
    for trap in [0, 1, 2]:
        for hit in [2, 3, 5]:
            case([handle(SAFE, "crack")] + [TICK] * 5, level=50, draws=[98, trap, hit])
    # The loot: each table, shuffled by several seeds, against each band of the roll.
    for table in [0, 1]:
        for seed in SEEDS:
            for rand in [0, 7, 8, 9, 59, 60, 61, 79, 80, 81, 89, 90, 91, 99]:
                case([handle(SAFE, "crack")] + [TICK] * 3, level=99, stethoscope=True,
                     draws=[0, table, rand], shuffleSeed=seed)
    # A full inventory at the loot (the add fails), and the player leaving before the pulse runs.
    case([handle(SAFE, "crack")] + [TICK] * 3, level=99, draws=[0, 1, 0], addFits=False, shuffleSeed=1)
    for ticks in range(4):
        case([handle(SAFE, "crack")] + [TICK] * ticks + [change(playerActive=False)] + [TICK] * 3,
             level=99, draws=[0, 0, 5], shuffleSeed=2)
        case([handle(SAFE, "crack")] + [TICK] * ticks + [change(playerActive=False)] + [TICK] * 3,
             level=50, draws=[98, 1, 3])
    # Two cracks in a row: two pulses, run in submission order.
    case([handle(SAFE, "crack"), TICK, handle(SAFE, "crack")] + [TICK] * 6, level=60,
         draws=[0, 98, 1, 40, 1, 4], shuffleSeed=5)
    for number, c in enumerate(cases):
        c["id"] = number
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
