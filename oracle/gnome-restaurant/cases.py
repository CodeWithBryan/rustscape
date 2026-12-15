"""Designed Gnome Restaurant corpus: every class's registration, each use-with handler with every registered node and
allowed item (and one it does not allow), the cook pulses (with the raw item gone mid-way), the four interfaces' set-up
and every button (made, low level, no spice, missing ingredients), the item options (prepare, mix-cocktail,
add-ingreds, pour, the delivery box and the reward token), GCCompletionDialogue for every job (delivered, not held,
no item, the points' token and charges), the activation dialogue and its delivery pulse, AluftGianneSnrDialogue at
every tutorial stage with getJob (box, bank, an existing job, the random job loop) and GnomeRestaurantPulse's timer,
AluftGianneJrDialogue and BlurberryDialogue."""

COOKING = 7
COOKERS = ["battas.GnomeBattaCooker", "bowls.GnomeBowlCooker", "cocktails.CocktailCooker", "crunchies.GnomeCrunchyCooker"]
CLASSES = [
    "content.minigame.gnomecooking.DeliveryBoxHandler",
    "content.minigame.gnomecooking.GCRewardTokenHandler",
    "content.minigame.gnomecooking.GCRewardTokenHandler$RewardTokenActivationDialogue",
] + ["content.minigame.gnomecooking." + c for c in [
    "battas.GnomeBattaCooker", "battas.GnomeBattaDishFiller", "battas.GnomeBattaGarnisher", "battas.GnomeBattaInterface",
    "battas.GnomeBattaPrepareHandler", "bowls.GnomeBowlCooker", "bowls.GnomeBowlGarnisher", "bowls.GnomeBowlInterface",
    "bowls.GnomeBowlPrepareHandler", "bowls.GnomebowlMouldFiller", "cocktails.CocktailCooker",
    "cocktails.CocktailFinisher", "cocktails.CocktailShakerHandler", "cocktails.GnomeCocktailInterface",
    "cocktails.PourMixerPlugin", "crunchies.GnomeCrunchyCooker", "crunchies.GnomeCrunchyGarnisher",
    "crunchies.GnomeCrunchyInterface", "crunchies.GnomeCrunchyPrepareHandler", "crunchies.GnomeCrunchyTrayFiller"]] + [
    "content.region.kandarin.gnomestronghold.dialogue." + c for c in
    ["AluftGianneJrDialogue", "AluftGianneSnrDialogue", "BlurberryDialogue"]]

RANGES = [17131, 2728]
# (with ids, type, allowed used ids) of each use-with class.
USES = {
    "GnomeBattaCooker": (RANGES, 2, [2250, 9478, 9480, 9482, 9483, 9485]),
    "GnomeBattaDishFiller": ([2164], 0, [2171]),
    "GnomeBattaGarnisher": ([2128, 2169], 0, [9479, 9481, 9484, 9486]),
    "GnomeBowlCooker": (RANGES, 2, [2178, 9558, 9559, 9561, 9563]),
    "GnomeBowlGarnisher": ([2128, 2130, 1975], 0, [9560, 9562, 9564]),
    "GnomebowlMouldFiller": ([2166], 0, [2171]),
    "CocktailCooker": (RANGES, 2, [9572, 9576]),
    "GnomeCrunchyCooker": (RANGES, 2, [9577, 9579, 9581, 9583, 2202]),
    "GnomeCrunchyGarnisher": ([1975, 2169, 2128], 0, [9578, 9580, 9582, 9584]),
    "GnomeCrunchyTrayFiller": ([2165], 0, [2171]),
}
# The ranges are shared by the four cookers: the last registered (the crunchy cooker) holds "use:range:2", so the
# other cookers are driven on their own registration (a case that defines only that class).
COOKER_CLASS = {"GnomeBattaCooker": CLASSES[3], "GnomeBowlCooker": CLASSES[8], "CocktailCooker": CLASSES[13],
                "GnomeCrunchyCooker": CLASSES[18]}

# (button, required items, level, spiced) of each interface's recipes.
BATTA = {3: ([(2128, 4), (2122, 1), (2110, 1), (2116, 1)], 25), 14: ([(2128, 1), (1985, 1), (2152, 1)], 26),
         25: ([(2162, 1), (1985, 1)], 27), 34: ([(1982, 2), (1985, 1), (2126, 1), (1957, 1), (1965, 1)], 28),
         47: ([(1982, 1), (1985, 1)], 29)}
