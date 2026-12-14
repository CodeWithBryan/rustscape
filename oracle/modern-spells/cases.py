"""Designed corpus of the standard book's spell listeners: ModernListeners' bodies run through SpellListeners.run,
SpellListener's helpers, SpellUtils.hasRunes and HomeTeleportHelper, unchanged, over a recording world."""

SCOPE = (
    "Unchanged ModernListeners, ModernData, Modern, SpellListener, SpellListeners, SpellUtils, HomeTeleportHelper, "
    "TeleportMethod, Runes, CombinationRune, MagicStaff, ZoneRestriction, Bones, Bar and Quests, compiled with Kotlin "
    "1.8.20/JDK 11 against the pinned ConstLib 1.4.28. The Skills constants and PlagueCityListeners' "
    "ARDOUGNE_TELE_ATTRIBUTE are pinned text spliced into adapters. Everything else is a recording adapter answering "
    "from the case: the player (attributes, levels and experience, messages, the inventory as 28 declared slots with "
    "getAmount/remove/add/hasSpaceFor/toArray, equipment, zones, the saved bones-to-peaches unlock, weak scripts, the "
    "pulse manager, the walking queue, the teleporter's send answer, the diary manager's finishTask and level, the "
    "house manager, the packet dispatch, timers, locks, the teleport location, the viewed tab, visualize, lock, "
    "dispatch of SpellCastEvent/TeleportEvent/ItemAlchemizationEvent/ResourceProducedEvent), GameWorld.ticks, "
    "ServerConstants.HOME_LOCATION, item definitions (name, tradeable, alchemizable, alchemy values: plain reads), "
    "the ContentAPI functions the bodies call (each one recorded call: getAttribute, sendMessage, sendDialogue, "
    "hasRequirement, inInventory, amountInInventory, addItem, playAudio, playGlobalAudio, queueScript, delayScript, "
    "stopExecuting, setCurrentScriptState, hasLineOfSight; face and visualize keep their pinned bodies), "
    "sendSkillDialogue (records the items and keeps the callbacks), MovementPulse (the base update records one walk "
    "step), the node's centre and face locations, and SmeltingPulse (its construction recorded). The driver calls "
    "SpellListeners.run with no node, an inventory slot's item or a scenery, then the movement pulse's update, a queued "
    "script at a stage, and the skill dialogue's callbacks. Not established: the teleport, smelting, script processor, "
    "movement, container, dialogue or quest behaviour behind those services (each has its own port), "
    "MagicTabInterface and PacketProcessor (read for provenance), and no injected failures. LunarListeners runs "
    "unchanged through the same SpellListeners.run (lunar- cases: its fifteen teleports with sendTeleport's LUNAR type "
    "and sendGroupTeleport over the case's local players, each another recording player answering from the case's "
    "players entry, and the home teleport at Lunar Isle). The lunar MagicSpell classes (MagicImbueSpell, VengeanceSpell, "
    "HealSpell, StatBoostSpell, StatRestoreSpell) run unchanged through MagicSpell.castSpell (lunar- cases): the caster's "
    "and other players' hitpoints, settings and activity, the local players and the Consumables lookup and potion "
    "effects are recording stand-ins answering from the case. LunarListeners' inventory spells (lunar- cases: Bake Pie and "
    "String Jewellery with their pulses, Humidify, Superglass Make with its draws, Plank Make, Hunter Kit) run over "
    "the unchanged CookableItems and LunarData with freeSlots, removeItem, animation durations and the draws answered "
    "from the case. LunarListeners' remaining spells (lunar- cases: Cure Other, Cure Me, Cure Group, Energy Transfer, "
    "Stat Spy, Monster Examine, NPC Contact, Dream with its queued script, Spellbook Swap, Cure Plant, Fertile Soil) "
    "run with the other players' poison, energies and skills, the NPC's definitions, the interfaces, the timers and "
    "the farming patch and compost bin answered from the case. MagicAltarListener runs unchanged (altar- cases: its "
    "registration, then its handler on the ancient and Lunar Isle altars over the quest gate, the magic level, the "
    "current book, the weapon interface's autocast and the prayer points) with hasRequirement, the static levels, the "
    "prayer points, the WeaponInterface extension, the spell book and SpellbookChangeEvent recorded from the case. "
    "LunarData's HunterKitInteraction runs unchanged (kit- cases: its registration and its \"open\" over freeSlots and "
    "the kit's removal) with addItemOrDrop recorded. NPCContactInterface runs unchanged (contact- cases: its three "
    "registrations, onOpen over Bert's saved attribute and Lost City, onClose, and every button of interface 429 after "
    "the spell, which calls the spell's stored lambda) with InterfaceListener, sendInterfaceConfig, isQuestComplete, "
    "the interface's close and DialogueInterpreter.open (the contact's key with its NPC and location, or a dialogue "
    "file's class) recorded; BertNPCContactDialogueFile is a stand-in holding its canContact and TheHandintheSand's "
    "attribute key (pinned text spliced in); the contacts' dialogues themselves are not run (their own ports). SpellbookSwapDialogue runs unchanged "
    "(swap- cases: its ids, open with the interpreter's key alone and with the perk's two arguments, then handle over "
    "each button, Desert Treasure, the stored runes and the perk's books) over a DialoguePlugin stand-in recording the "
    "interpreter's options and end(), with hasRequirement, the inventory's remove, addExperience, SpellbookChangeEvent, "
    "setSpellBook and openTab recorded. TeleotherSpells runs unchanged through MagicSpell.castSpell (teleother- "
    "cases) with the zone monitor's teleport check, the target's activity, teleblock, open interface, zones, combat "
    "pulse and accept-aid setting, the positioned graphic and the string packet recorded from the case. SpellTablets "
    "runs unchanged (tablet- cases: its two registrations and each \"break\") with forceAnimation recorded and the "
    "spell through the same SpellListeners.run. MTAListeners.kt runs unchanged (mta- cases): MTASpellListeners' "
    "playground alchemy, registered for the arena's five items under both alchemy buttons and run through the same "
    "SpellListeners.run, over an AlchemistZone stand-in whose COINS, AlchemistItem (forItem) and freeConvert are the "
    "original's members, freeConvert set from the case and each item's shuffled cost answered from it; MTAListeners' "
    "maze guardian talk-to and setDest, invoked with an NPC at a declared tile (the dialogue it opens is its own port; "
    "the playground's zone, pulse and cupboards are world::mta's corpus)."
)

NONE, OBJECT, ITEM, NPC = -5, -2, -3, -1
FIRE, WATER, AIR, EARTH, NATURE, LAW, COSMIC, ORB, BANANA = 554, 555, 556, 557, 561, 563, 564, 567, 1963
DUST, LAVA, STEAM, MIST, SMOKE, MUD = 4696, 4699, 4694, 4695, 4697, 4698
FIRE_STAFF, WATER_STAFF, AIR_STAFF, EARTH_STAFF = 1387, 1383, 1381, 1385
NAMES = {"554": "Fire rune", "555": "Water rune", "556": "Air rune", "557": "Earth rune", "561": "Nature rune",
         "563": "Law rune", "564": "Cosmic rune", "567": "Unpowered orb", "1963": "Banana", "995": "Coins",
         "440": "Iron ore", "453": "Coal", "436": "Copper ore", "438": "Tin ore", "444": "Gold ore",
         "447": "Mithril ore", "449": "Adamantite ore", "451": "Runite ore", "442": "Silver ore", "668": "Blurite ore",
         "2892": "Elemental ore", "1511": "Logs", "1704": "Amulet of glory(4)", "526": "Bones", "532": "Big bones",
         "6904": "Animals' bones", "6905": "Animals' bones", "6906": "Animals' bones", "6907": "Animals' bones",
         "1333": "Rune scimitar", "11694": "Armadyl godsword", "14631": "Seer's headband 1"}


def state(**changes):
    base = dict(ticks=100, attr={}, levels={"6": 99, "13": 99}, inv=[None] * 28, equip={}, names=NAMES, defs={},
                quests=[], zones=[], timers=[], diaryLevel=-1, teleBlocked=False, teleportSent=True,
                teleportLocked=False, restricted=False, home=None, space=True, walking=False, los=True,
                bonesToPeaches=False, loc=[3222, 3218, 0], target={}, houseExit=None, houseEnter=None)
    base.update(changes)
    return base


def inv(*slots):
    out = [None] * 28
    for i, s in enumerate(slots):
        out[i] = list(s) if s else None
    return out


def run(button, type=NONE, node=None, book="modern"):
    return dict(op="run", button=button, type=type, book=book, node=node)


def item(slot):
    return dict(kind="item", slot=slot)


def scenery(id, at=(2842, 3424, 0)):
    return dict(kind="scenery", id=id, at=list(at))


def setop(**values):
    return dict(op="set", state=values)


UPDATE = dict(op="update")


def script(stage):
    return dict(op="script", stage=stage)


TELEPORTS = {
    15: [(FIRE, 1), (AIR, 3), (LAW, 1)], 18: [(EARTH, 1), (AIR, 3), (LAW, 1)], 21: [(WATER, 1), (AIR, 3), (LAW, 1)],
    26: [(AIR, 5), (LAW, 1)], 32: [(WATER, 2), (LAW, 2)], 37: [(EARTH, 2), (LAW, 2)], 44: [(FIRE, 2), (LAW, 2)],
    47: [(FIRE, 2), (WATER, 2), (LAW, 2), (BANANA, 1)], 23: [(LAW, 1), (AIR, 1), (EARTH, 1)],
}
LEVELS = {15: 25, 18: 31, 21: 37, 26: 45, 32: 51, 37: 58, 44: 61, 47: 64, 23: 40}
QUESTS = ["Watchtower", "Eadgar's Ruse", "Monkey Madness"]
OPEN = dict(quests=QUESTS, attr={"/save:Ardougne:teleport": True})


def plenty(*extra):
    return inv((FIRE, 100), (WATER, 100), (AIR, 100), (EARTH, 100), (NATURE, 100), (LAW, 100), (COSMIC, 100),
               (BANANA, 5), *extra)


def dispatch_cases():
    cases = [dict(id="listeners", state=state(), ops=[dict(op="listeners")])]
    # Keys the original does not register do nothing; the wrong type does nothing.
    for button, type in [(1, NONE), (15, ITEM), (13, NONE), (60, NONE), (35, NONE), (0, OBJECT), (15, NPC)]:
        node = item(0) if type == ITEM else (scenery(2151) if type == OBJECT else None)
        cases.append(dict(id=f"unregistered-{button}-{type}", state=state(inv=plenty()), ops=[run(button, type, node)]))
    cases.append(dict(id="other-book", state=state(inv=plenty()), ops=[run(15, book="ancient"), run(15, book="lunar")]))
    # requires: the magic delay, the tablet, the level, each missing rune, staves and combination runes.
    for ticks, delay in [(100, 101), (100, 100), (100, 99), (-5, 0)]:
        cases.append(dict(id=f"delay-{ticks}-{delay}", state=state(ticks=ticks, inv=plenty(), attr={"magic-delay": delay, "spell:runes": [[1, 1]]}),
                          ops=[run(15)]))
    cases.append(dict(id="tablet", state=state(attr={"tablet-spell": True}, levels={"6": 1}), ops=[run(15)]))
    cases.append(dict(id="tablet-false", state=state(attr={"tablet-spell": False}, levels={"6": 1}), ops=[run(15)]))
    for level in [1, 24, 25, 26]:
        cases.append(dict(id=f"varrock-level-{level}", state=state(levels={"6": level}, inv=plenty()), ops=[run(15)]))
    for button, runes in TELEPORTS.items():
        for n, (rune, amount) in enumerate(runes):
            held = [(r, a - (1 if i == n else 0)) for i, (r, a) in enumerate(runes)]
            cases.append(dict(id=f"short-{button}-{rune}", state=state(inv=inv(*[h for h in held if h[1] > 0]), **OPEN),
                              ops=[run(button)]))
    for staff in [FIRE_STAFF, WATER_STAFF, AIR_STAFF, EARTH_STAFF, 1381, 3053, 6562, 11736]:
        cases.append(dict(id=f"staff-{staff}", state=state(equip={"3": staff}, inv=inv((LAW, 1), (FIRE, 1), (EARTH, 1))),
                          ops=[run(15), setop(ticks=200), run(18), setop(ticks=300), run(21)]))
    for combo in [DUST, LAVA, STEAM, MIST, SMOKE, MUD]:
        for amount in [0, 1, 2, 3, 5]:
            cases.append(dict(id=f"combo-{combo}-{amount}", state=state(inv=inv((combo, amount), (LAW, 3), (AIR, 2), (EARTH, 1), (FIRE, 1), (WATER, 1))),
                              ops=[run(15), setop(ticks=200), run(18), setop(ticks=300), run(21)]))
    cases.append(dict(id="stale-runes", state=state(inv=inv((LAW, 1)), attr={"spell:runes": [[995, 1]]}), ops=[run(15)]))
    cases.append(dict(id="runes-cast", state=state(inv=plenty(), attr={"spell:runes": 5}), ops=[run(15)]))
    return cases


