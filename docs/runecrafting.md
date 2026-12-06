# Runecrafting (`world::runecrafting`)

Scope: the pinned `content/global/travel/EssenceTeleport.kt` (the wizards'
essence mine teleport and the mine's exit portal),
`content/global/skill/runecrafting/RunecraftingPlugin.java` (its option
registrations and `handle`) and the data enums of `RunecraftingData.kt`
(`Staff`, `Tiara`, `Talisman`, `MysteriousRuins`, `Altar`) with `Rune.java`.

| original | here |
|---|---|
| `EssenceTeleport.Wizard`, `LOCATIONS`, the constants | `essence::WIZARDS`, `essence::LOCATIONS`, `essence::*` |
| `EssenceTeleport.teleport` and its pulse | `essence::teleport`, `essence::teleport_step` (`WorldPulse::Teleport`) |
| `EssenceTeleport.home` and its pulse | `essence::home`, `essence::home_step` (`WorldPulse::Home`) |
| `RunecraftingPlugin.newInstance` | `plugin::registrations` |
| `RunecraftingPlugin.handle`, `locate`, the squeeze pulse | `plugin::handle`, `plugin::locate`, `plugin::squeeze_step` (`WorldPulse::Squeeze`) |
| `Rune`, `Staff`, `Tiara`, `Talisman`, `MysteriousRuins`, `Altar` and their `forX` lookups | `data::RUNES`, `STAFFS`, `TIARAS`, `TALISMANS`, `RUINS`, `ALTARS`, `rune_for_item`, `talisman_for_item`, `ruins_for_object`, `altar_for_object`, ... |

Every call outside these classes is a required method of
`runecrafting::Host` with no default. The live binding is
`world/live/items/runecrafting.rs` (`Crafter`).

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::runecrafting::`, `cargo
  xtask runecrafting-oracle --check` (JDK 11) and the live_world
  `runecrafting` scenario (`RS09_LIVE_SCENARIOS=runecrafting`); also the
  `rune_mysteries` quest scenario when the essence teleport changes. Preserve
  the 113 cases.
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
- Pulses are `WorldPulse` values submitted to the live world's pulser; their
  classes are the original's (`EssenceTeleport$teleport$1`, `$home$1`,
  `RunecraftingPlugin$1`). A new pulse adds a variant there, not a closure.
- Refuse unported dependencies by name through `Host` (the live binding's
  `refuse`); never answer one with a success.

## Evidence, and what it does not show

- `fixtures/runecrafting/oracle.jsonl` (113 cases, 1,144 operations, 3,391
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
  throw.
- What the corpus does not establish (`scope` in
  `fixtures/runecrafting/provenance.json`): the player, NPC, items,
  scenery, definitions, projectiles, the pulser, teleports and every
  ContentAPI member are recording adapters answered from declared case
  state. The driver calls `handle`, `teleport`, `home` and the pulses'
  bodies directly; no option dispatch, movement or pulse runner is run.
  `RuneCraftPulse`, `MysteriousRuinListener`, `CombinationRunePlugin`,
  `RunePouchPlugin` and the TalismanEnchantingListener are compiled but no
  case runs them.
- The live world's `runecrafting` scenario: `rcnovice` (a regular player,
  Rune Mysteries at stage 0) uses Aubury's Teleport and gets the plugin's
  refusal without moving; `rcman` (a regular player, stage 100, a bronze
  pickaxe) uses Aubury's Teleport, lands on one of the seven mine
  locations, mines two rune essence from the nearest rock (5 Mining
  experience each, the gathering port's MiningListener) and takes the
  nearest exit portal back to Aubury's shop. No live check asserts the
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
- Refused by name: `RuneCraftPulse` (an altar's craft-rune), the abyss
  squeeze's overlay and minimap state, and `ClimbActionHandler` for the
  Ourania ladders.
- Not installed: `RunePouchPlugin` (the pouches' fill, empty, check, drop),
  `CombinationRunePlugin` (runes and talismans used on altars),
  `MysteriousRuinListener` (entering the ruins; the ruins are varbit
  morphs, and the live world refuses varbit-configured scenery),
  `TalismanEnchantingListener` and the abyss.

## Not ported

Rune crafting at the altars (`RuneCraftPulse`, the multiples, the Ourania
table, the diaries' tasks), the mysterious ruins' entry and the equipment
varbits, tiara and talisman binding, combination runes, the essence
pouches (`PouchManager`), the abyss and its mage, the Great Orb Project,
and the scrying orb's dialogue.
