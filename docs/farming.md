# Farming (`world::farming`, `world::live::farming`)

## Rules for changes

Read this section before changing this area: it lists the checks to run and
what must be preserved.

- Run `cargo test -p rs09-server --test all suite::farming::` and `cargo
  xtask farming-oracle --check` (Python, JDK 11) after any change under
  `world/farming`, `oracle/farming` or `fixtures/farming`, and the live
  world's `farming` scenario (`RS09_LIVE_SCENARIOS=farming`) after any
  change to `world/live/farming.rs`, the CropGrowth arms of the command
  host or the timers' `Farmed` wrapper. Preserve the 1,756 cases.
- `world/farming/data.rs` is generated from the pinned Kotlin enums by
  hand-checked script output: keep every constant's order (the ordinals are
  saved in the player file and are the patch map's keys), and keep
  `Plantable::for_item_id` last-wins (a `HashMap.put` loop) and
  `FarmingPatch::for_varbit` first-wins as the original's maps are filled.
- The patch state lives in the player's varbits; the `Patch` struct holds
  only what the original's fields hold. Never cache a varbit in `Patch`.
- `CropGrowth`'s clock is the real time (`System.currentTimeMillis`), as in
  the original. Tests advance it with the original's admin `::grow` and
  `::diseasecrops` commands, never with a test-only hook.
- A farming call this port does not bind is refused by name
  (`farming::Error::Binding`), never answered with a default.

## Scope

Group 1 of the farming port: the data, the patch state and the growth timer.

| original (`content/global/skill/farming`) | here |
|---|---|
| `PatchType` (13 constants, stage growth times, names) | `data::PatchType` |
| `Plantable` (61 constants and `forItemID`) | `data::Plantable`, `data::PLANTABLES` |
| `FarmingPatch` (45 constants, `forObject`, `nodeMap`, `getPatchFor`) | `data::FarmingPatch`, `live::farming::FarmingDefs` |
| `CompostType` | `data::CompostType` |
| `Patch` (every method: state, visual state, growth, disease, watering, protection, harvest amount and lives, `update`, `plant`, `clear`, `cureDisease`, `regrowIfTreeStump`, `isFlowerProtected`, `getStageGrowthMinutes`, ...) | `patch::Patch` |
| `timers/CropGrowth` (`PersistTimer(500, "farming:crops", isSoft = true)`: `run`, `onRegister`'s offline catch-up, `getInitialRunDelay`, `save`, `parse`, `getPatch`, `getPatches`) | `crops::Crops` |
| `core.tools.TickUtils` (`minutesToTicks`, `secondsToTicks`) | `farming::minutes_to_millis`, `farming::seconds_to_ticks` |

The bodies are functions over `farming::Host` (the player's varbits, the
clock, `LocalTime.now().minute`, `RandomFunction.random`, `log`, the
player's name and debug flag, and the patch scenery's definition); every
call outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/farming/oracle.jsonl` (1,756 cases, about 12,100 operations) is
  recorded from the unmodified Kotlin sources compiled with Kotlin
  1.8.20/JDK 11 (`oracle/farming/generate.py`, `cargo xtask farming-oracle`),
  and `cargo test -p rs09-server --test all suite::farming::` replays every
  case over this module and compares each result and each recorded call
  (`setVarbit`, `log`, the debug message, every draw, the timer start and
  every throw) in order. The cases cover every constant's fields, the
  lookups, every Patch method over generated states, the timer's run,
  registration with offline catch-up, initial delay at every minute, save
  and parse round trips, and malformed save data.
- What the corpus does not establish (`scope` in
  `fixtures/farming/provenance.json`): the varbit masks of the variables
  library (a plain store per varbit there; the live world uses the cache's
  layouts), the scenery definitions (a synthetic table), the timer manager
  (registration order, the process loop, soft timers) and the save file
  around the timer's own JSON.
- The patch map is a `HashMap<FarmingPatch, Patch>` in the original, whose
  iteration order follows the enum constants' identity hashes and so
  differs between runs. The corpus records the original's order and the
  replay walks the patches in it; the port walks them in insertion order.
  Only the order of the calls of one `run` (varbit writes, draws, logs)
  depends on it.
- The live world's `farming` scenario logs in a player whose save holds a
  Falador north-west allotment patch (potatoes, stage 1, state 7, a growth
  time far in the future): after login varbit 708 reads 7 in the client's
  varps (the timer was parsed and the patch's `update` set it), `::grow`
  moves it to 8, and the logout's save holds `patch-state` 8 and
  `patch-stage` 2.

## Live world

- `Live::install_farming` builds `FarmingDefs` at boot: the patch scenery
  definitions by varbit (`FarmingPatch.nodeMap`), each farming varbit's
  varp, start bit and mask from the cache, and the patch objects' ids.
- The `CropGrowth` timer is answered by `Farmed`, which wraps the timers'
  `Context` (`timers::content::Natives`) in the world tick, at login
  (parse, `onRegister`) and at save (`save`). In the save context the varbit
  writes go to the player's varp map directly and the varp frames are
  queued (`TimerCall::Varp`).
- `LocalTime.now().minute` is the clock's minute in UTC: the original's
  server zone is the host's, and the two agree for every zone whose offset
  is a whole number of hours.
- The command host binds `getOrStartTimer<CropGrowth>`, `getPatches`,
  `nextGrowth`, `diseaseMod` and `run` (`::grow`, `::diseasecrops`).
  Compost bins and the brewing vats stay refused by name.

## Not ported

Everything of `content/global/skill/farming` outside the table above:
`UseWithPatchHandler` (rake, seeds, water, compost, spade, plant cure,
trowel, pots), `PatchRaker`, `CropHarvester`, `InspectionHandler`,
`HealthChecker`, the fruit tree and tree options, `FarmingPatchZone`, the
tool leprechaun and its store (`ToolLeprechaunInterface`, `ToolLeprechaun`
dialogues), the farmers' protection dialogues and payments, `CompostBin`,
`CompostBins`, the `Compost` timer, `SackBasketFiller` and the seedling
and sapling handlers. A patch object's options are not bound: clicking a
patch does what the live world does for unhandled scenery.
