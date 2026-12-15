"""Designed pyre site corpus: each case a declared state and a list of operations."""

SITE = 25286
CHEWED, MANGLED = 11338, 11337
TINDERBOX = 590
BOWS = [841, 839, 843, 845, 849, 847, 853, 851, 857, 855, 861, 859]
LOGS = {"NORMAL": 1511, "ACHEY": 2862, "OAK": 1521, "WILLOW": 1519, "TEAK": 6333, "ARCTIC_PINE": 10810,
        "MAPLE": 1517, "MAHOGANY": 6332, "EUCALYPTUS": 12581, "YEW": 1515, "MAGIC": 1513}
TOOLS = ["BRONZE_AXE", "IRON_AXE", "STEEL_AXE", "BLACK_AXE", "MITHRIL_AXE", "ADAMANT_AXE", "RUNE_AXE", "DRAGON_AXE",
         "HATCHET_CLASS1", "HATCHET_CLASS3", "HATCHET_CLASS5", "INFERNO_ADZE"]
SHIP = "/save:barbtraining:pyreship"
BONUS = "/save:barbtraining:pyre-prayer-bonus"
DURATIONS = {"6724": 5}
# Sites: the four x the listener names, and others, in several rotations.
SITES = [
    [SITE, 2507, 3517, 0, 10, 1], [SITE, 2519, 3519, 0, 10, 0], [SITE, 2503, 3498, 0, 10, 3],
    [SITE, 2503, 3505, 0, 10, 2], [SITE, 2511, 3520, 0, 10, 1], [SITE, 2515, 3510, 1, 10, 4],
    [SITE, 2600, 3400, 0, 10, 7], [SITE, 2507, 3517, 2, 10, 5],
]


def player(name="a", inventory=None, attributes=None, hatchet="BRONZE_AXE", location=(2506, 3517, 0), active=True):
    p = dict(name=name, inventory={str(k): v for k, v in (inventory or {}).items()},
             attributes=attributes if attributes is not None else {SHIP: 1}, location=list(location))
    if hatchet is not None:
        p["hatchet"] = hatchet
    if not active:
        p["active"] = False
    return p


def ready(name="a", log=1511, bones=CHEWED, lighter=TINDERBOX, **kw):
    inv = {log: 1, bones: 1}
    if lighter:
        inv[lighter] = 1
    return player(name, inventory=inv, **kw)


def state(players=None, rolls=None, chance=None, scenery=None):
    s = dict(players=players or [ready()], durations=DURATIONS)
    if rolls is not None:
        s["rolls"] = rolls
    if chance is not None:
        s["chance"] = chance
    if scenery is not None:
        s["scenery"] = scenery
    return s


DEFINE = dict(op="define")


def construct(site=SITES[0], p=0):
    return dict(op="construct", site=site, player=p)


def dest(site=SITES[0], p=0):
    return dict(op="dest", site=site, player=p)


def script(stage, p=0):
    return dict(op="script", stage=stage, player=p)


def stages(n=8, p=0):
    return [script(k, p) for k in range(n)]


