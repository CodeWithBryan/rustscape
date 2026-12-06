# Runecrafting (`world::runecrafting`)

Scope: the pinned `content/global/travel/EssenceTeleport.kt` (the wizards'
essence mine teleport and the mine's exit portal),
`content/global/skill/runecrafting/RunecraftingPlugin.java` (its option
registrations and `handle`), `RuneCraftPulse.java` (crafting at the altars),
`MysteriousRuinListener.kt` (entering the ruins and the equipment varbits),
`CombinationRunePlugin.java` with `CombinationRune.java` (combination runes),
`TalismanEnchantingListener.kt` (binding talismans into tiaras and talisman
staves at the altars), `RunePouchPlugin.kt` with `PouchManager.kt` (the
essence pouches) and the data enums of `RunecraftingData.kt` (`Staff`,
`Tiara`, `Talisman`, `MysteriousRuins`, `Altar`) with `Rune.java`.

| original | here |
|---|---|
| `EssenceTeleport.Wizard`, `LOCATIONS`, the constants | `essence::WIZARDS`, `essence::LOCATIONS`, `essence::*` |
| `EssenceTeleport.teleport` and its pulse | `essence::teleport`, `essence::teleport_step` (`WorldPulse::Teleport`) |
| `EssenceTeleport.home` and its pulse | `essence::home`, `essence::home_step` (`WorldPulse::Home`) |
| `RunecraftingPlugin.newInstance` | `plugin::registrations` |
| `RunecraftingPlugin.handle`, `locate`, the squeeze pulse | `plugin::handle`, `plugin::locate`, `plugin::squeeze_step` (`WorldPulse::Squeeze`) |
| `RuneCraftPulse` (`Pulse.update`, `checkRequirements`, `animate`, `reward`, `craft`, `combine`, `getMultiplier`) | `craft::RuneCraftPulse`, `craft::multiplier` |
| `CombinationRunePlugin.handle`, `CombinationRune` | `craft::combination_handle`, `data::COMBINATION_RUNES` |
| `MysteriousRuinListener` (`defineListeners`, `handleTalisman`, `handleTiaraOrStaff`, the teleport and varbit scripts) | `ruins::registrations`, `ruins::handle_talisman`, `ruins::handle_tiara_or_staff`, `ruins::Script`, `ruins::equip_changed` |
| `TalismanEnchantingListener` (`defineListeners`, `handleTalismanUse` and its dialogue action, `checkRequirements`, `enchantTalisman` and its queued script) | `enchant::registrations`, `enchant::handle_use`, `enchant::dialogue_action`, `enchant::script` (`ruins::Script::Enchant`) |
| `RunePouchPlugin.handle`, `PouchManager` (`addToPouch`, `withdrawFromPouch`, `checkAmount`, `checkRequirement`, `isDecayedPouch`, `repair`) | `pouch::handle`, `pouch::add_to_pouch`, `pouch::withdraw_from_pouch`, `pouch::check_amount`, `pouch::check_requirement`, `pouch::is_decayed`, `pouch::repair`; the state, `save` and `parse` are `player::persisted::pouches` |
| `Rune`, `Staff`, `Tiara`, `Talisman`, `MysteriousRuins`, `Altar` and their `forX` lookups | `data::RUNES`, `STAFFS`, `TIARAS`, `TALISMANS`, `RUINS`, `ALTARS`, `rune_for_item`, `talisman_for_item`, `ruins_for_object`, `altar_for_object`, ... |

Every call outside these classes is a required method of
`runecrafting::Host` with no default. The live binding is
`world/live/items/runecrafting.rs` (`Crafter`).

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::runecrafting::`, `cargo
  xtask runecrafting-oracle --check` (JDK 11) and the live_world
  `runecrafting` scenario (`RS09_LIVE_SCENARIOS=runecrafting`); also the
  `rune_mysteries` quest scenario when the essence teleport changes. Preserve
  the 962 cases.
- Keep the quirks the corpus pins:
  - `handle` asks `QuestRepository.isComplete(RUNE_MYSTERIES)` (stage >= 100)
    first; an administrator passes without it, anyone else gets "You need to
    finish the Rune Mysteries Quest in order to do this." and `true`.
  - `Wizard.forNPC`: 844 is always CROMPERTY, any other id without a row is
    AUBURY.
  - The teleport pulse is `when (counter++)`: tick 0 the graphic, tick 1 the
    scrying orb, the teleporter, the graphic, `RandomFunction.random(0, 7)`
    (`RANDOM.nextInt(7)`) over `LOCATIONS`, the teleport and its event, tick 2
    the unlock. The orb's charge is read and written before the teleporter.
  - `Altar.forObject` matches id 0 as ASTRAL's portal;
    `MysteriousRuins.forObject` also matches the varbit ids 607 to 619.
  - Craft-rune at [3151, 3484, 0] (the Grand Exchange's Astral altar) sends
    "You can only craft Astral runes on Lunar Isle."; ASTRAL asks
    `hasRequirement(LUNAR_DIPLOMACY)`.
  - "locate" works out the direction with Java's wrapping `int` arithmetic.
  - `RuneCraftPulse.update` is `Pulse.update`: a Java exception in the body
    (an `OuraniaTable` index past 10 at a boosted level of 110 or more, a
    null rune) is printed, stops the pulse and finishes it (`Ok(true)`); a
    binding refusal (`Error::Binding`) is not a Java exception and
    propagates.
  - The craft's multiple rolls `getMultiplier` once per essence and adds;
    the multiplier honours `RUNECRAFTING_FORMULA_REVISION` (the live world
    reads it from the server constants) and the Lumbridge diary's elite
    air-rune bonus. Ourania rolls `RandomFunction.random(10000)` per
    essence over `OuraniaTable[level / 10]` (row 10 at exactly 99) and
    rewards twice the rune's experience.
  - `MysteriousRuinListener` registers its use-with on the ruins' ids
    including the varbit ids 607 to 619, as the original does; the
    elemental talisman enters only the air, water, earth and fire ruins;
    the teleport is a queued `WEAK` script after the message, the varbit
    update a `SOFT` script one tick after an equip or unequip.
  - `TalismanEnchantingListener` registers only the altars with a talisman
    (not Astral or Ourania), each for its own talisman, the silver tiara
    and the runecrafting staff; the talisman asks "Do you want to enchant a
    tiara or staff?" and its dialogue action takes button 2 (tiara) and 3
    (staff) only. The enchant is a `SOFT` script that locks 3 ticks at
    every stage: stage 0 the animation, graphic and message, stage 1
    removes the base then the talisman (the second removal is not tried if
    the first fails) and only then gives the result and experience (the
    staff gives none), stage 2 stops. The requirements are checked when
    the script is queued, not again at stage 1.
  - The pouches (`RunePouchPlugin`, `PouchManager`): "fill" does nothing
    when the inventory holds as many rune as pure essence (none of either
    included) and otherwise takes all of the kind there is more of.
    "Your pouch is full." is sent
    whenever the amount taken equals the free places, before the
    one-kind check; every fill of a pouch but the small one's own id
    costs that many charges, even a fill of nothing. When the charges run
    out the pouch loses capacity (medium 1, large 2, giant 3), its
    container is remade empty (the essence in it is lost), its charges
    become 9 times the new capacity and the undecayed id is renamed to
    the decayed one in the inventory, equipment and banks
    (`replaceAllItems`); at no capacity it is removed and "degraded
    completely" (if it is not in the inventory the fill goes on into the
    old container). The small pouch with no charges (only from a save) is
    renamed to the medium pouch's id. "empty" sends "Your pouch has no
    essence left in it." whenever the inventory has room for all of it,
    and gives what fits otherwise. "drop" opens dialogue 9878, which no
    dialogue has: dropping a pouch does nothing. `repair` restores the
    capacity and charges and keeps the stored essence.
  - `CombinationRunePlugin` is a `UseWithHandler` on every altar (handler
    id 20, `live/items/milking.rs`); it has no `getDestination`, so the
    player walks to the altar itself (`live/items/use_with.rs` `movement`).
- The ruins are varbit morphs: the live world resolves
  `Scenery.getChild(player)` through the player's varbits and varps
  (`live/scenery.rs` `Morphs`), so a listener on a child id (7103, 7104,
  ...) is found from the parent on the map. Keep morphs read through the
  canonical player's variables, never a cached value.
- Pulses are `WorldPulse` values submitted to the live world's pulser; their
  classes are the original's (`EssenceTeleport$teleport$1`, `$home$1`,
  `RunecraftingPlugin$1`). A new pulse adds a variant there, not a closure.
- Refuse unported dependencies by name through `Host` (the live binding's
  `refuse`); never answer one with a success.

## Evidence, and what it does not show

- `fixtures/runecrafting/oracle.jsonl` (962 cases, 7,272 operations, 19,565
  recorded calls) is recorded from the unmodified Kotlin/Java sources
  compiled with Kotlin 1.8.20/JDK 11 (`oracle/runecrafting/generate.py`,
  `cargo xtask runecrafting-oracle`), and `suite::runecrafting::` replays
  every case over this module (`oracle/runecrafting/native.rs`) and compares
  each result and recorded call in order. The cases: every registration in
  order, every table and lookup, the quest gate (complete, administrator,
  neither), each wizard's teleport with all seven draws, the scrying orb's
  charge grid, `home` from each teleporter, the portals' options, the abyss
  squeeze, an altar portal's use, the Astral location and requirement,
  `locate` over a grid of locations, the Ourania ladders and the casts that
  throw; `RuneCraftPulse` at every altar over levels and essence
  inventories, its requirements (levels, essence kinds, the Astral, Death
  and Blood quest requirements), Ourania at each level row with low and
  high rolls (the throwing rows included), the diaries' tasks, every
  formula revision, the Fist of Guthix gloves, inventories changed between
  ticks and the multiplier grid; `CombinationRunePlugin` with every
  elemental rune and talisman (and two items that are neither) on the four
  elemental altars and the mind altar, and its checks (level, pure
  essence, the talisman, Magic Imbue, the binding necklace and its last
  charges); `TalismanEnchantingListener`'s registrations, every altar with
  the tiara, the staff and its talisman (both options and an unused
  button), each requirement missing, an item that is not registered, and
  the items taken away between the script's stages; the pouches (every
  pouch id and two neighbours at each level boundary with every essence
  mix, mixing kinds, a full pouch, decay of each pouch with and without
  stored essence, degrading completely with and without the pouch held,
  the small pouch's zero charges, emptying into a full or nearly full
  inventory, "drop", an unknown option and `repair` of one or every
  pouch, each followed by the pouches' `save`); and
  `MysteriousRuinListener`'s registrations, every talisman
  on every ruin id, the quest, Entrana and Lost City requirements, entry
  with tiaras, staves and omni pieces worn, the teleport scripts and the
  equip and unequip varbit scripts.
- What the corpus does not establish (`scope` in
  `fixtures/runecrafting/provenance.json`): the player, NPC, items,
  scenery, definitions, projectiles, the pulser, teleports and every
  ContentAPI member are recording adapters answered from declared case
  state. The driver calls `handle`, `teleport`, `home` and the pulses'
  bodies directly; no option dispatch, movement or pulse runner is run.
  The pouches' `Container` is an adapter modelling the original's
  members for non-stackable items (the real class is pinned by
  inventory-oracle); the native side runs the real native container.
- The live world's `runecrafting` scenario: `rcnovice` (a regular player,
  Rune Mysteries at stage 0) uses Aubury's Teleport and gets the plugin's
  refusal without moving; `rcman` (a regular player, stage 100, a bronze
  pickaxe) uses Aubury's Teleport, lands on one of the seven mine
  locations, mines two rune essence from the nearest rock (5 Mining
  experience each, the gathering port's MiningListener) and takes the
  nearest exit portal back to Aubury's shop. Its save is then moved beside
  the air ruins south of Falador; it uses the air talisman on the ruins
  (scenery 2452, a varbit-607 morph), arrives at [2841, 4829, 0] with "You
  hold the Air talisman towards the mysterious ruins.", uses "Craft-rune"
  on the air altar (2478) and gets one air rune per essence, no essence
  left, "You bind the temple's power into air runes." and 5 Runecrafting
  experience per essence, then takes the altar's portal (2465) back to
  [2983, 3292, 0]. Before the portal (Runecrafting level 6, a binding
  necklace worn) it uses the water talisman on the air altar with two
  water runes and two pure essence: two mist runes, the talisman, runes and
  essence gone, 8 experience each and no craft message; then the silver
  tiara on the air altar: an air tiara, the tiara and air talisman gone,
  "You bind the power of the talisman into your tiara." and 25
  experience. Between the two, with three more pure essence and a small
  pouch, "Fill" puts three in the pouch ("Your pouch is full."), "Check"
  says "This pouch has space for 0 more essence.", and after the tiara
  "Empty" gives the three back ("Your pouch has no essence left in it.")
  and "Check" says 3. No live check asserts decay, repair, the other
  pouches, the talisman's tiara-or-staff options
  (bound, through the dialogue interpreter's action), the talisman staff,
  the 50% failure without a binding necklace (the corpus does), the
  graphics, the projectile, the audio, the scrying orb, Sedridor's,
  Distentor's or Cromperty's teleport, or the Wizards' Tower and Yanille
  returns. The `rune_mysteries` quest scenario stops before Sedridor's
  teleport (docs/rune-mysteries.md).

## Live world

- Installed (`Live::install_runecrafting`, when the class scan reaches
  RunecraftingPlugin): the scenery handlers ("craft-rune" on every altar,
  "use" on every altar portal and the mine portal 2492, "climb" on the
  Ourania ladders, "squeeze-through" on the abyss gaps), the NPC handlers
  (Aubury's and Cromperty's Teleport), and the talismans' "locate". The
  plugin walks to scenery and NPCs with the default destination.
- Sedridor's and Aubury's dialogues call `essence::teleport`
  (`ported/rune_mysteries.rs`).
- "craft-rune" submits `RuneCraftPulse` to the player's pulse manager (a
  content pulse, stopped by movement and logout like the other skill
  pulses); its body runs `update` each tick.
- `MysteriousRuinListener` is installed when the class scan reaches it: the
  use-with of talismans on the ruins, "enter" with a tiara, staff or omni
  piece worn, and the equip and unequip of every tiara, staff and omni
  piece (the ruins' varbits, varp 491). Its teleport and varbit scripts are
  queued scripts (`Queued::Ruin`).
- `CombinationRunePlugin` is installed with RunecraftingPlugin (handler
  id 20 on every altar): an elemental rune or talisman on an altar runs
  `RuneCraftPulse` in combination mode.
- `TalismanEnchantingListener` is installed when the class scan reaches
  it: the talisman, the silver tiara and the runecrafting staff on each
  altar; the tiara-or-staff options go through the dialogue interpreter
  and its action; the enchant is a queued script (`Queued::Ruin` with
  `ruins::Script::Enchant`).
- `RunePouchPlugin` is installed with RunecraftingPlugin ("fill", "empty",
  "check" and "drop" on 5509 to 5515) over the profile's persisted pouches
  (`player::persisted::pouches`, saved and parsed with the character).
  `replaceAllItems` renames in the inventory, equipment and both banks;
  with a beast of burden summoned it is refused by name (its container is
  the original's fifth).
- Refused by name: the abyss squeeze's overlay and minimap state,
  `ClimbActionHandler` for the Ourania ladders,
  `FOGGlovesManager.updateCharges` (crafting at an altar wearing its Fist
  of Guthix gloves: refused after the essence is removed and the runes
  given, before the experience), the Great Orb Project team (a player with
  the `gop_team` attribute), `ItemDefinition.canEnterEntrana` (the law
  ruins), and `getItemFromEquipment` of any slot but the hat and weapon.
- Not installed: the abyss.

## Not ported

The Fist of Guthix gloves'
charges, the Great Orb Project, Entrana's item check for the law ruins, the
pouch repair's callers (the Dark Mage, Wizard Korvak), the abyss and its mage, and the scrying
orb's dialogue.
