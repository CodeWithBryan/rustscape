"""Designed Fist of Guthix corpus: each case a declared state and a list of operations."""

TOKENS, COINS = 12852, 995
REGGIE = 7601
# FOGRewardsInterface's buttons and their (item, price).
SHOP = {
    2: (12894, 300), 7: (12901, 200), 12: (12887, 100), 19: (12971, 150), 24: (12978, 100), 29: (12964, 50),
    36: (12873, 1500), 41: (12880, 1000), 46: (12866, 250), 53: (12936, 150), 58: (12943, 200), 63: (12950, 300),
    68: (12957, 500), 75: (12985, 15), 80: (12988, 30), 85: (12991, 50), 90: (12994, 75), 95: (12997, 100),
    100: (13000, 150), 105: (13003, 200), 110: (13006, 300), 117: (12908, 50), 122: (12915, 100), 127: (12922, 200),
    132: (12929, 300), 139: (12856, 75), 144: (12857, 100), 149: (12858, 200), 154: (12859, 200), 161: (12860, 200),
    166: (12861, 200), 171: (12862, 200), 176: (12863, 75), 181: (12864, 75), 186: (12865, 75),
}
# Declared definitions: some with the "100" the shop strips (the charged forms' names).
NAMES = {str(item): f"Item {item} 100" if i % 3 == 0 else f"Item {item}" for i, (item, _) in enumerate(SHOP.values())}
EXAMINES = {str(item): f"A reward 100 of {item}." if i % 2 == 0 else f"A reward of {item}."
            for i, (item, _) in enumerate(SHOP.values())}
VIEW, BUY1, BUY5, BUY10, EXAMINE = 155, 196, 124, 199, 234
LADDER_DOWN, LADDER_UP = 30204, 30203


def player(name="a", inventory=None):
    return dict(name=name, inventory={str(k): v for k, v in (inventory or {}).items()})


def state(players=None, space=True, allow=None):
    s = dict(players=players or [player()], names=NAMES, examines=EXAMINES, space=space)
    if allow is not None:
        s["allowTokens"] = allow
    return s


BOOT = dict(op="boot")


def talk(npc=REGGIE, p=0):
    return dict(op="talk", npc=npc, player=p)


def handle(button=1, p=0, component=0):
    return dict(op="handle", button=button, component=component, player=p)


def button(button, opcode, p=0, slot=0, item=-1):
    return dict(op="button", button=button, opcode=opcode, slot=slot, item=item, player=p)


def ladder(id, at=(1675, 5599, 0), p=0):
    return dict(op="ladder", id=id, at=list(at), player=p)


def arrive(p=0):
    return dict(op="arrive", player=p)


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

    add("boot", state(), [BOOT])

    # FOGRewardsInterface: every button's value and examine, each buy size with and without the tokens and space.
    for b, (item, price) in SHOP.items():
        add(f"value and examine {b}", state(), [BOOT, button(b, VIEW), button(b, EXAMINE), P()])
        for opcode, n in [(BUY1, 1), (BUY5, 5), (BUY10, 10)]:
            add(f"buy {b} x{n} exact", state([player(inventory={TOKENS: price * n})]), [BOOT, button(b, opcode), P()])
        add(f"buy {b} short", state([player(inventory={TOKENS: price - 1})]), [BOOT, button(b, BUY1), P()])
    for b in [2, 75, 186]:
        item, price = SHOP[b]
        add(f"buy {b} no space", state([player(inventory={TOKENS: price * 10})], space=False),
            [BOOT, button(b, BUY1), button(b, BUY10), P()])
        add(f"buy {b} twice", state([player(inventory={TOKENS: price * 3})]),
            [BOOT, button(b, BUY1), button(b, BUY1), button(b, BUY1), button(b, BUY1), P()])
        add(f"buy {b} with spare tokens", state([player(inventory={TOKENS: price * 5 + 7, COINS: 3})]),
            [BOOT, button(b, BUY5), button(b, BUY1), P()])
    for b in [0, 1, 3, 13, 14, 50, 112, 187, 190, -1]:
        add(f"unhandled button {b}", state([player(inventory={TOKENS: 5000})]),
            [BOOT, button(b, VIEW), button(b, BUY1), P()])
    for opcode in [0, 9, 196 + 1, 145, 216]:
        add(f"other opcode {opcode}", state([player(inventory={TOKENS: 5000})]), [BOOT, button(2, opcode), P()])
    add("button before boot", state(), [button(2, VIEW)])

    # ReggieDialogue: the shop, nevermind, and the tokens with and without the setting.
    for allow in [None, False, True]:
        add(f"reggie shop {allow}", state(allow=allow), [BOOT, talk(), handle(2), handle(), handle(), P()])
        add(f"reggie nevermind {allow}", state(allow=allow), [BOOT, talk(), handle(3), handle(), P()])
        add(f"reggie third option {allow}", state([player(inventory={COINS: 1000000})], allow=allow),
            [BOOT, talk(), handle(4), handle(), handle(2), P()])
        add(f"reggie other button {allow}", state(allow=allow), [BOOT, talk(), handle(5), handle(1), handle(2), P()])
    for amount_button, amount in [(2, 50), (3, 100), (4, 250), (5, 500)]:
        for coins in [1000 * amount, 1000 * amount - 1, 1000 * amount + 999, 0]:
            add(f"reggie tokens {amount} with {coins}", state([player(inventory={COINS: coins} if coins else {})], allow=True),
                [BOOT, talk(), handle(4), handle(), handle(amount_button), P()])
    for b in [1, 6, 7]:
        add(f"reggie tokens button {b}", state([player(inventory={COINS: 600000})], allow=True),
            [BOOT, talk(), handle(4), handle(), handle(b), P()])
    add("reggie tokens with tokens held", state([player(inventory={COINS: 100000, TOKENS: 3})], allow=True),
        [BOOT, talk(), handle(4), handle(), handle(3), P()])
    add("reggie tokens no space", state([player(inventory={COINS: 50000})], space=False, allow=True),
        [BOOT, talk(), handle(4), handle(), handle(2), P()])
    add("reggie shop then buy", state([player(inventory={TOKENS: 400})], allow=True),
        [BOOT, talk(), handle(2), handle(), button(75, BUY10), button(29, BUY5), P()])
    add("reggie twice", state(allow=True), [BOOT, talk(), handle(3), talk(), handle(2), handle(), P()])
    add("talk to another npc", state(), [BOOT, talk(7600), handle(), P()])
    add("talk before boot", state(), [talk(), handle(), P()])

    # FogInteractionHandler: the two ladders and any other object.
    for id, at in [(LADDER_DOWN, (3240, 3575, 0)), (LADDER_UP, (1675, 5599, 0)), (LADDER_DOWN, (1, 2, 3))]:
        add(f"ladder {id} {at}", state(), [BOOT, ladder(id, at), arrive(), arrive(), P()])
    add("ladder other object", state(), [BOOT, ladder(30205), arrive(), P()])
    add("ladder before boot", state(), [ladder(LADDER_DOWN), arrive()])
    add("both ladders", state(), [BOOT, ladder(LADDER_DOWN), ladder(LADDER_UP), arrive(), P()])
    return cases