def teleport_cases():
    cases = []
    for button in TELEPORTS:
        for flags in [{}, dict(teleBlocked=True), dict(teleportSent=False)]:
            name = "-".join(f"{k}" for k in flags) or "ok"
            cases.append(dict(id=f"teleport-{button}-{name}", state=state(inv=plenty(), **OPEN, **flags),
                              ops=[run(button), run(button), setop(ticks=110), run(button)]))
        cases.append(dict(id=f"teleport-{button}-level", state=state(inv=plenty(), levels={"6": LEVELS[button] - 1}, **OPEN),
                          ops=[run(button)]))
        cases.append(dict(id=f"teleport-{button}-tablet", state=state(attr={"tablet-spell": True, "/save:Ardougne:teleport": True},
                                                                         quests=QUESTS, levels={"6": 1}), ops=[run(button)]))
    cases.append(dict(id="varrock-alt", state=state(inv=plenty(), attr={"diaries:varrock:alttele": True}), ops=[run(15)]))
    cases.append(dict(id="varrock-alt-false", state=state(inv=plenty(), attr={"diaries:varrock:alttele": False}), ops=[run(15)]))
    for level in [-1, 0, 1, 2]:
        for head in [None, 14631, 14630]:
            equip = {} if head is None else {"0": head}
            cases.append(dict(id=f"camelot-{level}-{head}", state=state(inv=plenty(), diaryLevel=level, equip=equip), ops=[run(26)]))
    for value in [None, False, True]:
        attr = {} if value is None else {"/save:Ardougne:teleport": value}
        cases.append(dict(id=f"ardougne-{value}", state=state(inv=plenty(), attr=attr), ops=[run(32)]))
    for button, quest in [(37, "Watchtower"), (44, "Eadgar's Ruse"), (47, "Monkey Madness")]:
        cases.append(dict(id=f"quest-{button}-no", state=state(inv=plenty()), ops=[run(button)]))
        cases.append(dict(id=f"quest-{button}-yes", state=state(inv=plenty(), quests=[quest]), ops=[run(button)]))
        cases.append(dict(id=f"quest-{button}-other", state=state(inv=plenty(), quests=[q for q in QUESTS if q != quest]), ops=[run(button)]))
    cases.append(dict(id="ape-no-banana", state=state(inv=inv((FIRE, 2), (WATER, 2), (LAW, 2)), quests=QUESTS), ops=[run(47)]))
    # House: no house, a house, teleblocked, no enter location.
    cases.append(dict(id="house-none", state=state(inv=plenty()), ops=[run(23)]))
    cases.append(dict(id="house", state=state(inv=plenty(), houseExit=[2954, 3224, 0], houseEnter=[1888, 5000, 0]), ops=[run(23)]))
    cases.append(dict(id="house-blocked", state=state(inv=plenty(), teleBlocked=True, houseExit=[2954, 3224, 0]), ops=[run(23)]))
    cases.append(dict(id="house-null-enter", state=state(inv=plenty(), houseExit=[2954, 3224, 0]), ops=[run(23)]))
    # Home teleport: the tutorial gate, its pulse's gates and every stage.
    done = {"tutorial:complete": True}
    cases.append(dict(id="home-tutorial", state=state(), ops=[run(0)]))
    cases.append(dict(id="home-tutorial-false", state=state(attr={"tutorial:complete": False}), ops=[run(0)]))
    cases.append(dict(id="home", state=state(attr=done), ops=[run(0)] + [script(s) for s in range(19)]))
    cases.append(dict(id="home-location", state=state(attr=done, home=[3094, 3491, 0], loc=[3000, 3000, 0]),
                      ops=[run(0), script(0), script(18)]))
    cases.append(dict(id="home-past", state=state(attr=done), ops=[run(0), script(19)]))
    cases.append(dict(id="home-teleblock", state=state(attr=done, timers=["teleblock"]), ops=[run(0)]))
    cases.append(dict(id="home-locked", state=state(attr=done, teleportLocked=True), ops=[run(0)]))
    cases.append(dict(id="home-restricted", state=state(attr=done, restricted=True), ops=[run(0)]))
    cases.append(dict(id="home-delay", state=state(attr=dict(done, **{"magic-delay": 104})), ops=[run(0), setop(ticks=105), run(0)]))
    cases.append(dict(id="home-tablet", state=state(attr=dict(done, **{"tablet-spell": True})), ops=[run(0)]))
    cases.append(dict(id="home-level", state=state(attr=done, levels={"6": 0}), ops=[run(0)]))
    return cases


def alch_defs(id, tradeable=True, alchemizable=False, low=40, high=60):
    return {str(id): dict(tradeable=tradeable, alchemizable=alchemizable, low=low, high=high)}


def alchemy_cases():
    cases = []
    runes = ((FIRE, 10), (NATURE, 2))
    for button in [13, 34]:
        base = dict(defs=alch_defs(1333, low=12800, high=19200))
        cases.append(dict(id=f"alch-{button}", state=state(inv=inv((1333, 1), *runes), **base),
                          ops=[run(button, ITEM, item(0)), run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-twice", state=state(inv=inv((1333, 1), (1333, 1), *runes), **base),
                          ops=[run(button, ITEM, item(0)), setop(ticks=106), run(button, ITEM, item(1))]))
        cases.append(dict(id=f"alch-{button}-coins", state=state(inv=inv((995, 50), *runes), defs=alch_defs(995)),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-coins-stack", state=state(inv=inv((1333, 1), (995, 50), *runes), **base),
                          ops=[run(button, ITEM, item(0))]))
        for t, a in [(False, False), (False, True), (True, True)]:
            cases.append(dict(id=f"alch-{button}-def-{t}-{a}", state=state(inv=inv((11694, 1), *runes), defs=alch_defs(11694, t, a, 100, 200)),
                              ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-playground", state=state(inv=inv((1333, 1), *runes), zones=["Alchemists' Playground"], **base),
                          ops=[run(button, ITEM, item(0))]))
        for amount in [1, 2]:
            for space in [True, False]:
                for value in [0, 5]:
                    cases.append(dict(id=f"alch-{button}-space-{amount}-{space}-{value}",
                                      state=state(inv=inv((1511, amount), *runes), space=space, defs=alch_defs(1511, low=value, high=value)),
                                      ops=[run(button, ITEM, item(0))]))
        for walking in [True, False]:
            cases.append(dict(id=f"alch-{button}-walking-{walking}", state=state(inv=inv((1333, 1), *runes), walking=walking, **base),
                              ops=[run(button, ITEM, item(0))]))
        for staff in [FIRE_STAFF, 1393, 1401, 3053, 11736, WATER_STAFF, 4675]:
            cases.append(dict(id=f"alch-{button}-staff-{staff}", state=state(inv=inv((1333, 1), (NATURE, 1)), equip={"3": staff}, **base),
                              ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-level", state=state(inv=inv((1333, 1), *runes), levels={"6": 20 if button == 13 else 54}, **base),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-no-nature", state=state(inv=inv((1333, 1), (FIRE, 10)), **base),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-tablet", state=state(inv=inv((1333, 1)), attr={"tablet-spell": True}, **base),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-full", state=state(inv=[[1333, 1]] + [[FIRE, 10]] + [[NATURE, 2]] + [[1511, 1]] * 25, **base),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"alch-{button}-runes-item", state=state(inv=inv((FIRE, 10), (NATURE, 2)), defs=alch_defs(FIRE, low=2, high=3)),
                          ops=[run(button, ITEM, item(1))]))
    return cases


def superheat_cases():
    cases = []
    runes = ((FIRE, 8), (NATURE, 2))
    ores = {"iron": [(440, 1)], "steel": [(440, 1), (453, 2)], "steel1": [(440, 1), (453, 1)], "bronze": [(436, 1), (438, 1)],
            "copper": [(436, 1)], "gold": [(444, 1)], "mithril": [(447, 1), (453, 4)], "mithril-short": [(447, 1), (453, 3)],
            "rune": [(451, 1), (453, 8)], "silver": [(442, 1)], "blurite": [(668, 1)], "coal": [(453, 9)],
            "adamant": [(449, 1), (453, 6)], "elemental": [(2892, 1)], "logs": [(1511, 1)]}
    for name, held in ores.items():
        slots = [(i, 1) for i, n in held for _ in range(n)]
        cases.append(dict(id=f"superheat-{name}", state=state(inv=inv(*slots, *runes)), ops=[run(25, ITEM, item(0))]))
        if len(held) > 1:
            cases.append(dict(id=f"superheat-{name}-second", state=state(inv=inv(*slots, *runes)), ops=[run(25, ITEM, item(len(slots) - 1))]))
    for level in [14, 15, 29, 30]:
        cases.append(dict(id=f"superheat-level-{level}", state=state(inv=inv((440, 1), (453, 1), (453, 1), *runes), levels={"6": 99, "13": level}),
                          ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="superheat-magic", state=state(inv=inv((440, 1), *runes), levels={"6": 42, "13": 99}), ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="superheat-runes", state=state(inv=inv((440, 1), (FIRE, 3), (NATURE, 1))), ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="superheat-staff", state=state(inv=inv((440, 1), (NATURE, 1)), equip={"3": FIRE_STAFF}), ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="superheat-names", state=state(inv=inv((1704, 1), *runes), names=dict(NAMES, **{"1704": "COAL"})), ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="superheat-names-ore", state=state(inv=inv((1704, 1), *runes), names=dict(NAMES, **{"1704": "Moore"})), ops=[run(25, ITEM, item(0))]))
    return cases


def other_cases():
    cases = []
    bones = inv((526, 1), (FIRE, 1), (526, 1), (532, 3), (EARTH, 10), (WATER, 10), (NATURE, 5), (6904, 2), (526, 1))
    for button in [9, 40]:
        for zones in [[], ["Creature Graveyard"]]:
            for unlock in [False, True]:
                for tablet in [None, False, True]:
                    attr = {} if tablet is None else {"tablet-spell": tablet}
                    cases.append(dict(id=f"bones-{button}-{len(zones)}-{unlock}-{tablet}",
                                      state=state(inv=bones, zones=zones, bonesToPeaches=unlock, attr=attr),
                                      ops=[run(button)]))
        cases.append(dict(id=f"bones-{button}-none", state=state(inv=inv((EARTH, 10), (WATER, 10), (NATURE, 5)), bonesToPeaches=True), ops=[run(button)]))
        cases.append(dict(id=f"bones-{button}-mta", state=state(inv=inv((6904, 1), (6905, 2), (6906, 3), (6907, 4), (526, 2), (EARTH, 10), (WATER, 10), (NATURE, 5)),
                                                                   zones=["Creature Graveyard"], bonesToPeaches=True), ops=[run(button)]))
        cases.append(dict(id=f"bones-{button}-level", state=state(inv=bones, levels={"6": 14 if button == 9 else 59}, bonesToPeaches=True), ops=[run(button)]))
    # Charge orbs: the walk, the arrival, the dialogue and the casting script.
    for button, obelisk, rune in [(35, 2151, WATER), (39, 29415, EARTH), (46, 2153, FIRE), (49, 2152, AIR)]:
        held = inv((COSMIC, 9), (rune, 90), (ORB, 1), (ORB, 1), (ORB, 1))
        target = dict(center=[2842, 3424, 0], face=[2842, 3423, 0])
        ops = [run(button, OBJECT, scenery(obelisk)), UPDATE, dict(op="maxAmount", item=0), dict(op="create", item=0, amount=2),
               script(0), script(0), dict(op="maxAmount", item=0)]
        cases.append(dict(id=f"orb-{button}", state=state(inv=held, target=target, loc=[2842, 3425, 0]), ops=ops))
        cases.append(dict(id=f"orb-{button}-far", state=state(inv=held, target=target, loc=[2842, 3436, 0]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE, setop(loc=[2842, 3434, 0]), UPDATE]))
        cases.append(dict(id=f"orb-{button}-plane", state=state(inv=held, target=target, loc=[2842, 3424, 1]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE]))
        cases.append(dict(id=f"orb-{button}-sight", state=state(inv=held, target=target, loc=[2842, 3425, 0], los=False),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE]))
        cases.append(dict(id=f"orb-{button}-three", state=state(inv=held, target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(3)), UPDATE]))
        cases.append(dict(id=f"orb-{button}-wrong", state=state(inv=held, target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(2152 if obelisk != 2152 else 2151)), UPDATE]))
        cases.append(dict(id=f"orb-{button}-norunes", state=state(inv=inv((ORB, 1)), target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE]))
        cases.append(dict(id=f"orb-{button}-script", state=state(inv=held, target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE, dict(op="create", item=0, amount=5),
                               script(0), script(0), script(0), script(0)]))
        cases.append(dict(id=f"orb-{button}-level", state=state(inv=held, target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE, dict(op="create", item=0, amount=1),
                               setop(levels={"6": 1}), script(0)]))
        cases.append(dict(id=f"orb-{button}-full", state=state(inv=[[COSMIC, 9], [rune, 90]] + [[ORB, 1]] * 26, target=target, loc=[2842, 3425, 0]),
                          ops=[run(button, OBJECT, scenery(obelisk)), UPDATE, dict(op="create", item=0, amount=1), script(0)]))
    # Five water orbs make the ResourceProducedEvent.
    held = inv((COSMIC, 30), (WATER, 300), (ORB, 6))
    cases.append(dict(id="orb-five", state=state(inv=held, target=dict(center=[2842, 3424, 0], face=[2842, 3423, 0]), loc=[2842, 3425, 0]),
                      ops=[run(35, OBJECT, scenery(2151)), UPDATE, dict(op="create", item=0, amount=6)] + [script(0)] * 6))
    return cases


