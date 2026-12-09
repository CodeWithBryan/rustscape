"""Designed brewing corpus: each case a declared state and a list of operations."""
import json

KELDAGRIM = [2914, 10195, 1]
PORT_PHAS = [3678, 9960, 0]
ORCHARD = [2486, 3375, 0]
ELSEWHERE = [3222, 3218, 0]

NAMES = {
    "5994": "Hammerstone hops", "5996": "Asgarnian hops", "255": "Harralander", "5998": "Yanillian hops",
    "6000": "Krandorian hops", "6004": "Bittercap mushroom", "6043": "Oak roots", "1975": "Chocolate dust",
    "6002": "Wildblood hops", "5992": "Apple-mush", "6113": "Kelda hops",
}
DURATIONS = {"2283": 3, "2295": 2, "780": 2, "2306": 4, "2285": 1, "2284": 1}
NOW = 1_700_000_000_000
CYCLE_MS = 36000 * 600

# Brewable rows: (ingredient, level, amount).
BREWABLES = [
    (5994, 19, 4), (5996, 26, 4), (255, 29, 4), (5998, 34, 4), (6000, 39, 4), (6004, 44, 4),
    (6043, 49, 1), (1975, 54, 4), (6002, 59, 4), (5992, 14, 4), (6113, 22, 1),
]
YEAST_VATS = [7444, 7449, 7454, 7459, 7464, 7469, 7474, 7479, 7484, 7489, 8871]
BARRELS = [8870, 7411, 7413, 7415, 7417, 7419, 7421, 7423, 7425, 7427, 7429, 7412, 7414, 7416, 7418,
           7420, 7422, 7424, 7426, 7428, 7430]


def state(at=None, inventory=None, varbits=None, cooking=99, now=NOW, rolls=None, attributes=None, scenery=None,
          full=False):
    return dict(at=at or KELDAGRIM, inventory={str(k): v for k, v in (inventory or {}).items()},
                varbits={str(k): v for k, v in (varbits or {}).items()}, cooking=cooking, now=now,
                rolls=rolls or [], names=NAMES, durations=DURATIONS, attributes=attributes or {},
                scenery={",".join(map(str, k)): v for k, v in (scenery or {}).items()}, full=full)


DEFINE = dict(op="define", which="brewing")
MUSH = dict(op="define", which="mush")
RUN = dict(op="run")
SAVE = dict(op="save")
STATE = dict(op="state")


def use(used, with_, at=None):
    op = dict(op="use", used=used, **{"with": with_})
    if at:
        op["at"] = at
    return op


def act(id, option):
    return dict(op="interact", id=id, option=option)


def script(index, *stages):
    return [dict(op="script", index=index, stage=s) for s in stages]


def hold(id, amount):
    return dict(op="hold", id=id, amount=amount)


def varbit(id, value):
    return dict(op="varbit", id=id, value=value)


def time(now):
    return dict(op="time", now=now)


def kelda(index=0):
    return dict(op="kelda", index=index)


def login(root):
    return dict(op="login", root=root if isinstance(root, str) else json.dumps(root))


def row(ordinal=0, stuff=False, nxt=NOW, stage=4, item=0):
    r = {"brew-ordinal": ordinal, "brew-stuff": stuff, "brewing-nextBrew": nxt, "brewing-stage": stage}
    if item is not None:
        r["brewing-item"] = item
    return r


def brewed(ingredient=5994, amount=4, at=None):
    """Water, malt, an ingredient and the yeast in, every script run through: a vat at BREWING1."""
    ops = [DEFINE, use(1929, 7437), *script(0, 0), use(6008, 7438), *script(1, 0, 1, 2), use(ingredient, 7441)]
    ops += script(2, 0) if amount == 1 else script(2, 0, 1, 2, 3, 4)
    ops += [use(5767, 7444), STATE]
    inv = {1929: 2, 6008: 2, ingredient: amount, 5767: 1}
    return ops, inv


