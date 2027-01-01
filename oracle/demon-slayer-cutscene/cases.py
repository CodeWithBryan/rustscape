"""The Demon Slayer cutscene corpus: DemonSlayerCutscene's and WallyCutscenePlugin's overrides (enter, leave and
locationUpdate at every quest stage, with and without Silverlight carried or worn, near and far from the circle),
the summoning script through Denath's flight and the dark wizards' attack, Delrith's two deaths, every incantation
(right, wrong, each word, out of range), the banishing; GypsyArisDialogue's branches at every quest stage (each
open argument, every option path, the fortune with and without a coin) and the Wally cutscene's script with both
of its pulses; and DemonSlayer's incantation generator over shuffle draws."""
import itertools

BASE = [3200, 3328, 0]
# The circle's centre is base + (27, 42).
CENTRE = [BASE[0] + 27, BASE[1] + 42, 0]
SILVERLIGHT = 2402
RIGHT = "Carlem... Aber... Purchai... Camerinthum... Gabindo"
# The buttons that type RIGHT (WORDS: Carlem, Aber, Camerinthum, Purchai, Gabindo).
RIGHT_BUTTONS = [1, 2, 4, 3, 5]
QUEST_STAGES = [0, 10, 20, 30, 100, 5, -1]


def state(**changes):
    base = dict(stage=0, base=BASE, loc=[BASE[0] + 29, BASE[1] + 47, 0], regionId=13108, talker=882,
                npcLoc=[3203, 3424, 0], found=[882], foundLoc=[3203, 3424, 0], inv=[], worn=[], draws=[0, 0, 0, 0],
                attrs={})
    base.update(changes)
    return base


def op(name, **fields):
    return dict(op=name, **fields)


def handle(button=0):
    return op("handle", button=button)


DS = [op("proto", which="ds"), op("register"), op("instance"), op("configure"), op("start"), op("open")]
WALLY = [op("proto", which="wally"), op("instance"), op("configure"), op("start"), op("open")]
DENATH = DS + [op("dialogue", kind="denath"), op("dOpen", arg="cutscene")]
# The summoning: Arise (0), the spell (1) and its pulse to Delrith's rising, Who's that (2), Denath (3, 4), the fight (5).
SUMMONING = [handle(), handle()] + [op("pulse", n=0)] * 7 + [handle()] * 4
FIGHT = DENATH + SUMMONING
DELRITH = [op("dialogue", kind="delrith"), op("dOpen", arg="none")]
# Wally: his cry (200), the swing pulse, the incantation (201, 202), the vortex (203) with its pulse, the stone (204),
# the end (205).
WALLY_SCRIPT = ([handle(), op("pulse", n=0), handle(), handle(), handle()] + [op("pulse", n=1)] * 7
                + [handle(), handle(), handle()])
GYPSY_WALLY = WALLY + [op("dialogue", kind="gypsy"), op("dOpen", arg="cutscene")]