SELF = dict(kind="self")
MIND, BLOOD, DEATH, SOUL = 558, 565, 560, 566


def cast(spell, node=SELF, book="MODERN"):
    return dict(op="cast", book=book, spell=spell, node=node)


def ground(id, at=(3222, 3220, 0), amount=1, charge=1000):
    return dict(kind="ground", id=id, amount=amount, charge=charge, at=list(at))


PULSE = dict(op="pulse")
ALL_RUNES = ((FIRE, 1000), (WATER, 1000), (AIR, 1000), (EARTH, 1000), (COSMIC, 1000), (LAW, 1000), (NATURE, 1000),
             (BLOOD, 1000), (MIND, 1000), (DEATH, 1000), (SOUL, 1000))
ENCHANTS = {
    5: (7, [(1637, 2550), (1656, 3853), (1694, 1727), (11072, 11074)], [(COSMIC, 1), (WATER, 1)]),
    16: (27, [(1639, 2552), (1658, 5521), (1696, 1729), (11076, 11079)], [(COSMIC, 1), (AIR, 3)]),
    28: (49, [(1641, 2568), (1660, 11194), (1698, 1725), (11085, 11088)], [(COSMIC, 1), (FIRE, 5)]),
    36: (57, [(1643, 2570), (1662, 11090), (1700, 1731), (11092, 11095)], [(COSMIC, 1), (EARTH, 10)]),
    51: (68, [(1645, 2572), (1664, 11113), (1702, 1704), (11115, 11126)], [(COSMIC, 1), (WATER, 15), (EARTH, 15)]),
    61: (87, [(6575, 6583), (6577, 11128), (6581, 6585), (11130, 11133)], [(COSMIC, 1), (FIRE, 20), (EARTH, 20)]),
}
SHAPES = [6899, 6898, 6900, 6901, 6903]
PLUGIN_NAMES = dict(NAMES, **{"558": "Mind rune", "565": "Blood rune", "560": "Death rune", "566": "Soul rune",
                              "1637": "Sapphire ring", "879": "Opal bolts", "9236": "Opal bolts (e)", "1381": "Staff of air",
                              "14726": "Staff of light", "4170": "Slayer's staff", "8841": "Void knight mace"})


def pstate(**changes):
    base = dict(names=PLUGIN_NAMES, locks=[])
    base.update(changes)
    return state(**base)


def enchant_cases():
    cases = [dict(id="plugins-spells", state=pstate(), ops=[dict(op="spells")])]
    for spell, (level, pairs, runes) in ENCHANTS.items():
        held = inv(*[(i, 1) for i, _ in pairs], *ALL_RUNES)
        ops = []
        for n in range(len(pairs)):
            ops += [cast(spell, item(n)), setop(ticks=100 + 2 * (n + 1))]
        cases.append(dict(id=f"enchant-{spell}", state=pstate(inv=held), ops=ops))
        for n in range(len(SHAPES)):
            cases.append(dict(id=f"enchant-{spell}-shape-{SHAPES[n]}", state=pstate(inv=inv((SHAPES[n], 1), *ALL_RUNES)), ops=[cast(spell, item(0))]))
        cases.append(dict(id=f"enchant-{spell}-other", state=pstate(inv=inv((1333, 1), *ALL_RUNES)), ops=[cast(spell, item(0))]))
        cases.append(dict(id=f"enchant-{spell}-self", state=pstate(inv=inv(*ALL_RUNES)), ops=[cast(spell)]))
        for at in [level - 1, level]:
            cases.append(dict(id=f"enchant-{spell}-level-{at}", state=pstate(inv=inv((pairs[0][0], 1), *ALL_RUNES), levels={"6": at}),
                              ops=[cast(spell, item(0))]))
        for n, (rune, amount) in enumerate(runes):
            held = [(r, a - (1 if i == n else 0)) for i, (r, a) in enumerate(runes)]
            cases.append(dict(id=f"enchant-{spell}-short-{rune}", state=pstate(inv=inv((pairs[0][0], 1), *[h for h in held if h[1] > 0])),
                              ops=[cast(spell, item(0))]))
        cases.append(dict(id=f"enchant-{spell}-exact", state=pstate(inv=inv((pairs[1][0], 1), *runes)), ops=[cast(spell, item(0))]))
        cases.append(dict(id=f"enchant-{spell}-chamber", state=pstate(inv=inv((pairs[0][0], 1), *ALL_RUNES), zones=["Enchantment Chamber"]),
                          ops=[cast(spell, item(0))]))
        for shape, convert in [(None, 0), ("CUBE", 0), ("CUBE", 9), ("BONUS", 9), ("BONUS", 0), ("PENTAMID", 12)]:
            cases.append(dict(id=f"enchant-{spell}-mta-{shape}-{convert}", state=pstate(inv=inv((6899, 1), *ALL_RUNES), zones=["Enchantment Chamber"],
                                                                                     shape=shape, attr={"mta-convert": convert}),
                              ops=[cast(spell, item(0))]))
        cases.append(dict(id=f"enchant-{spell}-mta-dragonstone", state=pstate(inv=inv((6903, 1), *ALL_RUNES), zones=["Enchantment Chamber"]),
                          ops=[cast(spell, item(0))]))
    sapphire = inv((1637, 1), (1637, 1), (COSMIC, 5), (WATER, 5))
    cases.append(dict(id="enchant-delay", state=pstate(inv=sapphire), ops=[cast(5, item(0)), cast(5, item(1)), setop(ticks=101), cast(5, item(1))]))
    cases.append(dict(id="enchant-magic-delay", state=pstate(inv=sapphire, attr={"magic-delay": 101}), ops=[cast(5, item(0))]))
    cases.append(dict(id="enchant-book", state=pstate(inv=sapphire, book=193), ops=[cast(5, item(0)), cast(5, item(0), "ANCIENT")]))
    for staff in [WATER_STAFF, 1395, 6562, AIR_STAFF]:
        cases.append(dict(id=f"enchant-staff-{staff}", state=pstate(inv=inv((1637, 1), (COSMIC, 1)), equip={"3": staff}), ops=[cast(5, item(0))]))
    for draw in [12, 13]:
        cases.append(dict(id=f"enchant-light-{draw}", state=pstate(inv=inv((1637, 1)), equip={"3": 14726}, draws=[draw]), ops=[cast(5, item(0))]))
    for spell_id, weapon in [(31, None), (31, 4170), (42, 1381), (42, 8841), (5, 1381)]:
        equip = {} if weapon is None else {"3": weapon}
        cases.append(dict(id=f"enchant-autocast-{spell_id}-{weapon}", state=pstate(inv=sapphire, autocast=spell_id, equip=equip), ops=[cast(5, item(0))]))
    cases.append(dict(id="enchant-mist", state=pstate(inv=inv((1637, 1), (COSMIC, 1), (MIST, 1))), ops=[cast(5, item(0))]))
    cases.append(dict(id="enchant-stale", state=pstate(inv=inv((1637, 1), (COSMIC, 1)), attr={"spell:runes": [[COSMIC, 1]]}), ops=[cast(5, item(0))]))
    cases.append(dict(id="unregistered-cast", state=pstate(inv=sapphire), ops=[cast(4, item(0)), cast(1), cast(5, item(0), "LUNAR")]))
    return cases


BOLTS = {14: (879, 4, [(COSMIC, 1), (AIR, 2)]), 29: (9337, 7, [(COSMIC, 1), (MIND, 1), (WATER, 1)]),
         18: (9335, 14, [(COSMIC, 1), (EARTH, 2)]), 22: (880, 24, [(COSMIC, 1), (WATER, 2)]),
         32: (9338, 27, [(NATURE, 1), (COSMIC, 1), (AIR, 3)]), 26: (9336, 29, [(COSMIC, 1), (FIRE, 2)]),
         35: (9339, 49, [(BLOOD, 1), (COSMIC, 1), (FIRE, 5)]), 38: (9340, 57, [(LAW, 2), (COSMIC, 1), (EARTH, 10)]),
         41: (9341, 68, [(SOUL, 1), (COSMIC, 1), (EARTH, 15)]), 44: (9342, 87, [(DEATH, 1), (COSMIC, 1), (FIRE, 20)])}


