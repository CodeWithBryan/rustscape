"""Designed corpus for CapnIzzyDialogue and PirateJackieDialogue."""


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(paid=False, coins=0, remove_fails=False, free_slots=28, master=False, can_claim=False, can_replace=False):
    attributes = {"capn_izzy": True} if paid else {}
    return dict(attributes=attributes, coins=coins, removeFails=remove_fails, freeSlots=free_slots, master=master,
                canClaim=can_claim, canReplace=can_replace)


def open_(variant):
    return dict(op="open") if variant is None else dict(op="open", variant=variant)


def buttons(*presses):
    return [dict(op="handle", button=b) for b in presses]


# Cap'n Izzy's greeting up to the five options (stages 0 to 5).
GREETING = (1, 1, 1, 1, 1, 1)


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    # Talk-to (CapnIzzyDialogue(0)): each option, for a master of Agility and not.
    for master in [False, True]:
        tag = "master" if master else "plain"
        case(f"izzy-place-{tag}", [open_(0)] + buttons(*GREETING, 1, 1, 1, 1, 1, 1, 1, 1), master=master)
        case(f"izzy-arena-{tag}", [open_(0)] + buttons(*GREETING, 2, 1, 1, 1, 1, 1), master=master)
        case(f"izzy-leave-{tag}", [open_(0)] + buttons(*GREETING, 5, 1), master=master)
        case(f"izzy-no-such-button-{tag}", [open_(0)] + buttons(*GREETING, 6, 0, 3, 2), master=master)
        case(f"izzy-cape-{tag}", [open_(0)] + buttons(*GREETING, 4, 1, 1, 1, 1), master=master, coins=99000)
        case(f"izzy-never-mind-{tag}", [open_(0)] + buttons(*GREETING, 3, 1, 1, 1, 2, 1), master=master)
    # The entrance fee through the talk: paid, short, a refused removal, paid now.
    for name, world in [("paid", dict(paid=True, coins=500)), ("broke", dict(coins=199)),
                        ("remove-fails", dict(coins=200, remove_fails=True)), ("pays", dict(coins=200)),
                        ("pays-rich", dict(coins=100000))]:
        case(f"izzy-fee-{name}", [open_(0)] + buttons(*GREETING, 3, 1, 1, 1, 1, 1, 1), **world)
    # The skillcape purchase (masters only): cannot afford, short of coins, no room, bought.
    case("izzy-cape-cannot-afford", [open_(0)] + buttons(*GREETING, 4, 1, 1, 1, 1), master=True, coins=99000)
    case("izzy-cape-short", [open_(0)] + buttons(*GREETING, 4, 1, 1, 2, 1, 1), master=True, coins=98999)
    case("izzy-cape-no-room", [open_(0)] + buttons(*GREETING, 4, 1, 1, 2, 1, 1), master=True, coins=99000,
         free_slots=1)
    case("izzy-cape-two-slots", [open_(0)] + buttons(*GREETING, 4, 1, 1, 2, 1, 1), master=True, coins=99000,
         free_slots=2)
    case("izzy-cape-plain-asks", [open_(0)] + buttons(*GREETING, 4, 1, 1, 1), coins=99000)
    # The ladder without the fee (CapnIzzyDialogue(1)).
    case("izzy-ladder", [open_(1)] + buttons(1, 1, 1))
    case("izzy-ladder-paid", [open_(1)] + buttons(1, 1), paid=True)
    # Pay (CapnIzzyDialogue(2)): every branch, then once more.
    for name, world in [("paid", dict(paid=True, coins=500)), ("broke", dict(coins=0)), ("short", dict(coins=199)),
                        ("remove-fails", dict(coins=200, remove_fails=True)), ("pays", dict(coins=200))]:
        case(f"izzy-pay-{name}", [open_(2)] + buttons(1, 1), **world)
    # Pirate Jackie's talk-to.
    case("jackie-place", [open_(None)] + buttons(1, 1, 1, 1, 1, 1, 1))
    case("jackie-what", [open_(None)] + buttons(1, 1, 1, 2, 1, 1, 1))
    case("jackie-trade", [open_(None)] + buttons(1, 1, 1, 3, 1, 1))
    case("jackie-leave", [open_(None)] + buttons(1, 1, 1, 5, 1))
    case("jackie-no-such-button", [open_(None)] + buttons(1, 1, 1, 6, 0))
    for button in [1, 2, 3, 4, 5]:
        case(f"jackie-diary-{button}", [open_(None)] + buttons(1, 1, 1, 4, 1, button, 1, 1, 1, 1))
    case("jackie-diary-claim", [open_(None)] + buttons(1, 1, 1, 4, 1, 1, 1, 1, 1, 1, 1), can_claim=True)
    case("jackie-diary-replace", [open_(None)] + buttons(1, 1, 1, 4, 1, 1, 1, 1), can_replace=True)
    case("jackie-diary-both", [open_(None)] + buttons(1, 1, 1, 4, 1, 1, 1), can_claim=True, can_replace=True)
    return cases
