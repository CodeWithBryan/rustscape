"""The Bogrog corpus: the plugin's registration, the "swap" option at each side of level 21, the item select's
callback over every pouch id, every scroll id and their notes (value and each swap amount), Swap X's input, the
dialogue's every stage and button, and a failure injected at each recorded call of the designed paths."""

POUCHES = [12047, 12043, 12059, 12019, 12009, 12778, 12049, 12055, 12808, 12067, 12063, 12091, 12800, 12053, 12065, 12021, 12818, 12780, 12798, 12814, 12073, 12075, 12077, 12079, 12081, 12083, 12087, 12071, 12051, 12095, 12097, 12099, 12101, 12103, 12105, 12107, 12816, 12041, 12061, 12007, 12035, 12027, 12531, 12812, 12784, 12810, 12023, 12085, 12037, 12015, 12045, 12123, 12031, 12029, 12033, 12820, 12057, 14623, 12792, 12069, 12011, 12782, 12794, 12013, 12025, 12017, 12039, 12089, 12093, 12802, 12804, 12806, 12788, 12776, 12786, 12796, 12822, 12790, 14422, 14424, 14426, 14428, 14430]
SCROLLS = [12425, 12445, 12428, 12459, 12533, 12838, 12460, 12432, 12839, 12430, 12446, 12440, 12834, 12447, 12433, 12429, 12443, 12443, 12443, 12443, 12461, 12431, 12422, 12448, 12458, 12458, 12458, 12458, 12458, 12458, 12458, 12462, 12829, 12426, 12444, 12441, 12454, 12453, 12463, 12424, 12836, 12840, 12835, 12455, 12468, 12427, 12436, 12467, 12464, 12452, 12439, 12438, 12423, 12830, 12451, 12826, 12449, 12450, 12841, 12465, 12831, 12457, 12824, 12824, 12824, 12442, 12456, 12837, 12832, 12466, 12434, 12833, 12437, 12827, 12828, 12435, 12825, 14421, 14421, 14421, 14421, 14421]

# Pouch notes declared by the cases: the noted id answers the pouch as its note id (and the pouch the noted id).
NOTED = {p + 1: p for p in POUCHES[:12]}


def state(level=21, inventory=(), notes=None, fail=None):
    s = dict(level=level, inventory=[list(x) for x in inventory],
             notes={str(k): v for k, v in (NOTED if notes is None else notes).items()})
    if fail:
        s["fail"] = dict(name=fail[0], at=fail[1])
    return s


def op(which, **fields):
    return dict(op=which, **fields)


