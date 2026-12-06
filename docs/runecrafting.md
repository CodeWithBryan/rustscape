# Runecrafting (`world::runecrafting`)

Scope: the pinned `content/global/travel/EssenceTeleport.kt` (the wizards'
essence mine teleport and the mine's exit portal),
`content/global/skill/runecrafting/RunecraftingPlugin.java` (its option
registrations and `handle`), `RuneCraftPulse.java` (crafting at the altars),
`MysteriousRuinListener.kt` (entering the ruins and the equipment varbits),
`CombinationRunePlugin.java` with `CombinationRune.java` (library and corpus
only, see Live world) and the data enums of `RunecraftingData.kt` (`Staff`,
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
| `Rune`, `Staff`, `Tiara`, `Talisman`, `MysteriousRuins`, `Altar` and their `forX` lookups | `data::RUNES`, `STAFFS`, `TIARAS`, `TALISMANS`, `RUINS`, `ALTARS`, `rune_for_item`, `talisman_for_item`, `ruins_for_object`, `altar_for_object`, ... |

Every call outside these classes is a required method of
`runecrafting::Host` with no default. The live binding is
`world/live/items/runecrafting.rs` (`Crafter`).

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::runecrafting::`, `cargo
  xtask runecrafting-oracle --check` (JDK 11) and the live_world
  `runecrafting` scenario (`RS09_LIVE_SCENARIOS=runecrafting`); also the
  `rune_mysteries` quest scenario when the essence teleport changes. Preserve
  the 534 cases.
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

- `fixtures/runecrafting/oracle.jsonl` (534 cases, 4,606 operations, 12,436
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
  charges); and `MysteriousRuinListener`'s registrations, every talisman
  on every ruin id, the quest, Entrana and Lost City requirements, entry
  with tiaras, staves and omni pieces worn, the teleport scripts and the
  equip and unequip varbit scripts.
- What the corpus does not establish (`scope` in
  `fixtures/runecrafting/provenance.json`): the player, NPC, items,
  scenery, definitions, projectiles, the pulser, teleports and every
  ContentAPI member are recording adapters answered from declared case
  state. The driver calls `handle`, `teleport`, `home` and the pulses'
  bodies directly; no option dispatch, movement or pulse runner is run.
  `RunePouchPlugin` and the TalismanEnchantingListener are compiled but no
  case runs them.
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
  [2983, 3292, 0]. No live check asserts the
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
- Refused by name: the abyss squeeze's overlay and minimap state,
  `ClimbActionHandler` for the Ourania ladders,
  `FOGGlovesManager.updateCharges` (crafting at an altar wearing its Fist
  of Guthix gloves: refused after the essence is removed and the runes
  given, before the experience), the Great Orb Project team (a player with
  the `gop_team` attribute), `ItemDefinition.canEnterEntrana` (the law
  ruins), and `getItemFromEquipment` of any slot but the hat and weapon.
- Not installed: `RunePouchPlugin` (the pouches' fill, empty, check, drop),
  `CombinationRunePlugin` (runes and talismans used on altars; ported and
  in the corpus, not bound live), `TalismanEnchantingListener` and the
  abyss.

## Not ported

The live binding of combination runes (`CombinationRunePlugin`), tiara and
talisman binding (`TalismanEnchantingListener`), the Fist of Guthix gloves'
charges, the Great Orb Project, Entrana's item check for the law ruins, the
essence pouches (`PouchManager`), the abyss and its mage, and the scrying
orb's dialogue.