def bolt_cases():
    cases = [dict(id="bolts-open", state=pstate(inv=inv(*ALL_RUNES)), ops=[cast(3), cast(3), setop(ticks=103), cast(3)])]
    for button, (bolt, level, runes) in BOLTS.items():
        for amount in [1, 10, 25]:
            cases.append(dict(id=f"bolts-{button}-{amount}", state=pstate(inv=inv((bolt, amount), *runes)),
                              ops=[dict(op="bolt", button=button), PULSE]))
        cases.append(dict(id=f"bolts-{button}-level", state=pstate(inv=inv((bolt, 5), *runes), levels={"6": level - 1}),
                          ops=[dict(op="bolt", button=button)]))
        for n, (rune, amount) in enumerate(runes):
            held = [(r, a - (1 if i == n else 0)) for i, (r, a) in enumerate(runes)]
            cases.append(dict(id=f"bolts-{button}-short-{rune}", state=pstate(inv=inv((bolt, 5), *[h for h in held if h[1] > 0])),
                              ops=[dict(op="bolt", button=button)]))
        cases.append(dict(id=f"bolts-{button}-none", state=pstate(inv=inv(*runes)), ops=[dict(op="bolt", button=button)]))
    for space in [True, False]:
        for amount in [10, 11]:
            cases.append(dict(id=f"bolts-space-{space}-{amount}", state=pstate(inv=inv((879, amount), (COSMIC, 1), (AIR, 2)), space=space),
                              ops=[dict(op="bolt", button=14), PULSE]))
    cases.append(dict(id="bolts-runes-gone", state=pstate(inv=inv((879, 5), (COSMIC, 1), (AIR, 2))),
                      ops=[dict(op="bolt", button=14), setop(inv=inv((879, 5), (AIR, 2))), PULSE]))
    cases.append(dict(id="bolts-staff", state=pstate(inv=inv((879, 5), (COSMIC, 1)), equip={"3": AIR_STAFF}),
                      ops=[dict(op="bolt", button=14), PULSE]))
    cases.append(dict(id="bolts-staff-water", state=pstate(inv=inv((9337, 5), (COSMIC, 1), (MIND, 1)), equip={"3": 6562}),
                      ops=[dict(op="bolt", button=29), PULSE]))
    for button in [0, 15, 47]:
        cases.append(dict(id=f"bolts-button-{button}", state=pstate(inv=inv((879, 5), *ALL_RUNES)), ops=[dict(op="bolt", button=button)]))
    cases.append(dict(id="bolts-level-cast", state=pstate(inv=inv(*ALL_RUNES), levels={"6": 3}), ops=[cast(3)]))
    return cases


def charge_cases():
    runes = inv((FIRE, 3), (BLOOD, 3), (AIR, 3))
    cases = [dict(id="charge", state=pstate(inv=runes), ops=[cast(58), dict(op="timer")])]
    cases.append(dict(id="charge-locked", state=pstate(inv=runes, locks=["charge_cast"]), ops=[cast(58)]))
    cases.append(dict(id="charge-level", state=pstate(inv=runes, levels={"6": 79}), ops=[cast(58)]))
    cases.append(dict(id="charge-runes", state=pstate(inv=inv((FIRE, 3), (BLOOD, 2), (AIR, 3))), ops=[cast(58)]))
    cases.append(dict(id="charge-staff", state=pstate(inv=inv((BLOOD, 3)), equip={"3": 1387}), ops=[cast(58)]))
    cases.append(dict(id="charge-unregistered", state=pstate(inv=runes, noSpellCharge=True), ops=[cast(58)]))
    cases.append(dict(id="charge-item", state=pstate(inv=inv((FIRE, 3), (BLOOD, 3), (AIR, 3))), ops=[cast(58, item(0))]))
    return cases


def grab_cases():
    runes = ((AIR, 1), (LAW, 1))
    here = [3222, 3218, 0]
    cases = []
    for at in [(3222, 3220, 0), (3222, 3233, 0), (3222, 3234, 0), (3233, 3229, 0), (3222, 3220, 1), (3222, 3218, 0)]:
        g = ground(1511, at)
        now = dict(id=1511, amount=1, charge=1000, at=list(at))
        cases.append(dict(id=f"grab-{at[0]}-{at[1]}-{at[2]}", state=pstate(inv=inv(*runes), loc=here, groundNow=now, groundActive=True),
                          ops=[cast(19, g), PULSE]))
    g = ground(995, amount=25, charge=7)
    now = dict(id=995, amount=25, charge=7, at=[3222, 3220, 0])
    for name, extra in [("interaction", dict(interactionLocked=True)), ("component", dict(componentLocked=True)),
                        ("clipped", dict(clipped=False)), ("space", dict(space=False)), ("take", dict(canTake=False)),
                        ("blocked", dict(blocked=True)), ("level", dict(levels={"6": 32})), ("runes", dict(inv=inv((AIR, 1))))]:
        st = dict(inv=inv(*runes), loc=here, groundNow=now, groundActive=True)
        st.update(extra)
        cases.append(dict(id=f"grab-{name}", state=pstate(**st), ops=[cast(19, g)]))
    for name, extra in [("gone", dict(groundNow=None)), ("ahab", dict(groundNow="ahab")), ("inactive", dict(groundActive=False)),
                        ("theatre", dict(zones=["Telekinetic Theatre"])), ("charged", dict())]:
        st = dict(inv=inv(*runes), loc=here, groundNow=now, groundActive=True)
        st.update(extra)
        cases.append(dict(id=f"grab-pulse-{name}", state=pstate(**st), ops=[cast(19, g), PULSE]))
    statue = dict(id=6888, amount=1, charge=1000, at=[3222, 3220, 0])
    cases.append(dict(id="grab-statue", state=pstate(inv=inv(*runes), loc=here, groundNow=statue, groundActive=True, zones=["Telekinetic Theatre"]),
                      ops=[cast(19, ground(6888)), PULSE]))
    cases.append(dict(id="grab-item", state=pstate(inv=inv((1511, 1), *runes)), ops=[cast(19, item(0)), cast(19)]))
    return cases


def bounty_cases():
    runes = inv((AIR, 1), (FIRE, 1), (LAW, 1))
    cases = [dict(id="bounty-none", state=pstate(inv=runes), ops=[cast(60)])]
    target = [3170, 3690, 0]
    for name, extra in [("no-entry", dict(bounty=dict(entry=False))), ("no-target", dict(bounty=dict(target=None))),
                        ("frozen", dict(timers=["frozen"])), ("stunned", dict(stunned=True)), ("frozen-stunned", dict(timers=["frozen"], stunned=True)),
                        ("teleport", dict(teleportNear=[3171, 3689, 0])), ("refused", dict(teleportNear=[3171, 3689, 0], teleportSent=False)),
                        ("level", dict(levels={"6": 31})), ("runes", dict(inv=inv((AIR, 1), (FIRE, 1))))]:
        st = dict(inv=runes, loc=[3160, 3680, 0], bounty=dict(target=target), teleportNear=[3171, 3689, 0])
        st.update(extra)
        cases.append(dict(id=f"bounty-{name}", state=pstate(**st), ops=[cast(60)]))
    for loc in [[3160, 3680, 0], [3100, 3600, 0], [3200, 3750, 0], [3170, 3690, 1], [3140, 3720, 0]]:
        cases.append(dict(id=f"bounty-combat-{loc[0]}-{loc[1]}-{loc[2]}", state=pstate(inv=runes, loc=loc, bounty=dict(target=target), inCombat=True),
                          ops=[cast(60)]))
    cases.append(dict(id="bounty-combat-runes", state=pstate(inv=inv((AIR, 1)), loc=[3160, 3680, 0], bounty=dict(target=target), inCombat=True),
                      ops=[cast(60)]))
    return cases


ANCIENT_TELEPORTS = {20: 54, 21: 60, 22: 66, 23: 72, 24: 78, 25: 84, 26: 90, 27: 96}


def ancient_cases():
    """AncientTeleportPlugin: each teleport sent (its RandomFunction.random(3) offset), refused, teleblocked, below its
    level, without runes, on its delay; the home teleport (homeTeleport, the event and a false answer); another book."""
    runes = inv(*ALL_RUNES)
    cases = []
    for button, level in ANCIENT_TELEPORTS.items():
        for name, extra in [("ok", dict(draws=[button % 3])), ("refused", dict(draws=[0], teleportSent=False)),
                            ("blocked", dict(teleBlocked=True)), ("level", dict(levels={"6": level - 1, "13": 99})),
                            ("runes", dict(inv=inv((LAW, 1), (FIRE, 1), (AIR, 1))))]:
            st = dict(inv=runes, book=193)
            st.update(extra)
            cases.append(dict(id=f"ancient-{button}-{name}", state=pstate(**st), ops=[cast(button, book="ANCIENT")]))
    cases.append(dict(id="ancient-delay", state=pstate(inv=runes, book=193, draws=[2, 1]),
                      ops=[cast(20, book="ANCIENT"), cast(20, book="ANCIENT"), setop(ticks=105), cast(20, book="ANCIENT")]))
    cases.append(dict(id="ancient-modern-book", state=pstate(inv=runes, draws=[0]), ops=[cast(20, book="ANCIENT")]))
    cases.append(dict(id="ancient-item", state=pstate(inv=runes, book=193, draws=[1]), ops=[cast(21, item(0), book="ANCIENT")]))
    done = {"tutorial:complete": True}
    for name, extra in [("home", {}), ("home-teleblock", dict(timers=["teleblock"])), ("home-locked", dict(teleportLocked=True)),
                        ("home-restricted", dict(restricted=True)), ("home-blocked", dict(teleBlocked=True)),
                        ("home-tutorial", dict(attr={}))]:
        st = dict(book=193, attr=done)
        st.update(extra)
        cases.append(dict(id=f"ancient-{name}", state=pstate(**st), ops=[cast(28, book="ANCIENT"), script(0), script(18)]))
    return cases


def tablet_cases():
    """SpellTablets: the registrations; each tablet broken with bones (the spell's conversion and the tablet removed),
    without bones (the spell's message, the tablet still removed), with Bones to Peaches unlocked or not, in the
    Creature Graveyard (the MTA shortcut), on the standard and other books, and while the magic delay runs."""
    b2b, b2p, bones = 8014, 8015, 526
    cases = [dict(id="tablet-registrations", state=pstate(), ops=[dict(op="tablets")])]
    brk = lambda slot: dict(op="tablet", node=item(slot))
    for tablet in [b2b, b2p]:
        for name, extra in [("bones", dict(inv=inv((tablet, 1), (bones, 1), (bones, 1)))),
                            ("stack", dict(inv=inv((tablet, 5), (bones, 1)))),
                            ("nobones", dict(inv=inv((tablet, 1), (995, 10)))),
                            ("peaches", dict(inv=inv((tablet, 1), (bones, 1)), bonesToPeaches=True)),
                            ("graveyard", dict(inv=inv((tablet, 1), (bones, 1)), zones=["Creature Graveyard"])),
                            ("ancient", dict(inv=inv((tablet, 1), (bones, 1)), book=193)),
                            ("delay", dict(inv=inv((tablet, 1), (bones, 1)), attr={"magic-delay": 105})),
                            ("level", dict(inv=inv((tablet, 1), (bones, 1)), levels={"6": 1, "13": 99}))]:
            cases.append(dict(id=f"tablet-{tablet}-{name}", state=pstate(**extra), ops=[brk(0)]))
    cases.append(dict(id="tablet-twice", state=pstate(inv=inv((b2b, 2), (bones, 1))), ops=[brk(0), setop(ticks=110), brk(0)]))
    return cases


TELEOTHERS = {54: (74, [(SOUL, 1), (LAW, 1), (EARTH, 1)]), 59: (82, [(SOUL, 1), (LAW, 1), (WATER, 1)]),
              62: (90, [(SOUL, 2), (LAW, 1)])}