def P(p=0):
    return dict(op="player", player=p)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    add("define", state(), [DEFINE])
    add("construct before define", state(), [construct(), dest()])
    for site in SITES:
        add(f"dest {site}", state(), [DEFINE, dest(site)])

    # The checks, in order.
    add("not started", state([ready(attributes={})]), [DEFINE, construct(), P()])
    add("stage 0 attribute", state([ready(attributes={SHIP: 0})]), [DEFINE, construct(), P()])
    for stage in [1, 2, 3]:
        add(f"started stage {stage}", state([ready(attributes={SHIP: stage})], chance=[0]),
            [DEFINE, construct(), *stages(), P()])
    add("no bones", state([player(inventory={1511: 1, TINDERBOX: 1})]), [DEFINE, construct()])
    add("mangled only", state([ready(bones=MANGLED)]), [DEFINE, construct(), P()])
    add("both bones", state([player(inventory={1511: 1, CHEWED: 1, MANGLED: 1, TINDERBOX: 1})], chance=[1]),
        [DEFINE, construct(), *stages(), P()])
    add("no lighter", state([ready(lighter=None)]), [DEFINE, construct()])
    for bow in BOWS:
        add(f"bow {bow}", state([ready(lighter=bow)], chance=[2]), [DEFINE, construct(), *stages(), P()])
    add("no axe", state([ready(hatchet=None)]), [DEFINE, construct()])
    add("no logs", state([player(inventory={CHEWED: 1, TINDERBOX: 1})]), [DEFINE, construct()])
    add("pyre logs are no logs", state([player(inventory={3438: 1, CHEWED: 1, TINDERBOX: 1})]), [DEFINE, construct()])
    add("logs in declared order", state([player(inventory={1513: 1, 1511: 1, 1521: 1, CHEWED: 1, TINDERBOX: 1})], chance=[3]),
        [DEFINE, construct(), *stages(), P()])
    add("active spirit", state(), [DEFINE, dict(op="spirit", at=[2507, 3518, 0], target=0), construct(), P()])
    add("inactive spirit", state(chance=[4]),
        [DEFINE, dict(op="spirit", at=[2507, 3518, 0], target=0, active=False), construct(), *stages(), P()])

    # Every log type and tool, chewed bones: the full ritual.
    for k, (name, log) in enumerate(LOGS.items()):
        add(f"ritual {name}", state([ready(log=log, attributes={SHIP: 1, BONUS: k})], chance=[k]),
            [DEFINE, construct(SITES[k % len(SITES)]), *stages(), P()])
        add(f"ritual {name} mangled", state([ready(log=log, bones=MANGLED)]),
            [DEFINE, construct(SITES[k % len(SITES)]), *stages(), P(), dict(op="npc", npc=0)])
    for k, tool in enumerate(TOOLS):
        add(f"tool {tool}", state([ready(hatchet=tool)], chance=[5 + k]), [DEFINE, construct(), *stages(), P()])
    for k in range(22):
        add(f"reward {k}", state(chance=[k]), [DEFINE, construct(), script(0), script(1), script(2), script(3), script(4), P()])
    add("reward none", state(chance=[None]), [DEFINE, construct(), *stages(), P()])
    add("dragon helm", state(rolls=[True]), [DEFINE, construct(), *stages(), P()])
    for site in SITES:
        add(f"ritual at {site}", state(chance=[6]), [DEFINE, construct(site), *stages(), P()])
        add(f"mangled at {site}", state([ready(bones=MANGLED)]), [DEFINE, construct(site), *stages(), P(), dict(op="npc", npc=0)])
    for at in [(2503, 3498, 0), (2506, 3499, 0), (2507, 3498, 0), (2503, 3502, 0), (2508, 3498, 0), (2503, 3498, 1)]:
        add(f"southern {at}", state([ready(location=at)], chance=[7]), [DEFINE, construct(SITES[2]), *stages(), P(), dict(op="npc", npc=0)])

    # Items gone before stage 4.
    for gone in [1511, CHEWED]:
        add(f"gone {gone}", state(chance=[0]),
            [DEFINE, construct(), *stages(4), dict(op="hold", id=gone, amount=0), *stages(8)[4:], P()])
    add("arctic pine gone", state([ready(log=10810)]),
        [DEFINE, construct(), *stages(4), dict(op="hold", id=10810, amount=0), *stages(8)[4:], P()])
    add("extra stages", state(chance=[0]), [DEFINE, construct(), *stages(10), P()])
    add("script before construct", state(), [DEFINE, script(0)])

    # The site in use: another player at the site and nearby sites, then after the ritual ends.
    two = [ready("a"), ready("b")]
    for other in [SITES[0], [SITE, 2507, 3520, 0, 10, 1], [SITE, 2510, 3517, 0, 10, 1], [SITE, 2509, 3519, 0, 10, 1],
                  [SITE, 2507, 3517, 1, 10, 1], [SITE, 2507, 3521, 0, 10, 1]]:
        add(f"in use {other}", state(two, chance=[0, 1]), [DEFINE, construct(SITES[0], 0), construct(other, 1), P(1)])
    add("free after the ritual", state(two, chance=[0, 1]),
        [DEFINE, construct(SITES[0], 0), *stages(8, 0), construct(SITES[0], 1), *stages(8, 1), P(0), P(1)])
    add("in use until the last stage", state(two, chance=[0, 1]),
        [DEFINE, construct(SITES[0], 0), *stages(7, 0), construct(SITES[0], 1), script(7, 0), construct(SITES[0], 1)])
    add("same player twice", state([player(inventory={1511: 2, CHEWED: 2, TINDERBOX: 1})], chance=[0, 1]),
        [DEFINE, construct(), construct(), *stages(), construct(), *stages(), P()])

    # FerociousBarbarianNPC.
    near = dict(op="spirit", at=[2507, 3518, 0], target=0)
    for attacking in [False, True]:
        add(f"tick near {attacking}", state(), [near, dict(op="tick", npc=0, attacking=attacking)])
        add(f"tick far {attacking}", state(), [near, dict(op="move", at=[2507, 3534, 0]), dict(op="tick", npc=0, attacking=attacking)])
        add(f"tick edge {attacking}", state(), [near, dict(op="move", at=[2507, 3533, 0]), dict(op="tick", npc=0, attacking=attacking)])
        add(f"tick plane {attacking}", state(), [near, dict(op="move", at=[2507, 3518, 1]), dict(op="tick", npc=0, attacking=attacking)])
        add(f"tick inactive {attacking}", state(), [near, dict(op="active", active=False), dict(op="tick", npc=0, attacking=attacking)])
    add("tick no target", state(), [dict(op="spirit", at=[2507, 3518, 0]), dict(op="tick", npc=0, attacking=False)])
    for message in [False, True]:
        add(f"attackable target {message}", state(two), [near, dict(op="attackable", npc=0, message=message)])
        add(f"attackable other {message}", state(two), [near, dict(op="attackable", npc=0, message=message, player=1)])
        add(f"attackable no target {message}", state(), [dict(op="spirit", at=[2507, 3518, 0]), dict(op="attackable", npc=0, message=message)])
    add("death by target", state(two), [near, dict(op="death", npc=0), P()])
    add("death by other", state(two), [near, dict(op="death", npc=0, player=1), P(), P(1)])
    add("ritual spirit dies", state([ready(bones=MANGLED)]),
        [DEFINE, construct(), *stages(5), dict(op="tick", npc=0, attacking=False), dict(op="attackable", npc=0, message=True),
         dict(op="death", npc=0), *stages(8)[5:], P(), construct(), P()])
    add("peaceful spirit cleared", state(chance=[0]), [DEFINE, construct(), *stages(6), dict(op="npc", npc=0)])
    return cases
