"""The Goblin Diplomacy corpus: GDiplomacyCutscene's overrides, GoblinGeneralDialogue's Goblin Diplomacy branches at
every quest stage (each random argument, every option, with and without the armour, either general, the other
general missing), the cutscene's script with Grubfoot's changing-room pulse at stages 10, 20 and 30 through the
finish, each dialogue stage with and without the cutscene, GoblinDiplomacyPlugin's options (the crates, the armour's
wear), GoblinMailPlugin's dyeing and dye mixing, and GrubFoot's config."""

BASE = [2944, 3456, 0]
WARTFACE, BENTNOZE = 4494, 4493
NAMES = {"4494": "General Wartface", "4493": "General Bentnoze", "1763": "Red dye", "1765": "Yellow dye",
         "1767": "Blue dye", "1769": "Orange dye", "1771": "Green dye", "1773": "Purple dye"}
MAILS = {10: 286, 20: 287, 30: 288}
DYES = [1763, 1769, 1765, 1771, 1767, 1773, 4622, 11808, 6955]
CRATES = [16557, 16561, 16560, 16559]


def state(**changes):
    base = dict(stage=0, tlt=0, base=BASE, loc=[2957, 3570, 0], regionId=11830 + 5, npcLoc=[2957, 3512, 0],
                general=WARTFACE, found=[WARTFACE, BENTNOZE], foundLoc=[2957, 3513, 0], inv=[], varps={}, draws=[0],
                ticks=1000, attrs={}, names=NAMES, object=16613)
    base.update(changes)
    return base


def op(name, **fields):
    return dict(op=name, **fields)


def handle(button=0):
    return op("handle", button=button)