def teleother_cases():
    """TeleotherSpells: each spell on another player (the accept interface opened for it), on the caster, an NPC and an
    item; the zone check, the target busy (inactive, teleblocked, an interface open), in combat in the Wilderness (and
    each half alone), not accepting aid, the level, the runes, the distance and the magic delay."""
    runes = inv(*ALL_RUNES)
    def target(id, **changes):
        base = dict(interfaceOpened=False, inCombat=False, zones=[])
        base.update(changes)
        return other(id, **base)
    people = {"1": target(1), "2": target(2, active=False), "3": target(3, teleBlocked=True),
              "4": target(4, interfaceOpened=True), "5": target(5, zones=["Wilderness"], inCombat=True),
              "6": target(6, zones=["Wilderness"]), "7": target(7, inCombat=True), "8": target(8, acceptAid=False),
              "9": target(9, loc=[3240, 3218, 0]), "10": target(10, loc=[3223, 3218, 1])}
    def st(**changes):
        base = dict(inv=runes, players=people, username="caster")
        base.update(changes)
        return pstate(**base)
    cases = []
    for button, (level, spell_runes) in TELEOTHERS.items():
        cases.append(dict(id=f"teleother-{button}", state=st(), ops=[cast(button, player(1))]))
        cases.append(dict(id=f"teleother-{button}-level", state=st(levels={"6": level - 1, "13": 99}), ops=[cast(button, player(1))]))
        short = [(r, n - 1) if i == 0 else (r, n) for i, (r, n) in enumerate(spell_runes)]
        cases.append(dict(id=f"teleother-{button}-runes", state=st(inv=inv(*[x for x in short if x[1] > 0])), ops=[cast(button, player(1))]))
        cases.append(dict(id=f"teleother-{button}-exact", state=st(inv=inv(*spell_runes)), ops=[cast(button, player(1))]))
    for t in range(2, 11):
        cases.append(dict(id=f"teleother-target-{t}", state=st(), ops=[cast(54, player(t))]))
    cases.append(dict(id="teleother-self", state=st(), ops=[cast(54)]))
    cases.append(dict(id="teleother-npc", state=st(npc=dict(at=[3223, 3218, 0], name="Man", level=2)),
                      ops=[cast(54, dict(kind="npc", id=1))]))
    cases.append(dict(id="teleother-item", state=st(), ops=[cast(54, item(0))]))
    cases.append(dict(id="teleother-zone", state=st(zoneBlocked=True), ops=[cast(54, player(1))]))
    cases.append(dict(id="teleother-delay", state=st(), ops=[cast(54, player(1)), cast(59, player(1)), setop(ticks=103),
                                                             cast(59, player(1))]))
    cases.append(dict(id="teleother-ancient-book", state=st(book=193), ops=[cast(54, player(1))]))
    return cases


ASTRAL, BODY = 9075, 559
LUNAR_NAMES = dict(PLUGIN_NAMES, **{"9075": "Astral rune", "559": "Body rune"})
LUNAR_TELEPORTS = {
    20: (69, [(ASTRAL, 2), (LAW, 1), (EARTH, 2)], None), 33: (70, [(ASTRAL, 2), (LAW, 1), (EARTH, 4)], "Moonclan Island"),
    31: (71, [(ASTRAL, 2), (LAW, 1), (EARTH, 6)], None), 24: (72, [(ASTRAL, 2), (LAW, 1), (WATER, 1)], None),
    34: (73, [(ASTRAL, 2), (LAW, 1), (WATER, 5)], "Waterbirth Island"), 0: (75, [(ASTRAL, 2), (LAW, 2), (FIRE, 3)], None),
    35: (77, [(ASTRAL, 2), (LAW, 2), (FIRE, 6)], "Barbarian Outpost"), 18: (78, [(ASTRAL, 2), (LAW, 2), (WATER, 4)], None),
    36: (79, [(ASTRAL, 2), (LAW, 2), (WATER, 8)], "Port Khazard"), 17: (85, [(ASTRAL, 3), (LAW, 3), (WATER, 10)], None),
    37: (86, [(ASTRAL, 3), (LAW, 3), (WATER, 14)], "Fishing Guild"), 21: (87, [(ASTRAL, 3), (LAW, 3), (WATER, 10)], None),
    38: (88, [(ASTRAL, 3), (LAW, 3), (WATER, 15)], "Catherby"), 28: (89, [(ASTRAL, 3), (LAW, 3), (WATER, 8)], None),
    39: (90, [(ASTRAL, 3), (LAW, 3), (WATER, 16)], "Ice Plateau"),
}
LUNAR_RUNES = ((ASTRAL, 1000), (FIRE, 1000), (WATER, 1000), (AIR, 1000), (EARTH, 1000), (LAW, 1000), (COSMIC, 1000),
               (NATURE, 1000), (MIND, 1000), (BODY, 1000), (BLOOD, 1000), (DEATH, 1000))


def lstate(**changes):
    """A lunar caster: magic 99, the lunar names, and no other players unless a case adds them."""
    base = dict(names=LUNAR_NAMES, locks=[], book=430, players={}, local=[0], doubles=[], durations={})
    base.update(changes)
    return state(**base)


def other(id, **changes):
    base = dict(loc=[3223, 3218, 0], active=True, acceptAid=True, teleBlocked=False, ironman=False, attr={},
                username=f"friend{id}")
    base.update(changes)
    return base


def lrun(button, type=NONE, node=None):
    return run(button, type, node, "lunar")


def lunar_teleport_cases():
    cases = []
    for button, (level, runes, group) in LUNAR_TELEPORTS.items():
        for flags in [{}, dict(teleBlocked=True), dict(teleportSent=False)]:
            name = "-".join(f"{k}" for k in flags) or "ok"
            cases.append(dict(id=f"lunar-teleport-{button}-{name}", state=lstate(inv=inv(*LUNAR_RUNES), **flags),
                              ops=[lrun(button), lrun(button), setop(ticks=110), lrun(button)]))
        for at in [level - 1, level]:
            cases.append(dict(id=f"lunar-teleport-{button}-level-{at}", state=lstate(inv=inv(*LUNAR_RUNES), levels={"6": at}),
                              ops=[lrun(button)]))
        for n, (rune, amount) in enumerate(runes):
            held = [(r, a - (1 if i == n else 0)) for i, (r, a) in enumerate(runes)]
            cases.append(dict(id=f"lunar-teleport-{button}-short-{rune}", state=lstate(inv=inv(*[h for h in held if h[1] > 0])),
                              ops=[lrun(button)]))
        cases.append(dict(id=f"lunar-teleport-{button}-exact", state=lstate(inv=inv(*runes)), ops=[lrun(button)]))
        cases.append(dict(id=f"lunar-teleport-{button}-tablet", state=lstate(attr={"tablet-spell": True}, levels={"6": 1}),
                          ops=[lrun(button)]))
        if group:
            # The group: the caster skipped, each refusal on its own player, and two who are asked.
            players = {"1": other(1), "2": other(2, teleBlocked=True), "3": other(3, active=False),
                       "4": other(4, acceptAid=False), "5": other(5, ironman=True), "6": other(6, username="Zezima")}
            for flags in [{}, dict(teleBlocked=True), dict(teleportSent=False)]:
                name = "-".join(f"{k}" for k in flags) or "ok"
                cases.append(dict(id=f"lunar-group-{button}-{name}",
                                  state=lstate(inv=inv(*LUNAR_RUNES), players=players, local=[1, 0, 2, 3, 4, 5, 6], **flags),
                                  ops=[lrun(button)]))
            cases.append(dict(id=f"lunar-group-{button}-alone", state=lstate(inv=inv(*LUNAR_RUNES), local=[0]), ops=[lrun(button)]))
            cases.append(dict(id=f"lunar-group-{button}-short", state=lstate(inv=inv(*runes[:-1]), players=players, local=[0, 1]),
                              ops=[lrun(button)]))
    # Staves and combination runes stand in for elemental runes in the lunar book too.
    cases.append(dict(id="lunar-teleport-staff", state=lstate(inv=inv((ASTRAL, 2), (LAW, 1)), equip={"3": WATER_STAFF}), ops=[lrun(24)]))
    cases.append(dict(id="lunar-teleport-mud", state=lstate(inv=inv((ASTRAL, 2), (LAW, 1), (MUD, 2))), ops=[lrun(20)]))
    cases.append(dict(id="lunar-teleport-delay", state=lstate(inv=inv(*LUNAR_RUNES), attr={"magic-delay": 101}), ops=[lrun(20)]))
    # Home: the lunar book's own destination through the shared helper.
    done = {"tutorial:complete": True}
    cases.append(dict(id="lunar-home", state=lstate(attr=done), ops=[lrun(16)] + [script(s) for s in range(19)]))
    cases.append(dict(id="lunar-home-tutorial", state=lstate(), ops=[lrun(16)]))
    cases.append(dict(id="lunar-home-teleblock", state=lstate(attr=done, timers=["teleblock"]), ops=[lrun(16)]))
    # The wrong node type and an unregistered button do nothing.
    cases.append(dict(id="lunar-unregistered", state=lstate(inv=inv(*LUNAR_RUNES)),
                      ops=[lrun(20, ITEM, item(0)), lrun(40), lrun(13), lrun(26), lrun(1, NONE)]))
    return cases


POTIONS = {"RESTORE": [2430, 127, 129, 131], "SUPER_RESTO": [3024, 3026, 3028, 3030], "PRAYER": [2434, 139, 141, 143],
           "ENERGY": [3008, 3010, 3012, 3014], "SUPER_ENERGY": [3016, 3018, 3020, 3022], "ATTACK": [2428, 121, 123, 125],
           "STRENGTH": [113, 115, 117, 119], "SUPER_ATTACK": [2436, 145, 147, 149], "ZAMORAK": [2450, 189, 191, 193],
           "SARADOMIN": [6685, 6687, 6689, 6691]}
POTION_NAMES = {"RESTORE": "Restore potion", "SUPER_RESTO": "Super restore", "PRAYER": "Prayer potion",
                "ENERGY": "Energy potion", "SUPER_ENERGY": "Super energy", "ATTACK": "Attack potion",
                "STRENGTH": "Strength potion", "SUPER_ATTACK": "Super attack", "ZAMORAK": "Zamorak brew",
                "SARADOMIN": "Saradomin brew"}
SHARK = 385


def share_world():
    """The consumables, potions, names and definitions the share spells read."""
    consumables = {str(SHARK): "FOOD"}
    names = dict(LUNAR_NAMES, **{str(SHARK): "Shark", "229": "Vial"})
    defs = {str(SHARK): dict(tradeable=True, alchemizable=False, low=0, high=0)}
    for name, ids in POTIONS.items():
        for n, id in enumerate(ids):
            consumables[str(id)] = name
            names[str(id)] = f"{POTION_NAMES[name]}({4 - n})"
            defs[str(id)] = dict(tradeable=True, alchemizable=False, low=0, high=0)
    return dict(consumables=consumables, potions={k: dict(ids=v) for k, v in POTIONS.items()}, names=names, defs=defs)


def friend(id, **changes):
    """Another player for the plugins: hitpoints too."""
    base = dict(lifepoints=50, maxLifepoints=99, levels={"3": 99}, interactionLocked=False)
    base.update(changes)
    return other(id, **base)


def plugin_state(**changes):
    base = dict(lifepoints=99, maxLifepoints=99, static={"3": 99}, inv=inv(*LUNAR_RUNES))
    base.update(changes)
    return lstate(**base)


def lcast(spell, node=SELF):
    return cast(spell, node, "LUNAR")


def player(id):
    return dict(kind="player", id=id)