BOWL = {3: ([(2162, 4), (1957, 2)], 30), 12: ([(1942, 2), (1957, 2)], 35),
        21: ([(2152, 4), (1985, 2), (2126, 1), (2128, 2)], 40), 34: ([(1973, 4), (2128, 1)], 42)}
CRUNCHY = {3: ([(2152, 2)], 10), 10: ([(2128, 2)], 12), 17: ([(2128, 1), (2162, 2)], 14), 26: ([(1973, 2)], 16)}
COCKTAIL = {3: ([(2015, 2), (2019, 1), (2120, 1), (2102, 1), (2108, 1)], 18), 16: ([(2015, 1), (2120, 3)], 20),
            23: ([(2114, 1), (2102, 1), (2108, 1)], 6), 32: ([(2114, 2), (2102, 1), (2108, 1)], 8),
            41: ([(2015, 1), (2019, 1), (2126, 1)], 32), 50: ([(2017, 1), (1973, 1), (2128, 1), (1927, 1)], 33),
            61: ([(2015, 1), (2021, 1), (2019, 1), (2102, 2), (2108, 1)], 37)}
INTERFACES = {434: (BATTA, 2249), 435: (BOWL, 2177), 437: (CRUNCHY, 2201), 436: (COCKTAIL, 2025)}
POUR = {9566: [(2116, 1), (2124, 1)], 9567: [(2124, 1), (2128, 1)], 9568: [(2106, 1)],
        9569: [(2122, 1), (2116, 1), (2112, 1)], 9570: [(2104, 1), (2110, 1), (2128, 1), (2124, 1)], 9571: [], 9574: []}

JOBS = [("CPT_ERRDO", "EASY", 3811), ("DALILAH", "EASY", 4588), ("GULLUCK", "EASY", 602), ("ROMETTI", "EASY", 601),
        ("NARNODE", "EASY", 670), ("MEEGLE", "EASY", 4597), ("PERRDUR", "EASY", 4587), ("SARBLE", "EASY", 4599),
        ("GIMLEWAP", "HARD", 4580), ("BLEEMADGE", "HARD", 3810), ("DALBUR", "HARD", 3809), ("BOLREN", "HARD", 469),
        ("SCHEPBUR", "HARD", 3817), ("IMBLEWYN", "HARD", 4586), ("ONGLEWIP", "HARD", 4585)]
EASY_TIPS = [(995, 50, 100), (995, 23, 76), (995, 10, 250)]
HARD_TIPS = [(9472, 1, 1), (9469, 5, 5), (1621, 3, 5), (1623, 6, 10), (561, 10, 15), (9381, 1, 3), (7937, 97, 97)]
FOOD = {2277: "Fruit batta", 2255: "Toad batta", 2259: "Cheese+tom batta", 2253: "Worm batta",
        2281: "Vegetable batta", 2185: "Chocolate bomb", 2195: "Veg ball", 2187: "Tangled toad's legs",
        2191: "Worm hole", 2217: "Toad crunchies", 2205: "Worm crunchies", 2209: "Chocchip crunchies",
        2213: "Spicy crunchies", 9514: "Fruit blast", 2092: "Drunk dragon", 2074: "Choc saturday",
        9510: "Short green guy", 9520: "Blurberry special", 9512: "Pineapple punch", 9508: "Wizard blizzard",
        0: "Dwarf remains"}
NPCS = {3811: "Captain Errdo", 4588: "Dalilah", 602: "Gulluck", 601: "Rometti", 670: "King Narnode Shareen",
        4597: "Meegle", 4587: "Perrdur", 4599: "Sarble", 4580: "Gimlewap", 3810: "Bleemadge", 3809: "Dalbur",
        469: "Bolren", 3817: "Schepbur", 4586: "Imblewyn", 4585: "Onglewip"}

ORDINAL = "gnome_cooking:job:job_ordinal"
NEEDED = "gnome_cooking:job:needed_item"
POINTS = "gnome_cooking:job:points"
REDEEM = "gnome_cooking:job:redeemable_food"
PROG = "gnome_cooking:gnome-cooking:tutorial:stage"
FIN = "gnome_cooking:gnome-cooking:tutorial:complete"


