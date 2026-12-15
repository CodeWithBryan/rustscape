"""Designed corpus for the ship travel classes."""

SEAMAN = "content.global.travel.ship.SeamanDialoguePlugin"
SEAMAN_LISTENER = "content.region.asgarnia.portsarim.handlers.SeamanListener"
CUSTOMS = "content.region.karamja.dialogue.CustomsOfficerDialogue"
CUSTOMS_PLUGIN = "content.region.karamja.handlers.CustomsOfficerPlugin"
BARNABY = "content.region.kandarin.ardougne.dialogue.CaptainBarnabyListener"
MONK = "content.region.asgarnia.portsarim.dialogue.MonkOfEntranaDialogue"
ENTRANA = "content.region.misc.entrana.handlers.EntranaListeners"
PORTS = "content.region.asgarnia.portsarim.handlers.PortsObjectPlugin"
# The class scan's order: scan.contentInterfaces, then scan.initializable.
ALL = [SEAMAN_LISTENER, BARNABY, ENTRANA, SEAMAN, MONK, PORTS, CUSTOMS, CUSTOMS_PLUGIN]

SHIPS = ["PORT_SARIM_TO_ENTRANA", "ENTRANA_TO_PORT_SARIM", "PORT_SARIM_TO_CRANDOR", "CRANDOR_TO_PORT_SARIM",
         "PORT_SARIM_TO_KARAMAJA", "KARAMJAMA_TO_PORT_SARIM", "ARDOUGNE_TO_BRIMHAVEN", "BRIMHAVEN_TO_ARDOUGNE",
         "CAIRN_ISLAND_TO_PORT_KHAZARD", "PORT_KHAZARD_TO_SHIP_YARD", "SHIP_YARD_TO_PORT_KHAZARD",
         "CAIRN_ISLAND_TO_PORT_SARIM", "PORT_SARIM_TO_PEST_CONTROL", "PEST_TO_PORT_SARIM", "FELDIP_TO_KARAMJA",
         "KARAMJA_TO_FELDIP"]

# PortsObjectPlugin's registrations: (id, option).
PORT_OBJECTS = [(i, "cross") for i in [2412, 2413, 17404, 17405, 2083, 2084, 14304, 14305, 2593, 2415, 2414, 2081,
                                       2082, 17398, 17399, 17394, 17395, 69, 17401, 17400, 2087, 2088, 2086, 2085,
                                       17402, 17403, 17392, 17393, 11209, 14307, 14306, 2594]]
PORT_OBJECTS += [(2590, "climb-down"), (2592, "climb-up")]

BRIMHAVEN = [2771, 3227, 0]
KARAMJA = [2954, 3147, 0]


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(coins=0, rum=0, ring=False, gloves=False, glove=None, quest=False, levels=(), tasks=(), entrana=True,
          at=(3029, 3217, 0), remove_fails=False, ds_stage=0, ds_ship=False, npcs=()):
    inventory = {}
    if coins:
        inventory["995"] = coins
    if rum:
        inventory["431"] = rum
    quests = {}
    if quest:
        quests["PIRATES_TREASURE"] = 100
    if ds_stage:
        quests["DRAGON_SLAYER"] = ds_stage
    return dict(inventory=inventory, worn={"12": 6465} if ring else {}, glove=glove, quests=quests,
                levels={k: True for k in levels} | ({"KARAMJA:0": True} if gloves else {}),
                tasks={k: True for k in tasks}, entrana=entrana, x=at[0], y=at[1], z=at[2], removeFails=remove_fails,
                dsShip=ds_ship, npcs={str(n): True for n in npcs})


def register(*classes):
    return [dict(op="register", **{"class": c}) for c in classes]


def open_(key, npc=None, fare=False):
    return dict(op="open", key=key, npc=key if npc is None else npc, fare=fare)


def buttons(*presses):
    return [dict(op="handle", button=b) for b in presses]


def files(*presses):
    return [dict(op="file", button=b) for b in presses]


def interact(type_, id_, option, at=None):
    op = dict(op="interact", type=type_, id=id_, option=option)
    if at is not None:
        op["at"] = at
    return op


def option(type_, id_, name):
    return dict(op="option", type=type_, id=id_, option=name)


def pulses(n):
    return [dict(op="pulse")] * n


