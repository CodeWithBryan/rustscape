"""Designed corpus for summoning creation and the beast of burden interface plugin. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global/skill/summoning"
POUCH, SCROLL = 669, 673
ONE, FIVE, TEN, ALL, X, LIST = 155, 196, 124, 199, 234, 166
OPCODES = [ONE, FIVE, TEN, ALL, X, LIST, 168, 0]
OBELISK = 28716


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def pouches():
    source = text("SummoningPouch.java")
    head = source[:source.index("private static final Map")]
    out = []
    for name, args in re.findall(r"^\s*([A-Z][A-Z_0-9]*)\((.*)\)[,;]\s*$", head, re.M):
        items = [(int(i), int(a or 1)) for i, a in re.findall(r"new Item\((\d+)(?:,\s*(\d+))?\)", args)]
        values = [v.strip() for v in args.split("new Item")[0].split(",") if v.strip()]
        if values[1] in ("true", "false"):
            values = values[:1] + values[2:]
        out.append(dict(name=name, slot=int(values[0]), pouch=int(values[1]), level=int(values[2]), items=items))
    if len(out) != 83:
        raise RuntimeError("SummoningPouch differs from the 83 constants this corpus expects")
    return out


def scrolls():
    rows = re.findall(r"^\s*([A-Z][A-Z_0-9]*)\((-?\d+), (\d+), ([\d.]+), (\d+), ([-\d, ]+)\)[,;]\s*$", text("SummoningScroll.java"), re.M)
    if len(rows) != 82:
        raise RuntimeError("SummoningScroll differs from the 82 constants this corpus expects")
    return [dict(name=n, slot=int(s), item=int(i), level=int(l), items=[int(x) for x in its.split(", ")]) for n, s, i, _, l, its in rows]


def held(*pairs):
    out = {}
    for id, amount in pairs:
        out[str(id)] = out.get(str(id), 0) + amount
    return out


def button(component, opcode, slot, id=0):
    return dict(op="button", component=component, opcode=opcode, button=id, slot=slot)


def burden(component, opcode, slot, id=0):
    return dict(op="burden", component=component, opcode=opcode, button=id, slot=slot)


def option(name, id=OBELISK):
    return dict(op="option", option=name, id=id)


def enter(value):
    return dict(op="input", value=value)


def change(**changes):
    return dict(op="set", state=changes)


PULSE, STOP = dict(op="pulse"), dict(op="stop")


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def ui_slot(slot):
    """The interface slot that names a table slot (`slot > 50 ? slot - 1 : slot`)."""
    return slot + 1 if slot >= 50 else slot


def requests():
    ps, ss = pouches(), scrolls()
    lists = {str(p["pouch"]): "Needs: " + p["name"] for p in ps[:20]}

    def state(**changes):
        base = dict(static=99, level=99, held={}, object=OBELISK, cs2=lists, examine={})
        base.update(changes)
        return base

    cases = [dict(state=state(), ops=[dict(op="registrations"), dict(op="tables")])]

    # The obelisk's options and the use-with handler.
    for static, level in [(99, 99), (99, 1), (50, 60), (1, 0), (40, 39)]:
        cases.append(dict(state=state(static=static, level=level),
                          ops=[option("renew-points"), option("renew-points"), option("infuse-pouch"), option("Infuse-pouch"), option("pray")]))
    for used in [12047, 12790, 1]:
        cases.append(dict(state=state(), ops=[dict(op="use", used=used, **{"with": 28731})]))

    # Every opcode on both interfaces and around the slots, with the switch buttons.
    everything = held(*[i for p in ps for i in p["items"]], *[(i, 1) for s in ss for i in s["items"]])
    for component in [POUCH, SCROLL, 168, 1]:
        for opcode in OPCODES:
            for slot in [-1, 0, 3, 49, 50, 51, 52, 77, 78, 79, 100]:
                cases.append(dict(state=state(held=everything), ops=[button(component, opcode, slot), enter(1), PULSE, PULSE, STOP]))
        for id in [17, 18, 16, 19]:
            cases.append(dict(state=state(), ops=[button(component, ONE, 0, id), button(component, X, 3, id)]))
    cases.append(dict(state=state(examine={"12425": "A scroll.", "12445": "Another."}),
                      ops=[button(168, 0, 0), button(168, 0, 1), button(168, 0, 2), button(168, 0, 51), button(168, 0, 100)]))

    # Each pouch and scroll: made, below its level, without one item, without everything.
    for rows, component in [(ps, POUCH), (ss, SCROLL)]:
        for row in rows:
            items = row["items"] if component == POUCH else [(i, 1) for i in row["items"]]
            full = held(*[(i, a * 2) for i, a in items])
            at = ui_slot(row["slot"])
            for level in [row["level"], row["level"] - 1]:
                cases.append(dict(state=state(static=level, held=full), ops=[button(component, ONE, at), PULSE, PULSE, PULSE, STOP]))
            cases.append(dict(state=state(held=held(*items[1:])), ops=[button(component, ONE, at), PULSE]))
            cases.append(dict(state=state(held={}), ops=[button(component, ALL, at), PULSE]))

    # Amounts against what is held.
    wolf, howl = ps[0], ss[0]
    for sets in [0, 1, 3, 5, 12, 30]:
        for opcode in [ONE, FIVE, TEN, ALL]:
            cases.append(dict(state=state(held=held(*[(i, a * sets) for i, a in wolf["items"]])),
                              ops=[button(POUCH, opcode, 0), PULSE, PULSE, PULSE, STOP]))
            cases.append(dict(state=state(held=held((howl["items"][0], sets))), ops=[button(SCROLL, opcode, 0), PULSE, PULSE, STOP]))
    # Uneven holdings: the shards run out first, then the charm.
    for items in [[(12158, 5), (12155, 5), (2859, 5), (12183, 20)], [(12158, 2), (12155, 9), (2859, 9), (12183, 99)]]:
        cases.append(dict(state=state(held=held(*items)), ops=[button(POUCH, FIVE, 0), PULSE, PULSE, STOP]))

    stocked = held(*[(i, a * 4) for i, a in wolf["items"]], (howl["items"][0], 4))
    for value in [0, -1, 1, 3, 28, "2", "abc", ""]:
        for component in [POUCH, SCROLL]:
            cases.append(dict(state=state(held=stocked), ops=[button(component, X, 0), enter(value), PULSE, PULSE, PULSE, STOP]))
    cases.append(dict(state=state(held=stocked), ops=[enter(3), PULSE, STOP]))
    cases.append(dict(state=state(held=stocked), ops=[button(POUCH, X, 0), change(static=0), enter(2), PULSE, STOP]))
    cases.append(dict(state=state(held=stocked), ops=[button(POUCH, X, 100), enter(2), PULSE]))

    # The object at 2209, 5344: missing, or another id.
    for obj in [None, 28670]:
        cases.append(dict(state=state(held=stocked, object=obj), ops=[button(POUCH, FIVE, 0), PULSE, PULSE, STOP]))
        cases.append(dict(state=state(held={}, object=obj), ops=[button(POUCH, ONE, 0), PULSE, STOP]))

    # The world changes under a running pulse.
    for changes in [dict(held={}), dict(static=1), dict(held=held((12158, 1))), dict(level=1)]:
        cases.append(dict(state=state(held=stocked), ops=[button(POUCH, TEN, 0), PULSE, change(**changes), PULSE, PULSE, STOP]))

    # List: the mapping, a missing key, a null mapping, a null map.
    for cs2 in [lists, {}, None, False]:
        cases.append(dict(state=state(cs2=cs2), ops=[button(POUCH, LIST, s) for s in [0, 1, 51, 100]] + [button(SCROLL, LIST, 3)]))
    # BurdenInterfacePlugin: the familiar, every opcode on both grids and around the slots, Withdraw-all, Store-X / Withdraw-X.
    inventory = [[12158, 2], None, [995, 1000], [12158, 3]] + [None] * 24
    beast = [[1511, 1], [995, 50], None]
    def bob(**changes):
        return state(**dict(dict(familiar="burden", inventory=inventory, beast=beast), **changes))
    for familiar in [None, "plain"]:
        cases.append(dict(state=state(familiar=familiar, inventory=inventory, beast=beast),
                          ops=[burden(665, ONE, 0), burden(671, ONE, 0, 29), burden(671, 168, 0)]))
    for component in [665, 671, 669, 1]:
        for opcode in OPCODES:
            for id in [0, 29, 28]:
                for slot in [-1, 0, 1, 2, 3, 27, 28, 65535]:
                    cases.append(dict(state=bob(examine={"12158": "A pouch.", "995": "Lovely money!"}),
                                      ops=[burden(component, opcode, slot, id), enter(4)]))
    for value in [0, -3, 7, 2147483647, "5", ""]:
        for component in [665, 671]:
            cases.append(dict(state=bob(), ops=[burden(component, X, 0), enter(value), enter(1)]))
    cases.append(dict(state=bob(), ops=[burden(665, X, 0), change(familiar=None), enter(2)]))
    cases.append(dict(state=bob(), ops=[button(POUCH, X, 0), burden(665, X, 2), enter(9)]))
    cases.append(dict(state=bob(beast=[]), ops=[burden(671, ONE, 0), burden(671, ONE, 0, 29), burden(671, 199, 0, 29)]))
    # SummoningTrainingRoom: the trapdoor (28675 open, 28676 close and climb-down), the cellar ladders (28653 down,
    # 28714 climb), the stairs up to the wolpertinger (28572) and the dead body (28586), at every quest stage band.
    def room(option, id, x=2927, y=3444, z=0):
        return dict(op="room", option=option, id=id, x=x, y=y, z=z)
    trapdoor = [room("open", 28675), room("close", 28676), room("open", 28675), room("climb-down", 28676)]
    for stage in [0, 10, 39, 40, 41, 50, 99, 100]:
        for extra in [{}, dict(held={"12528": 1}), dict(attrs={"has-key": True})]:
            cases.append(dict(state=state(stage=stage, **extra), ops=trapdoor))
    cases.append(dict(state=state(stage=40, held={"12528": 1}), ops=[room("climb-down", 28676, x=2926), room("climb-down", 28675),
                                                                    room("climb", 28714, x=2209, y=5349), room("climb", 28714),
                                                                    room("pray", 28675)]))
    for stage in [0, 10, 20, 30, 40, 50, 60, 99, 100]:
        for extra in [{}, dict(familiar="plain"), dict(held={"12047": 1, "12425": 3}), dict(held={"12047": 1}),
                      dict(held={"12425": 1}, inCutscene=True), dict(held={"12047": 1, "12425": 1}, inCutscene=True)]:
            cases.append(dict(state=state(stage=stage, **extra), ops=[room("climb-up", 28572), room("climb-down", 28653),
                                                                     room("search", 28586)]))
    cases.append(dict(state=state(stage=50, held={"12047": 1, "12425": 1}, activityStarts=False), ops=[room("climb-up", 28572)]))
    for extra in [{}, dict(held={"2859": 2}), dict(held={"2859": 1}), dict(space=False), dict(attrs={"searched-body": True})]:
        cases.append(dict(state=state(stage=30, **extra), ops=[room("search", 28586), room("search", 28586)]))
    # FamiliarFeedPlugin and FamiliarItemOptionPlugin (the pet cases, last): their registrations (with a missing baby and
    # a missing grown definition), food on a pet, a familiar and another NPC, and "drop"/"release" on pet items.
    for missing in [[], [1555], [12522], [1561], [7771]]:
        cases.append(dict(state=state(missingDefs=missing), ops=[dict(op="petRegister")]))
    for with_ in ["pet", "familiar", "npc"]:
        for food in [321, 1927, 526, 995, -1]:
            cases.append(dict(state=state(), ops=[{"op": "feed", "with": with_, "food": food}]))
    for id in [1555, 1561, 7771, 7772, 12522, 995]:
        for opt in ["drop", "release", "Release", "examine"]:
            for holding in [{}, {str(id): 1}]:
                cases.append(dict(state=state(held=holding), ops=[dict(op="petOption", id=id, amount=1, option=opt)]))
    cases.append(dict(state=state(held={"1555": 1}), ops=[dict(op="petOption", id=1555, amount=2, option="release"),
                                                         dict(op="petOption", id=1555, amount=1, option="release"),
                                                         dict(op="petOption", id=1555, amount=1, option="release")]))
    cases += incubator_cases()
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


def incubator_eggs():
    source = (MAIN / "pet/IncubatorEgg.java").read_bytes().replace(b"\r", b"").decode("utf-8")
    rows = re.findall(r"^\s*([A-Z_]+)\(new Item\((\d+)\), (\d+), (\d+), new Item\((\d+)\)\)[,;]\s*$", source, re.M)
    if len(rows) != 11:
        raise RuntimeError("IncubatorEgg differs from the 11 constants this corpus expects")
    return [dict(name=n, egg=int(e), level=int(l), time=int(t), product=int(p)) for n, e, l, t, p in rows]


def incubator_cases():
    """IncubatorHandler, IncubatorTimer and IncubatorEgg (appended last, so the earlier cases keep their ids)."""
    eggs = incubator_eggs()
    TAVERLEY, YANILLE, ELSEWHERE = [2930, 3450, 0], [2600, 3100, 0], [3200, 3200, 0]
    names = {str(e["product"]): e["name"].replace("_", " ").capitalize() for e in eggs}
    def state(**changes):
        base = dict(held={}, loc=TAVERLEY, now=1000000, free=28, names=names)
        base.update(changes)
        return base
    def use(egg, amount=1, with_=28550):
        return {"op": "incUse", "egg": egg, "amount": amount, "with": with_}
    def opt(option, id=28550):
        return dict(op="incOption", option=option, id=id)
    def at(region):
        return dict(op="incEgg", region=region)
    def set_(**state):
        return dict(op="set", state=state)
    SAVE, RUN = dict(op="incSave"), dict(op="incRun")
    cases = []
    ids = [e["egg"] for e in eggs] + [e["product"] for e in eggs] + [0, -1, 995, 12482]
    cases.append(dict(state=state(), ops=[dict(op="incTables", ids=ids), dict(op="incRegister")]
                      + [dict(op="incVarbit", region=r) for r in [11573, 10288, 0, -1, 12850, 11574]]))
    # Each egg through its whole life in Taverley: in, refused twice, inspected, run before and after it is done,
    # taken out (with and without room), and the empty timer's run.
    for e in eggs:
        done = 1000000 + e["time"] * 100 * 600 // 1000 * 1000
        cases.append(dict(state=state(held={str(e["egg"]): 1}), ops=[
            opt("inspect"), opt("take-egg"), use(e["egg"]), at(11573), use(e["egg"]), opt("inspect"), opt("take-egg"),
            SAVE, RUN, set_(now=done), RUN, set_(now=done + 1), RUN, RUN, opt("inspect"), set_(free=0), opt("take-egg"),
            set_(free=1), opt("take-egg"), at(11573), opt("take-egg"), SAVE, RUN]))
    # Where the egg goes: Yanille, elsewhere (varbit -1); other incubator ids; nothing held; too many; not an egg.
    for loc in [YANILLE, ELSEWHERE]:
        for with_ in [28550, 28352, 28359]:
            cases.append(dict(state=state(loc=loc, held={"12483": 1}), ops=[use(12483, 1, with_), opt("inspect", with_), SAVE]))
    for held, egg, amount in [({}, 12483, 1), ({"12483": 1}, 12483, 2), ({"995": 5}, 995, 1), ({"12483": 3}, 12483, 3)]:
        cases.append(dict(state=state(held=held), ops=[use(egg, amount), at(11573), SAVE]))
    # Two incubators, a third region, and a refused addItem.
    cases.append(dict(state=state(held={"12483": 1, "11964": 1, "5077": 1}), ops=[
        use(12483), set_(loc=YANILLE), use(11964), set_(loc=ELSEWHERE), use(5077), SAVE, dict(op="incOnRegister"),
        set_(now=99999999), RUN, RUN, set_(loc=TAVERLEY, adds=False), opt("take-egg"), opt("inspect"), SAVE,
        set_(loc=YANILLE, adds=True), opt("take-egg"), SAVE, RUN]))
    # The names: a vowel, an h before and not before an e, one letter, upper case, no name and an empty one.
    for name in ["Owl", "hatchling", "Hen", "h", "H", "ULU", "x", None, ""]:
        changed = dict(names)
        if name is None:
            del changed["12481"]
        else:
            changed["12481"] = name
        cases.append(dict(state=state(held={"12483": 1}, names=changed), ops=[
            use(12483), opt("inspect"), set_(now=99999999), RUN, opt("take-egg")]))
    # The companion: registerEgg over a running timer and in place of an egg, removeEgg, getEggFor; the HashMap's order
    # (buckets, the spread of high bits, growth past 12 entries); the run and onRegister of an NPC.
    regions = [11573, 10288, 0, 16, 32, 5, 65536 + 5, 131072, -1, 12850, 48, 64, 80, 96, 1 << 20, 7, 23]
    ops = [dict(op="incRegisterEgg", region=r, egg=i % 11) for i, r in enumerate(regions)]
    ops += [SAVE, dict(op="incOnRegister"), dict(op="incRemoveEgg", region=16), dict(op="incRemoveEgg", region=16),
            dict(op="incRegisterEgg", region=16, egg=3), dict(op="incRegisterEgg", region=0, egg=10), SAVE, at(0), at(99),
            set_(now=10**12), RUN, SAVE, dict(op="incRun", npc=True), dict(op="incOnRegister", npc=True)]
    cases.append(dict(state=state(), ops=ops))
    cases.append(dict(state=state(), ops=[dict(op="incRemoveEgg", region=11573), at(11573), dict(op="incRegisterEgg", region=11573, egg=0),
                                          dict(op="incRegisterEgg", region=11573, egg=1), at(11573), dict(op="incRemoveEgg", region=11573),
                                          dict(op="incRemoveEgg", region=11573), RUN, dict(op="incClear"), RUN, SAVE]))
    # parse: saved roots (strings and booleans as save writes them), numbers, the boolean's spellings, repeats, and
    # every failure (with what was parsed before it kept).
    def parse(eggs_):
        return dict(op="incParse", root={"eggs": eggs_} if eggs_ is not ... else {})
    good = [["11573", "0", "1000001", False], ["10288", "10", "5", True]]
    rows = [
        good, [], ..., [[11573, 3, 2000000, "true"]], [["11573", "3", "2000000", "TRUE"]], [["11573", "3", "2000000", "yes"]],
        [["11573", "3", "2000000", None]], [["11573", "1", "5", False], ["11573", "2", "6", True]],
        [["11573", "0", "1", False], None], [["11573", "0", "1", False], 5], [["11573", "0", "1"]], [["abc", "0", "1", False]],
        [["11573", "11", "1", False]], [["11573", "-1", "1", False]], [["11573", "0", "x", False]], [[1.5, "0", "1", False]],
        [[None, "0", "1", False]], [["11573", "0", "9223372036854775807", False]], [["+11573", "0", "-5", False]],
        [["11573", "0", "1", False, "extra"]], [[]],
    ]
    for row in rows:
        cases.append(dict(state=state(), ops=[parse(row), SAVE, dict(op="incOnRegister"), RUN, at(11573), at(10288)]))
    for root in [{"eggs": "none"}, {"eggs": None}, {"eggs": {"a": 1}}]:
        cases.append(dict(state=state(), ops=[dict(op="incParse", root=root), SAVE, RUN]))
    # The boundary of isDone (endTime < now) after a parse.
    for now in [999, 1000, 1001]:
        cases.append(dict(state=state(now=now), ops=[parse([["11573", "4", "1000", False]]), RUN, opt("inspect"), RUN]))
    return cases
