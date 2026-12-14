"""Designed Fishing Trawler corpus: each case a declared state and a list of operations."""

NAMES = {
    "389": "Raw manta ray", "395": "Raw sea turtle", "383": "Raw shark", "371": "Raw swordfish",
    "377": "Raw lobster", "359": "Raw tuna", "321": "Raw anchovies", "327": "Raw sardine", "317": "Raw shrimps",
    "987": "Loop half of a key", "985": "Tooth half of a key", "405": "Casket", "2651": "Pirate's hat",
    "7140": "Lucky cutlass", "698": "Broken armour", "687": "Broken arrow", "685": "Old boot",
    "1469": "Broken glass", "689": "Broken staff", "688": "Buttons", "697": "Damaged armour", "686": "Rusty sword",
    "1931": "Empty pot", "407": "Oyster",
}
BASE = [1856, 4800]
BOAT = BASE[0] + 36, BASE[1] + 24
SWAMP_PASTE, ROPE, BUCKET, FULL_BUCKET = 1941, 954, 583, 585


def player(name="a", fishing=50, inventory=None, z=0, ultimate=False, bank_full=False, attributes=None):
    return dict(name=name, fishing=fishing, inventory={str(k): v for k, v in (inventory or {}).items()}, z=z,
                ultimate=ultimate, bankFull=bank_full, attributes=attributes or {})


def state(players=None, ticks=1000, rolls=(), roll_default=100, doubles=(), tables=(), kints=(), kint_default=0,
          kbools=(), replaces=(), bases=(BASE,), next_start=None, inventory_full=False):
    s = dict(players=players or [player()], ticks=ticks, rolls=list(rolls), rollDefault=roll_default,
             doubles=list(doubles), tables=list(tables), kints=list(kints), kintDefault=kint_default,
             kbools=list(kbools), replaces=list(replaces), bases=[list(b) for b in bases], names=NAMES,
             inventoryFull=inventory_full)
    if next_start is not None:
        s["nextStart"] = next_start
    return s


BOOT = dict(op="boot")
ACTIVITY = dict(op="activity")


def tick(n=1):
    return dict(op="tick", n=n)


def pulse(index=0):
    return dict(op="pulse", index=index)


def session(n=0):
    return dict(op="session", session=n)


def act(id, option, type="SCENERY", at=(0, 0, 0), rot=0, p=0):
    return dict(op="interact", id=id, option=option, type=type, at=list(at), rot=rot, player=p)


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def started(n=1):
    """Boot, n players added, the wait elapsed and the waiting pulse run: the session starts."""
    return [BOOT] + [dict(op="add", player=i) for i in range(n)] + [tick(203), pulse(0)]


def set_(field, value, n=0):
    return dict(op="set", field=field, value=value, session=n)


HOLE = (BASE[0] + 30, BASE[1] + 23, 0)


