"""Designed cooking recipe corpus. Recipe rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
MAIN = ROOT / "reference/server/Server/src/main/content/global/skill/cooking"
# Declared item-name inputs (the cache definitions are not loaded by the oracle).
NAMES = {"2307": "Bread dough", "1953": "Pastry dough", "2283": "Pizza base", "1863": "Pitta dough",
         "2130": "Pot of cream", "6697": "Pat of butter", "1985": "Cheese"}
COMPLETE = "/save:tutorial:complete"
BUCKET, MILK, WATER_BUCKET, POT, FLOUR, JUG, JUG_WATER, BOWL_WATER, BOWL = 1925, 1927, 1929, 1931, 1933, 1935, 1937, 1921, 1923
CREAM, BUTTER, CHEESE = 2130, 6697, 1985
UNFERMENTED, GRAPES = 1995, 1987
CHURNS = [10093, 10094, 25720, 34800, 35931]
STEW_OBJECTS = [114, 2728, 2729, 2730, 2731, 2859, 3039, 4172, 5275, 8750, 9682, 12102, 14919, 16893, 21792, 22154, 22713,
                22714, 24283, 24284, 25730, 33500, 34410, 34495, 34546, 34565, 36973, 37629]
PULSE, STOP, WORLD, GET_ALL = dict(op="pulse"), dict(op="stop"), dict(op="world"), dict(op="getAll", index=0)


def text(name):
    return (MAIN / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def rows(name, count, columns=3):
    ids = r", ".join([r"Items\.[A-Z0-9_]+?_(\d+)"] * columns)
    found = [tuple(int(x) for x in m[:columns + 1]) for m in re.findall(rf"^\s+[A-Z_0-9]+\({ids}, (\d+)", text(name), re.M)]
    if len(found) != count:
        raise RuntimeError(f"{name} differs from the {count} rows this corpus expects")
    return found


def state(**changes):
    s = dict(level=99, held={}, bank={}, room=28, free=28, slot=5, attributes={}, draws=[], names={})
    s.update(changes)
    return s


def held(*pairs):
    out = {}
    for id, amount in pairs:
        out[str(id)] = out.get(str(id), 0) + amount
    return out


def use(used, with_, **extra):
    return dict(op="use", used=used, **{"with": with_}, **extra)


def change(**changes):
    return dict(op="set", state=changes)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def simple_cases():
    out = []
    # CakeListener: every ingredient on the tin, the level, a missing ingredient, no room.
    full = ((1944, 1), (MILK, 1), (FLOUR, 1), (1887, 1))
    for ingredient in [1944, MILK, FLOUR]:
        for level in [40, 39]:
            out.append(dict(state=state(level=level, held=held(*full)), ops=[use(ingredient, 1887), use(1887, ingredient)]))
    for missing in range(4):
        out.append(dict(state=state(held=held(*[p for i, p in enumerate(full) if i != missing])), ops=[use(1944, 1887)]))
    out.append(dict(state=state(held=held(*full), room=1), ops=[use(MILK, 1887)]))
    # CoconutListener.
    for have in [[], [(5974, 1)], [(5974, 2), (2347, 1)]]:
        out.append(dict(state=state(held=held(*have)), ops=[use(5974, 2347), use(2347, 5974)]))
    for have in [[], [(5976, 1)], [(229, 1)], [(5976, 1), (229, 1)]]:
        for room in [28, 1, 0]:
            out.append(dict(state=state(held=held(*have), room=room), ops=[use(5976, 229)]))
    # NettleTeaListener: the slots of both nodes.
    for slots in [(3, 7), (-1, 0)]:
        out.append(dict(state=state(held=held((1980, 1), (4239, 1))), ops=[use(1980, 4239, usedSlot=slots[0], withSlot=slots[1]),
                                                                          use(4239, 1980, usedSlot=slots[1], withSlot=slots[0])]))
    # SaucyKebabListener.
    for kebab in [1971, 1883, 1885, 1884]:
        for have in [[(kebab, 1), (4610, 1)], [(kebab, 1)], [(4610, 1)]]:
            out.append(dict(state=state(held=held(*have)), ops=[use(kebab, 4610), use(4610, kebab)]))
    out.append(dict(state=state(held=held((1971, 1), (4610, 1)), room=0), ops=[use(1971, 4610)]))
    out.append(dict(state=state(held=held((1971, 2), (4610, 2))), ops=[use(1971, 4610, usedAmount=2), use(1971, 4610, withAmount=3)]))
    # SkeweredFoodListener: each meat at, under and over its level.
    for raw, level in [(9978, 11), (3226, 16), (9986, 21), (2876, 30)]:
        for lv in [level - 1, level, 99]:
            for have in [[(raw, 1), (7225, 1)], [(raw, 1)]]:
                out.append(dict(state=state(level=lv, held=held(*have)), ops=[use(raw, 7225), use(7225, raw)]))
    # TeaInteraction.
    for tea in [4239, 4242, 4245, 7730, 7733, 7736, 4240]:
        for have in [[(tea, 1), (MILK, 1)], [(tea, 1)]]:
            out.append(dict(state=state(held=held(*have)), ops=[use(tea, MILK), use(MILK, tea)]))
    for tea in [4239, 4240, 4456, 4242]:
        for level in [19, 20]:
            for have in [[(tea, 1), (1980, 1)], [(1980, 1)]]:
                out.append(dict(state=state(level=level, held=held(*have)), ops=[use(tea, 1980), use(1980, tea)]))
    for have in [[(BOWL_WATER, 1), (4241, 1)], [(4241, 1)]]:
        out.append(dict(state=state(held=held(*have)), ops=[use(BOWL_WATER, 4241), use(4241, BOWL_WATER)]))
    for tea in [4239, 4240, 4242]:
        for level in [19, 20]:
            out.append(dict(state=state(level=level, held=held((tea, 1), (4244, 1))), ops=[use(tea, 4244), use(4244, tea)]))
    for pot in [7702, 7714, 7726, 7700]:
        out.append(dict(state=state(held=held((pot, 1), (7738, 1))), ops=[use(pot, 7738), use(7738, pot)]))
    for pot in [7700, 7712, 7724]:
        for level in [19, 20]:
            out.append(dict(state=state(level=level, held=held((pot, 1), (7691, 1))), ops=[use(pot, 7691), use(7691, pot)]))
    for pot in [7692, 7694, 7696, 7698, 7704, 7706, 7708, 7710, 7716, 7718, 7720, 7722]:
        for cup in [7728, 7732, 7735]:
            out.append(dict(state=state(held=held((pot, 1), (cup, 1))), ops=[use(pot, cup), use(cup, pot)]))
    out.append(dict(state=state(held=held((7692, 1))), ops=[use(7692, 7728)]))
    # WatermelonSliceListener.
    for have in [[(5982, 1)], []]:
        out.append(dict(state=state(held=held(*have)), ops=[use(5982, 946), use(946, 5982)]))
    return out


def dough_cases():
    out = []
    flour = FLOUR
    for water in [WATER_BUCKET, BOWL_WATER, JUG_WATER]:
        stocked = held((water, 1), (flour, 1))
        # The tutorial path: the attribute unset, false, or of another type.
        for attributes in [{}, {COMPLETE: False}]:
            out.append(dict(state=state(held=stocked, attributes=attributes), ops=[use(water, flour, usedSlot=4, withSlot=9)]))
        # The dialogue: each button, at, under and over the level.
        for button in [1, 2, 3, 4]:
            for level in [1, 34, 35, 57, 58]:
                out.append(dict(state=state(level=level, held=stocked, attributes={COMPLETE: True}),
                                ops=[use(water, flour), dict(op="file", button=button), PULSE, PULSE]))
        out.append(dict(state=state(held=stocked, attributes={COMPLETE: True}), ops=[use(flour, water), dict(op="file", button=1), PULSE]))
    stocked = held((WATER_BUCKET, 1), (flour, 1))
    complete = {COMPLETE: True}
    # No room, a missing ingredient, buttons the four options do not have, a second handle.
    for changes in [dict(free=0), dict(free=1), dict(held=held((flour, 1))), dict(held=held((WATER_BUCKET, 1))), dict(room=0), dict(room=1)]:
        out.append(dict(state=state(**{**dict(held=stocked, attributes=complete), **changes}),
                        ops=[use(WATER_BUCKET, flour), dict(op="file", button=2), PULSE]))
    for button in [0, 5, -1]:
        out.append(dict(state=state(held=stocked, attributes=complete), ops=[use(WATER_BUCKET, flour), dict(op="file", button=button), PULSE]))
    out.append(dict(state=state(held=stocked, attributes=complete),
                    ops=[use(WATER_BUCKET, flour), dict(op="file", button=1), dict(op="file", button=2), PULSE, STOP, dict(op="file", button=3)]))
    return out


def mix_cases(used, with_, level, extra_with=1):
    """standardMix: one of each, the dialogue, amounts and the queued script."""
    out = []
    for amounts in [(1, extra_with), (0, extra_with), (1, 0), (2, extra_with), (1, extra_with * 2)]:
        for lv in sorted({level, max(level - 1, 0)}):
            out.append(dict(state=state(level=lv, held=held((used, amounts[0]), (with_, amounts[1]))), ops=[use(used, with_), use(with_, used)]))
    stocked = held((used, 4), (with_, 4 * extra_with + 1))
    for amount in [1, 3, 6]:
        ops = [use(used, with_), GET_ALL, dict(op="create", amount=amount, index=0)]
        ops += [dict(op="script", stage=stage) for stage in range(amount + 1)]
        out.append(dict(state=state(level=level, held=stocked), ops=ops))
    if level > 1:
        out.append(dict(state=state(level=level - 1, held=stocked), ops=[use(used, with_), dict(op="create", amount=2, index=0), dict(op="script", stage=0)]))
        out.append(dict(state=state(level=level, held=stocked), ops=[use(used, with_), dict(op="create", amount=3, index=0), dict(op="script", stage=0),
                                                                     change(level=level - 1), dict(op="script", stage=1)]))
    out.append(dict(state=state(level=level, held=stocked, room=1), ops=[use(used, with_), dict(op="create", amount=3, index=0)]
                    + [dict(op="script", stage=s) for s in range(3)]))
    return out


def recipe_cases():
    out = []
    pies = rows("recipe/PieListener.kt", 21)
    pizzas = rows("recipe/PizzaListener.kt", 7)
    stews = rows("recipe/StewListener.kt", 4)
    toppings = rows("recipe/ToppingListener.kt", 12)
    potatoes = rows("recipe/PotatoListener.kt", 5, 2)
    for base, added, product, level in pies + pizzas + stews:
        out += mix_cases(base, added, level)[:4]
        out.append(dict(state=state(level=level, held=held((base, 3), (added, 3))), ops=[use(base, added), GET_ALL, dict(op="create", amount=2, index=0),
                                                                                       dict(op="script", stage=0), dict(op="script", stage=1)]))
    out += mix_cases(pies[0][0], pies[0][1], pies[0][3])
    for base, added, product, level in toppings:
        for knife in [[], [(946, 1)]]:
            out.append(dict(state=state(level=level, held=held((base, 1), (added, 1), *knife)), ops=[use(base, added), use(added, base)]))
            out.append(dict(state=state(level=level, held=held((base, 2), (added, 2), *knife)),
                            ops=[use(base, added), dict(op="create", amount=2, index=0), dict(op="script", stage=0), dict(op="script", stage=1)]))
    for added, product, level in potatoes:
        out += mix_cases(added, 6703, level)[:4]
    out += mix_cases(6701, BUTTER, 39)
    out += mix_cases(1891, 1973, 50) + mix_cases(1891, 1975, 50)[:4]
    out += mix_cases(2001, 5970, 60, 3) + mix_cases(2001, 2007, 60)
    out += mix_cases(2337, 2339, 50) + mix_cases(2313, 1953, 1)
    # Containers returned by an ingredient (a bucket of water, compost, fried mushrooms) and the full inventory.
    for room in [28, 0]:
        out.append(dict(state=state(held=held((7166, 1), (WATER_BUCKET, 1)), room=room), ops=[use(7164, WATER_BUCKET), use(7164, 434)]))
        out.append(dict(state=state(held=held((7164, 1), (WATER_BUCKET, 1)), room=room), ops=[use(7164, WATER_BUCKET)]))
        out.append(dict(state=state(held=held((6032, 1), (2315, 1)), room=room), ops=[use(6032, 2315)]))
        out.append(dict(state=state(held=held((7082, 1), (7084, 1)), room=room), ops=[use(7082, 7084)]))
    # Registered pairs that are no row, and pairs keyed by two classes.
    strays = [(2142, 2315), (2315, 2142), (2142, BOWL_WATER), (BOWL_WATER, 2142), (2142, 2289), (2289, 2142), (7072, 2142), (2142, 7072),
              (1942, BOWL_WATER), (BOWL_WATER, 1942), (1951, 434), (434, 1951), (361, 1923), (1923, 361), (361, 5988), (5988, 361),
              (1955, 2315), (1955, 7214), (1985, 2285), (1985, 6703), (6703, 1985), (1982, 2283), (1982, 7078), (2001, 2142), (2142, 2001),
              (1944, 1923), (1944, 1887), (1923, 1944), (1957, 1923), (1957, 7172), (7172, 1957), (2876, 7225), (2876, 7204),
              (3226, 7204), (7204, 3226), (5982, 7212), (5982, 946), (1929, 1933), (1929, 7164), (1937, 1987), (1987, 1937), (0, 0)]
    for pair in strays:
        out.append(dict(state=state(held=held((pair[0], 2), (pair[1], 2), (946, 1))), ops=[use(*pair)]))
    return out


def wine_cases():
    out = []
    for level in [34, 35]:
        for have in [[(GRAPES, 1), (JUG_WATER, 1)], [(GRAPES, 1)], [(JUG_WATER, 1)]]:
            out.append(dict(state=state(level=level, held=held(*have)), ops=[use(GRAPES, JUG_WATER), use(JUG_WATER, GRAPES)]))
    # The world pulse: the ninth call ferments, by the draw, in the inventory, else the bank, else nowhere.
    for draw in [0, 1]:
        for where in [dict(held=held((GRAPES, 1), (JUG_WATER, 1))), dict(held=held((GRAPES, 1), (JUG_WATER, 1)), room=0, bank=held((UNFERMENTED, 1)))]:
            ops = [use(GRAPES, JUG_WATER)] + [WORLD] * 10
            out.append(dict(state=state(draws=[draw], **where), ops=ops))
        ops = [use(GRAPES, JUG_WATER)] + [WORLD] * 8 + [change(held={}), WORLD]
        out.append(dict(state=state(draws=[draw], held=held((GRAPES, 1), (JUG_WATER, 1))), ops=ops))
        ops = [use(GRAPES, JUG_WATER)] + [WORLD] * 8 + [change(held={}, bank=held((UNFERMENTED, 2))), WORLD]
        out.append(dict(state=state(draws=[draw], held=held((GRAPES, 1), (JUG_WATER, 1))), ops=ops))
    return out


def chocolate_cases():
    out = []
    for bars in [0, 1, 3]:
        ops = [dict(op="handler", used=946, **{"with": 1973}, type=0)] + [PULSE] * (bars + 2)
        out.append(dict(state=state(held=held((1973, bars))), ops=ops))
    out.append(dict(state=state(held=held((1973, 2)), room=0), ops=[dict(op="handler", used=946, **{"with": 1973}, type=0), PULSE, PULSE, STOP]))
    # The knife on other items and the bar on the knife: no handler.
    out.append(dict(state=state(), ops=[dict(op="handler", used=946, **{"with": 1975}, type=0), dict(op="handler", used=1973, **{"with": 946}, type=0)]))
    return out


def stew_cases():
    out = [dict(state=state(), ops=[dict(op="handler", used=2001, **{"with": obj}, type=2) for obj in STEW_OBJECTS + [2732, 0]])]
    out.append(dict(state=state(), ops=[dict(op="handler", used=2003, **{"with": 3039}, type=2), dict(op="handler", used=2001, **{"with": 3039}, type=0)]))
    return out


def dairy_cases():
    out = []
    for churn in CHURNS + [10095]:
        for have in [[], [(MILK, 1)], [(CREAM, 1)], [(BUTTER, 1)]]:
            out.append(dict(state=state(held=held(*have)), ops=[dict(op="option", id=churn, option="churn")]))
    out.append(dict(state=state(held=held((MILK, 1))), ops=[dict(op="option", id=10093, option="use")]))
    # Every button of the chatbox, by what is held and the level.
    for button in range(2, 14):
        for have in [[(MILK, 12)], [(CREAM, 3)], [(BUTTER, 2)], [(MILK, 1), (CREAM, 1), (BUTTER, 1)], []]:
            for level in [99, 20]:
                ops = [dict(op="option", id=10093, option="churn"), dict(op="plugin", interface=74, button=button)] + [PULSE] * 3
                out.append(dict(state=state(level=level, held=held(*have)), ops=ops))
    for level in [20, 21, 37, 38, 47, 48]:
        for button in [6, 9, 12]:
            out.append(dict(state=state(level=level, held=held((MILK, 2))), ops=[dict(op="option", id=10093, option="churn"),
                                                                              dict(op="plugin", interface=74, button=button), PULSE, PULSE]))
    # Ten wanted, fewer held; no room for the bucket; a level lost and the milk gone while it runs.
    for changes in [dict(), dict(room=0), dict(room=1)]:
        ops = [dict(op="option", id=10093, option="churn"), dict(op="plugin", interface=74, button=4)] + [PULSE] * 5 + [STOP]
        out.append(dict(state=state(**{**dict(held=held((MILK, 4))), **changes}), ops=ops))
    for changes in [dict(level=1), dict(held={}), dict(held=held((CREAM, 3)))]:
        ops = [dict(op="option", id=10093, option="churn"), dict(op="plugin", interface=74, button=7), PULSE, change(**changes), PULSE, PULSE]
        out.append(dict(state=state(held=held((MILK, 5))), ops=ops))
    # The product's name: a/an, missing.
    for name in [None, "Apple butter", "UNDERCHEESE", ""]:
        out.append(dict(state=state(held=held((MILK, 1)), names={"6697": name}), ops=[dict(op="option", id=10093, option="churn"),
                                                                                     dict(op="plugin", interface=74, button=9), PULSE]))
    return out


def requests():
    cases = [dict(state=state(), ops=[dict(op="registrations")])]
    cases += simple_cases()
    cases += dough_cases()
    cases += recipe_cases()
    cases += wine_cases()
    cases += chocolate_cases()
    cases += stew_cases()
    cases += dairy_cases()
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
