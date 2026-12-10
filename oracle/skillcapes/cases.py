"""Designed skillcape corpus. Cape ids are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
SERVER = ROOT / "reference/server/Server/src/main"


def skillcapes():
    text = (SERVER / "core/game/global/Skillcape.java").read_bytes().replace(b"\r", b"").decode("utf-8")
    ids = [int(x) for x in re.search(r"SKILLCAPES = \{([^}]*)\}", text).group(1).split(",")]
    if len(ids) != 24:
        raise RuntimeError("Skillcape.SKILLCAPES differs from the 24 capes this corpus expects")
    return ids


def data_ids():
    text = (SERVER / "content/data/skill/SkillcapePerks.java").read_bytes().replace(b"\r", b"").decode("utf-8")
    return [int(x) for row in re.findall(r"^\t[A-Z_]+\(([\d, ]+)\)", text, re.M) for x in row.split(",")]


PERKS = [
    "BAREFISTED_SMITHING", "DIVINE_FAVOR", "CONSTANT_GLOW", "PRECISION_MINER", "GREAT_AIM", "NEST_HUNTER",
    "PRECISION_STRIKES", "FINE_ATTUNEMENT", "GRAND_BULLWARK", "ACCURATE_MARKSMAN", "DAMAGE_SPONG", "MARATHON_RUNNER",
    "LIBRARIAN_MAGUS", "ABYSS_WARPING", "SEED_ATTRACTION", "TRICKS_OF_THE_TRADE", "HASTY_COOKING", "SMOOTH_HANDS",
    "PET_MASTERY", "BREWMASTER", "NONE",
]
ATTRIBUTES = {
    "CONSTANT_GLOW": "cape_perks:eternal-glow", "PRECISION_STRIKES": "cape_perks:precision-strikes",
    "LIBRARIAN_MAGUS": "cape_perks:librarian-magus", "DAMAGE_SPONG": "cape_perks:damage-sponge",
}
IKOV = [2639, 9738, 0]
LUMBRIDGE = [3222, 3218, 0]


def state(**changes):
    base = dict(name="alice", location=LUMBRIDGE, attr={}, levels={}, mastered=0, freeSlots=28, coins=99000,
                removes=True, adds=True, inventory=[None] * 4, equipment=[None] * 3, bank=[None] * 2, rack=[],
                store={}, perks=True)
    base.update(changes)
    return base


def op(kind, **args):
    return dict(op=kind, **args)


STATE = op("state")


def requests():
    capes = skillcapes()
    ids = data_ids()
    cases = [dict(state=state(), ops=[op("registrations"), op("tables")])]
    probe = sorted({i + d for i in set(capes) | set(ids) for d in (-1, 0, 1, 2, 3)} | {-1, 0, 995, 9699, 9700, 14836, 65535})
    cases.append(dict(state=state(), ops=[op("forId", id=i) for i in probe]))
    cases.append(dict(state=state(), ops=[op("capeIndex", id=i) for i in probe]))
    cases.append(dict(state=state(), ops=[op("trimmed", skill=s) for s in range(-1, 26)]))
    # isMaster and getItems over the levels and the mastered count.
    for skill in [-1, 0, 7, 23, 24, 25]:
        for level in [1, 98, 99, 100]:
            cases.append(dict(state=state(levels={str(skill): level}), ops=[op("isMaster", skill=skill)]))
        for mastered in [0, 1, 2, 24]:
            cases.append(dict(state=state(mastered=mastered), ops=[op("items", skill=skill)]))
    # purchase: each skill, then each requirement in order.
    for skill in range(-1, 25):
        cases.append(dict(state=state(levels={str(skill): 99}, mastered=1), ops=[op("purchase", skill=skill)]))
        cases.append(dict(state=state(levels={str(skill): 99}, mastered=3), ops=[op("purchase", skill=skill)]))
    for level in [98, 99]:
        for free in [0, 1, 2, 28]:
            for coins in [0, 98999, 99000, 200000]:
                for removes in [False, True]:
                    for adds in [False, True]:
                        cases.append(dict(state=state(levels={"5": level}, freeSlots=free, coins=coins, removes=removes,
                                                      adds=adds), ops=[op("purchase", skill=5)]))
    # trim: every cape (and its neighbours) in each container and the rack.
    neighbours = sorted({c + d for c in capes for d in (-1, 0, 1, 2)} | {1, 995, 9699, 9700})
    for start in range(0, len(neighbours), 4):
        chunk = neighbours[start:start + 4]
        slots = [[i, n + 1] for n, i in enumerate(chunk)] + [None]
        cases.append(dict(state=state(inventory=slots, equipment=list(reversed(slots)), bank=[None, [chunk[0], 7]],
                                      rack=chunk), ops=[op("trim"), STATE]))
    cases.append(dict(state=state(inventory=[], equipment=[], bank=[], rack=[]), ops=[op("trim"), STATE]))
    # A rack that already holds the trimmed cape keeps it where it is.
    cases.append(dict(state=state(rack=[9748, 9747, 9750, 9751, 9753]), ops=[op("trim"), STATE, op("trim"), STATE]))
    # isActive, activate and deactivate of every perk, with perks on, off and without settings.
    for perks in [True, False, None]:
        base = state(perks=perks) if perks is not None else {k: v for k, v in state().items() if k != "perks"}
        cases.append(dict(state=base, ops=[x for p in PERKS for x in [op("isActive", perk=p), op("activate", perk=p),
                                                                       op("isActive", perk=p)]] + [STATE]))
        cases.append(dict(state=dict(base, attr={a: True for a in ATTRIBUTES.values()}),
                          ops=[x for p in PERKS for x in [op("activate", perk=p), op("deactivate", perk=p),
                                                          op("isActive", perk=p)]] + [STATE]))
    # The firemaking cape's light in and around the Temple of Ikov's dark basement.
    for at in [IKOV, [2647, 9738, 0], [2648, 9738, 0], [2645, 9744, 0], [2639, 9738, 1], [2639, 9746, 0],
               [2639, 9747, 0], [2624, 9728, 0], [2687, 9791, 0], [2688, 9738, 0], LUMBRIDGE]:
        for perks in [True, False]:
            cases.append(dict(state=state(location=at, perks=perks),
                              ops=[op("activate", perk="CONSTANT_GLOW"), STATE]))
            for cape in [9804, 9805, 9806, 9747]:
                cases.append(dict(state=state(location=at, perks=perks), ops=[op("unequip", id=cape), STATE]))
    # operate of every perk, with perks on and off, and the stores' cooldowns.
    for perks in [True, False]:
        cases.append(dict(state=state(perks=perks), ops=[op("operate", perk=p) for p in PERKS if p != "SEED_ATTRACTION"]))
    for used in [None, 0, 2, 3, 4, 2.5, "x", True]:
        store = {} if used is None else {"daily-librarian-magus": {"alice": used}, "daily-abyss-warp": {"alice": used}}
        cases.append(dict(state=state(store=store), ops=[op("operate", perk="LIBRARIAN_MAGUS"),
                                                         op("operate", perk="ABYSS_WARPING"), STATE]))
    for cooldown in [True]:
        cases.append(dict(state=state(store={"daily-seed-attract": {"alice": cooldown}}),
                          ops=[op("operate", perk="SEED_ATTRACTION"), STATE]))
    for helmet in [None, False, True]:
        attr = {} if helmet is None else {"cape_perks:tott:helmet-stored": helmet}
        cases.append(dict(state=state(attr=attr), ops=[op("operate", perk="TRICKS_OF_THE_TRADE")]))
    # The two plugins over every registered id and its neighbours.
    plugin_ids = sorted({i + d for i in ids for d in (-1, 0, 1)})
    for start in range(0, len(plugin_ids), 10):
        chunk = plugin_ids[start:start + 10]
        cases.append(dict(state=state(), ops=[op("operateOption", id=i) for i in chunk if i not in (9810, 9811)]))
        cases.append(dict(state=state(attr={a: True for a in ATTRIBUTES.values()}),
                          ops=[x for i in chunk for x in [op("equip", id=i), op("unequip", id=i)]] + [STATE]))
    # updateCapePerks: the cape slot and others, each cape, with perks active before.
    for slot in [0, 1, 2, 3]:
        for cape in [None, 9747, 9804, 9780, 12170, 14831]:
            cases.append(dict(state=state(attr={a: True for a in ATTRIBUTES.values()}),
                              ops=[op("update", slot=slot, cape=cape), STATE]))
    for cape in capes:
        for perks in [True, False]:
            cases.append(dict(state=state(perks=perks), ops=[op("update", slot=1, cape=cape), op("update", slot=1, cape=cape + 1), STATE]))
    for number, case in enumerate(cases):
        case["id"] = number
    return cases


def census(out):
    kinds = {}
    for case in out:
        for o, result in zip(case["ops"], case["expected"]):
            key = o["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))