def census(out):
    kinds = {}
    for case in out:
        for request, result in zip(case["ops"], case["expected"]):
            key = request["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def incantation_buttons(buttons):
    """Delrith's dialogue typing the words of `buttons`, with each word's options."""
    ops = []
    for b in buttons:
        ops += [handle(), handle(b)]
    return ops


def requests():
    cases = []

    def add(ops, **extra):
        cases.append(dict(state=state(**extra), ops=ops))

    # The overrides of both cutscenes, with each missing input.
    for start in [DS, WALLY]:
        tail = [op("startLoc"), op("spawn"), op("fade"), op("end")]
        add(start + tail)
        for extra in [dict(base=None), dict(opens=False), dict(starts=False), dict(found=[])]:
            add(start + tail, stage=30, **extra)
        add(start[:3] + tail)
        add(start[:1] + [op("instance"), op("open")])
    add([op("proto", which="ds"), op("instance"), op("start"), op("open")])

    # enter at every quest stage, cutscene flag and Silverlight; an NPC entering.
    for stage in QUEST_STAGES:
        for flag in [None, True, False]:
            for inv, worn in [([], []), ([SILVERLIGHT], []), ([], [SILVERLIGHT]), ([SILVERLIGHT], [SILVERLIGHT])]:
                attrs = {} if flag is None else {"demon-slayer:cutscene": flag}
                add([op("proto", which="ds"), op("instance"), op("enter"), op("enter")], stage=stage, attrs=attrs,
                    inv=inv, worn=worn)
    add([op("proto", which="ds"), op("instance"), op("enter", who="npc")], stage=30, inv=[SILVERLIGHT])
    add([op("proto", which="ds"), op("instance"), op("enter")], stage=30, quest=False)
    add([op("proto", which="wally"), op("instance"), op("enter"), op("leave"), op("locUpdate")], stage=30,
        inv=[SILVERLIGHT])

    # locationUpdate and leave by distance from the centre, the flag, the base, an NPC, logout.
    for dx, dy in [(0, 0), (8, 0), (6, 6), (9, 0), (13, 0), (10, 9), (14, 0), (0, -14), (30, 30)]:
        loc = [CENTRE[0] + dx, CENTRE[1] + dy, 0]
        for flag in [None, True]:
            attrs = {} if flag is None else {"demon-slayer:cutscene": flag}
            for logout in [False, True]:
                add([op("proto", which="ds"), op("instance"), op("locUpdate"), op("leave", logout=logout),
                     op("leave")], loc=loc, attrs=attrs)
            add([op("proto", which="ds"), op("instance"), op("locUpdate"), op("leave")], loc=loc, attrs=attrs,
                base=None)
    add([op("proto", which="ds"), op("instance"), op("locUpdate", who="npc"), op("leave", who="npc")])

    # The summoning script to the fight, then Delrith's two deaths, at each pulse count.
    for stage in [30, 0]:
        add(FIGHT + [op("death"), op("death"), op("death", killer="none")], stage=stage)
    add(FIGHT + [op("wizardInit", n=0), op("wizardTick", n=0), op("wizardTick", n=2), op("wizardInit", n=3)])
    add(DENATH + [op("wizardInit", n=0), op("wizardTick", n=0), op("wizardInit", n=1), op("wizardTick", n=2)])
    add([op("proto", which="ds"), op("instance"), op("start"), op("open"), op("dialogue", kind="denath"),
         op("dOpen", arg="cutscene"), op("wizardInit", n=0), op("wizardTick", n=0)] + SUMMONING
        + [op("wizardTick", n=0), op("death")])
    add(DENATH + [handle(), handle()] + [op("pulse", n=0)] * 3 + [op("death")])
    add(DENATH + [handle(), handle(), handle(), op("pulse", n=0)])
    add(DENATH + [handle()] * 8)
    for extra in [dict(base=None), dict(loc=[3100, 3100, 0])]:
        add(DS[:4] + [op("set", state=extra), op("start"), op("open"), op("dialogue", kind="denath"),
                      op("dOpen", arg="cutscene")] + SUMMONING)
    # Denath's opens and every stage, with and without the cutscene.
    for arg in ["none", "null", "npc", "npcOther", "npcNull", "nullCutscene", "otherCutscene"]:
        add(DS + [op("dialogue", kind="denath"), op("dOpen", arg=arg), handle(), handle()])
    for s in range(-1, 8):
        for start in [DENATH, [op("dialogue", kind="denath"), op("dOpen", arg="npc")],
                      [op("proto", which="ds"), op("instance"), op("dialogue", kind="denath"),
                       op("dOpen", arg="cutscene")]]:
            add(start + [op("stage", stage=s), handle(), handle(), op("pulse", n=0)])

    # The incantation: right, wrong, each word in each place, out of range, without the cutscene; then the banishing.
    stored = {"demon-slayer:incantation": RIGHT}
    for stage in [30, 100]:
        add(FIGHT + [op("death")] + DELRITH + incantation_buttons(RIGHT_BUTTONS)
            + [handle(), op("pulse", n=1), handle(), op("pulse", n=2)], stage=stage, attrs=stored)
    add(FIGHT + DELRITH + incantation_buttons(RIGHT_BUTTONS) + [op("pulse", n=1)], attrs=stored, stage=30)
    add(FIGHT + [op("death")] + DELRITH + incantation_buttons([1, 2, 3, 4, 5]) + [handle(), handle(), handle()],
        attrs=stored, stage=30)
    for place in range(5):
        for word in range(1, 6):
            buttons = list(RIGHT_BUTTONS)
            if buttons[place] == word:
                continue
            buttons[place] = word
            add(FIGHT + DELRITH + incantation_buttons(buttons) + [handle(), handle()], attrs=stored, stage=30)
    for bad in [0, 6, -1]:
        add(FIGHT + DELRITH + [handle(), handle(bad), handle(), handle(1)], attrs=stored, stage=30)
    for draws in [[0, 0, 0, 0], [4, 3, 2, 1], [1, 0, 1, 0], [3, 1, 0, 1]]:
        add(FIGHT + DELRITH + incantation_buttons(RIGHT_BUTTONS) + [handle()], draws=draws, stage=30)
        add(FIGHT + DELRITH + incantation_buttons([5, 4, 3, 2, 1]) + [handle()], draws=draws, stage=30)
    # Delrith's dialogue without the cutscene, and walked on past its end.
    add(DELRITH + incantation_buttons(RIGHT_BUTTONS) + [handle(), handle()], attrs=stored)
    add(DELRITH + incantation_buttons([1, 1, 1, 1, 1]) + [handle(), handle(), handle()], attrs=stored)
    add(DELRITH + incantation_buttons(RIGHT_BUTTONS * 2) + [handle()], attrs=stored)
    add(FIGHT + DELRITH + incantation_buttons(RIGHT_BUTTONS) + [handle(), handle(), op("pulse", n=1),
                                                                 op("pulse", n=2), op("pulse", n=3)],
        attrs=stored, stage=30)
    for s in range(-1, 6):
        add(FIGHT + DELRITH + [op("stage", stage=s), handle(1), handle(), handle()], attrs=stored, stage=30)

    # The incantation generator over shuffle draws, saved and not.
    for draws in itertools.product(range(5), [0, 3], [0, 2], [0, 1]):
        add([op("generate"), op("incantation"), op("generate")], draws=list(draws))
    add([op("incantation"), op("generate")], attrs={"demon-slayer:incantation": "Aber"})
    add([op("incantation")], draws=[5, 0, 0, 0])

    # Gypsy Aris at every quest stage, each open argument, every option path, with and without a coin.
    talk = [op("dialogue", kind="gypsy"), op("dOpen", arg="npc")]
    for stage in QUEST_STAGES:
        for inv in [[], [995]]:
            for first in range(5):
                for then in range(5):
                    add(talk + [handle(first)] * 4 + [handle(then)] * 26, stage=stage, inv=inv)
            for path in itertools.product([1, 2, 3], repeat=3):
                walk = []
                for b in path:
                    walk += [handle()] * 3 + [handle(b)]
                add(talk + walk + [handle()] * 12, stage=stage, inv=inv)
        for arg in ["none", "null", "npcOther", "npcNull", "nullCutscene", "otherCutscene", "npc"]:
            add([op("dialogue", kind="gypsy"), op("dOpen", arg=arg), handle(), handle(1), handle()], stage=stage)
        add(GYPSY_WALLY + [handle(), handle(1), handle(), handle(), handle(4), handle()], stage=stage)
    add(talk + [handle()] * 5, quest=False)
    add([op("dialogue", kind="gypsy"), handle()], stage=10)
    # Each Gypsy stage directly, at each quest stage, with and without a cutscene.
    gypsy_stages = ([-1, 0] + list(range(1, 5)) + list(range(10, 19)) + [20, 21, 22, 30, 31, 40, 41, 42]
                    + list(range(50, 58)) + list(range(110, 114)) + list(range(120, 124)) + list(range(130, 135))
                    + [180] + list(range(200, 206)) + [999])
    for stage in [0, 10, 20, 30, 100]:
        for s in gypsy_stages:
            for start in [talk, GYPSY_WALLY]:
                add(start + [op("stage", stage=s), handle(1), handle(2)], stage=stage, inv=[995],
                    attrs={"demon-slayer:incantation": RIGHT})
    # The fortune: the coin taken, missing; the Gypsy missing.
    add(talk + [handle(), handle(), handle(1), handle(), handle()], inv=[995, 995])
    add([op("dialogue", kind="gypsy"), op("dOpen", arg="nullCutscene"), op("stage", stage=10), handle(), handle()],
        inv=[995])

    # The Wally cutscene's script: with each draw, a stored incantation, no base, no cutscene, the fade's reopening.
    for draws in [[0, 0, 0, 0], [4, 3, 2, 1], [2, 2, 1, 0]]:
        add(GYPSY_WALLY + WALLY_SCRIPT + [op("fade")], draws=draws)
    add(GYPSY_WALLY + WALLY_SCRIPT, attrs={"demon-slayer:incantation": RIGHT})
    add(GYPSY_WALLY + [op("set", state=dict(base=None))] + WALLY_SCRIPT)
    add([op("proto", which="wally"), op("instance"), op("dialogue", kind="gypsy"), op("dOpen", arg="cutscene")]
        + [op("set", state=dict(base=None))] + WALLY_SCRIPT)
    add([op("dialogue", kind="gypsy"), op("dOpen", arg="npcNull")] + WALLY_SCRIPT)
    add([op("dialogue", kind="gypsy"), op("dOpen", arg="npcOther")] + WALLY_SCRIPT)
    add(GYPSY_WALLY + [handle(), handle(), handle(), handle()] + [op("pulse", n=1)] * 2 + [op("pulse", n=0)]
        + [op("pulse", n=1)] * 6 + [handle()] * 3)
    add(GYPSY_WALLY + [op("stage", stage=203), handle(), op("pulse", n=0), op("pulse", n=0), op("pulse", n=0),
                       op("pulse", n=0)])
    add(GYPSY_WALLY + WALLY_SCRIPT + [op("fade"), op("dialogue", kind="gypsy"), op("dOpen", arg="cutscene"),
                                      handle(), handle(), handle(1)] + [handle()] * 4, stage=10)
    return cases
