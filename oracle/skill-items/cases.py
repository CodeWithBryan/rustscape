"""Designed corpus for the skill-side item handlers. Table rows are read from the pinned sources, not typed here."""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTENT = ROOT / "reference/server/Server/src/main/content"
CHISEL, HANDLE = 1755, 466
GRANITE_2KG, GRANITE_5KG, GRANITE_500G = 6981, 6983, 6979


def text(name):
    return (CONTENT / name).read_bytes().replace(b"\r", b"").decode("utf-8")


def pickaxe_heads():
    source = text("global/skill/gather/PickaxeRepairPlugin.kt")
    heads = [int(n) for n in re.search(r"UseWithHandler\(([\d,]+)\)", source).group(1).split(",")]
    if len(heads) != 6:
        raise RuntimeError("PickaxeRepairPlugin differs from the 6 heads this corpus expects")
    return heads


def state(**changes):
    base = dict(held={}, free=28, room=28)
    base.update(changes)
    return base


def held(*pairs):
    return {str(id): amount for id, amount in pairs}


def handle(plugin, used, with_, amount=None):
    op = dict(op="handle", plugin=plugin, used=used, **{"with": with_})
    if amount is not None:
        op["amount"] = amount
    return op


def census(out):
    kinds = {}
    for case in out:
        for op, result in zip(case["ops"], case["expected"]):
            key = op["op"] + (":" + op["plugin"] if "plugin" in op else "") + (":" + op["dialogue"] if "dialogue" in op else "") \
                + (":throws" if "throws" in result else "")
            kinds[key] = kinds.get(key, 0) + 1
    return dict(sorted(kinds.items()))


def pickaxe_cases():
    out = []
    # Every head (and some other items: the `else -> 0` product), with and without the handle and the head, and a full inventory.
    for head in pickaxe_heads() + [HANDLE, 1265, 0]:
        for holding in [held((HANDLE, 1), (head, 1)), held((head, 1)), held((HANDLE, 1)), {}, held((HANDLE, 2), (head, 3))]:
            for room in [28, 0]:
                out.append(dict(state=state(held=holding, room=room), ops=[handle("pickaxe", head, HANDLE), handle("pickaxe", head, HANDLE)]))
    # The event's own amount is the head removed.
    out.append(dict(state=state(held=held((HANDLE, 1), (480, 2))), ops=[handle("pickaxe", 480, HANDLE, 2), handle("pickaxe", 480, HANDLE, 2)]))
    return out


def granite_cases():
    out = []
    for used in [GRANITE_2KG, GRANITE_5KG, CHISEL, GRANITE_500G, 0]:
        for with_ in [CHISEL, GRANITE_2KG]:
            for free in [3, 4, 28]:
                for holding in [held((GRANITE_2KG, 1), (GRANITE_5KG, 1), (CHISEL, 1)), held((CHISEL, 1)), held((GRANITE_2KG, 2), (GRANITE_5KG, 2))]:
                    for room in [28, 1, 0]:
                        out.append(dict(state=state(held=holding, free=free, room=room), ops=[handle("granite", used, with_), handle("granite", used, with_)]))
    return out


def requests():
    cases = [dict(state=state(), ops=[dict(op="registrations")])]
    cases += pickaxe_cases()
    cases += granite_cases()
    cases += shield_cases()
    cases += godsword_cases()
    cases += ammo_cases()
    cases += barb_cases()
    cases += ecto_cases()
    cases += spirit_cases()
    cases += ghost_cases()
    cases += withitem_cases()
    cases += godsword_hilt_cases()
    cases += lava_firelighter_cases()
    cases += poison_cases()
    cases += impjar_cases()
    cases += fruit_cases()
    cases += bolt_pouch_cases()
    cases += fur_cases()
    for n, case in enumerate(cases):
        case["id"] = n
    return cases


# ---------------------------------------------------------------------- the anvil dialogues
HAMMER = 2347
SHIELD_LEFT, SHIELD_RIGHT, ANTI_DRAGON, VISAGE = 2366, 2368, 1540, 11286
GODSWORD_PIECES = [11710, 11712, 11714, 11686, 11688, 11692]


def open_dialogue(name, *args):
    return dict(op="open", dialogue=name, args=list(args))


def next_(button=1):
    return dict(op="next", iface=210, button=button)


def shield_cases():
    out = []
    full = [(HAMMER, 1), (SHIELD_LEFT, 1), (SHIELD_RIGHT, 1), (ANTI_DRAGON, 1), (VISAGE, 1)]
    for kind in [1, 2, 3, 0]:
        for missing in [None, HAMMER, SHIELD_LEFT, SHIELD_RIGHT, ANTI_DRAGON, VISAGE]:
            for perk in [False, True]:
                for room in [28, 0]:
                    holding = held(*[(i, n) for i, n in full if i != missing])
                    out.append(dict(state=state(held=holding, perk=perk, room=room),
                                    ops=[open_dialogue("shield", kind, 1), next_(), next_(), next_()]))
    # No argument: args[0] fails after the hammer check; a null argument fails the unboxing.
    out.append(dict(state=state(held=held(*full)), ops=[open_dialogue("shield"), next_()]))
    out.append(dict(state=state(held=held(*full)), ops=[open_dialogue("shield", None), next_()]))
    # A handle before any open stage: stage 0 is the default.
    out.append(dict(state=state(held=held(*full)), ops=[next_(), open_dialogue("shield", 2), next_(), next_()]))
    return out


def godsword_cases():
    out = []
    pairs = [(a, b) for a in GODSWORD_PIECES for b in GODSWORD_PIECES if a != b]
    for used in GODSWORD_PIECES + [1]:
        for other in GODSWORD_PIECES + [None]:
            for extra in [None, 11714]:
                holding = [(used, 1)] + ([(other, 1)] if other else []) + ([(extra, 1)] if extra and extra not in (used, other) else [])
                for room in [28, 0]:
                    out.append(dict(state=state(held=held(*holding), room=room),
                                    ops=[open_dialogue("godsword", used), next_(), next_(), next_()]))
    # The used piece missing from the inventory (removals fail), and every pair held twice.
    for used, other in pairs[:6]:
        out.append(dict(state=state(held=held((other, 1))), ops=[open_dialogue("godsword", used), next_(), next_()]))
        out.append(dict(state=state(held=held((used, 2), (other, 2))), ops=[open_dialogue("godsword", used), next_(), next_()]))
    out.append(dict(state=state(held=held((11710, 1))), ops=[open_dialogue("godsword"), next_()]))
    return out


# ---------------------------------------------------------------------- AmmoMouldOnFurnace
STEEL_BAR, AMMO_MOULD, CANNONBALL = 2353, 4, 2


def furnaces():
    source = text("global/handlers/item/withobject/AmmoMouldOnFurnace.kt")
    ids = [int(n) for n in re.search(r"intArrayOf\(([\d, ]+)\)", source).group(1).split(", ")]
    if len(ids) != 12:
        raise RuntimeError("AmmoMouldOnFurnace differs from the 12 furnaces this corpus expects")
    return ids


