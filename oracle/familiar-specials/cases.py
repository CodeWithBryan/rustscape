"""Designed corpus for the combat familiar classes: construction, the special move against every kind of target and
answer, and the pulses each special submits."""
import copy

CLASSES = [
    ("SpiritWolfNPC", 6829), ("ThornySnailNPC", 6806), ("ArcticBearNPC", 6839), ("SpiritJellyNPC", 6992),
    ("SpiritLarupiaNPC", 7337), ("BronzeMinotaurNPC", 6853), ("IronMinotaurNPC", 6855), ("SteelMinotaurNPC", 6857),
    ("MithrilMinotaurNPC", 6859), ("AdamantMinotaurNPC", 6861), ("RuneMinotaurNPC", 6863),
]
F, P = [3200, 3200, 0], [3201, 3200, 0]
# Target tiles around the familiar: east, west, north, south, diagonal, far, the same tile.
TILES = [[3204, 3201, 0], [3195, 3199, 0], [3201, 3206, 0], [3200, 3193, 0], [3203, 3203, 0], [3210, 3200, 0], [3200, 3200, 0]]


def base(**changes):
    state = dict(locations=dict(f=F, p=P, t=TILES[0]), target="npc", targetId=1, walkRadius=6, canCombatSpecial=True,
                 canAttack=True, accurate=True, draws=[3, 7, 5, 2], level=40, cutscene=False, wolfDial=False)
    state.update(changes)
    return state


def case(name, ident, state, specials=1, pulses=0, construct_only=False):
    ops = [dict(op="construct")]
    if not construct_only:
        ops += [dict(op="special")] * specials + [dict(op="pulse")] * pulses
    return {"class": name, "id": ident, "state": state, "ops": ops}


def at(tile, **changes):
    state = base(**changes)
    state["locations"] = dict(state["locations"], t=tile)
    return state


def requests():
    out = []
    for name, ident in CLASSES:
        out.append(case(name, ident, base(), construct_only=True))
        out.append(case(name, ident + 1, base(), construct_only=True))
        out.append(case(name, ident, base(canCombatSpecial=False, canAttack=False)))
        for kind in ["player", "other", None]:
            out.append(case(name, ident, base(target=kind), pulses=0))
        out.append(case(name, ident, base(target="player"), pulses=1))
        for tile in TILES:
            for accurate in [True, False]:
                out.append(case(name, ident, at(tile, accurate=accurate), pulses=1))
        for draws in [[0, 0], [9, 5], [9, 6], [20, 9], [1, 3]]:
            out.append(case(name, ident, base(draws=draws + [4, 4]), pulses=1))
        out.append(case(name, ident, base(), specials=2, pulses=2))
        for level in [0, 1, 3, 99]:
            out.append(case(name, ident, base(level=level)))
        if name == "SpiritWolfNPC":
            for radius in [0, 20, 21, 100]:
                out.append(case(name, ident, base(walkRadius=radius), pulses=1))
            for target in [6990, 1]:
                for dial in [False, True]:
                    for attack in [True, False]:
                        out.append(case(name, ident, base(cutscene=True, wolfDial=dial, targetId=target, canAttack=attack), pulses=1))
            out.append(case(name, ident, base(cutscene=True, target="player")))
            out.append(case(name, ident, base(cutscene=True), construct_only=True))
            for tile in TILES:
                out.append(case(name, ident, at(tile, canAttack=False), pulses=1))
        # A pulse with nothing submitted: the driver's list is empty.
        out.append(case(name, ident, base(canCombatSpecial=False, canAttack=False), pulses=1))
    return out


def census(out):
    kinds = {}
    for row in out:
        kinds[row["class"]] = kinds.get(row["class"], 0) + 1
    return dict(sorted(kinds.items()))