def requests():
    cases = []

    def add(name, st, ops):
        cases.append(dict(name=name, state=st, ops=ops))

    two = [player("a", inventory={SWAMP_PASTE: 1, ROPE: 1, BUCKET: 1}), player("b", fishing=99)]
    # The waiting room.
    add("boot", state(), [BOOT, ACTIVITY, pulse(0), ACTIVITY])
    add("past start, nobody waiting", state(next_start=900), [BOOT] + [x for _ in range(3) for x in (pulse(0), tick(50))] + [ACTIVITY])
    add("first and second player", state(two), [BOOT, dict(op="add", player=0), ACTIVITY, dict(op="add", player=1), ACTIVITY])
    add("countdown messages", state(two), [BOOT, dict(op="add", player=0), dict(op="add", player=1), tick(3), pulse(0),
                                           tick(1), pulse(0), tick(99), pulse(0), tick(1), pulse(0), ACTIVITY])
    add("removed before the start", state(two), [BOOT, dict(op="add", player=0), dict(op="remove", player=0),
                                                tick(203), pulse(0), ACTIVITY])
    add("start is the plugin's", state(two), [BOOT, dict(op="start", player=1), ACTIVITY])
    for music in (0, 1):
        add(f"session starts, music roll {music}", state(two, rolls=[music], kints=[0, 1, 2, 3, 4, 5, 6, 7],
                                                       kbools=[True, False, True, False, True]),
            started(2) + [ACTIVITY, session(), dict(op="session", of=1)])
    add("holes repeat (location equality against the local tile)", state(kints=[2, 2, 2, 2, 2]), started() + [session()])
    add("sixteen players cap the holes", state([player(str(i)) for i in range(18)], kints=list(range(8)) * 3),
        started(18) + [session()])
    # The trawler pulse.
    # A tick without leaks draws the hole roll, then murphy's chat and walk rolls; the fifteenth draws the net first.
    for roll in (5, 10, 11):
        add(f"fifteenth tick net roll {roll}", state(two, rolls=[1] + [100] * 42 + [roll], kints=[0, 1, 2, 3, 4] + [0, 1] * 8),
            started(2) + [pulse(1) for _ in range(15)] + [session(), pulse(1)])
    add("net already ripped on the thirtieth", state(two, rolls=[1] + [100] * 42 + [3] + [100] * 45),
        started(2) + [pulse(1) for _ in range(30)] + [session()])
    add("hole spawns and leaks", state(two, rolls=[1, 100, 9, 100, 100, 100, 100, 100], kints=[0, 1, 2, 3, 4, 3, 3]),
        started(2) + [pulse(1), session(), pulse(1), session()])
    for answers in ([False, True], [False, False]):
        add(f"hole replace answers {answers}", state(rolls=[1, 9], kints=[0, 1, 2, 3, 4, 0], replaces=answers),
            started() + [pulse(1), session()])
    add("no holes left", state(rolls=[1]), started() + [dict(op="spawnHole")] * 6 + [session()])
    for chat, walk, k in ((10, 6, 1), (0, 0, 0), (11, 7, 1)):
        add(f"murphy chats {chat} walks {walk}", state(two, rolls=[1, 100, chat, walk], kints=[0, 1, 2, 3, 4, k, 5]),
            started(2) + [pulse(1)])
    for k in range(4):
        add(f"sunk phrase {k}", state(rolls=[1, 0, 100], kints=[0, 1, 2, 3, 4, k]),
            started() + [set_("sank", True), pulse(1)])
    add("murphy warns of water", state(two, rolls=[1, 100, 15, 5, 7], kints=[0, 1, 2, 3, 4, 0, 2]),
        started(2) + [set_("water", 250), dict(op="spawnHole"), dict(op="tickMurphy")])
    for k in range(3):
        add(f"murphy above two hundred {k}", state(rolls=[1, 3, 100], kints=[0, 1, 2, 3, 4, k]),
            started() + [set_("water", 200), dict(op="tickMurphy")])
    add("last minute and the end", state(two, rolls=[1]), started(2) + [set_("fish", 13), set_("timeLeft", 3), pulse(1),
                                                                       pulse(1), pulse(1), session(), ACTIVITY])
    add("end with three players rounds up", state([player("a"), player("b"), player("c")], rolls=[1]),
        started(3) + [set_("fish", 10), set_("timeLeft", 1), pulse(1)])
    add("overlay minutes", state(rolls=[1]), started() + [set_("timeLeft", 101), pulse(1), set_("timeLeft", 100),
                                                         pulse(1), set_("water", 499), pulse(1)])
    add("the boat sinks", state(two, rolls=[1, 9, 100, 100, 100, 100, 100], kints=[0, 1, 2, 3, 4, 0, 1, 2],
                                bases=(BASE, (BASE[0] + 64, BASE[1]))),
        started(2) + [set_("water", 499), pulse(1), session(), pulse(1), pulse(2), session(), ACTIVITY])
    add("inactive sessions are cleared", state(two, rolls=[1]), started(2) + [set_("timeLeft", 1), pulse(1)]
        + [pulse(0) for _ in range(102)] + [ACTIVITY])
    # The listeners.
    add("entrance plank", state([player("a", fishing=14), player("b", fishing=15)]),
        [BOOT, act(2178, "cross"), act(2178, "cross", p=1), ACTIVITY, act(2178, "Cross", p=1), ACTIVITY])
    add("exit plank without a session", state(two), [BOOT, act(2178, "cross"), act(2179, "cross"), ACTIVITY])
    add("exit plank in a session", state(two, rolls=[1]), started(2) + [act(2179, "cross", p=1), session(),
                                                                     act(2179, "cross", p=1)])
    add("fill without a session", state(two), [BOOT, act(2167, "fill", at=HOLE)])
    add("fill with paste", state(two, rolls=[1, 30]), started(2) + [act(2167, "fill", at=HOLE, rot=3),
        dict(op="ppulse"), dict(op="ppulse"), dict(op="ppulse"), dict(op="ppulse"), session()])
    add("fill without paste", state(two, rolls=[1]), started(2) + [act(2167, "fill", at=HOLE, p=1),
        dict(op="ppulse", player=1), dict(op="ppulse", player=1), dict(op="ppulse", player=1)])
    add("fill, murphy silent", state(two, rolls=[1, 31]), started(2) + [act(2167, "fill", at=HOLE),
        dict(op="ppulse"), dict(op="ppulse")])
    add("net without a session", state(two), [BOOT, act(2164, "inspect"), dict(op="handle", iface=228, button=1)])
    add("net in perfect condition", state(two, rolls=[1]), started(2) + [act(2165, "inspect"),
        dict(op="handle", iface=210, button=1), dict(op="handle", iface=210, button=1)])
    for who, button in ((0, 1), (1, 1), (0, 2)):
        add(f"ripped net, player {who} button {button}", state(two, rolls=[1]), started(2) + [
            set_("netRipped", True), act(2164, "inspect", p=who), dict(op="handle", player=who, iface=210, button=1),
            dict(op="handle", player=who, iface=228, button=button), dict(op="handle", player=who, iface=228, button=1),
            session()])
    add("repair net directly", state(two, rolls=[1]), started(2) + [dict(op="repairNet"), dict(op="repairNet", player=1)])
    add("reward net without rolls", state(two), [BOOT, act(2166, "inspect")])
    for button in (1, 2):
        add(f"reward net button {button}", state([player("a", fishing=81, attributes={"ft-rolls": 3})],
                                                 tables=[0, 685, 405], doubles=[0.1]),
            [BOOT, act(2166, "inspect"), dict(op="handle", iface=228, button=button), act(2166, "inspect")])
    add("barrel", state(two), [BOOT, act(2159, "climb-on"), act(2160, "climb-on", p=1)])
    add("full bucket", state([player("a", inventory={FULL_BUCKET: 1}), player("b")]),
        [BOOT, act(FULL_BUCKET, "empty", type="ITEM"), dict(op="ppulse"), dict(op="ppulse"), dict(op="ppulse"),
         act(FULL_BUCKET, "empty", type="ITEM", p=1), dict(op="ppulse", player=1), dict(op="ppulse", player=1)])
    add("bail without a session", state(two), [BOOT, act(BUCKET, "bail-with", type="ITEM")])
    add("bail upstairs", state([player("a", z=1, inventory={BUCKET: 1})], rolls=[1]),
        started() + [act(BUCKET, "bail-with", type="ITEM")])
    add("bail water", state(two, rolls=[1]), started(2) + [set_("water", 30), act(BUCKET, "bail-with", type="ITEM"),
        dict(op="ppulse"), dict(op="ppulse"), dict(op="ppulse"), session(), act(BUCKET, "bail-with", type="ITEM"),
        dict(op="ppulse"), dict(op="ppulse"), set_("water", 15), act(BUCKET, "bail-with", type="ITEM", p=1),
        dict(op="ppulse", player=1), dict(op="ppulse", player=1)])
    add("bail with no water", state(two, rolls=[1]), started(2) + [act(BUCKET, "bail-with", type="ITEM"),
        dict(op="ppulse"), dict(op="ppulse"), dict(op="ppulse")])
    add("bail after the game", state(two, rolls=[1]), started(2) + [set_("timeLeft", 1), pulse(1),
        act(BUCKET, "bail-with", type="ITEM")])
    add("bail after sinking", state(two, rolls=[1], bases=(BASE, BASE)), started(2) + [set_("water", 500), pulse(1),
        act(BUCKET, "bail-with", type="ITEM"), dict(op="session", of=0)])
    add("logout in a session", state(two, rolls=[1]), started(2) + [dict(op="logout", key="ft-logout"), session(),
        dict(op="logout", player=1, key="ft-logout")])
    add("logout after the game", state(two, rolls=[1]), started(2) + [set_("timeLeft", 1), pulse(1),
        dict(op="logout", key="ft-logout")])
    # The overlay and the loot.
    for ripped, fish, water, minutes in ((False, 0, 0, 10), (True, 7, 250, 1)):
        add(f"overlay {ripped} {fish}", state(), [dict(op="overlay", water=water, ripped=ripped, fish=fish, time=minutes)])
    for level in (15, 50, 79, 81, 99):
        add(f"fish roll level {level}", state(tables=[0] * 4, doubles=[0.99, 0.7, 0.62, 0.0, 0.7, 0.5]),
            [dict(op="loot", level=level, rolls=4, skip=False)])
    junk = [687, 1469, 689, 688, 697, 685, 407, 1931, 686]
    misc = [987, 985, 405, 2651, 7140]
    for skip in (False, True):
        add(f"loot rows skip {skip}", state(tables=junk + misc + [0]), [dict(op="loot", level=40, rolls=15, skip=skip)])
    add("reward messages", state([player("a", fishing=99)], tables=[0] * 9 + junk + misc + [0, 0],
                                 doubles=[0.0, 0.9, 0.0, 0.9, 0.9, 0.0, 0.9, 0.9, 0.9, 0.0] + [0.0] * 20),
        [dict(op="reward", level=99, rolls=25, skip=False)])
    add("reward skip junk", state([player("a", fishing=60)], tables=junk + [0, 405]), [dict(op="reward", level=60, rolls=11, skip=True)])
    add("reward ultimate", state([player("a", ultimate=True)], tables=[0, 0, 685, 405]), [dict(op="reward", level=40, rolls=4, skip=False)])
    add("reward bank full", state([player("a", bank_full=True)], tables=[0, 685, 405]), [dict(op="reward", level=40, rolls=3, skip=False)])
    add("reward nothing", state(), [dict(op="reward", level=40, rolls=0, skip=False), dict(op="reward", level=40, rolls=-1, skip=False)])
    add("long fish line splits", state([player("a", fishing=99)], tables=[0] * 9,
                                       doubles=[0.0, 0.9, 0.0, 0.9, 0.9, 0.0, 0.9, 0.9, 0.9, 0.0, 0.9, 0.9, 0.9, 0.9, 0.0,
                                                0.9, 0.9, 0.9, 0.9, 0.9, 0.0, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.0]),
        [dict(op="reward", level=99, rolls=9, skip=False)])
    return cases