def use_scenery(used, scenery, at=(3109, 3500, 0)):
    return dict(op="use", used=used, scenery=[scenery, *at])


PULSE = dict(op="pulse")


def ammo_cases():
    out = []
    ids = furnaces()
    stocked = held((STEEL_BAR, 3), (AMMO_MOULD, 1))
    done = ["DWARF_CANNON"]
    # Every furnace, with and without the quest, the level and the mould.
    for furnace in ids:
        out.append(dict(state=state(held=stocked, quests=done, level=35), ops=[use_scenery(STEEL_BAR, furnace), dict(op="getAll", index=0)]))
    for quests in [[], done, ["COOKS_ASSISTANT"]]:
        for level in [34, 35, 99]:
            for holding in [stocked, held((STEEL_BAR, 1)), held((AMMO_MOULD, 1))]:
                out.append(dict(state=state(held=holding, quests=quests, level=level), ops=[use_scenery(STEEL_BAR, ids[0])]))
    # Something else on a furnace, a bar on another scenery.
    out.append(dict(state=state(held=stocked, quests=done, level=35), ops=[use_scenery(2349, ids[0]), use_scenery(STEEL_BAR, 2783)]))
    # The pulse: one, two and all bars, the bars running out, a failing removal, no room.
    for amount, bars, room in [(1, 3, 28), (2, 3, 28), (3, 3, 28), (5, 2, 28), (0, 3, 28), (-1, 1, 28), (2, 2, 0)]:
        ops = [use_scenery(STEEL_BAR, ids[0]), dict(op="getAll", index=0), dict(op="create", amount=amount, index=0)] + [PULSE] * 36
        out.append(dict(state=state(held=held((STEEL_BAR, bars), (AMMO_MOULD, 1)), quests=done, level=35, room=room), ops=ops))
    # The bars taken away while the pulse runs (the removal at tick 7 fails, tick 10 ends it).
    ops = [use_scenery(STEEL_BAR, ids[0]), dict(op="create", amount=3, index=0)] + [PULSE] * 5 + [dict(op="set", state=dict(held=held((AMMO_MOULD, 1))))] + [PULSE] * 8
    out.append(dict(state=state(held=stocked, quests=done, level=35), ops=ops))
    # Operations without their dialogue or pulse.
    out.append(dict(state=state(held=stocked, quests=done, level=35), ops=[PULSE, dict(op="create", amount=1, index=0), dict(op="getAll", index=0)]))
    return out


# ---------------------------------------------------------------------- BarbSpearListener and BarbSpearPulse
BARB_ANVIL = 25349
SPEAR, HASTA = "/save:barbtraining:spear", "/save:barbtraining:hasta"
# Display names of the products (service inputs: the case's item definitions).
METALS = ["Bronze", "Iron", "Steel", "Mithril", "Adamant", "Rune"]


def spears():
    source = text("global/skill/smithing/BarbSpearListener.kt")
    rows = re.findall(r"BarbSpears\(Items\.\w+_(\d+), Items\.\w+_(\d+), Items\.\w+_(\d+), Items\.\w+_(\d+), (\d+),", source)
    if len(rows) != 6:
        raise RuntimeError("BarbSpearListener differs from the 6 spears this corpus expects")
    return [tuple(int(n) for n in row) for row in rows]


def spear_names():
    names = {}
    for metal, (_, _, spear, hasta, _) in zip(METALS, spears()):
        names[str(spear)] = metal + " spear"
        names[str(hasta)] = metal + " hasta"
    return names


def barb_state(row, spear=1, hasta=1, level=None, holding=None, **more):
    bar, log, _, _, need = row
    attrs = {}
    if spear is not None:
        attrs[SPEAR] = spear
    if hasta is not None:
        attrs[HASTA] = hasta
    return state(held=holding if holding is not None else held((HAMMER, 1), (bar, 3), (log, 2)), attrs=attrs,
                 level=need if level is None else level, names=spear_names(), **more)


def barb_cases():
    out = []
    rows = spears()
    # Every spear row under each training stage: the dialogue, getAll and both names.
    for row in rows:
        bar, log, spear, hasta, need = row
        for stages in [(0, 0), (1, 0), (0, 1), (1, 1), (3, 2), (None, None), (2, 0)]:
            out.append(dict(state=barb_state(row, *stages), ops=[use_scenery(bar, BARB_ANVIL), dict(op="getAll", index=0),
                                                                    dict(op="name", item=spear), dict(op="name", item=hasta)]))
        # The refusals: no hammer (with and without the perk), no log, a level short.
        for st in [barb_state(row, holding=held((bar, 1), (log, 1))), barb_state(row, holding=held((bar, 1), (log, 1)), perk=True),
                   barb_state(row, holding=held((HAMMER, 1), (bar, 1))), barb_state(row, level=need - 1)]:
            out.append(dict(state=st, ops=[use_scenery(bar, BARB_ANVIL)]))
    bronze = rows[0]
    bar, log, spear, hasta, need = bronze
    # Other items on the anvil and a bar on another anvil.
    out.append(dict(state=barb_state(bronze), ops=[use_scenery(log, BARB_ANVIL), use_scenery(HAMMER, BARB_ANVIL), use_scenery(bar, 2783)]))
    # A missing name: the one-option label and getName fail.
    out.append(dict(state=dict(barb_state(bronze, 1, 0), names={}), ops=[use_scenery(bar, BARB_ANVIL), dict(op="name", item=spear)]))
    # The pulse: each index and amount, the training stage moved on, the stock running out, no room.
    for stages, index in [((1, 1), 0), ((1, 1), 1), ((3, 3), 0), ((0, 1), 0), ((1, 0), 0)]:
        for amount, bars, logs, room in [(1, 3, 3, 28), (2, 3, 3, 28), (5, 2, 3, 28), (3, 3, 1, 28), (0, 3, 3, 28), (2, 3, 3, 0)]:
            st = barb_state(bronze, *stages, holding=held((HAMMER, 1), (bar, bars), (log, logs)), room=room)
            ops = [use_scenery(bar, BARB_ANVIL), dict(op="getAll", index=index), dict(op="create", amount=amount, index=index)] + [PULSE] * 12
            out.append(dict(state=st, ops=ops))
    # Indexes outside the items.
    for index in [1, 2, -1]:
        out.append(dict(state=barb_state(bronze, 1, 0), ops=[use_scenery(bar, BARB_ANVIL), dict(op="create", amount=1, index=index)]))
    # The perk without a hammer: the perk's animation.
    out.append(dict(state=barb_state(bronze, holding=held((bar, 2), (log, 2)), perk=True),
                    ops=[use_scenery(bar, BARB_ANVIL), dict(op="create", amount=2, index=0)] + [PULSE] * 6))
    # Requirements failing at start (the level lowered) and during the pulse (the hammer taken), and the pulse stopped.
    out.append(dict(state=barb_state(bronze), ops=[use_scenery(bar, BARB_ANVIL), dict(op="set", state=dict(level=need - 1)),
                                                   dict(op="create", amount=1, index=0), PULSE, PULSE]))
    out.append(dict(state=barb_state(bronze), ops=[use_scenery(bar, BARB_ANVIL), dict(op="create", amount=3, index=0), PULSE, PULSE,
                                                   dict(op="set", state=dict(held=held((bar, 3), (log, 3)))), PULSE, PULSE]))
    out.append(dict(state=barb_state(bronze), ops=[use_scenery(bar, BARB_ANVIL), dict(op="create", amount=3, index=0), PULSE, PULSE,
                                                   dict(op="stop"), dict(op="stop")]))
    # Operations without their dialogue or pulse.
    out.append(dict(state=barb_state(bronze), ops=[dict(op="stop"), dict(op="name", item=spear)]))
    return out