def player(**changes):
    base = dict(inventory={}, bank={}, levels={str(COOKING): 99}, freeSlots=28, attributes={})
    base.update(changes)
    return base


def inv(*items):
    out = {}
    for id, amount in items:
        out[str(id)] = out.get(str(id), 0) + amount
    return out


def state(players=None, **changes):
    base = dict(players=players or [player()], draws=[], kdraws=[], tips=[], now=1000000,
                itemNames={str(k): v for k, v in FOOD.items()}, npcNames={str(k): v for k, v in NPCS.items()})
    base.update(changes)
    return base


SETUP = dict(op="setup")


def define(c):
    return dict(op="define", **{"class": c})


def use(used, with_, type=0, who=0):
    return dict(op="use", player=who, type=type, used=list(used), **{"with": list(with_)})


def option(item, opt, who=0):
    return dict(op="option", player=who, item=list(item), option=opt)


def button(component, b, who=0):
    return dict(op="button", player=who, component=component, button=b)


def open_(key, who=0):
    return dict(op="open", player=who, key=key)


def dialogue(b=1, who=0):
    return dict(op="dialogue", player=who, button=b)


def pulses(n):
    return [dict(op="pulses")] * n


def set_player(who=0, **values):
    return dict(op="set", player=who, state=values)


def set_world(**values):
    return dict(op="set", state=values)


def attr(key, value, who=0):
    return dict(op="attr", player=who, key=key, value=value)


def file_(job, who=0, stage=0):
    return dict(op="file", player=who, job=job, stage=stage)