def lunar_plugin_cases():
    cases = []
    # Magic Imbue: the active charge, the level, the runes, then a second cast while charged.
    cases.append(dict(id="lunar-imbue", state=plugin_state(), ops=[lcast(13), setop(ticks=104), lcast(13), setop(ticks=121), lcast(13)]))
    for value in [99, 100, 101]:
        cases.append(dict(id=f"lunar-imbue-active-{value}", state=plugin_state(attr={"spell:imbue": value}), ops=[lcast(13)]))
    cases.append(dict(id="lunar-imbue-level", state=plugin_state(levels={"6": 81}), ops=[lcast(13)]))
    cases.append(dict(id="lunar-imbue-runes", state=plugin_state(inv=inv((ASTRAL, 2), (FIRE, 7), (WATER, 6))), ops=[lcast(13)]))
    cases.append(dict(id="lunar-imbue-staff", state=plugin_state(inv=inv((ASTRAL, 2), (FIRE, 7)), equip={"3": WATER_STAFF}), ops=[lcast(13)]))
    cases.append(dict(id="lunar-imbue-steam", state=plugin_state(inv=inv((ASTRAL, 2), (STEAM, 7))), ops=[lcast(13)]))
    # Vengeance and Vengeance Other.
    cases.append(dict(id="lunar-veng", state=plugin_state(), ops=[lcast(14), setop(ticks=120), lcast(14), setop(ticks=150), lcast(14)]))
    for value in [149, 150, 151]:
        cases.append(dict(id=f"lunar-veng-delay-{value}", state=plugin_state(ticks=150, attr={"vengeance_delay": value}), ops=[lcast(14)]))
    friends = {"1": friend(1), "2": friend(2, acceptAid=False), "3": friend(3, loc=[3240, 3218, 0])}
    cases.append(dict(id="lunar-veng-level", state=plugin_state(levels={"6": 93}, players=friends), ops=[lcast(14), lcast(19, player(1))]))
    cases.append(dict(id="lunar-veng-runes", state=plugin_state(inv=inv((ASTRAL, 4), (DEATH, 2), (EARTH, 9))), ops=[lcast(14)]))
    for target in [1, 2, 3]:
        cases.append(dict(id=f"lunar-veng-other-{target}", state=plugin_state(players=friends), ops=[lcast(19, player(target))]))
    cases.append(dict(id="lunar-veng-other-self", state=plugin_state(players=friends), ops=[lcast(19)]))
    cases.append(dict(id="lunar-veng-other-item", state=plugin_state(players=friends), ops=[lcast(19, item(0))]))
    cases.append(dict(id="lunar-veng-other-delay", state=plugin_state(players=friends, attr={"vengeance_delay": 140}), ops=[lcast(19, player(1))]))
    cases.append(dict(id="lunar-veng-other-runes", state=plugin_state(players=friends, inv=inv((ASTRAL, 3), (DEATH, 2), (EARTH, 9))),
                      ops=[lcast(19, player(1))]))
    # Heal Other: the caster's eleven percent, each refusal, then the transfer.
    heal = {"1": friend(1), "2": friend(2, active=False), "3": friend(3, interactionLocked=True), "4": friend(4, acceptAid=False),
            "5": friend(5, lifepoints=99), "6": friend(6, levels={"3": 80}, lifepoints=80)}
    for target in range(1, 7):
        cases.append(dict(id=f"lunar-heal-other-{target}", state=plugin_state(players=heal, lifepoints=73), ops=[lcast(29, player(target))]))
    for lifepoints in [9, 10, 11, 14]:
        cases.append(dict(id=f"lunar-heal-other-hp-{lifepoints}", state=plugin_state(players=heal, lifepoints=lifepoints, static={"3": 99}),
                          ops=[lcast(29, player(1))]))
    cases.append(dict(id="lunar-heal-other-self", state=plugin_state(players=heal), ops=[lcast(29)]))
    cases.append(dict(id="lunar-heal-other-item", state=plugin_state(players=heal), ops=[lcast(29, item(0))]))
    cases.append(dict(id="lunar-heal-other-level", state=plugin_state(players=heal, levels={"6": 91}), ops=[lcast(29, player(1))]))
    cases.append(dict(id="lunar-heal-other-runes", state=plugin_state(players=heal, inv=inv((BLOOD, 1), (LAW, 2), (ASTRAL, 3))),
                      ops=[lcast(29, player(1))]))
    # Heal Group: the local players filtered, nobody left, the caster's hitpoints.
    group = {"1": friend(1), "2": friend(2, acceptAid=False), "3": friend(3, active=False), "4": friend(4, lifepoints=99),
             "5": friend(5, lifepoints=7)}
    for lifepoints in [80, 33, 1]:
        cases.append(dict(id=f"lunar-heal-group-{lifepoints}", state=plugin_state(players=group, local=[1, 0, 2, 3, 4, 5], lifepoints=lifepoints),
                          ops=[lcast(30)]))
    cases.append(dict(id="lunar-heal-group-nobody", state=plugin_state(players=group, local=[0, 2, 3, 4]), ops=[lcast(30)]))
    cases.append(dict(id="lunar-heal-group-zero", state=plugin_state(players=group, local=[0, 1], lifepoints=0, static={"3": 1}), ops=[lcast(30)]))
    cases.append(dict(id="lunar-heal-group-low", state=plugin_state(players=group, local=[0, 1], lifepoints=5), ops=[lcast(30)]))
    cases.append(dict(id="lunar-heal-group-runes", state=plugin_state(players=group, local=[0, 1], inv=inv((BLOOD, 3), (LAW, 6), (ASTRAL, 3))),
                      ops=[lcast(30)]))
    # Stat Boost and Stat Restore Pot Share.
    world = share_world()
    share = {"1": friend(1), "2": friend(2, acceptAid=False), "3": friend(3, active=False), "4": friend(4), "5": friend(5),
             "6": friend(6, interactionLocked=True)}
    def potion_case(name, spell, potion, local, **extra):
        st = dict(world, players=share, local=local, inv=inv((potion, 1), *LUNAR_RUNES))
        st.update(extra)
        cases.append(dict(id=name, state=plugin_state(**st), ops=[lcast(spell, item(0))]))
    for spell, ids in [(26, POTIONS["ATTACK"] + POTIONS["SUPER_ATTACK"][:1]), (27, POTIONS["SUPER_RESTO"] + POTIONS["PRAYER"][:1])]:
        for potion in ids:
            potion_case(f"lunar-share-{spell}-{potion}", spell, potion, [0, 1, 2, 3, 4, 5, 6])
        first = ids[0]
        potion_case(f"lunar-share-{spell}-one", spell, ids[3], [1, 0])
        potion_case(f"lunar-share-{spell}-nobody", spell, first, [0, 2, 3, 6])
        potion_case(f"lunar-share-{spell}-alone", spell, first, [0])
        potion_case(f"lunar-share-{spell}-empty", spell, first, [])
        potion_case(f"lunar-share-{spell}-shark", spell, SHARK, [0, 1])
        potion_case(f"lunar-share-{spell}-vial", spell, 229, [0, 1])
        potion_case(f"lunar-share-{spell}-level", spell, first, [0, 1], levels={"6": 80})
        potion_case(f"lunar-share-{spell}-untradeable", spell, first, [0, 1],
                    defs=dict(world["defs"], **{str(first): dict(tradeable=False, alchemizable=False, low=0, high=0)}))
        for other_potion in ["RESTORE", "ZAMORAK", "SARADOMIN", "ENERGY", "STRENGTH"]:
            potion_case(f"lunar-share-{spell}-{other_potion.lower()}", spell, POTIONS[other_potion][1], [0, 1, 4])
        st = dict(world, players=share, local=[0, 1], inv=inv((first, 1), (ASTRAL, 3), (EARTH, 12), (WATER, 9)))
        cases.append(dict(id=f"lunar-share-{spell}-runes", state=plugin_state(**st), ops=[lcast(spell, item(0))]))
        cases.append(dict(id=f"lunar-share-{spell}-self", state=plugin_state(**dict(world, players=share, local=[0, 1])), ops=[lcast(spell)]))
    cases.append(dict(id="lunar-plugins-spells", state=plugin_state(), ops=[dict(op="spells")]))
    return cases


PIES = {2321: "Uncooked berry pie", 2319: "Uncooked meat pie", 7168: "Raw mud pie", 2317: "Uncooked apple pie",
        7186: "Raw fish pie", 7216: "Raw summer pie", 2325: "Redberry pie"}
INVENTORY_NAMES = dict(LUNAR_NAMES, **{str(k): v for k, v in PIES.items()}, **{
    "2327": "Meat pie", "7170": "Mud pie", "2323": "Apple pie", "7188": "Fish pie", "7218": "Summer pie",
    "385": "Shark", "229": "Vial", "227": "Vial of water", "1925": "Bucket", "1929": "Bucket of water", "1935": "Jug",
    "1937": "Jug of water", "1831": "Waterskin(0)", "1823": "Waterskin(4)", "1980": "Empty cup", "4458": "Cup of water",
    "5331": "Watering can", "5340": "Watering can(8)", "1783": "Bucket of sand", "1781": "Soda ash", "401": "Seaweed",
    "10978": "Swamp weed", "1775": "Molten glass", "1673": "Gold amulet", "1692": "Gold amulet", "1675": "Sapphire amulet",
    "1694": "Sapphire amulet", "4082": "Salve shard", "4081": "Salve amulet", "1714": "Unstrung symbol",
    "1716": "Unblessed symbol", "1511": "Logs", "960": "Plank", "1521": "Oak logs", "8778": "Oak plank",
    "6333": "Teak logs", "8780": "Teak plank", "6332": "Mahogany logs", "8782": "Mahogany plank", "995": "Coins",
    "11159": "Hunter kit"})


def istate(**changes):
    base = dict(names=INVENTORY_NAMES, levels={"6": 99, "7": 30, "12": 99}, freeSlots=10)
    base.update(changes)
    return plugin_state(**base)