# ---------------------------------------------------------------------- the Ectofuntus
LOADER, GRINDER, BIN, POT, BUCKET, ECTOPLASM = 11162, 11163, 11164, 1931, 1925, 4286
HOPPER, MEAL_BIN, LOADED = "/save:bonegrinder-hopper", "/save:bonegrinder-bin", "/save:bonegrinder-bones"
# Declared animation durations (service inputs): the fill, the wind and the scoop.
DURATIONS = {"1649": 3, "1648": 4, "1650": 2}


def bones():
    source = text("global/skill/prayer/Bones.kt")
    rows = re.findall(r"^\s+\w+\(Items\.\w+_(\d+), [\d.]+, (?:Items\.\w+_(\d+)|null)\)", source, re.M)
    if len(rows) != 31:
        raise RuntimeError("Bones differs from the 31 rows this corpus expects")
    return [(int(a), int(b) if b else None) for a, b in rows]


def on(id_, option):
    return dict(op="on", id=id_, option=option)


def ecto_state(holding, attrs=None, **more):
    return state(held=holding, attrs=attrs or {}, durations=DURATIONS, **more)


def ecto_cases():
    out = []
    rows = bones()
    # Fill with each bone held (the first row held wins), the marinated bones, nothing, and each attribute set.
    for bone, meal in rows:
        out.append(dict(state=ecto_state(held((bone, 1), (POT, 1))), ops=[on(LOADER, "fill")]))
    for attrs in [{HOPPER: True}, {MEAL_BIN: True}, {HOPPER: False, MEAL_BIN: False}]:
        out.append(dict(state=ecto_state(held((526, 2)), attrs), ops=[on(LOADER, "fill")]))
    out.append(dict(state=ecto_state({}), ops=[on(LOADER, "fill")]))
    out.append(dict(state=ecto_state(held((532, 1), (526, 1))), ops=[on(LOADER, "fill")]))
    # A bone used on the loader (the registration names the loader as the used item), the loader's other options.
    out.append(dict(state=ecto_state(held((526, 1))), ops=[use_scenery(526, LOADER), use_scenery(LOADER, 526), on(LOADER, "Fill"), on(LOADER, "wind")]))
    # Wind, status and empty under each state.
    for attrs in [{}, {HOPPER: True}, {MEAL_BIN: True}, {HOPPER: True, MEAL_BIN: True}, {MEAL_BIN: True, LOADED: 0},
                  {LOADED: 3}, {HOPPER: True, LOADED: 13}, {MEAL_BIN: True, LOADED: 13}, {MEAL_BIN: True, LOADED: 27},
                  {MEAL_BIN: True, LOADED: 31}]:
        for holding in [held((POT, 1)), {}]:
            st = ecto_state(holding, dict(attrs))
            out.append(dict(state=st, ops=[on(GRINDER, "status"), on(GRINDER, "wind"), on(BIN, "empty"),
                                           dict(op="pulse", index=0), dict(op="pulse", index=0), dict(op="pulse", index=0),
                                           dict(op="pulse", index=0), dict(op="pulse", index=0), on(GRINDER, "status")]))
    # The whole cycle with the bones held: the auto pulse, its world fill pulse, the wind and the empty it runs.
    for holding, room in [(held((526, 2), (POT, 2)), 28), (held((536, 1), (POT, 1)), 28), (held((526, 1)), 28), (held((526, 1), (POT, 1)), 0)]:
        ops = [on(LOADER, "fill")]
        # The auto pulse is pulses[0]; it submits the fill (pulses[1]) and runs the wind and empty pulses after it.
        for step in range(7):
            ops.append(dict(op="pulse", index=0))
            for other in range(1, 6):
                for _ in range(5):
                    ops.append(dict(op="pulse", index=other))
        out.append(dict(state=ecto_state(holding, room=room), ops=ops))
    # EctoplasmFillPlugin: a bucket, several buckets, a failing removal.
    for buckets, room in [(1, 28), (3, 28), (0, 28), (2, 0)]:
        ops = [handle("ectoplasm", BUCKET, 5461)] + [dict(op="pulse", index=0)] * 4
        out.append(dict(state=ecto_state(held((BUCKET, buckets)) if buckets else {}, room=room), ops=ops))
    # Worship: the first slot with a bonemeal decides; no ectoplasm, no bonemeal, neither; the charges counted.
    for slots, holding, room in [([4255, ECTOPLASM], held((4255, 1), (ECTOPLASM, 1)), 28),
                                 ([None, 4268, 4255, ECTOPLASM], held((4268, 1), (4255, 1), (ECTOPLASM, 1)), 28),
                                 ([4271], held((4271, 1)), 28), ([ECTOPLASM], held((ECTOPLASM, 1)), 28), ([], {}, 28),
                                 ([526, ECTOPLASM], held((526, 1), (ECTOPLASM, 1)), 28),
                                 ([4255, ECTOPLASM], held((4255, 1), (ECTOPLASM, 1)), 1),
                                 ([4255], held((4255, 1), (ECTOPLASM, 0)), 28)]:
        out.append(dict(state=ecto_state(holding, slots=slots, ecto=4, room=room), ops=[dict(op="worship"), dict(op="worship")]))
    return out


# ---------------------------------------------------------------------- SpiritShieldBlessListener
ELIXIR, SPIRIT, BLESSED, HAMMER = 13754, 13734, 13736, 2347
SIGILS = {13746: 13738, 13748: 13740, 13750: 13742, 13752: 13744}
SPIRIT_NAMES = {"13746": "Arcane sigil", "13748": "Divine sigil", "13750": "Elysian sigil", "13752": "Spectral sigil",
                "13738": "Arcane spirit shield", "13740": "Divine spirit shield", "13742": "Elysian spirit shield",
                "13744": "Spectral spirit shield"}


def spirit_state(holding, prayer, smithing=1, room=28, names=SPIRIT_NAMES):
    return state(held=holding, room=room, levels={"5": prayer, "13": smithing}, names=names, username="shieldsmith")