def requests():
    out = []

    def case(name, ops, **st):
        out.append(dict(id=len(out), name=name, state=state(**st), ops=ops))

    case("registrations", [DEFINE, MUSH])
    case("before registration", [use(1929, 7437), act(7442, "turn"), use(1955, 7403), RUN, SAVE, STATE])
    case("unregistered pairs", [DEFINE, MUSH, use(1929, 7438), use(6008, 7437), act(7442, "open"), act(7411, "drain"),
                                use(1925, 7403), use(1955, 7406)])

    # Water.
    for at in [KELDAGRIM, PORT_PHAS]:
        case(f"water at {at}", [DEFINE, use(1929, 7437), *script(0, 0, 1)], at=at, inventory={1929: 3})
    case("water, one bucket", [DEFINE, use(1929, 7437), *script(0, 0)], inventory={1929: 1})
    case("water, none", [DEFINE, use(1929, 7437)])
    case("water elsewhere", [DEFINE, use(1929, 7437), *script(0, 0)], at=ELSEWHERE, inventory={1929: 2})
    # Malt.
    case("malt", [DEFINE, use(6008, 7438), *script(0, 0, 1, 2, 3)], inventory={6008: 2})
    case("malt at Port Phasmatys", [DEFINE, use(6008, 7438), *script(0, 0, 1, 2)], at=PORT_PHAS, inventory={6008: 3})
    case("malt, one", [DEFINE, use(6008, 7438)], inventory={6008: 1})
    case("malt taken away", [DEFINE, use(6008, 7438), *script(0, 0), hold(6008, 0), *script(0, 1)], inventory={6008: 2})
    case("malt gone first", [DEFINE, use(6008, 7438), hold(6008, 0), *script(0, 0)], inventory={6008: 2})
    case("malt elsewhere", [DEFINE, use(6008, 7438), *script(0, 0, 1)], at=ELSEWHERE, inventory={6008: 2})

    # Every ingredient at, below and without enough.
    for ingredient, level, amount in BREWABLES:
        if ingredient in (5992, 6113):
            continue
        for at in [KELDAGRIM, PORT_PHAS]:
            case(f"ingredient {ingredient} at {at}", [DEFINE, use(ingredient, 7441), *script(0, 0, 1, 2, 3, 4, 5), STATE,
                                                      use(ingredient, 7441)],
                 at=at, inventory={ingredient: amount}, cooking=level)
        case(f"ingredient {ingredient} below level", [DEFINE, use(ingredient, 7441)], inventory={ingredient: 4},
             cooking=level - 1)
        case(f"ingredient {ingredient} too few", [DEFINE, use(ingredient, 7441)], inventory={ingredient: amount - 1})
    case("ingredient taken mid-way", [DEFINE, use(5994, 7441), *script(0, 0, 1), hold(5994, 0), *script(0, 2), STATE],
         inventory={5994: 4})
    case("ingredient elsewhere", [DEFINE, use(5994, 7441)], at=ELSEWHERE, inventory={5994: 4})
    # Apple mush: an empty vat takes it, a malted one refuses.
    case("apple mush on the empty vat", [DEFINE, use(5992, 7437), *script(0, 0, 1, 2, 3, 4), STATE],
         inventory={5992: 4})
    case("apple mush low level", [DEFINE, use(5992, 7437)], inventory={5992: 4}, cooking=13)
    case("apple mush on malt", [DEFINE, use(5992, 7441)], inventory={5992: 4})
    # Kelda hops: Keldagrim's bypass, nothing elsewhere.
    case("kelda hops at Keldagrim", [DEFINE, use(6113, 7441), *script(0, 0)], inventory={6113: 1}, varbits={736: 2})
    case("kelda hops at Port Phasmatys", [DEFINE, use(6113, 7441)], at=PORT_PHAS, inventory={6113: 1})
    case("kelda hops gone", [DEFINE, use(6113, 7441), hold(6113, 0), *script(0, 0)], inventory={6113: 1})
    case("kelda hops elsewhere", [DEFINE, use(6113, 7441)], at=ELSEWHERE, inventory={6113: 1})

    # The Stuff.
    case("the stuff", [DEFINE, use(8988, 7441), use(8988, 7441), STATE], inventory={8988: 2})
    case("the stuff, none", [DEFINE, use(8988, 7441), STATE])
    case("the stuff, one", [DEFINE, use(8988, 7441), hold(8988, 1), use(8988, 7441)], inventory={8988: 1})

    # Yeast.
    for vat in YEAST_VATS:
        case(f"yeast on {vat}", [DEFINE, use(5767, vat), STATE], inventory={5767: 1})
    case("yeast, none", [DEFINE, use(5767, 7444)])
    case("yeast on 8871, kelda mixed", [DEFINE, use(5767, 8871), *script(0, 0)], inventory={5767: 1},
         varbits={736: 68})
    case("yeast on 8871 at 69", [DEFINE, use(5767, 8871), STATE], inventory={5767: 1}, varbits={736: 69})
    case("yeast on 8871 at Port Phasmatys", [DEFINE, use(5767, 8871), STATE], at=PORT_PHAS, inventory={5767: 1},
         varbits={736: 68})
    case("kelda yeast gone", [DEFINE, use(5767, 8871), hold(5767, 0), *script(0, 0)], inventory={5767: 1},
         varbits={736: 68})

    # Whole brews with the timer.
    for ingredient, level, amount in BREWABLES[:10]:
        ops, inv = brewed(ingredient, amount)
        ops += [RUN, STATE, RUN, STATE, SAVE, act(7442, "turn"), *script(3, 0), STATE, SAVE]
        case(f"brew {ingredient}", ops, inventory=inv, rolls=[0, 1, 0, 2, 0])
    for name, rolls in [("no step", [3]), ("bad", [0, 0]), ("step then bad", [0, 1, 0, 0]),
                        ("done not mature", [0, 1, 0, 1, 3]), ("done mature", [0, 1, 0, 1, 0]),
                        ("bad roll 0 on step", [1, 0, 2]), ("idle twice", [4, 4, 4])]:
        ops, inv = brewed()
        ops += [RUN, STATE, RUN, STATE, RUN, STATE, SAVE]
        case(f"timer {name}", ops, inventory=inv, rolls=rolls)
    ops, inv = brewed()
    case("timer with the stuff", [DEFINE, use(8988, 7441), *ops[1:], RUN, RUN, STATE],
         inventory={**inv, 8988: 1}, rolls=[0, 1, 0, 1, 1])
    ops, inv = brewed()
    case("timer with the stuff, mature", [DEFINE, use(8988, 7441), *ops[1:], RUN, RUN, STATE],
         inventory={**inv, 8988: 1}, rolls=[0, 1, 0, 1, 0])
    case("timer of an empty vat", [DEFINE, act(7442, "turn"), RUN, STATE, RUN])
    case("timer keeps a full barrel", [DEFINE, act(7442, "turn"), RUN, STATE], varbits={738: 15})
    ops, inv = brewed()
    case("timer, two vats", ops + [use(1929, 7437, PORT_PHAS)] + [RUN, STATE, SAVE], inventory=inv, rolls=[0, 1, 4])

    # The valve.
    case("valve of an empty vat", [DEFINE, act(7442, "turn"), *script(0, 0)])
    case("valve, barrel full", [DEFINE, use(5994, 7441), *script(0, 0, 1, 2, 3), act(7443, "turn"), *script(1, 0)],
         inventory={5994: 4}, varbits={738: 15})
    case("valve while brewing", [*brewed()[0], act(7442, "turn"), *script(3, 0)], inventory=brewed()[1])
    case("valve of a mixed vat", [DEFINE, use(5994, 7441), *script(0, 0, 1, 2, 3), act(7442, "turn"), STATE],
         inventory={5994: 4})
    case("valve of a mixed vat, Port Phasmatys", [DEFINE, use(5994, 7441), *script(0, 0, 1, 2, 3), act(7442, "turn"),
                                                  STATE], at=PORT_PHAS, inventory={5994: 4})
    for name, rolls in [("bad", [0, 0]), ("done", [0, 1, 0, 1, 1]), ("mature", [0, 1, 0, 1, 0])]:
        for ingredient in [5994, 5992]:
            ops, inv = brewed(ingredient)
            ops += [RUN, RUN, STATE, act(7442, "turn"), *script(3, 0), STATE]
            case(f"valve of a {name} vat of {ingredient}", ops, inventory=inv, rolls=rolls)
    case("valve elsewhere", [DEFINE, act(7442, "turn")], at=ELSEWHERE)
    case("valve, kelda brewing", [DEFINE, act(7442, "turn"), varbit(736, 70), act(7442, "turn")], varbits={736: 69})
    case("valve, kelda done", [DEFINE, act(7442, "turn"), *script(0, 0)], varbits={736: 71})
    case("valve, kelda done at Port Phasmatys", [DEFINE, act(7442, "turn"), *script(0, 0)], at=PORT_PHAS,
         varbits={736: 71})

    # Levelling.
    values = [15, 8, 9, 143, 136, 16 + 7, 80 + 7, 80, 72 + 7, 128 + 80 + 3, 3, 131, 1, 2, 4, 0, 88, 100]
    for value in values:
        for container in [1919, 5769]:
            case(f"level {value} with {container}", [DEFINE, use(container, 7411)],
                 inventory={container: 1}, varbits={738: value})
    case("level with a missing glass", [DEFINE, use(1919, 7411)], varbits={738: 15})
    case("level at Port Phasmatys", [DEFINE, use(1919, 7430)], at=PORT_PHAS, inventory={1919: 1}, varbits={739: 87})
    case("level option with glasses", [DEFINE, act(7411, "Level"), *script(0, 0, 1, 2, 3)], inventory={1919: 3},
         varbits={738: 9})
    case("level option with kegs", [DEFINE, act(7411, "level"), *script(0, 0, 1, 2)], inventory={5769: 3},
         varbits={738: 15})
    case("level option, nothing", [DEFINE, act(8870, "Level"), *script(0, 0)], varbits={738: 3})
    case("level option, kelda with a keg", [DEFINE, act(8870, "Level"), *script(0, 0)], inventory={5769: 1},
         varbits={738: 3})
    case("level option, empty barrel", [DEFINE, act(7411, "Level"), *script(0, 0)], inventory={1919: 1})
    for barrel in BARRELS[::5]:
        case(f"level option on {barrel}", [DEFINE, act(barrel, "Level"), *script(0, 0)], inventory={1919: 1},
             varbits={738: 15})
    # Draining.
    for barrel in [7408, 7409, 7410]:
        case(f"drain {barrel}", [DEFINE, act(barrel, "Drain"), RUN], varbits={738: 1})
    case("drain at Port Phasmatys", [DEFINE, act(7408, "drain")], at=PORT_PHAS, varbits={739: 2})

    # Kelda Stout from hops to the barrel.
    case("kelda stout", [DEFINE, use(6113, 7441), *script(0, 0), use(5767, 8871), *script(1, 0), kelda(0),
                         kelda(0), kelda(0), act(7442, "turn"), *script(2, 0), use(1919, 8870)],
         inventory={6113: 1, 5767: 1, 1919: 1}, varbits={736: 2})
    for value in [68, 69, 70, 71, 0]:
        case(f"kelda timer at {value}", [DEFINE, use(5767, 8871), varbit(736, 68), *script(0, 0), varbit(736, value),
                                         kelda(0), kelda(1)], inventory={5767: 2}, varbits={736: 68})
    case("kelda yeast twice", [DEFINE, use(5767, 8871), *script(0, 0), varbit(736, 68), use(5767, 8871),
                               *script(1, 0), varbit(736, 69), kelda(0), kelda(1)],
         inventory={5767: 2}, varbits={736: 68})

    # Login: parse, then registerTimer's catch-up.
    case("login, one vat brewing", [login({"brewing": [row()]}), STATE, RUN, STATE, SAVE], now=NOW + 10)
    case("login, due once", [login({"brewing": [row(nxt=NOW - 1000)]}), STATE], rolls=[0, 1, 2])
    case("login, due three cycles", [login({"brewing": [row(nxt=NOW - 3 * CYCLE_MS - 5000)]}), STATE],
         rolls=[2, 3, 4, 0, 1, 1])
    case("login, due until done", [login({"brewing": [row(nxt=NOW - 5 * CYCLE_MS, stuff=True)]}), STATE],
         rolls=[0, 1, 0, 1, 0])
    case("login, due and bad", [login({"brewing": [row(nxt=NOW - 2 * CYCLE_MS)]}), STATE], rolls=[0, 0])
    case("login, seconds overflow", [login({"brewing": [row(nxt=NOW - 3_000_000_000)]}), STATE], rolls=[1])
    case("login, long overdue", [login({"brewing": [row(nxt=NOW - 3_000_000_000_000)]}), STATE], rolls=[0, 0])
    case("login, both vats", [login({"brewing": [row(0, stage=5, item=3), row(1, stage=7, item=9)]}), STATE, SAVE])
    for stage in range(10):
        case(f"login, stage {stage}", [login({"brewing": [row(stage=stage, item=1)]}), STATE, SAVE])
    for item in [None, "null", "abc", 99, -1, 10, "4", 2.0]:
        r = row()
        if item is None:
            del r["brewing-item"]
        else:
            r["brewing-item"] = item
        case(f"login, item {item!r}", [login({"brewing": [r]}), STATE, SAVE])
    case("login, repeated ordinal", [login({"brewing": [row(0, stage=4), row(0, stage=5, item=2)]}), STATE])
    case("login, ordinal 2", [login({"brewing": [row(2)]}), STATE])
    case("login, ordinal text", [login({"brewing": [row("0", stuff="TRUE", nxt=str(NOW), stage="6")]}), STATE])
    case("login, bad ordinal", [login({"brewing": [row("x")]}), STATE])
    case("login, double ordinal", [login({"brewing": [row(1.0)]}), STATE])
    case("login, missing next", [login({"brewing": [{"brew-ordinal": 0, "brewing-stage": 4}]}), STATE])
    case("login, missing stage", [login({"brewing": [{"brew-ordinal": 0, "brewing-nextBrew": 0}]}), STATE])
    case("login, no brewing", [login({}), STATE])
    case("login, brewing null", [login({"brewing": None}), STATE])
    case("login, brewing object", [login({"brewing": {}}), STATE])
    case("login, row null", [login({"brewing": [None]}), STATE])
    case("login, row array", [login({"brewing": [[0]]}), STATE])
    case("login, empty", [login({"brewing": []}), STATE, RUN])
    case("login then a handler", [login({"brewing": [row(1, stage=3, item=4)]}), DEFINE, use(5767, 7444, PORT_PHAS),
                                  STATE], at=PORT_PHAS, inventory={5767: 1})

    # The ::brew command's body.
    for force in [[True, False, False, False], [False, True, False, False], [False, False, True, False],
                  [False, False, False, True], [False, False, False, False]]:
        ops, inv = brewed()
        case(f"brew command {force}", ops + [dict(op="brew", force=force), STATE, dict(op="brew", force=force), STATE],
             inventory=inv, rolls=[1, 1, 1, 1, 1, 1])
    case("brew command without a timer", [dict(op="brew", force=[True, False, False, False]), STATE])

    # Apple mush.
    barrels = [(KELDAGRIM, [2914, 10193, 1], 8807), (PORT_PHAS, [3676, 9959, 0], 7403), (ORCHARD, [2484, 3375, 0], 7403)]
    for at, barrel, id in barrels:
        case(f"mush at {at}", [MUSH, use(1955, id, barrel), *script(0, 0, 1, 2, 3, 4, 5, 6, 7, 8), use(1925, 7406)],
             at=at, inventory={1955: 4, 1925: 1}, scenery={tuple(barrel): id + 1})
    case("mush from the start tile", [MUSH, use(1955, 7403, [2484, 3375, 0]), *script(0, 0, 1)],
         at=[2484, 3375, 0], inventory={1955: 4, 1925: 1})
    case("mush, barrel gone", [MUSH, use(1955, 7403, [2484, 3375, 0]), *script(0, 0, 1, 2, 3, 4, 5, 6, 7)],
         at=ORCHARD, inventory={1955: 4, 1925: 1})
    case("mush, barrel replaced", [MUSH, use(1955, 8807, [2484, 3375, 0]), *script(0, 7)],
         at=ORCHARD, inventory={1955: 4, 1925: 1}, scenery={(2484, 3375, 0): 1})
    case("mush, apples gone", [MUSH, use(1955, 7403, [2484, 3375, 0]), hold(1955, 0), *script(0, 0, 1)],
         at=ORCHARD, inventory={1955: 4, 1925: 1})
    case("mush, bucket gone", [MUSH, use(1955, 7403, [2484, 3375, 0]), hold(1925, 0), *script(0, 7)],
         at=ORCHARD, inventory={1955: 4, 1925: 1})
    case("mush, level 13", [MUSH, use(1955, 7403)], at=ORCHARD, inventory={1955: 4, 1925: 1}, cooking=13)
    case("mush, three apples", [MUSH, use(1955, 7403)], at=ORCHARD, inventory={1955: 3, 1925: 1})
    case("mush, no bucket", [MUSH, use(1955, 8807)], at=ORCHARD, inventory={1955: 4})
    case("mush elsewhere", [MUSH, use(1955, 7403, [3220, 3218, 0]), *script(0, 0)], at=ELSEWHERE,
         inventory={1955: 4, 1925: 1})
    case("tap with the apples in", [MUSH, use(1925, 8737), use(1925, 7406)], at=ORCHARD, inventory={1925: 1},
         attributes={"cooking:brewing-apples": True})
    case("tap without a bucket", [MUSH, use(1925, 7406), use(1925, 7406)], at=ORCHARD,
         attributes={"cooking:brewing-apples": True})
    case("tap, nothing in", [MUSH, use(1925, 7406)], at=ORCHARD, inventory={1925: 1})

    # CalquatDecant.
    case("keg tables", [dict(op="kegs", ids=[5769, 5777, 5775, 5771, 5857, 5851, 5849, 5843, 5929, 5923, 6118, 1913, 0])])
    kegs = [(5777, 5857), (5785, 5865), (5793, 5873), (5849, 5929)]
    for four, mature in kegs[:2]:
        for a in range(4):
            for b in range(4):
                case(f"combine {four - 2 * a} and {four - 2 * b}",
                     [dict(op="combine", used=[four - 2 * a, 3], **{"with": [four - 2 * b, 7]})])
        case(f"combine mature {mature}", [dict(op="combine", used=[mature - 2, 1], **{"with": [mature - 4, 2]})])
        case(f"combine plain and mature {four}", [dict(op="combine", used=[four - 2, 1], **{"with": [mature - 2, 2]})])
        for dose in range(4):
            case(f"pour {four - 2 * dose}", [dict(op="pour", glass=[1919, 0], keg=[four - 2 * dose, 5])])
            case(f"pour mature {mature - 2 * dose}", [dict(op="pour", glass=[1919, 0], keg=[mature - 2 * dose, 5])])
    case("combine different drinks", [dict(op="combine", used=[5775, 1], **{"with": [5783, 2]})])
    case("combine a non-keg", [dict(op="combine", used=[1919, 1], **{"with": [5775, 2]})])
    case("pour a non-keg", [dict(op="pour", glass=[1919, 0], keg=[5769, 5])])
    return out


def census(out):
    counts = {}
    for case in out:
        for result in case["expected"]:
            for event in result["trace"]:
                counts[event[0]] = counts.get(event[0], 0) + 1
    return dict(sorted(counts.items()))