def requests():
    cases = []

    def case(name, ops, st=None):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=st or state(), ops=ops))

    # The class scan's registrations, class by class, then all.
    for c in CLASSES:
        case(f"define-{c.rsplit('.', 1)[1]}", [define(c)])
    case("define-all", [define(c) for c in CLASSES])

    # The use-with handlers: every registered node with every allowed item (held) and one it does not allow.
    for name, (withs, type, allowed) in USES.items():
        setup = [define(COOKER_CLASS[name])] if name in COOKER_CLASS else [SETUP]
        for w in withs:
            for used in allowed + [1]:
                held = inv((used, 1), (w, 1)) if type == 0 else inv((used, 1))
                ops = setup + [use((used, 1), (w, 1), type)]
                if type == 2:
                    ops += pulses(4)
                case(f"use-{name}-{w}-{used}", ops, state([player(inventory=held)]))
        if type == 2:
            # The raw item gone before the pulse's last step; and the item never held.
            for used in allowed:
                case(f"use-{name}-gone-{used}", setup + [use((used, 1), (withs[0], 1), 2)] + pulses(2)
                     + [set_player(inventory={})] + pulses(2), state([player(inventory=inv((used, 1)))]))
            case(f"use-{name}-full", setup + [use((allowed[0], 1), (withs[0], 1), 2)] + pulses(4),
                 state([player(inventory=inv((allowed[0], 1)), full=True)]))
    # The chocolate bomb's extra cream and dust.
    for w in (2130, 1975):
        for held in ([(2130, 2), (1975, 1)], [(2130, 3), (1975, 2)], [(2130, 1), (1975, 1)], [(2130, 2)], []):
            case(f"use-bomb-{w}-{len(held)}", [SETUP, use((9560, 1), (w, 1))],
                 state([player(inventory=inv((9560, 1), *held))]))
    case("use-unregistered", [SETUP, use((2171, 1), (1, 1)), use((2250, 1), (17132, 1), 2)])
    case("use-before-setup", [use((2171, 1), (2164, 1))])

    # The interfaces: their set-up and every button.
    for comp, (recipes, half) in INTERFACES.items():
        case(f"iface-open-{comp}", [SETUP, dict(op="componentOpen", player=0, component=comp)])
        for b, (req, level) in recipes.items():
            full = list(req) + [(half, 1), (2169, 1)]
            case(f"iface-{comp}-{b}-made", [SETUP, button(comp, b)], state([player(inventory=inv(*full))]))
            case(f"iface-{comp}-{b}-level", [SETUP, button(comp, b)],
                 state([player(inventory=inv(*full), levels={str(COOKING): level - 1})]))
            case(f"iface-{comp}-{b}-exact", [SETUP, button(comp, b)],
                 state([player(inventory=inv(*full), levels={str(COOKING): level})]))
            case(f"iface-{comp}-{b}-nospice", [SETUP, button(comp, b)],
                 state([player(inventory=inv(*(list(req) + [(half, 1)])))]))
            case(f"iface-{comp}-{b}-missing", [SETUP, button(comp, b)],
                 state([player(inventory=inv(*(full[1:])))]))
            case(f"iface-{comp}-{b}-nohalf", [SETUP, button(comp, b)],
                 state([player(inventory=inv(*(list(req) + [(2169, 1)])))]))
        case(f"iface-{comp}-other", [SETUP, button(comp, 1), button(comp, 99)])
        case(f"iface-{comp}-lowspice", [SETUP, button(comp, list(recipes)[0])],
             state([player(levels={str(COOKING): 1})]))

    # The item options.
    for item in (2249, 2177, 2201):
        case(f"prepare-{item}", [SETUP, option((item, 1), "prepare")])
    case("mix-cocktail", [SETUP, option((2025, 1), "mix-cocktail")])
    case("option-unregistered", [SETUP, option((2025, 1), "prepare"), option((1, 1), "check")])
    for unf, req in ((9573, [(1975, 1), (2130, 1)]), (9575, [(2116, 1), (2130, 1)])):
        case(f"finish-{unf}", [SETUP, option((unf, 1), "add-ingreds")], state([player(inventory=inv((unf, 1), *req))]))
        case(f"finish-{unf}-missing", [SETUP, option((unf, 1), "add-ingreds")],
             state([player(inventory=inv((unf, 1), req[0]))]))
    for mix, req in POUR.items():
        case(f"pour-{mix}", [SETUP, option((mix, 1), "pour")],
             state([player(inventory=inv((mix, 1), (2026, 1), *req))]))
        case(f"pour-{mix}-noglass", [SETUP, option((mix, 1), "pour")], state([player(inventory=inv((mix, 1), *req))]))
        if req:
            case(f"pour-{mix}-nogarnish", [SETUP, option((mix, 1), "pour")],
                 state([player(inventory=inv((mix, 1), (2026, 1), *req[1:]))]))
    # The delivery box.
    case("box-nojob", [SETUP, option((9477, 1), "check")])
    for n, (job, level, npc) in enumerate(JOBS):
        case(f"box-{job}", [SETUP, option((9477, 1), "check")],
             state([player(attributes={ORDINAL: n, NEEDED: ["item", list(FOOD)[n], 1]})]))
    case("box-noitem", [SETUP, option((9477, 1), "check")], state([player(attributes={ORDINAL: 3})]))
    case("box-badjob", [SETUP, option((9477, 1), "check")], state([player(attributes={ORDINAL: 15})]))
    case("box-negjob", [SETUP, option((9477, 1), "check")], state([player(attributes={ORDINAL: -2})]))
    case("box-wrongtype", [SETUP, option((9477, 1), "check")], state([player(attributes={ORDINAL: True})]))
    # The reward token.
    for charges in (0, 1, 7):
        case(f"token-check-{charges}", [SETUP, option((9474, 1), "check")],
             state([player(attributes={REDEEM: charges} if charges else {})]))
    case("token-other", [SETUP, option((9474, 1), "drop")])
    for b, amount in ((1, 1), (2, 5), (3, 10)):
        kd = list(range(amount))
        case(f"token-activate-{amount}", [SETUP, option((9474, 1), "activate"), dialogue(b)] + pulses(31)
             + [dialogue(1)], state([player(attributes={REDEEM: 10})], kdraws=kd, draws=[amount + 1]))
        case(f"token-few-{amount}", [SETUP, option((9474, 1), "activate"), dialogue(b)],
             state([player(attributes={REDEEM: amount - 1})]))
        case(f"token-space-{amount}", [SETUP, option((9474, 1), "activate"), dialogue(b)],
             state([player(attributes={REDEEM: 10}, freeSlots=amount - 1)]))
    case("token-activate-other", [SETUP, option((9474, 1), "activate"), dialogue(4), dialogue(1)],
         state([player(attributes={REDEEM: 10})]))
    case("token-activate-14", [SETUP, open_(939382893), dialogue(1)] + pulses(31),
         state([player(attributes={REDEEM: 3})], kdraws=[12], draws=[14]))
    case("token-activate-full", [SETUP, open_(939382893), dialogue(2)] + pulses(16),
         state([player(attributes={REDEEM: 5}, full=True)], kdraws=[0, 1, 2, 3, 4], draws=[0]))

    # GCCompletionDialogue: every job delivered, then the ways it is not.
    for n, (job, level, npc) in enumerate(JOBS):
        food = list(FOOD)[n % 20]
        if level == "EASY":
            tip, draws = EASY_TIPS[n % 3], [n]
        else:
            tip = HARD_TIPS[n % len(HARD_TIPS)]
            draws = [1] if tip[1] != tip[2] else []
        case(f"deliver-{job}", [file_(job)],
             state([player(inventory=inv((food, 1)), attributes={ORDINAL: n, NEEDED: ["item", food, 1]})],
                   tips=[tip[0]], draws=draws))
        case(f"deliver-{job}-notheld", [file_(job)], state([player(attributes={ORDINAL: n, NEEDED: ["item", food, 1]})]))
    case("deliver-noitem", [file_("DALILAH")], state([player(inventory=inv((2255, 1)))]))
    case("deliver-wrongtype", [file_("DALILAH")], state([player(attributes={NEEDED: 5})]))
    case("deliver-stage", [file_("DALILAH", stage=1)])
    for points, redeem in ((6, None), (9, None), (21, None), (21, 4), (21, 10), (33, 9), (45, 11), (-3, None),
                           (True, None)):
        attrs = {ORDINAL: 0, NEEDED: ["item", 2255, 1], POINTS: points}
        if redeem is not None:
            attrs[REDEEM] = redeem
        case(f"deliver-points-{points}-{redeem}", [file_("CPT_ERRDO")],
             state([player(inventory=inv((2255, 1)), attributes=attrs)], tips=[995], draws=[3]))
    case("deliver-twice", [file_("GIMLEWAP"), file_("GIMLEWAP")],
         state([player(inventory=inv((2255, 2)), attributes={NEEDED: ["item", 2255, 1], POINTS: 9})],
               tips=[9472], draws=[]))
    case("deliver-amount", [file_("BOLREN")],
         state([player(inventory=inv((2255, 1)), attributes={NEEDED: ["item", 2255, 2]})]))

    # AluftGianneJrDialogue.
    case("jr-fresh", [SETUP, open_(4572), dialogue(), dialogue(), dialogue(), dialogue()])
    for prog in (0, 10, 22):
        case(f"jr-prog-{prog}", [SETUP, open_(4572), dialogue(), dialogue()],
             state([player(attributes={PROG: prog})]))
    case("jr-wrongtype", [SETUP, open_(4572)], state([player(attributes={PROG: True})]))

    # AluftGianneSnrDialogue: every tutorial stage.
    case("snr-stranger", [SETUP, open_(850), dialogue(), dialogue()])
    case("snr-start", [SETUP, open_(850)] + [dialogue()] * 8, state([player(attributes={PROG: 0})]))
    case("snr-start-nospace", [SETUP, open_(850)] + [dialogue()] * 8,
         state([player(attributes={PROG: 0}, space=False)]))
    case("snr-batta", [SETUP, open_(850)] + [dialogue()] * 7,
         state([player(attributes={PROG: 10}, inventory=inv((2255, 1)))]))
    case("snr-batta-missing", [SETUP, open_(850), dialogue(), dialogue(), dialogue()],
         state([player(attributes={PROG: 10})]))
    case("snr-crunchies", [SETUP, open_(850)] + [dialogue()] * 3, state([player(attributes={PROG: 13})]))
    case("snr-crunchies-nospace", [SETUP, open_(850)] + [dialogue()] * 3,
         state([player(attributes={PROG: 13}, space=False)]))
    case("snr-crunchies-done", [SETUP, open_(850)] + [dialogue()] * 7,
         state([player(attributes={PROG: 15}, inventory=inv((2217, 1)))]))
    case("snr-crunchies-missing", [SETUP, open_(850), dialogue(), dialogue()], state([player(attributes={PROG: 15})]))
    for prog in (18, 20, 22, 7, 301):
        case(f"snr-prog-{prog}", [SETUP, open_(850), dialogue(), dialogue(), dialogue()],
             state([player(attributes={PROG: prog})]))
    case("snr-wrongtype", [SETUP, open_(850)], state([player(attributes={FIN: 1})]))
    # getJob: hard and easy, the box held, banked or given, the random job loop.
    case("snr-job-hard", [SETUP, open_(850), dialogue(), dialogue(1), dialogue()],
         state([player(attributes={FIN: True, PROG: 22})], kdraws=[8, 13]))
    case("snr-job-easy-loop", [SETUP, open_(850), dialogue(), dialogue(2)],
         state([player(attributes={FIN: True}, inventory=inv((9477, 1)))], kdraws=[9, 14, 2, 19]))
    case("snr-job-hard-loop", [SETUP, open_(850), dialogue(), dialogue(1)],
         state([player(attributes={FIN: True}, bank=inv((9477, 1)))], kdraws=[0, 7, 4, 12, 0]))
    case("snr-job-other", [SETUP, open_(850), dialogue(), dialogue(3)], state([player(attributes={FIN: True})]))
    case("snr-job-have", [SETUP, open_(850), dialogue(), dialogue(2)],
         state([player(attributes={FIN: True, ORDINAL: 4})]))
    case("snr-job-full", [SETUP, open_(850), dialogue(), dialogue(2)],
         state([player(attributes={FIN: True}, full=True)], kdraws=[3, 5]))
    case("snr-job-badkdraw", [SETUP, open_(850), dialogue(), dialogue(2)],
         state([player(attributes={FIN: True})], kdraws=[3, 25]))
    # GnomeRestaurantPulse: its timer messages, the job done, the job run out.
    minute = 60000
    timer = [SETUP, open_(850), dialogue(), dialogue(2)]
    times = [0, 1, minute, minute + 1, 2 * minute + 5, 3 * minute + 5, 5 * minute + 59999, 6 * minute, 6 * minute + 1]
    ops = list(timer)
    for t in times:
        ops += [set_world(now=1000000 + t)] + pulses(1)
    case("snr-timer-easy", ops, state([player(attributes={FIN: True})], kdraws=[1, 0]))
    ops = list(timer[:3]) + [dialogue(1)]
    for t in [0, 2 * minute, 4 * minute, 10 * minute + 59999, 11 * minute]:
        ops += [set_world(now=1000000 + t)] + pulses(1)
    case("snr-timer-hard", ops, state([player(attributes={FIN: True})], kdraws=[10, 0]))
    case("snr-timer-done", timer + pulses(1) + [attr(ORDINAL, None)] + pulses(2) + [file_("CPT_ERRDO")],
         state([player(attributes={FIN: True})], kdraws=[0, 0]))
    case("snr-timer-delivered", timer + pulses(1) + [file_("CPT_ERRDO")] + pulses(2),
         state([player(attributes={FIN: True}, inventory=inv((2277, 1)))], kdraws=[0, 0], tips=[995], draws=[7]))
    case("snr-timer-past", timer + [set_world(now=1000000 - 3 * minute - 1)] + pulses(1),
         state([player(attributes={FIN: True})], kdraws=[0, 0]))

    # BlurberryDialogue.
    case("blurberry-start", [SETUP, open_(848)] + [dialogue()] * 8, state([player(attributes={PROG: 18})]))
    case("blurberry-start-nospace", [SETUP, open_(848)] + [dialogue()] * 8,
         state([player(attributes={PROG: 18}, space=False)]))
    case("blurberry-blast", [SETUP, open_(848)] + [dialogue()] * 6,
         state([player(attributes={PROG: 20}, inventory=inv((9514, 1)))]))
    case("blurberry-blast-missing", [SETUP, open_(848), dialogue(), dialogue()], state([player(attributes={PROG: 20})]))
    case("blurberry-22", [SETUP, open_(848), dialogue(), dialogue(), dialogue()], state([player(attributes={PROG: 22})]))
    case("blurberry-done", [SETUP, open_(848), dialogue(), dialogue()],
         state([player(attributes={PROG: 22, FIN: True})]))
    case("blurberry-18-done", [SETUP, open_(848), dialogue()], state([player(attributes={PROG: 18, FIN: True})]))
    for prog in (None, 10, 13):
        case(f"blurberry-stuck-{prog}", [SETUP, open_(848), dialogue(), dialogue()],
             state([player(attributes={} if prog is None else {PROG: prog})]))
    case("blurberry-wrongtype", [SETUP, open_(848)], state([player(attributes={PROG: True})]))
    case("dialogue-unregistered", [SETUP, open_(851), dialogue()])
    return cases


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
