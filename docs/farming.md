# Farming (`world::farming`, `world::live::farming`)

## Rules for changes

Read this section before changing this area: it lists the checks to run and
what must be preserved.

- Run `cargo test -p rs09-server --test all suite::farming::` and `cargo
  xtask farming-oracle --check` (Python, JDK 11) after any change under
  `world/farming`, `oracle/farming` or `fixtures/farming`, and the live
  world's `farming` scenario (`RS09_LIVE_SCENARIOS=farming`) after any
  change to `world/live/farming.rs`, `world/live/items/farming.rs`,
  `world/live/items/seedlings.rs`, the farmed-tree arms of
  `world/live/items/woodcutting.rs`, the CropGrowth arms of the command host or the timers' `Farmed` wrapper (which also answers the summoning incubator's IncubatorTimer: run the live_world `incubator` scenario too, docs/summoning.md).
  Run the `patchzone` scenario (about five minutes: Githan comes after 500
  ticks) after a change to `world/farming/patch_zone.rs` or
  `world/live/items/patch_zone.rs`.
  Preserve the 6,379 cases. The leprechaun dialogues are content-kit ports
  (`world/content/global/tool_leprechaun*_dialogue.rs`): after a change
  there run `cargo xtask tool-leprechaun-dialogue-oracle --check`,
  `tool-leprechaun-goth-dialogue-oracle` and
  `tool-leprechaun-on-vacation-dialogue-oracle`, `cargo test -p rs09-server
  --test all -- suite::content_dialogues::global suite::content_registry::`
  and the live_world `toolleprechaun` scenario.
- The tool store lives in the player's varbits 1435-1443 and 1848, set
  with `save = true` as the original does. The pinned VarpManager.save
  writes nothing, so the store is not in the save file (the live scenario
  checks that): never add a save of it here.
- The patch map's and the bin map's order is the original's HashMap order,
  which follows identity hashes and changed when the leprechaun classes
  joined the build (284 rows of the older cases moved: only patch and bin
  orders, save JSON order included). The replay follows the recorded
  order, so a regenerated corpus may reorder those rows again. Adding
  cases must not move the older rows: the oracle's driver finds the
  seedling and stump timers by class name and `Player.getBank` makes a new
  view each call, because hashing a class object (`W.timers.get(Class)`),
  loading one (`instanceof`) or one more `Player` field at start-up moved
  145-285 of the older rows. Compare the regenerated corpus's first rows
  with the old ones before committing. The identity hashes also follow the
  JVM build and its run (the CDS archive, the GC, the JIT, the processor
  count: CI's Temurin JDK recorded another order than a local OpenJDK), so
  the oracle runs the JVM with `-XX:+UnlockExperimentalVMOptions
  -XX:hashCode=2`, which gives every object the identity hash 1: the maps
  then keep the order HashMap's own code gives equal hashes, the same on
  every JVM. Keep those flags.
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
- A compost bin is a shared handle (`compost::BinHandle`): the original's
  pulses capture the `CompostBin` object, which the `Compost` timer may
  drop from its map (a bin in its default state) while a pulse still holds
  it. Never look a bin up again from a pulse body.
- FarmerPayOptionDialogue holds its patch's `FarmingPatch` and looks the
  patch up again (the original holds the `Patch`; the map never drops one).
  Live, `attemptPay` opens the file only after its patch map is put back
  into the timer (`FarmWorld::opened`): the file's first `handle` reads
  that map, so never open it from inside `with_crops`.
- SeedlingGrowth and StumpGrowth live on the player's timer manager
  (`Farmed`). The live `StumpGrowth.run` reads the clock once for the
  whole run, so that the CropGrowth a due stump's `getPatchFor` starts is
  registered before the stumps are walked (the original reads it for each
  stump, the same millisecond in practice); the corpus reads it per stump.
  `Seedling` and `Stump` have identity equality: `removeAll` removes the
  rows the run picked, by position, never equal rows.
- A farming call this port does not bind is refused by name
  (`farming::Error::Binding`), never answered with a default.
- The handlers' pulses and scripts are values (`actions::FarmPulse`,
  `actions::Script`) that capture the `FarmingPatch` and look the patch up
  again; a pulse body's `delay = n` is written back to the live pulse. Keep
  every handler's call order: the corpus compares each recorded call.

