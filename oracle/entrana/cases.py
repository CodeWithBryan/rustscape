"""Designed corpus for ItemDefinition.canEnterEntrana and isAllowedOnEntrana.

The two id sets are read from the pinned source, not typed here.
"""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
ITEM = ROOT / "reference/server/Server/src/main/core/cache/def/impl/ItemDefinition.java"
RUNECRAFT_CAPE, RUNECRAFT_CAPET = 9765, 9766
# A declared catalog: equipment slot ordinals, bonuses and inventory options (the live world reads the cache's).
CATALOG = {
    # Plain items: no slot, no bonuses.
    "1436": dict(actions=[None, None, None, None, "Drop"]),
    "1511": dict(actions=["Use", None, None, None, "Drop"]),
    # A bronze sword: weapon, bonuses.
    "1277": dict(equipment_slot=3, bonuses=[4, 3, -2, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0], actions=[None, "Wield", None, None, "Drop"]),
    # A wizard hat: head, all-zero bonuses but magic.
    "579": dict(equipment_slot=0, bonuses=[0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0], actions=[None, "Wear", None, None, "Drop"]),
    # A plain robe: chest, every bonus zero.
    "577": dict(equipment_slot=4, bonuses=[0] * 15, actions=[None, "Wear", None, None, "Drop"]),
    # An amulet, a ring and arrows with bonuses: allowed by slot.
    "1731": dict(equipment_slot=2, bonuses=[0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], actions=[None, "Wear", None, None, "Drop"]),
    "2550": dict(equipment_slot=12, bonuses=[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], actions=[None, "Wear", "Rub", None, "Drop"]),
    "882": dict(equipment_slot=13, bonuses=[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0], actions=[None, "Wield", None, None, "Drop"]),
    # A pouch: summoned (case-insensitive), no bonuses.
    "12047": dict(actions=["SUMMON", None, None, None, "Drop"]),
    "12043": dict(actions=["Summon", None, None, None, "Drop"]),
    # Slots out of range: -1 default and 14 both read as null.
    "9001": dict(equipment_slot=14, bonuses=[1] + [0] * 14),
    "9002": dict(equipment_slot=-1, bonuses=[0] * 15),
    # Options null, bonuses with a zero-length array.
    "9003": dict(bonuses=[]),
    # Runecrafting capes: with bonuses so only the perk check lets them through.
    str(RUNECRAFT_CAPE): dict(equipment_slot=1, bonuses=[0, 0, 0, 0, 0, 9, 9, 9, 9, 9, 0, 0, 0, 0, 0], actions=[None, "Wear", None, None, "Drop"]),
    str(RUNECRAFT_CAPET): dict(equipment_slot=1, bonuses=[0, 0, 0, 0, 0, 9, 9, 9, 9, 9, 0, 0, 0, 0, 0], actions=[None, "Wear", None, None, "Drop"]),
}


def id_set(name):
    source = ITEM.read_bytes().replace(b"\r", b"").decode("utf-8")
    body = re.search(r"HashSet<Integer> " + name + r" = new HashSet\(Arrays\.asList\((.*?)\)\);", source, re.S).group(1)
    body = re.sub(r"/\*.*?\*/", "", body, flags=re.S)
    return [int(x) for x in re.findall(r"Items\.[A-Z0-9_]+_(\d+)", body)]


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def state(**changes):
    base = dict(familiar=False, pet=False, perks=False, inventory=[None] * 28, equipment=[None] * 14, catalog=CATALOG)
    base.update(changes)
    return base


def slots(size, *ids):
    out = list(ids) + [None] * (size - len(ids))
    return out


def requests():
    allowed, banned = id_set("entranaAllowedItems"), id_set("entranaBannedItems")
    if len(allowed) != 57 or len(banned) != 9:
        raise RuntimeError(f"the Entrana id sets differ: {len(allowed)} allowed, {len(banned)} banned")
    cases = []

    def case(name, ops, **changes):
        cases.append(dict(id=f"{len(cases):04d}-{name}", state=state(**changes), ops=ops))

    # isAllowedOnEntrana of every listed id, of each catalog row, and of an id the catalog has no row for.
    for id in allowed + banned + [int(k) for k in CATALOG] + [995, 4151]:
        case(f"allowed-{id}", [dict(op="allowed", id=id)])
    # A banned id with an allowed slot still fails; an allowed id with bonuses still passes.
    catalog = dict(CATALOG)
    catalog["12"] = dict(equipment_slot=13, bonuses=[1] * 15)
    catalog["88"] = dict(equipment_slot=10, bonuses=[0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0])
    case("banned-slot", [dict(op="allowed", id=12), dict(op="allowed", id=88)], catalog=catalog)

    # canEnterEntrana: empty, the familiar and pet flags.
    for familiar in [False, True]:
        for pet in [False, True]:
            case(f"enter-familiar-{familiar}-pet-{pet}", [dict(op="enter")], familiar=familiar, pet=pet)
    # Containers: allowed things, then one weapon in either container and either position.
    fine = [1436, 1511, 579, 1731, 2550, 882, 88]
    case("enter-fine", [dict(op="enter")], inventory=slots(28, *fine), equipment=slots(14, 577, 1731))
    case("enter-sword-inventory-first", [dict(op="enter")], inventory=slots(28, 1277, 1436))
    case("enter-sword-inventory-last", [dict(op="enter")], inventory=slots(28, 1436, 1511, 1277))
    case("enter-sword-equipped", [dict(op="enter")], inventory=slots(28, 1436), equipment=[None, None, None, 1277] + [None] * 10)
    case("enter-gaps", [dict(op="enter")], inventory=[None, 1436, None, None, 1511] + [None] * 23, equipment=[None] * 14)
    case("enter-pouch", [dict(op="enter")], inventory=slots(28, 1436, 12047))
    case("enter-banned", [dict(op="enter")], inventory=slots(28, 10))
    case("enter-familiar-with-sword", [dict(op="enter")], familiar=True, inventory=slots(28, 1277))
    case("enter-pet-with-sword", [dict(op="enter")], familiar=True, pet=True, inventory=slots(28, 1277))
    # The runecrafting capes: the trimmed one passes regardless of the perks, the untrimmed only with them.
    for perks in [False, True]:
        for cape in [RUNECRAFT_CAPE, RUNECRAFT_CAPET]:
            case(f"enter-cape-{cape}-perks-{perks}", [dict(op="enter")], perks=perks,
                 equipment=[None, cape] + [None] * 12)
            case(f"enter-cape-{cape}-perks-{perks}-sword", [dict(op="enter")], perks=perks,
                 inventory=slots(28, cape, 1277))
    # Short and empty containers (toArray's length is the container's).
    case("enter-short", [dict(op="enter")], inventory=[1436], equipment=[])
    # A whole session: check twice over the same state.
    case("enter-twice", [dict(op="enter"), dict(op="enter"), dict(op="allowed", id=1277)], inventory=slots(28, 579, 9003, 9002))
    case("enter-out-of-range", [dict(op="enter")], inventory=slots(28, 9001))
    return cases