def requests():
    cases = []

    def case(name, ops, **world):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**world), ops=ops))

    case("register-all", register(*ALL))
    case("ships", [dict(op="ships")])
    # ShipTravelPulse for every ship, to its end and once more.
    for ship in SHIPS:
        case(f"pulse-{ship.lower()}", [dict(op="sail", ship=ship)] + pulses(25))

    # SeamanDialoguePlugin (376-378): Talk-to, every option, with and without the ring, the gloves and the coins.
    for key in [376, 377, 378]:
        for ring in [False, True]:
            for gloves in [False, True]:
                for coins in [0, 15, 30]:
                    tag = f"{key}-ring{int(ring)}-gloves{int(gloves)}-coins{coins}"
                    world = dict(ring=ring, gloves=gloves, coins=coins)
                    case(f"seaman-yes-{tag}", register(SEAMAN) + [open_(key)] + buttons(1, 1, 1, 1, 1, 1), **world)
                    if coins == 30:
                        case(f"seaman-no-{tag}", register(SEAMAN) + [open_(key)] + buttons(1, 1, 2, 1, 1), **world)
                        case(f"seaman-charm-{tag}", register(SEAMAN) + [open_(key)] + buttons(1, 1, 3, 1, 1, 1, 1),
                             **world)
                        case(f"seaman-button4-{tag}", register(SEAMAN) + [open_(key)] + buttons(1, 1, 4, 1), **world)
    # Pay-fare (open with a second argument): the quest, the ring, the gloves, the coins.
    for key in [376, 377, 378]:
        for quest in [False, True]:
            for ring in [False, True]:
                for gloves in [False, True]:
                    for coins in [0, 15, 30]:
                        tag = f"{key}-q{int(quest)}-ring{int(ring)}-gloves{int(gloves)}-coins{coins}"
                        case(f"seaman-fare-{tag}", register(SEAMAN) + [open_(key, fare=True)] + buttons(1, 1, 1, 1),
                             quest=quest, ring=ring, gloves=gloves, coins=coins)
    case("seaman-fare-remove-fails", register(SEAMAN) + [open_(377, fare=True)] + buttons(1), quest=True, coins=30,
         remove_fails=True)
    case("seaman-charm-done", register(SEAMAN) + [open_(377)] + buttons(1, 1, 3, 1, 1, 1), ring=True,
         tasks=["FALADOR:1:10"])
    case("seaman-no-key", register(SEAMAN) + [open_(379)])

    # SeamanListener: "pay-fare" on any NPC opens its dialogue with the fare argument.
    for npc in [376, 377, 378, 380, 381, 4974, 1]:
        case(f"seaman-listener-{npc}", register(SEAMAN_LISTENER) + [interact("NPC", npc, "pay-fare"),
                                                                   interact("NPC", npc, "talk-to")])

    # CustomsOfficerDialogue (380): Talk-to, every branch, at Brimhaven, Karamja and elsewhere.
    for place, at in [("brimhaven", BRIMHAVEN), ("karamja", KARAMJA), ("elsewhere", [3000, 3000, 0])]:
        for glove in [None, 0, 2]:
            for coins in [0, 15, 30]:
                tag = f"{place}-glove{glove}-coins{coins}"
                world = dict(at=at, glove=glove, coins=coins)
                case(f"customs-search-ok-{tag}", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 2, 1, 1, 1, 1, 1),
                     **world)
        case(f"customs-search-no-{place}", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 2, 1, 1, 2, 1, 1),
             at=at, coins=30)
        case(f"customs-fare-{place}", register(CUSTOMS) + [open_(380, fare=True)] + buttons(1, 1, 1, 1),
             at=at, coins=30, quest=True)
    case("customs-why", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 1, 1, 1, 1))
    case("customs-refuse", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 3, 1, 1, 1))
    case("customs-customs", register(CUSTOMS) + [open_(380)] + buttons(1, 2, 1, 1, 1))
    case("customs-button-3", register(CUSTOMS) + [open_(380)] + buttons(1, 3, 1))
    case("customs-button-4", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 4, 1))
    case("customs-pay-button-3", register(CUSTOMS) + [open_(380, fare=True)] + buttons(1, 3, 1), quest=True,
         coins=30)
    case("customs-remove-fails", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 2, 1, 1, 1, 1, 1),
         at=KARAMJA, coins=30, remove_fails=True)
    for rum in [1, 2, 3, 4, 5]:
        case(f"customs-search-rum-{rum}", register(CUSTOMS) + [open_(380)] + buttons(1, 1, 1, 1, 2, 1, 1, 1),
             at=KARAMJA, coins=30, rum=rum)
        case(f"customs-fare-rum-{rum}", register(CUSTOMS) + [open_(380, fare=True)] + buttons(1, 1, 1),
             at=KARAMJA, coins=30, rum=rum, quest=True)
    case("customs-fare-no-quest", register(CUSTOMS) + [open_(380, fare=True)] + buttons(1, 1),
         at=KARAMJA, coins=30, rum=1)
    case("customs-no-381", register(CUSTOMS) + [open_(381)])

    # CustomsOfficerPlugin: "option:pay-fare" on 380 and 381.
    for npc in [380, 381, 382]:
        for quest in [False, True]:
            case(f"customs-plugin-{npc}-q{int(quest)}", register(CUSTOMS_PLUGIN) + [option("NPC", npc, "pay-fare")],
                 quest=quest)

    # CaptainBarnabyListener (4974): Talk-to's file, and Pay-fare.
    for coins in [0, 29, 30, 100]:
        case(f"barnaby-talk-yes-{coins}", register(BARNABY) + [interact("NPC", 4974, "talk-to")]
             + files(0, 1, 1, 1, 1, 1), coins=coins)
        case(f"barnaby-pay-{coins}", register(BARNABY) + [interact("NPC", 4974, "pay-fare")], coins=coins)
    case("barnaby-talk-no", register(BARNABY) + [interact("NPC", 4974, "talk-to")] + files(0, 1, 1, 2, 1))
    case("barnaby-talk-button3", register(BARNABY) + [interact("NPC", 4974, "talk-to")] + files(0, 1, 1, 3, 1, 1))
    case("barnaby-remove-fails", register(BARNABY) + [interact("NPC", 4974, "pay-fare")], coins=30,
         remove_fails=True)
    case("barnaby-other-npc", register(BARNABY) + [interact("NPC", 4975, "talk-to")])

    # MonkOfEntranaDialogue: the Port Sarim monks and the Entrana monks, every option, with and without armour.
    for key in [2728, 657, 2729]:
        for entrana in [True, False]:
            for done in [False, True]:
                tasks = ["FALADOR:0:14"] if done else []
                case(f"monk-go-{key}-e{int(entrana)}-d{int(done)}", register(MONK) + [open_(key)]
                     + buttons(1, 2, 1, 1, 1, 1, 1), entrana=entrana, tasks=tasks)
        case(f"monk-no-{key}", register(MONK) + [open_(key)] + buttons(1, 1, 1, 1))
        case(f"monk-button3-{key}", register(MONK) + [open_(key)] + buttons(1, 3, 1))
    for key in [2730, 2731, 658]:
        case(f"monk-leave-{key}", register(MONK) + [open_(key)] + buttons(1, 1, 1, 1, 1))
        case(f"monk-stay-{key}", register(MONK) + [open_(key)] + buttons(1, 2, 1, 1))
        case(f"monk-button3-{key}", register(MONK) + [open_(key)] + buttons(1, 3, 1))
    case("monk-other-npc", register(MONK) + [open_(2728, npc=2730)] + buttons(1, 1, 1, 1))

    # EntranaListeners: "take-boat" on each monk, the armour check's file.
    for npc in [2730, 658, 2731]:
        case(f"take-boat-leave-{npc}", register(ENTRANA) + [interact("NPC", npc, "take-boat")])
    for npc in [2728, 657, 2729]:
        for done in [False, True]:
            tasks = ["FALADOR:0:14"] if done else []
            case(f"take-boat-go-{npc}-d{int(done)}", register(ENTRANA) + [interact("NPC", npc, "take-boat")],
                 tasks=tasks)
        case(f"take-boat-refused-{npc}", register(ENTRANA) + [interact("NPC", npc, "take-boat")] + files(0, 1, 1),
             entrana=False)
    case("take-boat-other", register(ENTRANA) + [interact("NPC", 2732, "take-boat")])

    # PortsObjectPlugin: every scenery id and option.
    for id_, name in PORT_OBJECTS:
        case(f"ports-{id_}-{name}", register(PORTS) + [option("SCENERY", id_, name)])
    for stage, ship, found in [(100, False, True), (100, False, False), (0, False, True), (0, True, True),
                               (50, True, False), (50, False, False)]:
        case(f"ports-2593-s{stage}-ship{int(ship)}-npc{int(found)}", register(PORTS) + [option("SCENERY", 2593, "cross")],
             ds_stage=stage, ds_ship=ship, npcs=[744] if found else [])
    case("ports-69-found", register(PORTS) + [option("SCENERY", 69, "cross")], npcs=[563])
    case("ports-2412-other-option", register(PORTS) + [option("SCENERY", 2412, "climb-up")])
    case("ports-2590-cross", register(PORTS) + [option("SCENERY", 2590, "cross")])

    # A whole journey: Port Sarim to Karamja by the seaman's fare and back by the customs officer.
    case("journey-karamja", register(*ALL) + [interact("NPC", 377, "pay-fare"), open_(377, fare=True)] + pulses(10)
         + [option("SCENERY", 2082, "cross"), interact("NPC", 380, "pay-fare"), open_(380, fare=True)]
         + buttons(1, 1, 1) + pulses(9), quest=True, coins=60, at=KARAMJA)
    return cases