## Scope

The data, the patch state, the growth timer, the handlers that work on
a patch with an item or the "harvest", "pick", "inspect", "check-health",
"chop-down" and "chop down" options, the compost bins (their state,
the `Compost` timer, their options and an item used on them) and the tool
leprechauns (the tool store, the noter, their NPC options and their three
dialogues) and the farmers' protection (their "pay" options and the payment
dialogue).

| original (`content/global/skill/farming`) | here |
|---|---|
| `PatchType` (13 constants, stage growth times, names) | `data::PatchType` |
| `Plantable` (61 constants and `forItemID`) | `data::Plantable`, `data::PLANTABLES` |
| `FarmingPatch` (45 constants, `forObject`, `nodeMap`, `getPatchFor`) | `data::FarmingPatch`, `live::farming::FarmingDefs` |
| `CompostType` | `data::CompostType` |
| `Patch` (every method: state, visual state, growth, disease, watering, protection, harvest amount and lives, `update`, `plant`, `clear`, `cureDisease`, `regrowIfTreeStump`, `isFlowerProtected`, `getStageGrowthMinutes`, ...) | `patch::Patch` |
| `timers/CropGrowth` (`PersistTimer(500, "farming:crops", isSoft = true)`: `run`, `onRegister`'s offline catch-up, `getInitialRunDelay`, `save`, `parse`, `getPatch`, `getPatches`) | `crops::Crops` |
| `core.tools.TickUtils` (`minutesToTicks`, `secondsToTicks`) | `farming::minutes_to_millis`, `farming::seconds_to_ticks` |
| `UseWithPatchHandler` (every branch: rake, seed dibber, spade, secateurs, trowel and plant pots, plant cure, watering cans, compost and supercompost, every plantable with its checks and its queued planting script) | `actions::use_with`, `actions::script`, `actions::FarmPulse` |
| `PatchRaker` | `actions::rake`, `PulseKind::Rake` |
| `CropHarvester` (`handle`, `harvestPulse`, with `GiantEntNPC.modifyFarmingReward`) | `actions::harvest`, `actions::harvest_pulse`, `PulseKind::Harvest` |
| `InspectionHandler` | `actions::inspect` |
| `HealthChecker` ("check-health") | `actions::check_health` |
| `FruitAndBerryPicker` (its picking options, with its pulse) | `actions::pick`, `PulseKind::Pick` |
| `FruitTreeChopper` ("chop-down", "chop down", with its pulse) | `actions::chop`, `PulseKind::Chop` |
| `core.tools.prependArticle`, `StringUtils.plusS` | `actions::prepend_article`, `actions::plus_s` |
| `CompostBins` (4 constants, `forObjectID`, `getBinForPlayer`) | `compost::CompostBins`, `compost::bin_for_player` |
| `CompostBin` (every method: add, close, open, take, finish, convert, reset, readiness, `updateBit`, `save`, `parse`) | `compost::CompostBin` |
| `timers/Compost` (`PersistTimer(500, "farming:compost", isSoft = true)`: `run`, `getInitialRunDelay`, `getBin`, `save`, `parse`) | `compost::Compost` |
| `CompostBinOptionHandler` ("open", "close", "take-tomato" on the bins' child definitions) | `compost::option` |
| `UseWithBinHandler` (`loadNodes`, compost potions, the bucket, every other item, with their pulses) | `compost::use_with`, `compost::BinPulse` |
| `ToolLeprechaunInterface` (`onOpen`, `onClose`, both `on` listeners: every withdrawal and deposit, the stacked amounts by opcode, the amount prompts' handlers) | `leprechaun::on_open`, `on_close`, `withdraw_button`, `deposit_button`, `input` |
| `LeprechaunNoter` (`onUseAnyWith` on the four leprechauns) | `leprechaun::note` |
| `ToolLeprechaunHandler` ("exchange", "teleport") | `leprechaun::handle` |
| `ToolLeprechaunDialogue`, `ToolLeprechaunGothDialogue` (content kit) | `content::global::tool_leprechaun_dialogue` (`Leprechaun`, `Kind`), `tool_leprechaun_goth_dialogue` |
| `ToolLeprechaunOnVacationDialogue` (content kit) | `content::global::tool_leprechaun_on_vacation_dialogue` |
| `DigUpPatchDialogue` (`open`, `handle`, the queued script: the tree's roots and the scarecrow back) | `dig::DigUp` over `dig::DigTalk`, `actions::Script::DigUp`, `dig::script` |
| `BasketsAndSacks` (8 constants, `containers`, `forId`, `checkIsFirst`, `checkIsLast`, `checkWhich`) | `sacks::BASKETS_AND_SACKS`, `sacks::Container` |
| `SackBasketOptionHandler` (`newInstance`, "fill", "empty", "remove-one") | `sacks::handler_keys`, `sacks::handle` over `sacks::Sacks` |
| `SeedOnPlantPot.kt` (`SeedlingListener`: both `onUseWith(IntType.ITEM, ...)`, `addSeedToPot`, `waterSeedling`, `getSeedling`, the seed, seedling and can arrays) | `seedlings::add_seed_to_pot`, `water_seedling`, `seedling_of`, `TREE_SEEDS`, `TREE_SEEDLINGS`, `WATERING_CANS` over `seedlings::Nursery` |
| `timers/SeedlingGrowth` (`PersistTimer(1, "farming:seedling", isSoft = true)`: `addSeedling`, `run` in the inventory and the bank, `save`, `parse`), `Seedling` | `seedlings::Seedlings` over `seedlings::Garden`, `seedlings::Seedling` |
| `timers/StumpGrowth` (`PersistTimer(1, "farming:stump", isSoft = true)`: `addStump`, `run`, `save`, `parse`), `Stump` | `seedlings::Stumps`, `seedlings::Stump` |
| `Farmers` (25 constants, `forId`) | `farmers::FARMERS`, `farmers::farmer_patches` |
| `FarmerPayOptionHandler` (both `on(IntType.NPC, ...)`, `attemptPay`) | `farmers::PAY_OPTIONS`, `farmers::pay_target`, `farmers::attempt_pay` |
| `FarmerPayOptionDialogue` (every stage, quick pay and the full offer, the spirit tree's three items, the calquat's quest check, the tree removal) | `farmers::PayDialogue` over `farmers::Talk` |
| `FarmingPatchZone` (`defineAreaBorders`, `areaEnter`, `areaLeave`, `tick`, `spawnGithan`) and its `SpiritDialogue` (`handle`, `end`) | `patch_zone::borders`, `PatchZone::{area_enter, area_leave, tick}`, `spawn_githan`, `spirit_handle`, `spirit_end` |

The bodies are functions over `farming::Host` (the player's varbits, the
clock, `LocalTime.now().minute`, `RandomFunction.random`, `log`, the
player's name and debug flag, and the patch scenery's definition); every
call outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/farming/oracle.jsonl` (6,379 cases) is
  recorded from the unmodified Kotlin sources compiled with Kotlin
  1.8.20/JDK 11 (`oracle/farming/generate.py`, `cargo xtask farming-oracle`),
  and `cargo test -p rs09-server --test all suite::farming::` replays every
  case over this module and compares each result and each recorded call
  (`setVarbit`, `log`, the debug message, every draw, the timer start and
  every throw) in order. The cases cover every constant's fields, the
  lookups, every Patch method over generated states, the timer's run,
  registration with offline catch-up, initial delay at every minute, save
  and parse round trips, and malformed save data; and the handlers: the
  rake on every patch at every weed state with its pulse to the end, every
  plantable on its own patch type (both script stages) and on the wrong
  ones, every planting refusal (level, weeds, a crop growing, seeds, tools,
  the spirit tree, the Troll Stronghold quest, the Seers' diary jute task),
  watering cans in every patch state, compost on every state, the spade on
  a dead and a living patch, secateurs on every trimmable type, the trowel
  and pots, plant cure, harvest of every plantable on its patch type to the
  end (with magic secateurs, a Giant entity, no space, no tool), inspect
  of every patch in every state, check-health on every patch type in its
  checkable and other states, picking every fruit and berry patch from
  full to empty (and with no space), and chopping every fruit tree (with and
  without a hatchet, at each stump state). The compost bins: every
  `CompostBin` method on every bin (items one by one past full, each kind of
  finish, mixed contents, the readiness edge at each rotting draw, partial
  amounts), the timer's run (an empty bin dropped, ready bins finished once,
  several bins), each option on every bin node in each bin state (with a
  full and a free inventory), every allowed item used on an empty bin with
  its pulse to the end, every item kind on a bin in each state (full,
  closed, finished compost, supercompost and tomatoes, open and closed),
  and save/parse round trips and malformed bin data. The tool leprechauns
  (394 cases): the listeners' registration, open and close, every
  withdrawal button with the tool stored or not and with and without
  space (secateurs plain and magic, the watering can at each stored value
  with a full inventory), the stacked withdrawals and deposits at every
  opcode (1, 5, all, X and an unknown one) over held, stored and free
  amounts near the caps, the amount prompts with high, zero, negative and
  text answers (`value as Int`: a ClassCastException), the single tools'
  and secateurs' deposits, the highest watering can of the inventory,
  buttons no branch names; the noter with each leprechaun on a crop with a
  note, a banknote, coins, a crop without a note and an item held 0 times;
  the handler's options and a null node. The farmers' protection (692
  cases): every farmer with every "pay" option (an index past a single
  patch throws) and a non-farmer; every plantable of a farmer's patch type
  growing on that patch, with the payment held, none, as notes, the first
  item only and one short, through the quick pay (offer, "Yes", the refused
  second payment) and the full dialogue (offer, answer, deal, refusal);
  every early state (weeds, weeded, dead, diseased, protected, grown,
  grown and diseased) on six patch types, quick and not, with and without
  the 200 coins and an NPC; the grown tree's removal; the calquat before
  and after Jungle Potion; stages without their fields and no file; the
  spirit tree paid with notes and with a missing item. DigUpPatchDialogue
  (103 cases): opened on eight patch/plantable pairs (allotment, two trees,
  two fruit trees, scarecrow, marigolds, bush) in weeds, weeded, growing,
  grown, dead, and for the trees at the stump state and one past it, plus
  tree patches with no plantable past the weeds (the original's NPE), each
  answered "Yes" and "No" with the queued script run to its end; a second
  handle; the script after the patch changed under it. The sacks and
  baskets (719 cases): the handler's registrations and `forId` with the
  first, last and index of every id; "fill" on every container with none,
  one, three and twelve of its produce and without space, "empty" and
  "remove-one" (twice) on every container; the produce itself under each
  option (the original's index out of bounds) and a container not held;
  the empty sack and basket with each produce or fruit in the handler's
  order and several held; another item, an unknown option, a null node.
  The seedlings and stumps (233 cases): both registrations, `getSeedling`
  of every seed and seedling and the timers' identifiers and intervals;
  every tree seed (and another item) on a plant pot with and without the
  trowel, the seed or pot missing, pots of 0, 2 and 5; every seedling on
  every watering can, the empty can and another item, a seedling or can
  missing; two watered seedlings run across both five-minute edges with
  the sapling in the inventory, the bank, both or neither; `addSeedling`
  of overflowing ids; save and parse round trips and malformed data (bad
  numbers, a missing array, non-object rows, a too-long integer); a stump
  of each tree patch (and a fruit tree, an unknown varbit) at the stump
  state and either side across its TTL, `addStump` at wrapping tick
  counts, a stump on a patch the map does not hold yet, and the stumps'
  save and parse. FarmingPatchZone (10 cases, appended last): its borders;
  who enters the players map (the level bound at 15 and 16, a second
  entry, a leave and a re-entry, an NPC, a stranger's leave, a level that
  drops while inside), the ticks to both of Githan's visits and past them
  with one player and with three (two reaching 500 on the same tick, in
  the map's order), an artificial player who never counts, and
  SpiritDialogue on its own with both lines, with and without its NPC, at
  each stage. The driver calls the MapArea members itself (the MapZone and
  its registration are not covered) and records the NPC's location, init,
  moveStep and face, openDialogue and poofClear: spawning, the step's
  direction, the dialogue interface and the poof pulse are the live
  binding's, with no corpus. The players map's order is the pinned
  identity hash's (`-XX:hashCode=2`), which is insertion order.
- The three leprechaun dialogues have their own content-kit corpora
  (`fixtures/tool-leprechaun-dialogue`, 560 cases;
  `fixtures/tool-leprechaun-goth-dialogue`, 560;
  `fixtures/tool-leprechaun-on-vacation-dialogue`, 536; 23 designed cases
  each, the rest failure sweeps), replayed by
  `suite::content_dialogues::global::*`. They compile the whole of
  ToolLeprechaunDialogue.kt; the Vinesweeper teleport is a recording kit
  stand-in (`oracle/content-kit/stand-ins/content/minigame/vinesweeper`).
- What the corpus does not establish (`scope` in
  `fixtures/farming/provenance.json`): the varbit masks of the variables
  library (a plain store per varbit there; the live world uses the cache's
  layouts), the scenery definitions (a synthetic table), the timer manager
  (registration order, the process loop, soft timers) and the save file
  around the timer's own JSON. For the handlers: the pulses' and scripts'
  runners (the driver calls `pulse()` and the script's stages itself; the
  pulse manager, the script processor's timing, `delayScript` and the walk
  to the patch are not covered), the inventory (a map of held amounts:
  `hasSpaceFor` is a declared flag), the item names and animation durations
  (declared), `hasRequirement` (a declared flag; its messages are not
  covered), the diary (declared completion, recorded `finishTask`) and the
  familiar (a declared Giant entity). For the bins: the bin definitions are
  synthetic (7836-7839 carry varbits 740-743), `inventory.isFull` is a
  declared flag, and the Compost timer's registration and run loop are the
  driver's, as for CropGrowth. For the leprechauns: the interface
  listeners' registry and the input dialogue's runner (the driver calls the
  stored handlers), `inventory.toArray` (declared slots), the item
  definitions (declared names, `noted` and `notes`), `freeSlots` (a declared
  number) and the dialogue interpreter's interfaces.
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
  `patch-stage` 2. Then a fresh player (`farmhand`) uses a rake on the
  Falador north-west allotment (8550 at 3050, 3307): the varbit goes from
  weeds to 3 and three weeds are in the inventory; uses three potato seeds
  on it ("You plant 3 potato seeds in the allotment.", varbit 6); `::grow`
  four times (varbit 7 to 10); then the grown patch's "Harvest" option: "You
  begin to harvest the allotment.", potatoes in the inventory and either "The
  allotment is now empty." with the varbit back at 3 or, when the rolled
  lives outlast the free slots, "You have run out of inventory space." with
  the crop still grown. Grown marigolds in
  the Falador flower patch (from the save) keep the disease roll from
  making the crop sick. A third player (`farmcure`, no flower protection)
  rakes the allotment and plants potatoes, sends `::diseasecrops` (whose
  own timer run grows the crop a stage; a crop at stage 0 cannot catch
  disease) and `::grow` once; "Inspect" reports "The patch is diseased and needs
  attending to before it dies.", plant cure gives "You treat the allotment
  with the plant cure." and "It is restored to health." with an empty vial
  back, and "Inspect" then reports the patch growing. No live check covers
  check-health, picking, chopping, the other tools, the other patch types or
  the refusals; the corpus does.

## Live world

- SeedlingGrowth and StumpGrowth are answered by `Farmed` too (run every
  tick, initial delay 1, save, parse, `TimerRegistry` resolve of
  "farming:seedling" and "farming:stump"). `getOrStartTimer` of either is
  `Live::with_seedlings` or `Live::with_stumps`. `items/seedlings.rs`
  registers SeedlingListener's two use-with lambdas in the class scan's
  order (super::everyday, `IntType.ITEM`) and answers SeedlingGrowth's
  containers: the inventory's first slot holding the seedling and
  `replace` with its listeners, the bank's `get`, `remove` and `add`.
  WoodcuttingListener's farmed tree (`items/woodcutting.rs`) binds
  `FarmingPatch.forObject` (the scenery definition's varbit),
  `getPatchFor`, the patch's current state and
  `getOrStartTimer<StumpGrowth>(player).addStump`. live_world `farming`
  ends with the seed part: `farmseed`'s saved SeedlingGrowth grows a
  watered oak seedling into an oak sapling in its inventory slot and a
  banked watered willow seedling into a willow sapling in the bank; an
  acorn used on a plant pot (with the trowel) sows an oak seedling ("You
  sow an acorn in the plantpot."), the seedling used on a watering can (8)
  waters it (the can is 7), and the save holds the seedling for five
  minutes. Then the stump part: `farmstump`'s saved oak stump on the
  Lumbridge tree patch (varbit 703 at 14) grows back into the oak (13),
  and the save holds no stump timer. No live scenario fells a farmed tree
  (the Lumbridge tree patch's location is not checked): the woodcutting
  services of that path are bound but only the gathering corpus covers
  their order.

- `Live::install_farming` builds `FarmingDefs` at boot: the patch scenery
  definitions by varbit (`FarmingPatch.nodeMap`), each farming varbit's
  varp, start bit and mask from the cache, and the patch objects' ids.
- The `CropGrowth` timer is answered by `Farmed`, which wraps the timers'
  `Context` (`timers::content::Natives`) in the world tick, at login
  (parse, `onRegister`) and at save (`save`). In the save context the
  varbits are read from the save's projected varps (`CoreData::varps`, the
  timer callbacks' state, `FarmState`): the file's `core_data.varp` is
  parsed into them before the timers, and `Player::publish` copies them
  over the canonical map after the parse, so a write must land there (an
  offline catch-up or a bin's restored state would otherwise be undone by
  the file's own varp). Each write also goes to the player's varp map, and
  the varp frames are queued (`TimerCall::Varp`). live_world's `farmload`
  save holds a stale varp for its patch to check this.
- `LocalTime.now().minute` is the clock's minute in UTC: the original's
  server zone is the host's, and the two agree for every zone whose offset
  is a whole number of hours.
- `items/farming.rs` installs UseWithPatchHandler's use-with lambda in the
  class scan's order (super::everyday), CropHarvester and
  InspectionHandler, HealthChecker, FruitAndBerryPicker and FruitTreeChopper
  on the scenery definitions' options (in the original's registration order), runs the pulses as STANDARD pulses of the player's
  pulse manager and the scripts as WEAK scripts of the ScriptProcessor.
  `familiarManager.familiar is GiantEntNPC` and `is WolpertingerNPC` read
  the summoned familiar's class (docs/summoning.md, "Three scenery
  classes"; the giant ent's doubled reward is not played by a live_world
  scenario: `RandomFunction.roll(2)` cannot be pinned there); the hatchet is
  `SkillingTool.getHatchet` of the gathering port; DigUpPatchDialogue is
  `items/dig.rs`'s native DialoguePlugin (67984003, registered when
  `scan.initializable` names it), opened with the patch once the spade's
  use has put the patch map back; `hasRequirement` is the live quest framework's.
- `FarmingPatch.forObjectID` reads the cache definition's varbit
  (`configFileId`).
- The command host binds `getOrStartTimer<CropGrowth>`, `getPatches`,
  `nextGrowth`, `diseaseMod` and `run` (`::grow`, `::diseasecrops`).
  The brewing vats stay refused by name.
- The `Compost` timer is answered by `Farmed` too (run, initial delay 1,
  save, parse, `TimerRegistry` resolve of "farming:compost").
  `getOrStartTimer<Compost>` in a bin handler is `Live::with_compost`: a
  timer the handler started is registered right after the handler, with
  the bins it made (registration has no other side effect: `onRegister`
  only keeps the player). `install_farming` adds the bins' varbits
  (740-743) to the layouts a save's parse writes through.
- `CompostBinOptionHandler.newInstance` sets its handler on "open",
  "close" and "take-tomato" of every child definition of 7836-7839 when
  `scan.initializable` names it (in the scan's order among the patch
  handlers); UseWithBinHandler's `onUseWith` is registered in the class
  scan's order (super::everyday) on 7836-7840. Bin pulses run as STANDARD
  pulses of the player's pulse manager next to the patch pulses
  (`items::farming::Task`).
- The tool leprechauns: `items/leprechaun.rs` defines
  ToolLeprechaunInterface's listeners (interface 125's open and close,
  its buttons; the side tab 126's buttons) when `scan.initializable` names
  the class, registers LeprechaunNoter's use-any-with on 3021, 8000, 4965
  and 2861, and sets ToolLeprechaunHandler on the NPC definitions'
  "exchange" and "teleport". The amount prompts are the live input
  dialogue (`Script::Leprechaun`); a text answer is the original's
  ClassCastException, which the live world logs as the input's type error.
  The store's varbits are set as saved, and are not in the save file (the
  pinned VarpManager.save writes nothing). The teleport is the Vinesweeper
  binding's (docs/vinesweeper.md). The three dialogues are bound by the content kit
  (`live/ported/tool_leprechaun_dialogue.rs` passes the teleport to that binding).
- live_world `farming` ends with the shed part: a crop noted on the
  Falador leprechaun, "Exchange" (option 3), deposits of a rake, buckets
  and a watering can, withdrawals of a bucket and the rake, the empty
  compost message, and a save without the store. The `toolleprechaun`
  dialogue scenario walks the greeting, "What tools can you store?" and
  "No thanks".
- `items/farmers.rs`: FarmerPayOptionHandler's two `on(IntType.NPC, ...)`
  are registered in the class scan's order (super::everyday) as generic NPC
  option listeners; FarmerPayOptionDialogue is a native DialogueFile of the
  player's interpreter (super::farming's `Farm` answers `Talk`: the file's
  lines and topics, the item definitions' notes, the quest repository's
  Jungle Potion stage, the appearance's gender). The full offer (the
  dialogue without quick pay) is reached from GardenerDialoguePlugin's "Would
  you look after my crops for me?" (docs/gardener-dialogue-plugin.md, live_world
  `gardenercrops`). live_world `farming` ends with the pay part:
  `farmpay` pays Elstan's "Pay (north-west)" (option 3) two buckets of
  compost for growing potatoes ("Yes" in "Pay 2 buckets of compost?"), is
  refused a second payment, and the save holds `patch-paidprot` true. Then
  the dig part: `farmdig` uses a spade on growing potatoes, answers "Yes"
  to "Are you sure you want to dig up this patch?", and the patch is
  cleared ("You have successfully cleared this patch for new crops.",
  varbit 708 back to 3). Then the sack part: `farmsack` uses "Fill"
  (option 1) on an empty sack with four potatoes (a sack of potatoes(4)),
  "Remove-one" (option 2) and "Empty" (option 3): the empty sack and the
  four potatoes back.
- `items/sacks.rs`: SackBasketOptionHandler's `newInstance` puts its
  object on the item definitions' option keys when `scan.initializable`
  names it; InteractPlugin's item option runs it (`handler_handle`), with
  the patch handlers' host (the canonical inventory, messages).

- `items/patch_zone.rs`: FarmingPatchZone's MapZone (`FarmingPatchZoneMapArea`,
  the three borders registered and configured at boot when
  `scan.contentInterfaces` names the class) calls `areaEnter` and
  `areaLeave` from the zone monitor; its `tick` runs first among the
  installed tick listeners (the scan's order). Githan is a new NPC 7122 at
  the player's tile, `init()`, one `moveStep()` (west, south, east, north:
  the first step a dumb path reaches), facing the player, and
  SpiritDialogue is a native DialogueFile opened with the NPC; its `end`
  poofs the NPC through the implings' poof pulse. Githan is made with
  `Live::npc_new_transient` (no start-up root): once the poof's `clear()`
  has dropped the repository's handle and the dialogue has let it go,
  `Live::reclaim_transient_npcs` removes the node, its rows and AI.
  `isArtificial` is false
  (every player here is a session's). The live_world `patchzone` scenario
  logs in a Farming level 1 player on the Falador allotment (region
  12083), waits the 500 ticks for Githan (the NPC is shown and the first
  line opens), continues, and sees the NPC gone. No live check covers the
  second visit at 1000 ticks, the level bound, the other two borders or
  leaving the zone; the corpus covers the zone's own members.

## Not ported

Everything of `content/global/skill/farming` outside the table above (the
gardeners' own dialogue, `content/global/dialogue/GardenerDialoguePlugin`, is a
content port: docs/gardener-dialogue-plugin.md). A patch's "Guide" option does what the live world
does for an option without a handler. The Vinesweeper teleport (the
leprechauns' "teleport" option and their "Can you take me to Winkin's
Farm?") is the Vinesweeper binding's (docs/vinesweeper.md). Teclyn
(2861) has the leprechaun options but no dialogue of these classes.