REGISTER = [op("register"), op("proto")]


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def designed():
    cases = []
    # The registration, then the option at levels around 21, and another option.
    for level in [1, 20, 21, 99]:
        cases.append(dict(state=state(level=level), ops=REGISTER + [op("option", name="swap"), op("option", name="talk-to"),
                                                                   op("select", slot=0, index=0)]))
    # Every pouch: value, swap 1, swap 5 (3 held: clamped), swap 10.
    for pouch in POUCHES:
        cases.append(dict(state=state(inventory=[(0, pouch, 3), (5, 12183, 7)]),
                          ops=REGISTER + [op("option", name="swap"), op("select", slot=0, index=0),
                                          op("select", slot=0, index=1), op("select", slot=0, index=2),
                                          op("select", slot=0, index=3)]))
    # Every scroll: value, swap 10 of 50 and swap 5.
    for scroll in sorted(set(SCROLLS)):
        cases.append(dict(state=state(inventory=[(2, scroll, 50)]),
                          ops=REGISTER + [op("option", name="swap"), op("select", slot=2, index=0),
                                          op("select", slot=2, index=3), op("select", slot=2, index=2)]))
    # Noted pouches (the declared notes) and an undeclared note; an unknown item; empty and out-of-range slots;
    # indexes past Swap X.
    for noted in list(NOTED)[:6] + [POUCHES[20] + 1]:
        cases.append(dict(state=state(inventory=[(0, noted, 4)]),
                          ops=REGISTER + [op("option", name="swap"), op("select", slot=0, index=0),
                                          op("select", slot=0, index=1)]))
    cases.append(dict(state=state(inventory=[(0, 995, 100), (1, 12047, 1)]),
                      ops=REGISTER + [op("option", name="swap"), op("select", slot=0, index=0),
                                      op("select", slot=0, index=1), op("select", slot=3, index=1),
                                      op("select", slot=-1, index=0), op("select", slot=28, index=0),
                                      op("select", slot=1, index=5), op("select", slot=1, index=10),
                                      op("select", slot=1, index=-1)]))
    # Swap X: an amount, more than held, zero, negative, text; and the input before any prompt.
    for value in [2, 40, 0, -3, "abc"]:
        cases.append(dict(state=state(inventory=[(0, 12047, 5), (1, 12425, 30)]),
                          ops=REGISTER + [op("input", value=1), op("option", name="swap"), op("select", slot=0, index=4),
                                          op("input", value=value), op("select", slot=1, index=4),
                                          op("input", value=value)]))
    # The swap's shards stack onto held shards, or land in the first empty slot.
    cases.append(dict(state=state(inventory=[(0, 12047, 2), (3, 12183, 1)] + [(i, 1511, 1) for i in range(4, 28)]),
                      ops=REGISTER + [op("option", name="swap"), op("select", slot=0, index=3)]))
    # The dialogue: the shop branch and the swap branch, at levels 20 and 21; other buttons; an NPC id over 8591.
    for level in [20, 21]:
        for button in [1, 2, 3, 0]:
            cases.append(dict(state=state(level=level, inventory=[(0, 12047, 1)]),
                              ops=REGISTER + [op("dOpen", arg="npc", npc=4472), op("dHandle", iface=0, button=0)]
                              + [op("dHandle", iface=228, button=button)] * 5 + [op("select", slot=0, index=1)]))
    cases.append(dict(state=state(), ops=REGISTER + [op("dOpen", arg="npc", npc=9000), op("dHandle", iface=0, button=0),
                                                       op("dHandle", iface=228, button=1), op("dHandle", iface=0, button=0)]))
    for arg in ["none", "other"]:
        cases.append(dict(state=state(), ops=REGISTER + [op("dOpen", arg=arg), op("dHandle", iface=0, button=0),
                                                           op("dHandle", iface=228, button=1),
                                                           op("dHandle", iface=0, button=0),
                                                           op("dHandle", iface=0, button=0)]))
    return cases


# The designed paths each recorded call of which fails once in turn (name, how many calls of it to try).
SWEEPS = [
    (dict(state=state(level=21, inventory=[(0, 12047, 3), (1, POUCHES[0] + 1, 2), (2, 12425, 9)]),
          ops=REGISTER + [op("option", name="swap"), op("select", slot=0, index=0), op("select", slot=0, index=1),
                          op("select", slot=1, index=1), op("select", slot=2, index=3), op("select", slot=0, index=4),
                          op("input", value=1)])),
    (dict(state=state(level=21, inventory=[(0, 12047, 1)]),
          ops=REGISTER + [op("dOpen", arg="npc", npc=4472), op("dHandle", iface=0, button=0),
                          op("dHandle", iface=228, button=2)] + [op("dHandle", iface=0, button=0)] * 3)),
    (dict(state=state(level=20),
          ops=REGISTER + [op("dOpen", arg="npc", npc=4472), op("dHandle", iface=0, button=0),
                          op("dHandle", iface=228, button=1)] + [op("dHandle", iface=0, button=0)] * 2
          + [op("option", name="swap")])),
]
NAMES = ["npcDefinition", "handlerPut", "definePlugin", "staticLevel", "message", "sendItemSelect", "invGet",
         "invAmount", "invRemove", "invAdd", "noteId", "sendInputDialogue", "npcId", "npcDialogue", "playerDialogue",
         "options", "end", "openShop"]


def requests():
    cases = designed()
    for case in SWEEPS:
        cases.append(case)
        for name in NAMES:
            for at in [1, 2]:
                failed = dict(state=dict(case["state"], fail=dict(name=name, at=at)), ops=case["ops"])
                cases.append(failed)
    for n, case in enumerate(cases):
        case["id"] = n
    return cases