def spirit_cases():
    out = []
    # The blessing at an altar: each component, a scenery that is no altar, the items missing, the level (its message
    # does not return), removals and an addition failing.
    for used in [ELIXIR, SPIRIT, BLESSED]:
        for altar in [409, 39842, 2783]:
            out.append(dict(state=spirit_state(held((ELIXIR, 1), (SPIRIT, 1)), 85), ops=[use_scenery(used, altar)]))
    for holding in [held((ELIXIR, 1)), held((SPIRIT, 1)), {}, held((ELIXIR, 2), (SPIRIT, 1))]:
        out.append(dict(state=spirit_state(holding, 99), ops=[use_scenery(ELIXIR, 2640), use_scenery(ELIXIR, 2640)]))
    for prayer in [1, 84, 85, 99]:
        for room in [28, 0]:
            out.append(dict(state=spirit_state(held((ELIXIR, 1), (SPIRIT, 1)), prayer, room=room),
                            ops=[use_scenery(SPIRIT, 4008), use_scenery(SPIRIT, 4008)]))
    # A sigil at an anvil: each sigil and anvil, the shield, the levels, the hammer, then each button of the options.
    for sigil in SIGILS:
        for anvil in [2782, 26817, 37622, 409]:
            out.append(dict(state=spirit_state(held((sigil, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85),
                            ops=[use_scenery(sigil, anvil), dict(op="action", button=2), dict(op="action", button=2)]))
    for prayer, smithing in [(89, 85), (90, 84), (99, 99), (1, 1)]:
        for holding in [held((13746, 1), (BLESSED, 1), (HAMMER, 1)), held((13746, 1), (BLESSED, 1)), held((13746, 1), (HAMMER, 1))]:
            out.append(dict(state=spirit_state(holding, prayer, smithing), ops=[use_scenery(13746, 2783)]))
    for button in [1, 2, 3]:
        out.append(dict(state=spirit_state(held((13748, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85),
                        ops=[use_scenery(13748, 6150), dict(op="action", button=button)]))
    # The action with the shield or sigil gone after the options, with no room, and without the names (null).
    st = spirit_state(held((13750, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85)
    out.append(dict(state=st, ops=[use_scenery(13750, 4306), dict(op="set", state=dict(held=held((13750, 1), (HAMMER, 1)))),
                                   dict(op="action", button=2)]))
    out.append(dict(state=spirit_state(held((13750, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85, room=0),
                    ops=[use_scenery(13750, 4306), dict(op="action", button=2)]))
    out.append(dict(state=spirit_state(held((13752, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85, names={}),
                    ops=[use_scenery(13752, 22725), dict(op="action", button=2)]))
    out.append(dict(state=spirit_state(held((13752, 1), (BLESSED, 1), (HAMMER, 1)), 90, 85, names={"13752": "Spectral sigil"}),
                    ops=[use_scenery(13752, 22725), dict(op="action", button=2)]))
    out.append(dict(state=spirit_state({}, 99), ops=[dict(op="action", button=2)]))
    return out


# ---------------------------------------------------------------------- GhostDiscipleDialogue, TokenCollectOption
TOKENS = 4278


def ghost_state(ecto=0, z=0, space=True, room=28):
    return state(ecto=ecto, z=z, space=space, room=room)


def ghost_open(*args):
    return dict(op="open", dialogue="ghost", args=list(args))


def nexts(*buttons):
    return [dict(op="next", iface=228, button=b) for b in buttons]


def ghost_cases():
    out = []
    # Talk-to: the fountain conversation through every option and back, on the ground floor and upstairs.
    for button in [1, 2, 3, 4, 5, 6]:
        out.append(dict(state=ghost_state(), ops=[ghost_open("npc")] + nexts(1, 1, button, 1, 1, 1, 1, 1)))
    for z in [1, 2]:
        out.append(dict(state=ghost_state(z=z), ops=[ghost_open("npc")] + nexts(1, 1, 1)))
    # Talk-to with charges: the tokens (stage 80), without room in the inventory, and an addition failing.
    for ecto, space, room in [(1, True, 28), (7, True, 28), (3, False, 28), (2, True, 0), (-1, True, 28)]:
        out.append(dict(state=ghost_state(ecto=ecto, space=space, room=room), ops=[ghost_open("npc")] + nexts(1, 1, 1)))
    # "collect" (TokenCollectOption): with charges, none, no room (stage stays 0), and its other options.
    for ecto, space in [(4, True), (0, True), (5, False), (0, False)]:
        for z in [0, 1]:
            out.append(dict(state=ghost_state(ecto=ecto, z=z, space=space), ops=[dict(op="option", option="collect")] + nexts(1, 1, 1)))
    for option in ["Collect", "talk-to", ""]:
        out.append(dict(state=ghost_state(ecto=2), ops=[dict(op="option", option=option), dict(op="next", iface=228, button=1)]))
    # The open's arguments: a null npc (npc() then speaks as the key), two arguments, none, a number first.
    out.append(dict(state=ghost_state(), ops=[ghost_open(None)] + nexts(1, 1, 1, 1)))
    out.append(dict(state=ghost_state(ecto=2), ops=[ghost_open(None, True)] + nexts(1)))
    out.append(dict(state=ghost_state(ecto=2), ops=[ghost_open("npc", 1)]))
    out.append(dict(state=ghost_state(), ops=[ghost_open()]))
    out.append(dict(state=ghost_state(), ops=[ghost_open(1686)]))
    # Continue after the end.
    out.append(dict(state=ghost_state(), ops=[ghost_open("npc")] + nexts(1, 1, 5, 1, 1)))
    return out


# ---------------------------------------------------------------------- CalquatKeg, WatermelonOnSack, HaySackOnSpear, OilFishingRodListener
FRUIT, KNIFE_ID, KEG = 5980, 946, 5769
STABBED, MELON = 6058, 5982
HAY, SPEAR = 6057, 1237
OIL, ROD, THIN_SNAIL, PESTLE, BOTTLE = 1582, 307, 3363, 233, 3377


def use_item(used, with_):
    return dict(op="useItem", used=list(used) if isinstance(used, tuple) else [used],
                **{"with": list(with_) if isinstance(with_, tuple) else [with_]})


def ticks(n, index=0):
    return [dict(op="pulse", index=index) for _ in range(n)]


def withitem_cases():
    out = []
    # CalquatKeg: either order, the fruit missing, no room; a pair nobody registered.
    for pair in [(FRUIT, KNIFE_ID), (KNIFE_ID, FRUIT)]:
        for holding, room in [(held((FRUIT, 1), (KNIFE_ID, 1)), 28), (held((KNIFE_ID, 1)), 28), (held((FRUIT, 2), (KNIFE_ID, 1)), 0)]:
            out.append(dict(state=state(held=holding, room=room), ops=[use_item(*pair), use_item(*pair)]))
    out.append(dict(state=state(held=held((FRUIT, 1))), ops=[use_item(FRUIT, 1755), use_item(5982, KNIFE_ID)]))
    # WatermelonOnSack: the Farming level (getStatLevel), each removal and the addition failing.
    for level in [1, 22, 23, 99]:
        for pair in [(STABBED, MELON), (MELON, STABBED)]:
            out.append(dict(state=state(held=held((STABBED, 1), (MELON, 1)), levels={"19": level}), ops=[use_item(*pair)]))
    for holding, room in [(held((MELON, 1)), 28), (held((STABBED, 1)), 28), (held((STABBED, 1), (MELON, 1)), 0), ({}, 28)]:
        out.append(dict(state=state(held=holding, room=room, levels={"19": 50}), ops=[use_item(STABBED, MELON), use_item(STABBED, MELON)]))
    # HaySackOnSpear: the used item's own amount, the spear missing, no room.
    for used, holding, room in [((HAY, 1), held((HAY, 1), (SPEAR, 1)), 28), ((HAY, 2), held((HAY, 1), (SPEAR, 1)), 28),
                                ((HAY, 1), held((HAY, 1)), 28), ((HAY, 1), held((HAY, 1), (SPEAR, 1)), 0), ((HAY, 1), {}, 28)]:
        out.append(dict(state=state(held=holding, room=room), ops=[use_item(used, SPEAR), use_item(SPEAR, used)]))
    # OilFishingRodListener: the oil (on the pulse's second tick, then nothing, never done) and the snail (the
    # animation on the first tick, the slime on the fourth), without the bottle, failures.
    for holding, room in [(held((OIL, 1), (ROD, 1)), 28), (held((OIL, 1)), 28), (held((OIL, 1), (ROD, 1)), 1), (held((OIL, 1), (ROD, 1)), 0)]:
        out.append(dict(state=state(held=holding, room=room), ops=[use_item(OIL, ROD)] + ticks(4)))
    out.append(dict(state=state(held=held((OIL, 2), (ROD, 1))), ops=[use_item((ROD, 1), (OIL, 2))] + ticks(3)))
    for holding, room in [(held((THIN_SNAIL, 1), (PESTLE, 1), (BOTTLE, 1)), 28), (held((THIN_SNAIL, 1), (PESTLE, 1)), 28),
                          (held((PESTLE, 1), (BOTTLE, 1)), 28), (held((THIN_SNAIL, 1), (BOTTLE, 1)), 0)]:
        out.append(dict(state=state(held=holding, room=room), ops=[use_item(PESTLE, THIN_SNAIL)] + ticks(6)))
    return out


# ---------------------------------------------------------------------- GodswordHiltAttachPlugin, GodswordDismantlePlugin
GS_BLADE = 11690
GS_HILTS = [11702, 11704, 11706, 11708]
GS_NAMES = {"11694": "Armadyl godsword", "11696": "Bandos godsword", "11698": "Saradomin godsword",
            "11700": "Zamorak godsword"}


def slots_of(*pairs):
    out = [None] * 28
    for slot, id in pairs:
        out[slot] = id
    return out


def hilt(used, base):
    return dict(op="slotted", plugin="hilt", used=used, **{"with": base})


def godsword_hilt_cases():
    out = []
    # Each hilt on the blade, then again (the slots are empty).
    for h in GS_HILTS:
        st = state(held=held((h, 1), (GS_BLADE, 1)), slots=slots_of((0, h), (1, GS_BLADE)), names=GS_NAMES)
        out.append(dict(state=st, ops=[hilt([h, 1, 0], [GS_BLADE, 1, 1]), hilt([h, 1, 0], [GS_BLADE, 1, 1])]))
    h = GS_HILTS[0]
    # A null used item, the items not held, a stale slot (each), a slot out of range, no room, no names (isPlusN).
    out.append(dict(state=state(held=held((GS_BLADE, 1)), slots=slots_of((1, GS_BLADE))), ops=[hilt(None, [GS_BLADE, 1, 1])]))
    for holding in [held((h, 1)), held((GS_BLADE, 1)), held((h, 1), (GS_BLADE, 1))]:
        out.append(dict(state=state(held=holding, slots=slots_of((0, h), (1, GS_BLADE)), names=GS_NAMES),
                        ops=[hilt([h, 2, 0], [GS_BLADE, 1, 1])]))
    for slots in [slots_of((0, 995), (1, GS_BLADE)), slots_of((0, h), (1, 995)), slots_of((1, GS_BLADE)), slots_of((0, h)),
                  slots_of((0, h), (1, GS_BLADE)) ]:
        out.append(dict(state=state(held=held((h, 1), (GS_BLADE, 1)), slots=slots, names=GS_NAMES),
                        ops=[hilt([h, 1, 0], [GS_BLADE, 1, 0])]))
    out.append(dict(state=state(held=held((h, 1), (GS_BLADE, 1)), slots=slots_of((0, h), (1, GS_BLADE))),
                    ops=[hilt([h, 1, 0], [GS_BLADE, 1, 30])]))
    out.append(dict(state=state(held=held((h, 1), (GS_BLADE, 1)), slots=slots_of((0, h), (1, GS_BLADE)), room=0, names={}),
                    ops=[hilt([h, 1, 0], [GS_BLADE, 1, 1])]))
    out.append(dict(state=state(held=held((h, 1), (GS_BLADE, 1)), slots=slots_of((0, h), (1, GS_BLADE)),
                                names={"11694": "Hilted sword"}), ops=[hilt([h, 1, 0], [GS_BLADE, 1, 1])]))
    out.append(dict(state=state(held=held((h, 1), (GS_BLADE, 1)), slots=slots_of((0, h), (1, GS_BLADE)),
                                names={"11694": "the godsword"}), ops=[hilt([h, 1, 0], [GS_BLADE, 1, 1])]))
    # Dismantle each godsword; a stale slot, a negative slot, a full inventory, no room for the second item.
    for g in [11694, 11696, 11698, 11700]:
        out.append(dict(state=state(held=held((g, 1)), slots=slots_of((3, g))),
                        ops=[dict(op="dismantle", item=[g, 1, 3], option="dismantle")]))
    g = 11694
    full = [995] * 28
    full[5] = g
    for slots, item, room in [(slots_of((3, 995)), [g, 1, 3], 28), (slots_of((3, g)), [g, 1, -1], 28), (full, [g, 1, 5], 28),
                              (slots_of((3, g)), [g, 1, 3], 1), (slots_of((3, g)), [g, 1, 3], 0)]:
        out.append(dict(state=state(held=held((g, 1)), slots=slots, room=room),
                        ops=[dict(op="dismantle", item=item, option="dismantle")]))
    return out


# ---------------------------------------------------------------------- FirelighterPlugin, LavaScalePlugin, AntifireMakePlugin
LIGHTERS = [(7329, 7404), (7330, 7405), (7331, 7406), (10326, 10329), (10327, 10328)]


def lava_firelighter_cases():
    out = []
    # Each lighter on the logs and the logs on it; then again; nothing held; no room; a pair without a lighter.
    for lighter, _ in LIGHTERS:
        st = state(held=held((lighter, 1), (1511, 2)))
        out.append(dict(state=st, ops=[handle("firelighter", lighter, 1511), handle("firelighter", 1511, lighter),
                                       handle("firelighter", lighter, 1511)]))
    out.append(dict(state=state(held=held((1511, 1))), ops=[handle("firelighter", 7329, 1511)]))
    out.append(dict(state=state(held=held((7329, 1))), ops=[handle("firelighter", 1511, 7329)]))
    out.append(dict(state=state(held=held((7329, 1), (1511, 1)), room=0), ops=[handle("firelighter", 7329, 1511)]))
    out.append(dict(state=state(held=held((1511, 2))), ops=[handle("firelighter", 1511, 1511)]))
    out.append(dict(state=state(held=held((233, 1))), ops=[handle("firelighter", 233, 1511)]))
    # The scale ground with each roll, without a scale, without room.
    for roll in [3, 4, 5]:
        out.append(dict(state=state(held=held((14695, 2), (233, 1)), rolls=[roll]), ops=[handle("lava", 14695, 233)]))
    out.append(dict(state=state(held=held((14695, 1), (233, 1)), rolls=[4, 5]),
                    ops=[handle("lava", 14695, 233), handle("lava", 14695, 233)]))
    out.append(dict(state=state(held=held((14695, 1)), rolls=[5], room=0), ops=[handle("lava", 233, 14695)]))
    # Each dose with enough shards, exactly enough, too few; several potions; no room; an unknown id (getReq's 4).
    for dose in [2452, 2454, 2456, 2458]:
        for count, shards in [(1, 4), (3, 12), (2, 3), (1, 1), (5, 20)]:
            out.append(dict(state=state(held=held((dose, count), (14768, shards))), ops=[handle("antifire", 14768, dose)]))
    out.append(dict(state=state(held=held((2452, 2), (14768, 20)), room=0), ops=[handle("antifire", 14768, 2452)]))
    out.append(dict(state=state(held=held((995, 2), (14768, 20))), ops=[handle("antifire", 14768, 995)]))
    return out


# ---------------------------------------------------------------------- PoisonedWeaponListeners
def poison_sets():
    source = text("global/handlers/item/withitem/PoisonedWeaponListeners.kt")
    body = source[source.index("enum class PoisonSets"):source.index("companion object")]
    rows = []
    for _name, args in re.findall(r"([A-Z_]+)\(([^()]*)\)[,;]", body):
        if _name == "PoisonSets":
            continue
        rows.append([int(re.search(r"(\d+)$", a.strip()).group(1)) for a in args.split(",")])
    if len(rows) != 59:
        raise RuntimeError("PoisonedWeaponListeners differs from the 59 sets this corpus expects")
    return rows


def poison_use(used, with_):
    return dict(op="useItem", used=used, **{"with": with_})


def poison_cases():
    out = []
    sets = poison_sets()
    names = {str(s[0]): n for s, n in zip(sets, ["Bronze arrow", "Iron Dagger"] * 30)}
    # Every set with each poison (and the pair flipped), its amounts 1, 5 and 12 (min 5).
    for i, s in enumerate(sets):
        poison = [187, 5937, 5940][i % 3]
        amount = [1, 5, 12][i % 3]
        st = state(held=held((poison, 1), (s[0], amount)), names=names)
        pair = [poison_use([poison, 1], [s[0], amount])] if i % 2 == 0 else [poison_use([s[0], amount], [poison, 1])]
        out.append(dict(state=st, ops=pair))
        # Cleaning each poisoned id of the set.
        for k, p in enumerate(s[1:]):
            amt = [1, 3, 9][k]
            out.append(dict(state=state(held=held((3188, 1), (p, amt))), ops=[poison_use([3188, 1], [p, amt])]))
    s = sets[0]
    # Fewer held than the event's amount (the removal fails), no poison held, no room, no name (null),
    # a cloth on a base, a poison on a poisoned item.
    out.append(dict(state=state(held=held((187, 1), (s[0], 2)), names=names), ops=[poison_use([187, 1], [s[0], 9])]))
    out.append(dict(state=state(held=held((s[0], 3)), names=names), ops=[poison_use([5940, 1], [s[0], 3])]))
    out.append(dict(state=state(held=held((187, 1), (s[0], 3)), names=names, room=0), ops=[poison_use([187, 1], [s[0], 3])]))
    out.append(dict(state=state(held=held((187, 1), (s[0], 3))), ops=[poison_use([187, 1], [s[0], 3])]))
    out.append(dict(state=state(held=held((3188, 1), (s[0], 3))), ops=[poison_use([3188, 1], [s[0], 3])]))
    out.append(dict(state=state(held=held((187, 1), (s[1], 3))), ops=[poison_use([187, 1], [s[1], 3])]))
    out.append(dict(state=state(held=held((3188, 1), (s[1], 0))), ops=[poison_use([3188, 1], [s[1], 2])]))
    return out


# ---------------------------------------------------------------------- ImpJarCreatePlugin
def impjar(used, with_):
    return dict(op="impjar", used=used, **{"with": with_})


def impjar_cases():
    out = []
    # The still with each allowed item and an unrelated one, at each varp (0 empty, 32 lamp oil, 64 repellent, 7 other).
    for varp in [0, 32, 64, 7]:
        for used in [1939, 11262, 10012, 4525, 4535, 4546, 4700, 4600, 6097, 11264, 995]:
            for holding in [held((used, 1)), held((used, 1), (4525, 1)), {}]:
                out.append(dict(state=state(held=holding, varp=varp), ops=[impjar([used, 1, 4], "scenery")]))
    # A slot outside the inventory; the still twice (tar, then the lamp).
    out.append(dict(state=state(held=held((11262, 1)), varp=0), ops=[impjar([11262, 1, -1], "scenery")]))
    out.append(dict(state=state(held=held((1939, 1), (4546, 1)), varp=0),
                    ops=[impjar([1939, 1, 0], "scenery"), impjar([4546, 1, 1], "scenery"), impjar([4546, 1, 1], "scenery")]))
    # Anchovy oil: paste on 6097 (with and without the vial and 8 paste, no room), and the reverse.
    for holding in [held((229, 1), (11266, 8)), held((229, 1), (11266, 7)), held((11266, 8)), held((229, 2), (11266, 20))]:
        for room in [28, 0]:
            out.append(dict(state=state(held=holding, room=room), ops=[impjar([11266, 8, 2], [6097, 1, 3])]))
    out.append(dict(state=state(held=held((229, 1), (11266, 8))), ops=[impjar([6097, 1, 3], [11266, 8, 2])]))
    # Repellent: the oil on each flower, on a non-flower, flower not held, the flower on the oil (nothing).
    for flower in [2460, 2477, 6010, 6012, 995]:
        out.append(dict(state=state(held=held((11264, 1), (flower, 1))), ops=[impjar([11264, 1, 0], [flower, 1, 5])]))
    out.append(dict(state=state(held=held((11264, 1))), ops=[impjar([11264, 1, 0], [2460, 1, 5])]))
    out.append(dict(state=state(held=held((11264, 1), (2460, 1))), ops=[impjar([2460, 1, 5], [11264, 1, 0])]))
    out.append(dict(state=state(held=held((11264, 1), (2460, 1))), ops=[impjar([11264, 1, 30], [2460, 1, 5])]))
    return out


# ---------------------------------------------------------------------- FruitCutting
KNIFE = 946


def fruits():
    source = text("global/handlers/item/withitem/FruitCutting.kt")
    rows = []
    for m in re.finditer(r"[A-Z]+\(Items\.\w+?_(\d+), (?:Items\.\w+?_(\d+)|-1), Item\(Items\.\w+?_(\d+)(?:, (\d+))?\)\)", source):
        fruit, chunk, slice_, amount = m.groups()
        rows.append((int(fruit), int(chunk) if chunk else -1, int(slice_), int(amount) if amount else 1))
    if len(rows) != 5:
        raise RuntimeError("FruitCutting differs from the 5 fruits this corpus expects")
    return rows


def fruit_use(used, with_):
    return dict(op="useItem", used=used, **{"with": with_})


def file_next(button, iface=140):
    return dict(op="fileNext", iface=iface, button=button)


def fruit_cases():
    out = []
    rows = fruits()
    names = {}
    for fruit, chunk, slice_, _ in rows:
        names[str(fruit)] = {2114: "Pineapple", 1963: "Banana", 2102: "Lemon", 2120: "Lime", 2108: "Orange"}[fruit]
    # Each fruit on the knife (and flipped), then each button of interface 140 (twice: the stage stays).
    for fruit, chunk, slice_, amount in rows:
        for flipped in [False, True]:
            for button in [1, 2, 0, 3]:
                st = state(held=held((fruit, 2), (KNIFE, 1)), names=names)
                use = fruit_use([KNIFE, 1], [fruit, 1]) if flipped else fruit_use([fruit, 1], [KNIFE, 1])
                out.append(dict(state=st, ops=[use, file_next(button), file_next(button), file_next(button)]))
        # Not held, no room, no name (a null name throws), another interface's button, no file opened.
        for st in [state(held=held((KNIFE, 1)), names=names), state(held=held((fruit, 1), (KNIFE, 1)), names=names, room=0),
                   state(held=held((fruit, 1), (KNIFE, 1)))]:
            out.append(dict(state=st, ops=[fruit_use([fruit, 1], [KNIFE, 1]), file_next(1), file_next(2)]))
        out.append(dict(state=state(held=held((fruit, 1), (KNIFE, 1)), names=names),
                        ops=[fruit_use([fruit, 1], [KNIFE, 1]), file_next(1, 210), file_next(2, 0)]))
    out.append(dict(state=state(held=held((2114, 1)), names=names), ops=[file_next(1)]))
    # The knife on something else; a fruit on something else.
    out.append(dict(state=state(held=held((KNIFE, 1), (995, 1))), ops=[fruit_use([KNIFE, 1], [995, 1])]))
    out.append(dict(state=state(held=held((2114, 1), (1755, 1))), ops=[fruit_use([2114, 1], [1755, 1])]))
    return out


# ---------------------------------------------------------------------- BoltPouchListener, BoltPouchInterface
POUCH = 9433
POUCH_SLOTS = ["/save:boltpouch-slot1", "/save:boltpouch-slot2", "/save:boltpouch-slot3", "/save:boltpouch-slot4"]
POUCH_QTY = [2469, 2470, 2471, 2472]


def pouch_allowed():
    source = text("global/handlers/item/BoltPouchListener.kt")
    body = source[source.index("BOLT_POUCH_ALLOWED_ITEMS"):source.index("// helper function")]
    ids = [int(n) for n in re.findall(r"Items\.\w+?_(\d+)\b", body)]
    if len(ids) != 61:
        raise RuntimeError("BoltPouchListener differs from the 61 bolts this corpus expects")
    return ids


def pouch_state(slots=(), **changes):
    """slots: (id or None, qty) per pouch slot, in order."""
    attrs, varbits = {}, {}
    for (id_, qty), key, varbit in zip(slots, POUCH_SLOTS, POUCH_QTY):
        if id_ is not None:
            attrs[key] = id_
        varbits[str(varbit)] = qty
    return state(attrs=attrs, varbits=varbits, **changes)


def pouch_button(button, opcode=155, slot=-1):
    return dict(op="ifaceButton", iface=433, button=button, opcode=opcode, slot=slot)


BOLT_NAMES = {"877": "Bronze bolts", "9140": "Iron bolts", "9144": "Rune bolts", "9245": "Onyx bolts (e)",
              "8882": "Bone bolts", "9433": "Bolt pouch"}


def bolt_pouch_cases():
    out = []
    allowed = pouch_allowed()
    # Each bolt used on the empty pouch (and the pair flipped for every other one).
    for i, bolt in enumerate(allowed):
        use = dict(op="useItem", used=[POUCH, 1], **{"with": [bolt, 7]})
        if i % 2:
            use = dict(op="useItem", used=[bolt, 7], **{"with": [POUCH, 1]})
        out.append(dict(state=pouch_state(held=held((POUCH, 1), (bolt, 7 + i))), ops=[use]))
    b, c = 877, 9140
    use = dict(op="useItem", used=[POUCH, 1], **{"with": [b, 1]})
    # The slot choice: the same bolt with room, full (255), another bolt in each slot, all slots taken, an
    # empty slot after taken ones, the same bolt in a later slot, nothing held (toAdd 0), a stale id with qty 0.
    for slots in [[(b, 250)], [(b, 255)], [(c, 3)], [(c, 3), (b, 254)], [(c, 3), (c, 4), (c, 5), (c, 6)],
                  [(c, 3), (c, 4), (c, 5), (b, 255)], [(c, 3), (c, 4), (c, 5), (b, 200)], [(c, 3), (None, 0), (b, 9)],
                  [(c, 0)], [(None, 5)], [(b, 255), (b, 255), (b, 255), (b, 255)]]:
        for amount in [10, 0, 300]:
            out.append(dict(state=pouch_state(slots, held=held((POUCH, 1), (b, amount))), ops=[use, use]))
    # Open, and destroy: the options' action with each button (3 destroys and drops every stored slot).
    for slots in [[], [(b, 20)], [(b, 20), (None, 0), (c, 255), (9245, 1)], [(None, 4)]]:
        out.append(dict(state=pouch_state(slots, held=held((POUCH, 1))),
                        ops=[dict(op="itemOn", id=POUCH, option="open", item=[POUCH, 1])]))
        for button in [3, 2, 4]:
            for holding in [held((POUCH, 1)), {}]:
                out.append(dict(state=pouch_state(slots, held=holding, z=1), ops=[
                    dict(op="itemOn", id=POUCH, option="destroy", item=[POUCH, 1]), dict(op="action", button=button),
                    dict(op="action", button=button)]))
    out.append(dict(state=pouch_state(), ops=[dict(op="itemOn", id=POUCH, option="empty", item=[POUCH, 1]),
                                             dict(op="itemOn", id=877, option="open", item=[877, 1])]))
    # The interface: onOpen's update over each equipment and slot state.
    for ammo in [None, [b, 40], [8882, 1], [12345, 3]]:
        for slots in [[], [(b, 20)], [(b, 20), (c, 5), (9144, 255), (9245, 1)], [(None, 0), (4, 2)], [(12345, 1)],
                      [(b, 1), (12345, 1)]]:
            st = pouch_state(slots, names=BOLT_NAMES)
            if ammo:
                st["ammo"] = ammo
            out.append(dict(state=st, ops=[dict(op="ifaceOpen", iface=433)]))
    out.append(dict(state=pouch_state(), ops=[dict(op="ifaceOpen", iface=434),
                                              dict(op="ifaceButton", iface=434, button=4, opcode=155, slot=-1)]))
    # The buttons: remove (4, 8, 12, 16), wield (3, 7, 11, 15), unwield (19), others.
    for button in [4, 8, 12, 16, 3, 7, 11, 15, 19, 0, 5, 18]:
        for slots in [[(b, 20), (c, 5), (9144, 255), (9245, 1)], [], [(None, 3), (None, 3), (None, 3), (None, 3)]]:
            for ammo in [None, [b, 40], [c, 2]]:
                st = pouch_state(slots, names=BOLT_NAMES, held=held((POUCH, 1)))
                if ammo:
                    st["ammo"] = ammo
                out.append(dict(state=st, ops=[pouch_button(button), pouch_button(button)]))
    slots = [(b, 20), (c, 5), (9144, 255), (9245, 1)]
    # No room to remove; no free slot to swap the ammo; the requirement unmet; the equipment's add failing; the
    # unequip leaving the ammo; the stack overflowing Int; no names; another opcode.
    for changes in [dict(room=0), dict(free=0), dict(req=False), dict(equip=False), dict(unequip=False),
                    dict(ammo=[b, 2147483600]), dict(names={}), dict(free=0, ammo=None)]:
        for button in [4, 3, 7, 19]:
            st = pouch_state(slots, names=BOLT_NAMES, held=held((POUCH, 1)), ammo=[c, 2])
            st.update(changes)
            if st.get("ammo") is None:
                st.pop("ammo")
            out.append(dict(state=st, ops=[pouch_button(button), dict(op="ifaceOpen", iface=433)]))
    out.append(dict(state=pouch_state(slots, names=BOLT_NAMES), ops=[pouch_button(4, opcode=196, slot=7)]))
    return out


FUR_SLOTS = [34, 37, 43, 46, 51, 54, 59, 62, 166, 169, 172, 177, 180, 183, 189, 192, 195, 334, 345, 357]
FURS = [10117, 10121, 10119, 10123, 10095, 10099, 10103, 10115, 10125, 10127]
FUR_NAMES = {"10117": "Polar kebbit fur", "10121": "Common kebbit fur", "10119": "Feldip weasel fur",
             "10123": "Desert devil fur", "10095": "Tatty larupia fur", "10099": "Tatty graahk fur",
             "10103": "Tatty kyatt fur", "10115": "Dark kebbit fur", "10125": "Spotted kebbit fur",
             "10127": "Dashing kebbit fur", "10065": "Polar camo top", "10071": "Spottier cape",
             "10045": "Larupia hat", "10037": "Kyatt top"}


def fur_click(slot, opcode, button=26):
    return dict(op="componentHandle", iface=477, opcode=opcode, button=button, slot=slot, item=-1)


def fur_cases():
    out = []
    opened = dict(op="componentOpen", iface=477)
    # Open: nothing held, each fur at its amount (2, or 1 for the tatty ones), one short, every fur, coins only.
    out.append(dict(state=state(), ops=[opened]))
    for fur in FURS:
        need = 1 if fur in (10095, 10099, 10103) else 2
        out.append(dict(state=state(held=held((fur, need))), ops=[opened]))
        if need == 2:
            out.append(dict(state=state(held=held((fur, 1))), ops=[opened]))
    out.append(dict(state=state(held=held(*[(f, 2) for f in FURS])), ops=[opened]))
    out.append(dict(state=state(held=held((995, 100000), (10117, 2), (10127, 9))), ops=[opened]))
    # Every slot with every opcode (buy 1, 5, 10, value, another): enough of both; no fur; no coins.
    plenty = held(*[(f, 40) for f in FURS], (995, 100000))
    for slot in FUR_SLOTS:
        for opcode in [196, 124, 199, 155, 0]:
            out.append(dict(state=state(held=plenty, names=FUR_NAMES), ops=[fur_click(slot, opcode)]))
        out.append(dict(state=state(held=held((995, 100000))), ops=[fur_click(slot, 196)]))
        out.append(dict(state=state(held=held(*[(f, 40) for f in FURS])), ops=[fur_click(slot, 124)]))
    # Just enough and one short of the fur or the coins for five; no room for the product; both buys of a row.
    for slot, fur, need, price in [(34, 10117, 2, 20), (166, 10095, 1, 500), (357, 10127, 2, 800), (334, 10115, 2, 600)]:
        for f, c in [(need * 5, price * 5), (need * 5 - 1, price * 5), (need * 5, price * 5 - 1)]:
            out.append(dict(state=state(held=held((fur, f), (995, c))), ops=[fur_click(slot, 124), fur_click(slot, 196)]))
        out.append(dict(state=state(held=held((fur, 40), (995, 100000)), room=0), ops=[fur_click(slot, 199)]))
    # Slots with no piece, buttons other than the item container's, and value without names (the fur's throws).
    for slot in [0, 33, 35, 63, 165, 196, 358, 359, -1]:
        out.append(dict(state=state(held=plenty), ops=[fur_click(slot, 196), fur_click(slot, 155)]))
    out.append(dict(state=state(held=plenty), ops=[fur_click(34, 196, button=3), fur_click(34, 155, button=-1)]))
    out.append(dict(state=state(names={"10117": "Polar kebbit fur"}), ops=[fur_click(34, 155)]))
    out.append(dict(state=state(names={"10065": "Polar camo top"}), ops=[fur_click(34, 155)]))
    out.append(dict(state=state(held=plenty), ops=[dict(op="componentOpen", iface=478),
                                                   dict(op="componentHandle", iface=478, opcode=196, button=26,
                                                        slot=34, item=-1)]))
    return out