def lunar_inventory_cases():
    cases = []
    runes = LUNAR_RUNES
    # Bake Pie: the pies the cooking level allows, a pulse per pie, the runes at each.
    pies = inv((2321, 1), (SHARK, 1), (2319, 1), (7216, 1), (2317, 1), *runes)
    cases.append(dict(id="lunar-pie", state=istate(inv=pies, durations={"4413": 3}),
                      ops=[lrun(15), PULSE, PULSE, PULSE, PULSE, PULSE]))
    cases.append(dict(id="lunar-pie-one", state=istate(inv=inv((7168, 1), *runes)), ops=[lrun(15), PULSE, PULSE]))
    cases.append(dict(id="lunar-pie-none", state=istate(inv=inv((SHARK, 1), (2325, 1), *runes)), ops=[lrun(15)]))
    cases.append(dict(id="lunar-pie-level", state=istate(inv=inv((7186, 1), *runes), levels={"6": 99, "7": 46}), ops=[lrun(15)]))
    cases.append(dict(id="lunar-pie-magic", state=istate(inv=inv((2321, 1), *runes), levels={"6": 64, "7": 30}), ops=[lrun(15)]))
    cases.append(dict(id="lunar-pie-runes", state=istate(inv=inv((2321, 1), (ASTRAL, 1), (FIRE, 5), (WATER, 3))), ops=[lrun(15)]))
    cases.append(dict(id="lunar-pie-runes-out", state=istate(inv=inv((2321, 1), (2319, 1), (ASTRAL, 1), (FIRE, 5), (WATER, 4))),
                      ops=[lrun(15), PULSE, PULSE, PULSE]))
    # Humidify: every empty in the inventory, then none.
    empties = inv((229, 1), (1925, 1), (SHARK, 1), (1935, 1), (1831, 1), (1980, 1), (5331, 1), (229, 1), *runes)
    cases.append(dict(id="lunar-humidify", state=istate(inv=empties, durations={"6294": 4}), ops=[lrun(7), lrun(7)]))
    cases.append(dict(id="lunar-humidify-none", state=istate(inv=inv((SHARK, 1), (227, 1), *runes)), ops=[lrun(7)]))
    cases.append(dict(id="lunar-humidify-runes", state=istate(inv=inv((229, 1), (ASTRAL, 1), (WATER, 2), (FIRE, 1))), ops=[lrun(7)]))
    # Superglass Make: the weeds and sand, the 30% draws, missing ingredients.
    glass = inv((1783, 1), (1781, 1), (1783, 1), (401, 1), (1783, 1), (10978, 1), (1783, 1), *runes)
    cases.append(dict(id="lunar-glass", state=istate(inv=glass, doubles=[0.1, 0.3, 0.29999]), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-weed", state=istate(inv=inv((1781, 1), (1781, 1), (1783, 1), *runes), doubles=[0.9]), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-nosand", state=istate(inv=inv((1781, 1), *runes)), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-noweed", state=istate(inv=inv((1783, 1), *runes)), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-nothing", state=istate(inv=inv(*runes)), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-full", state=istate(inv=inv((1783, 1), (401, 1), *runes), space=False, doubles=[0.5]), ops=[lrun(25)]))
    cases.append(dict(id="lunar-glass-runes", state=istate(inv=inv((1783, 1), (401, 1), (ASTRAL, 2), (FIRE, 6), (AIR, 9))), ops=[lrun(25)]))
    # String Jewellery: a pulse per amulet, the requirements again in each.
    amulets = inv((1673, 1), (SHARK, 1), (1675, 1), (4082, 1), (1714, 1), *runes)
    cases.append(dict(id="lunar-string", state=istate(inv=amulets, durations={"4412": 2}),
                      ops=[lrun(22), PULSE, PULSE, PULSE, PULSE, PULSE]))
    cases.append(dict(id="lunar-string-none", state=istate(inv=inv((SHARK, 1), *runes)), ops=[lrun(22), PULSE]))
    cases.append(dict(id="lunar-string-runes-out", state=istate(inv=inv((1673, 1), (1675, 1), (ASTRAL, 2), (EARTH, 10), (WATER, 5))),
                      ops=[lrun(22), PULSE, PULSE]))
    cases.append(dict(id="lunar-string-level", state=istate(inv=inv((1673, 1), *runes), levels={"6": 79}), ops=[lrun(22)]))
    # The pulse's requires meets the magic delay its own cast set until the ticks pass it.
    cases.append(dict(id="lunar-string-ticks", state=istate(inv=amulets, durations={"4412": 2}),
                      ops=[lrun(22), PULSE, setop(ticks=104), PULSE, PULSE, setop(ticks=108), PULSE, setop(ticks=112), PULSE,
                           setop(ticks=116), PULSE]))
    # Plank Make: each log, the price, the coins, a log of no plank.
    for log, price in [(1511, 70), (1521, 175), (6333, 350), (6332, 1050)]:
        for coins in [price - 1, price, 2000]:
            cases.append(dict(id=f"lunar-plank-{log}-{coins}", state=istate(inv=inv((log, 1), (995, coins), *runes)),
                              ops=[lrun(11, ITEM, item(0))]))
    cases.append(dict(id="lunar-plank-shark", state=istate(inv=inv((SHARK, 1), (995, 2000), *runes)), ops=[lrun(11, ITEM, item(0))]))
    cases.append(dict(id="lunar-plank-runes", state=istate(inv=inv((1511, 1), (995, 2000), (ASTRAL, 2), (NATURE, 1), (EARTH, 14))),
                      ops=[lrun(11, ITEM, item(0))]))
    cases.append(dict(id="lunar-plank-none", state=istate(inv=inv((1511, 1), (995, 2000), *runes)), ops=[lrun(11)]))
    # Hunter Kit: the free slots, the kit added or not.
    for free in [0, 1, 5]:
        cases.append(dict(id=f"lunar-kit-{free}", state=istate(inv=inv(*runes), freeSlots=free), ops=[lrun(8)]))
    cases.append(dict(id="lunar-kit-nospace", state=istate(inv=inv(*runes), space=False), ops=[lrun(8)]))
    cases.append(dict(id="lunar-kit-runes", state=istate(inv=inv((ASTRAL, 2), (EARTH, 1))), ops=[lrun(8)]))
    return cases


PLAYER_KIND = -4
NEAR = dict(center=[3223, 3218, 0], face=[3223, 3218, 0])


def player_state(**changes):
    """A lunar caster beside other players: energies, hitpoints and levels."""
    base = dict(run=80.0, spec=100, poisoned=False, players={}, target=NEAR, levels={"6": 99, "3": 99},
                static={"3": 99})
    base.update(changes)
    return plugin_state(**base)


def person(id, **changes):
    base = dict(run=30.0, spec=40, poisoned=True, levels={str(k): k + 10 for k in range(25)},
                static={str(k): k + 20 for k in range(25)})
    base.update(changes)
    return friend(id, **base)


def at_player(button, id):
    return [lrun(button, PLAYER_KIND, player(id)), UPDATE]


def lunar_player_cases():
    cases = []
    runes = LUNAR_RUNES
    people = {"1": person(1), "2": person(2, active=False), "3": person(3, interactionLocked=True),
              "4": person(4, acceptAid=False), "5": person(5, poisoned=False), "6": person(6, run=95.5, spec=90),
              "7": person(7, run=100.0, spec=100)}
    # Cure Other.
    for target in range(1, 6):
        cases.append(dict(id=f"lunar-cure-other-{target}", state=player_state(players=people), ops=at_player(1, target)))
    cases.append(dict(id="lunar-cure-other-npc", state=player_state(npc=dict(at=[3223, 3218, 0], name="Man", level=2, lifepoints=7, maxHit=1,
                                                                             poisonImmune=False)),
                      ops=[lrun(1, NPC, dict(kind="npc", id=1))]))
    cases.append(dict(id="lunar-cure-other-runes", state=player_state(players=people, inv=inv((ASTRAL, 1), (LAW, 1), (EARTH, 9))),
                      ops=at_player(1, 1)))
    cases.append(dict(id="lunar-cure-other-far", state=player_state(players=people, target=dict(center=[3240, 3218, 0], face=[3240, 3218, 0])),
                      ops=at_player(1, 1)))
    # Cure Me and Cure Group.
    for poisoned in [False, True]:
        cases.append(dict(id=f"lunar-cure-me-{poisoned}", state=player_state(poisoned=poisoned), ops=[lrun(23)]))
        cases.append(dict(id=f"lunar-cure-group-{poisoned}", state=player_state(poisoned=poisoned, players=people, local=[1, 0, 2, 3, 4, 5]),
                          ops=[lrun(3)]))
    cases.append(dict(id="lunar-cure-me-runes", state=player_state(poisoned=True, inv=inv((ASTRAL, 2), (LAW, 1), (COSMIC, 1))), ops=[lrun(23)]))
    cases.append(dict(id="lunar-cure-group-alone", state=player_state(local=[0]), ops=[lrun(3)]))
    # Energy Transfer: each refusal, the hitpoints, the energies capped either way.
    for target in [1, 2, 3, 4, 6, 7]:
        cases.append(dict(id=f"lunar-energy-{target}", state=player_state(players=people, lifepoints=73), ops=at_player(5, target)))
    for lifepoints, run, spec in [(10, 80.0, 100), (11, 80.0, 100), (99, 5.0, 30), (99, 100.0, 0), (55, 61.25, 75)]:
        cases.append(dict(id=f"lunar-energy-hp-{lifepoints}-{run}-{spec}", state=player_state(players=people, lifepoints=lifepoints, run=run, spec=spec),
                          ops=at_player(5, 1)))
    cases.append(dict(id="lunar-energy-npc", state=player_state(npc=dict(at=[3223, 3218, 0], name="Man", level=2, lifepoints=7, maxHit=1,
                                                                         poisonImmune=False)),
                      ops=[lrun(5, NPC, dict(kind="npc", id=1))]))
    # Stat Spy.
    cases.append(dict(id="lunar-spy", state=player_state(players=people), ops=at_player(9, 1)))
    cases.append(dict(id="lunar-spy-zezima", state=player_state(players={"1": person(1, username="Zezima")}), ops=at_player(9, 1)))
    cases.append(dict(id="lunar-spy-runes", state=player_state(players=people, inv=inv((COSMIC, 2), (ASTRAL, 2), (BODY, 4))), ops=at_player(9, 1)))
    # Monster Examine: the distance, the definitions, the poison immunity.
    for name, npc in [("man", dict(at=[3223, 3218, 0], name="Man", level=2, lifepoints=7, maxHit=1, poisonImmune=False)),
                      ("dragon", dict(at=[3225, 3220, 0], name="Green dragon", level=79, lifepoints=None, maxHit=8, poisonImmune=True)),
                      ("far", dict(at=[3240, 3218, 0], name="Man", level=2, lifepoints=7, maxHit=1, poisonImmune=False))]:
        cases.append(dict(id=f"lunar-examine-{name}", state=player_state(npc=npc), ops=[lrun(6, NPC, dict(kind="npc", id=1)), UPDATE]))
    cases.append(dict(id="lunar-examine-runes", state=player_state(npc=dict(at=[3223, 3218, 0], name="Man", level=2, lifepoints=7, maxHit=1,
                                                                             poisonImmune=False), inv=inv((ASTRAL, 1), (MIND, 1))),
                      ops=[lrun(6, NPC, dict(kind="npc", id=1)), UPDATE]))
    # NPC Contact: the interface, then the contact's lambda.
    cases.append(dict(id="lunar-contact", state=player_state(), ops=[lrun(4), dict(op="contact"), setop(ticks=110), dict(op="contact")]))
    cases.append(dict(id="lunar-contact-runes", state=player_state(inv=inv((ASTRAL, 1), (COSMIC, 1), (AIR, 1))), ops=[lrun(4)]))
    # Dream: full hitpoints, then the script's stages over the heal and the hard reset.
    cases.append(dict(id="lunar-dream-full", state=player_state(lifepoints=99), ops=[lrun(10)]))
    dream = [lrun(10), script(0)]
    for t in [109, 114, 154, 155, 160, 199, 200, 204, 205, 210, 255, 260]:
        dream += [setop(ticks=t), script(1)]
    cases.append(dict(id="lunar-dream", state=player_state(lifepoints=50, healAmount=1, durations={"6295": 4}), ops=dream))
    cases.append(dict(id="lunar-dream-heal-full", state=player_state(lifepoints=98, healAmount=1, durations={"6295": 4}),
                      ops=[lrun(10), script(0), setop(ticks=154, lifepoints=99), script(1), script(1)]))
    cases.append(dict(id="lunar-dream-runes", state=player_state(lifepoints=50, inv=inv((ASTRAL, 2), (BODY, 4), (COSMIC, 1))), ops=[lrun(10)]))
    # Spellbook Swap.
    cases.append(dict(id="lunar-swap", state=player_state(), ops=[lrun(12)]))
    cases.append(dict(id="lunar-swap-level", state=player_state(levels={"6": 95}), ops=[lrun(12)]))
    # Cure Plant and Fertile Soil over the farming stand-ins.
    patch_at = dict(center=[2809, 3463, 0], face=[2809, 3463, 0])
    for name, extra in [("bin", dict(compostBin=True)), ("none", dict(farmingPatch=False)), ("weedy", dict(patch=["isWeedy"])),
                        ("empty", dict(patch=["isEmptyAndWeeded"])), ("grown", dict(patch=["isGrown"])), ("dead", dict(patch=["isDead"])),
                        ("healthy", dict(patch=[])), ("diseased", dict(patch=["isDiseased"])), ("fertilized", dict(patch=["isFertilized"]))]:
        st = dict(compostBin=False, farmingPatch=True, patch=[], target=patch_at, loc=[2810, 3463, 0])
        st.update(extra)
        for button in [32, 2]:
            cases.append(dict(id=f"lunar-farm-{button}-{name}", state=player_state(**st),
                              ops=[lrun(button, OBJECT, scenery(8151, (2809, 3463, 0))), UPDATE]))
    return cases


ANCIENT_ALTAR, LUNAR_ALTAR = 6552, 17010
BOTH_QUESTS = ["Desert Treasure", "Lunar Diplomacy"]


def altar_state(**changes):
    """A player at an altar: both quests, magic 99, prayer 52 with 43.5 points, the standard book."""
    base = dict(quests=BOTH_QUESTS, static={"6": 99, "5": 52}, prayer=43.5, book=192, weaponInterface=False)
    base.update(changes)
    return state(**base)


def altar_cases():
    cases = [dict(id="altar-registration", state=altar_state(), ops=[dict(op="altars")])]
    pray = lambda altar: dict(op="altar", node=scenery(altar, (2100, 3863, 0) if altar == LUNAR_ALTAR else (3233, 9311, 0)))
    for altar in [ANCIENT_ALTAR, LUNAR_ALTAR]:
        # The quest gate (hasRequirement's own message), each quest alone.
        for quests in [[], ["Desert Treasure"], ["Lunar Diplomacy"]]:
            cases.append(dict(id=f"altar-{altar}-quests-{len(quests)}-{'-'.join(q[0] for q in quests)}",
                              state=altar_state(quests=quests), ops=[pray(altar)]))
        # The magic level, at and below each altar's.
        for level in [49, 50, 64, 65]:
            cases.append(dict(id=f"altar-{altar}-level-{level}", state=altar_state(static={"6": level, "5": 52}), ops=[pray(altar)]))
        # The book it swaps from and back to.
        for book in [192, 193, 430]:
            cases.append(dict(id=f"altar-{altar}-book-{book}", state=altar_state(book=book), ops=[pray(altar)]))
        # The weapon interface's autocast.
        for weapon, autocast in [(False, 8), (True, None), (True, 8)]:
            st = altar_state(weaponInterface=weapon)
            if autocast is not None:
                st["autocast"] = autocast
            cases.append(dict(id=f"altar-{altar}-autocast-{weapon}-{autocast}", state=st, ops=[pray(altar)]))
        # Praying twice: there and back.
        cases.append(dict(id=f"altar-{altar}-twice", state=altar_state(), ops=[pray(altar), pray(altar)]))
    for points in [0.0, 1.25]:
        cases.append(dict(id=f"altar-prayer-{points}", state=altar_state(prayer=points), ops=[pray(ANCIENT_ALTAR)]))
    return cases


def hunter_kit_cases():
    cases = [dict(id="kit-registration", state=lstate(), ops=[dict(op="kits")])]
    kit = (11159, 1)
    # freeSlots below, at and above six; the kit missing; opened twice.
    for free in [0, 5, 6, 7, 27]:
        cases.append(dict(id=f"kit-free-{free}", state=lstate(inv=inv(kit), freeSlots=free), ops=[dict(op="kit", node=item(0))]))
    cases.append(dict(id="kit-missing", state=lstate(inv=inv((995, 1), kit), freeSlots=26), ops=[dict(op="kit", node=item(1)), setop(inv=inv((995, 1))), dict(op="kit", node=item(0))]))
    return cases


BERT_KEY = "/save:thehandinthesand_bert_post_quest"


def contact_state(**changes):
    """A lunar caster with NPC Contact's runes: Bert's attribute and Lost City as the case declares."""
    base = dict(completed=[])
    base.update(changes)
    return player_state(**base)


def contact_cases():
    cases = [dict(id="contact-registration", state=contact_state(), ops=[dict(op="contactListeners")])]
    opened = dict(op="contactOpen")
    # onOpen over Bert's attribute (absent, false, true, another type) and Lost City.
    for name, attr in [("none", {}), ("false", {BERT_KEY: False}), ("true", {BERT_KEY: True}), ("int", {BERT_KEY: 1})]:
        for completed in [[], ["Lost City"]]:
            cases.append(dict(id=f"contact-open-bert-{name}-{len(completed)}", state=contact_state(attr=dict(attr), completed=completed),
                              ops=[opened]))
    # onClose with and without the spell's lambda.
    cases.append(dict(id="contact-close-none", state=contact_state(), ops=[dict(op="contactClose")]))
    cases.append(dict(id="contact-close-cast", state=contact_state(), ops=[lrun(4), opened, dict(op="contactClose")]))
    # Every button after the cast, with every contact's gate open.
    everyone = dict(attr={BERT_KEY: True}, completed=["Lost City"])
    for button in range(0, 51):
        cases.append(dict(id=f"contact-button-{button}", state=contact_state(**everyone),
                          ops=[lrun(4), opened, dict(op="contactButton", button=button)]))
    # The gates shut: Bert and Chaeldar answer nothing.
    for button in [11, 39, 29, 48]:
        cases.append(dict(id=f"contact-shut-{button}", state=contact_state(), ops=[lrun(4), dict(op="contactButton", button=button)]))
    # No lambda stored (no cast), a value of another type, a second click, the runes short.
    cases.append(dict(id="contact-nocast", state=contact_state(), ops=[dict(op="contactButton", button=13)]))
    cases.append(dict(id="contact-other-value", state=contact_state(attr={"contact-caller": 5}), ops=[dict(op="contactButton", button=13)]))
    cases.append(dict(id="contact-twice", state=contact_state(), ops=[lrun(4), dict(op="contactButton", button=45),
                                                                     dict(op="contactButton", button=45)]))
    cases.append(dict(id="contact-runes", state=contact_state(inv=inv((ASTRAL, 1), (COSMIC, 1), (AIR, 2))),
                      ops=[lrun(4), setop(inv=inv((ASTRAL, 1), (COSMIC, 1))), dict(op="contactButton", button=28)]))
    return cases


def swap_cases():
    cases = [dict(id="swap-ids", state=player_state(), ops=[dict(op="swapIds")])]
    opening = lambda args=1: dict(op="swapOpen", args=args)
    choose = lambda button, iface=228: dict(op="swapHandle", iface=iface, button=button)
    runes = [[LAW, 1], [COSMIC, 2], [ASTRAL, 3]]
    # The cast, then each answer, with and without Desert Treasure.
    for quests in [[], ["Desert Treasure"]]:
        for button in [0, 1, 2, 3]:
            cases.append(dict(id=f"swap-cast-{len(quests)}-{button}", state=player_state(quests=quests, book=430),
                              ops=[lrun(12), opening(), choose(button)]))
    # The stored runes: none, an empty list, short in the inventory, then a second answer.
    cases.append(dict(id="swap-no-runes", state=player_state(book=430), ops=[opening(), choose(2)]))
    cases.append(dict(id="swap-empty-runes", state=player_state(book=430, attr={"spell:runes": []}), ops=[opening(), choose(2)]))
    cases.append(dict(id="swap-short-runes", state=player_state(book=430, attr={"spell:runes": runes}, inv=inv((LAW, 1), (COSMIC, 1))),
                      ops=[opening(), choose(2), choose(2)]))
    cases.append(dict(id="swap-tablet", state=player_state(book=430, attr={"spell:runes": runes, "tablet-spell": True}),
                      ops=[opening(), choose(2)]))
    cases.append(dict(id="swap-other-value", state=player_state(book=430, attr={"spell:runes": 3}), ops=[opening(), choose(2)]))
    # The perk's three books and the buttons outside them.
    for button in [0, 1, 2, 3, 4]:
        cases.append(dict(id=f"swap-perk-{button}", state=player_state(book=430), ops=[opening(2), choose(button)]))
    return cases


MTA_ITEMS = [6893, 6894, 6895, 6896, 6897]
MTA_NAMES = ["LEATHER_BOOTS", "ADAMANT_KITESHIELD", "ADAMANT_HELM", "EMERALD", "RUNE_LONGSWORD"]
MTA_COINS = 8890


def mta_cases():
    """MTAListeners.kt: MTASpellListeners' playground alchemy (each item's shuffled cost and the free convert are the
    playground's statics, declared by the case) and MTAListeners' maze guardian talk-to with its destination."""
    cases = []
    costs = [1, 5, 8, 10, 30]
    runes = ((FIRE, 10), (NATURE, 2))
    for button in [13, 34]:
        level = 21 if button == 13 else 55
        mta = lambda **c: state(**dict(dict(costs=costs, free=None), **c))
        for n, id in enumerate(MTA_ITEMS):
            cases.append(dict(id=f"mta-{button}-{id}", state=mta(inv=inv((id, 1), *runes)),
                              ops=[run(button, ITEM, item(0)), run(button, ITEM, item(0))]))
            cases.append(dict(id=f"mta-{button}-{id}-free", state=mta(inv=inv((id, 1)), free=MTA_NAMES[n]),
                              ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-free-other", state=mta(inv=inv((6894, 1)), free="EMERALD"),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-twice", state=mta(inv=inv((6893, 1), (6897, 1), *runes)),
                          ops=[run(button, ITEM, item(0)), setop(ticks=104), run(button, ITEM, item(1))]))
        cases.append(dict(id=f"mta-{button}-stack", state=mta(inv=inv((6896, 1), (MTA_COINS, 40), *runes)),
                          ops=[run(button, ITEM, item(0))]))
        for have in [9990, 9999, 10000, 12000]:
            cases.append(dict(id=f"mta-{button}-deposit-{have}", state=mta(inv=inv((6896, 1), (MTA_COINS, have), *runes)),
                              ops=[run(button, ITEM, item(0))]))
        for id in [6893, 6894]:
            cases.append(dict(id=f"mta-{button}-{id}-no-space", state=mta(inv=inv((id, 1), *runes), space=False),
                              ops=[run(button, ITEM, item(0))]))
            cases.append(dict(id=f"mta-{button}-{id}-no-space-free", state=mta(inv=inv((id, 1)), space=False, free=MTA_NAMES[id - 6893]),
                              ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-level", state=mta(inv=inv((6893, 1), *runes), levels={"6": level - 1}),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-level-free", state=mta(inv=inv((6893, 1)), levels={"6": level - 1}, free="LEATHER_BOOTS"),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-no-nature", state=mta(inv=inv((6895, 1), (FIRE, 10))),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-no-runes", state=mta(inv=inv((6895, 1))),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-delay", state=mta(inv=inv((6895, 1), *runes), attr={"magic-delay": 101}),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-tablet", state=mta(inv=inv((6895, 1)), attr={"tablet-spell": True}),
                          ops=[run(button, ITEM, item(0))]))
        cases.append(dict(id=f"mta-{button}-staff", state=mta(inv=inv((6897, 1), (NATURE, 1)), equip={"3": FIRE_STAFF}),
                          ops=[run(button, ITEM, item(0))]))
        # The other books' and the other buttons' keys, and an ordinary item under the same buttons.
        cases.append(dict(id=f"mta-{button}-lunar", state=mta(inv=inv((6893, 1), *runes)),
                          ops=[run(button, ITEM, item(0), book="lunar")]))
        cases.append(dict(id=f"mta-{button}-npc-type", state=mta(inv=inv((6893, 1), *runes)),
                          ops=[run(button, NONE, None)]))
    cases.append(dict(id="mta-25-item", state=state(inv=inv((6893, 1), *runes), costs=costs, free=None, names=dict(NAMES, **{"6893": "Leather boots"})),
                      ops=[run(25, ITEM, item(0))]))
    cases.append(dict(id="mta-maze-listeners", state=state(), ops=[dict(op="mazeListeners")]))
    guardian = [3360, 3310, 0]
    npc = dict(kind="npc", id=3102)
    cases.append(dict(id="mta-maze-talk", state=state(npc=dict(at=guardian)), ops=[dict(op="mazeTalk", node=npc)]))
    for dx in [-3, 0, 2]:
        for dy in [-1, 0, 4]:
            loc = [guardian[0] + dx, guardian[1] + dy, 0]
            cases.append(dict(id=f"mta-maze-dest-{dx}-{dy}", state=state(npc=dict(at=guardian), loc=loc),
                              ops=[dict(op="mazeDest", node=npc)]))
    cases.append(dict(id="mta-maze-dest-plane", state=state(npc=dict(at=[3360, 3310, 1]), loc=[3358, 3310, 0]),
                      ops=[dict(op="mazeDest", node=npc)]))
    return cases


def requests():
    return (dispatch_cases() + teleport_cases() + alchemy_cases() + superheat_cases() + other_cases()
            + enchant_cases() + bolt_cases() + charge_cases() + grab_cases() + bounty_cases() + ancient_cases() + teleother_cases() + tablet_cases()
            + lunar_teleport_cases() + lunar_plugin_cases() + lunar_inventory_cases() + lunar_player_cases()
            + altar_cases() + hunter_kit_cases() + contact_cases() + swap_cases() + mta_cases())


def census(out):
    kinds = {}
    for case in out:
        group = case["id"].split("-")[0]
        kinds[group] = kinds.get(group, 0) + 1
    return dict(designed=len(out), byGroup=dict(sorted(kinds.items())))