STARTED = [op("proto"), op("register"), op("instance"), op("configure"), op("start"), op("open")]
CUTSCENE = STARTED + [op("dialogue"), op("dOpen", arg="cutscene")]
TALK = [op("dialogue"), op("dOpen", arg="npc")]
# The cutscene's script: Grubfoot called (60, 61), sent to change (62), the pulse to its end, then the generals.
SCRIPT = [handle(), handle(), handle()] + [op("pulse", n=0)] * 17 + [handle()] * 8
STAGES = (list(range(-1, 2)) + list(range(10, 13)) + list(range(20, 23)) + list(range(30, 49)) + [50, 60, 61, 62]
          + list(range(99, 106)) + [119, 120, 121, 999])


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def requests():
    cases = []

    def add(ops, **extra):
        cases.append(dict(state=state(**extra), ops=ops))

    # The cutscene's overrides at every Grubfoot form.
    for stage in [0, 10, 20, 30, 100]:
        add(STARTED + [op("startLoc"), op("spawn")], stage=stage)
    for extra in [dict(base=None), dict(opens=False), dict(starts=False)]:
        add(STARTED + [op("startLoc")], stage=10, **extra)
    add([op("proto"), op("register"), op("instance"), op("startLoc"), op("spawn")])

    # Talking to either general outside the cutscene: each draw, every option, walked past its end.
    for stage in [0, 10, 20, 30, 40, -1]:
        for general in [WARTFACE, BENTNOZE]:
            for draw in range(4):
                for held in ([False, True] if stage in MAILS else [False]):
                    inv = [MAILS[stage]] if held else []
                    varps = {"62": {10: 1, 20: 4, 30: 5}.get(stage, 0)}
                    kw = dict(stage=stage, general=general, draws=[draw], inv=inv, varps=varps)
                    talk = TALK + [handle()] * 3
                    add(talk, **kw)
                    for button in [1, 2, 3, 4]:
                        add(talk + [handle(button)] + [handle()] * 14, **kw)
                    # The dye answers and the armour answers (stage 30's option).
                    add(talk + [handle(3), handle(), handle(), handle(), handle(), handle(2)] + [handle()] * 12, **kw)
                    add(talk + [handle(3), handle(), handle(), handle(), handle(), handle(1)] + [handle()] * 4, **kw)
    # Not here: The Lost Tribe at 43 and Goblin Diplomacy complete (goblin-general-dialogue's corpus, the content
    # port's branches).
    # The other general missing, the mail held at the start.
    add(TALK + [handle()] * 3 + [handle(3)] + [handle()] * 10, found=[])
    add(TALK + [handle()] * 3 + [handle(3)] + [handle()] * 10, stage=10, inv=[286], varps={"62": 1}, found=[])
    # The open's arguments.
    for arg in ["none", "null", "npcOther", "npcNull"]:
        add([op("dialogue"), op("dOpen", arg=arg)], stage=10)
    add([op("dialogue"), op("dOpen", arg="npc"), handle(), handle(), handle(), handle(3), handle()], stage=10, inv=[286],
        varps={"62": 1})

    # The cutscene's script at each stage, the armour held or not, through the finish.
    for stage, varp in [(10, 1), (20, 4), (30, 5), (0, 0)]:
        for held in [True, False]:
            inv = [MAILS.get(stage, 288)] if held else []
            add(CUTSCENE + SCRIPT, stage=stage, varps={"62": varp}, inv=inv)
        add(CUTSCENE + SCRIPT, stage=stage, varps={"62": varp}, inv=[MAILS.get(stage, 288)], draws=[3], general=BENTNOZE)
    add(CUTSCENE + [handle()] * 3 + [op("pulse", n=0)] * 3, stage=10, varps={"62": 1}, object=None)
    add(CUTSCENE + [handle()] * 3 + [op("pulse", n=0)] * 20 + [op("pulse", n=1)], stage=20, varps={"62": 4})

    # Every dialogue stage, with and without the cutscene, at each quest stage.
    for stage, varp in [(0, 0), (10, 1), (20, 4), (30, 5), (40, 0)]:
        for s in STAGES:
            for button in [0, 1, 2]:
                for start in [TALK, CUTSCENE]:
                    add(start + [op("stage", stage=s), handle(button), handle()], stage=stage, varps={"62": varp},
                        inv=[MAILS.get(stage, 288)])

    # GoblinDiplomacyPlugin: the armour's wear, the crates' search (due, not due, a full inventory), other nodes.
    for node, ids, option in [("item", [288, 286, 287, 9054, 1], "wear"), ("scenery", CRATES + [1], "search"),
                              ("item", [288], "search"), ("scenery", [16557], "wear")]:
        for i in ids:
            add([op("plugin"), op("option", node=node, id=i, option=option), op("isWalk", node=node, id=i)])
    for crate in CRATES:
        add([op("plugin"), op("option", node="scenery", id=crate, option="search"),
             op("option", node="scenery", id=crate, option="search")])
        add([op("plugin"), op("option", node="scenery", id=crate, option="search")], attrs={f"crate:{crate}": 1000})
        add([op("plugin"), op("option", node="scenery", id=crate, option="search")], attrs={f"crate:{crate}": 999})
        add([op("plugin"), op("option", node="scenery", id=crate, option="search")], full=True)

    # GoblinMailPlugin: each dye on the armour and back, the dye mixes, the misses.
    pairs = [(d, 288) for d in DYES] + [(288, d) for d in DYES] + [(288, 288), (288, 1), (1, 288)]
    pairs += [(a, b) for a in [1763, 1765, 1767, 1769] for b in [1763, 1765, 1767, 1769] if a != b]
    for used, with_ in pairs:
        for inv in [[used, with_], []]:
            add([op("mail"), op("use", used=used, **{"with": with_})], inv=inv)

    # GrubFoot's config.
    for varp in [0, 1, 4, 5, 6, 7, -1]:
        add([op("forConfig")], varps={"62": varp})
    for t in ["NORMAL", "ORANGE", "BLUE", "BROWN"]:
        add([op("setConfig", type=t), op("forConfig")])
    return cases
