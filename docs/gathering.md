# Gathering skills: tables, woodcutting, mining and fishing

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For gathering tables, tools, woodcutting, mining, fishing or the gathering
  binding (world/gathering), run `cargo test -p rs09-server --test all suite::gathering::`,
  `cargo xtask gathering-oracle --check` with Python/JDK 11 (it reproduces both
  corpora) and `python tools/port_gathering.py --check`; for binding.rs also
  run the skills, inventory, container_ownership, container_listeners and
  item_definitions suites. Preserve all 10,504 cases; the first 9,281 lines
  are the woodcutting/mining corpus byte for byte (the test pins their
  SHA-256), so new cases are appended, never inserted. Preserve the 362
  binding cases. Every outside call is a required service in the
  original order; never add defaults or perform one inside the library. Keep
  the four generators distinct (shared RANDOM, Math.random, thread-local,
  Collections.shuffle) and their draw counts; the pinned JDK 11 thread-local
  nextDouble can return its bound. The listener and the legacy pulse differ
  (sound draw order, adze roll, bark XP, felling identifiers, Varrock
  thresholds, essence shortcut, message channel): keep each as its source has
  it. The gem-rock table is shared state shuffled by every roll. Fishing:
  FishingListener and FishingPulse differ too (hasSpaceFor on the API versus
  the container, roll(20) after versus random(100) <= 5 before the catch,
  incrementAttribute versus get/set, rewardXP versus the three-argument
  addExperience, barehand rules, the debug line, skill tasks, Location
  identity). Keep rollFish's draw order (randomize(100) for the big net, one
  shared nextDouble per eligible fish, `<`), the stripy-feather question per
  lure fish, hasBait's short circuit, removeBait from the last bait, the
  repeated name lookups in the two dialogue texts, the pulse's first reward
  that only sets the delay, and the never-finishing barehand Pulse(1) whose
  random(1) is never one. Item names, the en-US default locale, the adapter
  world state, player direction as a step vector and the modelled per-tick
  driver are oracle inputs, not ports. binding::Host answers skill, inventory,
  equipment-slot and item-name requests from native player::skills,
  inventory::container and the definition registry with the pinned ContentAPI
  bodies; its corpus runs the unmodified sources over the original Skills,
  Container and Item. Do not answer any other service there: scripts/clocks,
  pulses, the listener registry, attributes, messages, scenery, inEquipment,
  bank/beast-of-burden containers and EquipmentContainer's own overrides
  remain required services, and removeItem removes one default-charge unit
  because the service carries only the id. Pickaxe repair
  and the FishingPulse option handlers are not ported; spot movement
  (FishingNPC and FishSpots: gathering/fishing_npc.rs, run live by
  world/live/fishing_spots.rs) and barbarian fishing
  (gathering/barbarian.rs, run live by world/live/items/barbarian.rs)
  are ported without a corpus, as are firemaking (world/firemaking.rs,
  run live by world/live/items/firemaking.rs for logs in the inventory
  and on the ground; docs/firemaking.md), bone burying (world/bone_burying.rs, run live
  by world/live/items/bones.rs: the "bury" option only, no altar and no
  BoneBuryEvent; docs/bone-burying.md), praying at altars
  (world/prayer_altar.rs, run live by world/live/items/altar.rs and
  replayed against the JVM corpus fixtures/prayer-altar from
  oracle/prayer-altar, the live binding is not; the chaos altar 61's
  "check" is installed, and Merlin's Crystal's stage 80 is refused live
  because that quest is not registered; docs/prayer-altar.md),
  fletching logs with a knife (world/fletching_logs.rs, run live by
  world/live/items/fletching.rs with the make-X skill dialogue;
  docs/fletching-logs.md), stringing bows and assembling arrows
  (world/fletching_assembly.rs, run live by
  world/live/items/fletching_assembly.rs; broad arrows are always refused
  because SlayerFlags is not ported; docs/fletching-assembly.md), bolts,
  darts, crossbow limbs, gem bolt tips and the mithril grapple
  (world/fletching_ammo.rs, run live by
  world/live/items/fletching_ammo.rs; broad bolts are always refused and
  darts need a save that already holds Tourist Trap complete;
  docs/fletching-ammo.md), ZogreFletchingListeners (world/fletching_zogre.rs,
  run live by world/live/items/fletching_zogre.rs: the comp ogre bow's
  equip gate and brutal arrows, the quest stage read through the quest
  framework; docs/fletching-ammo.md; the four
  fletching libraries are replayed against the JVM corpus
  fixtures/fletching from oracle/fletching, their live bindings are not),
  pickpocketing (world/thieving_pickpocket.rs, run live by
  world/live/items/pickpocket.rs; replayed against the JVM corpus
  fixtures/thieving from oracle/thieving, the live binding is not; the
  treasure trail manager is not ported; SkillcapePerks is docs/skillcapes.md;
  docs/thieving-pickpocket.md), the Dig Site workmen's "steal-from"
  (world/thieving_digsite.rs, run live by
  world/live/items/digsite_pickpocket.rs, same corpus; the rest of
  TheDigSiteListeners is not ported; live_world `digsite`), market stalls (world/thieving_stall.rs,
  run live by world/live/items/stalls.rs; replayed against the JVM
  corpus fixtures/thieving-stalls from oracle/thieving-stalls, the live
  binding is not; the Rellekka fur and fish stalls always refuse because
  no quest is ported; docs/thieving-stalls.md), thieving chests
  (world/thieving_chest.rs, run live by world/live/items/chests.rs;
  replayed against the JVM corpus fixtures/thieving-chests from
  oracle/thieving-chests, the live binding is not;
  docs/thieving-chests.md), doors
  (world/door_option.rs and world/doors.rs, run live by
  world/live/items/doors.rs with no JVM corpus of the binding; a door
  option the booted original gives to other content, fixtures/door-claims
  from oracle/door-claims embedded as world/door_claims.txt, is refused
  by name; docs/live-world-doors.md), lock-picked doors
  (world/thieving_door.rs, run live by world/live/items/pick_doors.rs;
  replayed against the JVM corpus fixtures/thieving-doors from
  oracle/thieving-doors, the live binding is not;
  docs/thieving-doors.md), herblore's herb cleaning and potion mixing
  (world/herblore.rs, run live by world/live/items/herblore.rs; replayed
  against the JVM corpus fixtures/herblore from oracle/herblore, the live
  binding is not; the potions that ask hasRequirement always refuse;
  docs/herblore.md), herblore's grinding, herb tar and barbarian mixes
  (world/herblore_tools.rs, run live by
  world/live/items/herblore_tools.rs through UseWithHandler's
  item-on-item pulse; replayed against the JVM corpus
  fixtures/herblore-tools from oracle/herblore-tools, the live binding is
  not; swamp toads' "remove-legs" too; docs/herblore-tools.md), crafting's
  gem cutting, limestone bricks, amulet stringing and silver stringing
  (world/crafting_tools.rs, run live by
  world/live/items/crafting_tools.rs; replayed against the JVM corpus
  fixtures/crafting-tools from oracle/crafting-tools, the live binding is
  not; docs/crafting-tools.md), crafting's battlestaves, glassblowing,
  molten glass and spiky vambraces (world/crafting_wares.rs, run live by
  world/live/items/crafting_wares.rs; replayed against the JVM corpus
  fixtures/crafting-wares from oracle/crafting-wares, the live binding is
  not; docs/crafting-wares.md), crafting's spinning and silver casting
  (world/crafting_stations.rs, run live by
  world/live/items/crafting_stations.rs; replayed against the JVM corpus
  fixtures/crafting-stations from oracle/crafting-stations, the live
  binding is not; docs/crafting-stations.md), crafting's jewellery
  casting (world/crafting_jewellery.rs, run live by
  world/live/items/crafting_jewellery.rs; replayed against the JVM corpus
  fixtures/crafting-jewellery from oracle/crafting-jewellery, the live
  binding is not; the Slayer ring is refused live except through its
  unguarded Make-X;
  docs/crafting-jewellery.md), crafting's leather with a needle
  (world/crafting_leather.rs, run live by
  world/live/items/crafting_leather.rs; replayed against the JVM corpus
  fixtures/crafting-leather from oracle/crafting-leather, the live binding
  is not; docs/crafting-leather.md), crafting's pottery
  (world/crafting_pottery.rs, run live by
  world/live/items/crafting_pottery.rs; replayed against the JVM corpus
  fixtures/crafting-pottery from oracle/crafting-pottery, the live binding
  is not; docs/crafting-pottery.md), crafting's weaving at a loom
  (world/crafting_weaving.rs, run live by
  world/live/items/crafting_weaving.rs; replayed against the JVM corpus
  fixtures/crafting-weaving from oracle/crafting-weaving, the live binding
  is not; docs/crafting-weaving.md), crafting's studded, snakeskin and
  yak-hide armour and tanning (world/crafting_armour.rs and
  world/crafting_tanning.rs, run live by world/live/items/crafting_armour.rs
  and world/live/items/crafting_tanning.rs; live_world `tanning` and
  `yakarmour`; replayed against the JVM corpus
  fixtures/crafting-armour from oracle/crafting-armour, the live binding
  is not; docs/crafting-armour.md), crafting's light sources and snelms
  (world/crafting_lights.rs, run live by
  world/live/items/crafting_lights.rs; replayed against the JVM corpus
  fixtures/crafting-lights from oracle/crafting-lights, the live binding
  is not; tanning (TanningProduct, TanningInterface) and yak armour are
  docs/crafting-armour.md, the tanners' dialogues are not ported;
  docs/crafting-lights.md), agility's Gnome Stronghold, Barbarian
  Outpost and Wilderness courses (world/agility.rs over world/force_movement.rs, run live by
  world/live/items/agility.rs with the players' ForceMove mask; replayed
  against the JVM corpus fixtures/agility from oracle/agility, the live
  binding is not; BarcrawlManager and the guard's dialogue are bound
  (docs/barcrawl.md); the stile and the grapples are ported (the stile starts falconry); the other
  courses are not ported;
  docs/agility.md) and Otto
  Godblessed's barbarian
  training conversation (dialogue_dsl/otto.rs, run live by
  world/live/items/otto.rs; its spear topic always rejects because no
  quest is registered, and the two books cannot be read); of the
  library the listeners are installed in a live world (the woodcutting
  pulse, WoodcuttingListener's, MiningListener's and FishingListener's
  scripts and ProspectListener: world/live/items/woodcutting.rs, mining.rs
  and fishing.rs, a binding without a corpus; MiningSkillPulse and
  FishingPulse are not installed; after touching it run the live_world `gather`
  scenario) and the examples' bronze-axe stand-in is
  unrelated.

## Overview

`world::gathering` ports, as a library, the pinned `SkillingTool`,
`WoodcuttingNode`, `MiningNode` and `SkillingResource` tables, the
`RandomFunction` methods they use, `WoodcuttingListener`,
`WoodcuttingSkillPulse`, `MiningListener`, `MiningSkillPulse`,
`ProspectListener`, and for fishing the `Fish`, `FishingOption` and
`FishingSpot` tables, `FishingListener` and the legacy `FishingPulse` with the
`SkillPulse` members it inherits (`fishing.rs`). `binding.rs` joins the
library to the native skills and item containers (see "Binding"). Of all
this the listeners run in the live world: `WoodcuttingSkillPulse`, started
by an axe used on a tree; `WoodcuttingListener`, `MiningListener` and
`FishingListener`, whose `defineInteraction` metadata is in the native
listener registry and whose handlers run as interaction scripts of the
player's ScriptProcessor; and `ProspectListener` with its message pulse
(`world/live/items/woodcutting.rs`, a `service::Context` written without a
corpus of its own, `world/live/items/mining.rs`,
`world/live/items/fishing.rs` and `world/live/scripts.rs`:
docs/live-world.md). `MiningSkillPulse` and `FishingPulse` are not
installed (no option of the pinned source's listeners starts them). The
controlled examples do not use the library: the bronze-axe stand-in under
`crates/server/examples/common/skilling.rs` is unchanged and is still not a
port. Fishing-spot movement (`FishingNPC` and the `FishSpots` table,
`gathering/fishing_npc.rs`) is ported without a JVM corpus (unit tests against
the source's control flow only) and runs in the live world
(`world/live/fishing_spots.rs`). Barbarian fishing (`fishing/barbfishing/`:
`SpotManager` and its `BarbFishingSpot` NPCs, `BarbFishInteractionListeners`,
`BarbFishingPulse`, `KnifeWithFish` and `FishCuttingPulse`,
`gathering/barbarian.rs`) is ported the same way, without a JVM corpus, and
runs in the live world (`world/live/items/barbarian.rs`); `SpotManager`
picks locations with Kotlin's `Collection.random()`, which this port takes
to be the thread-local generator, and nothing checks that against a JVM.
Otto Godblessed's conversation, which sets the barbarian training attributes
these bodies read, is `world/dialogue_dsl/otto.rs` ([dialogue DSLs](dialogue-dsl.md)).
**Not ported:** `PickaxeRepairPlugin` and the option handlers that start
`FishingPulse`.

## Shape

Every call the original bodies make into a system outside this slice is one
`service::Service` request, issued in the original order with the original
arguments, through `service::Context::call`. Scenery replacement, animation,
audio, messages and dialogue, the experience hand-off, containers, equipment,
item names, diaries, familiars, perks, timers, farming patches, bird nests,
firemaking data, projectiles, the script queue/clock helpers and the pulse
manager are all such requests. The library performs none of them and supplies
no defaults; a failing service stops the body with its completed prefix in
place. Deferred bodies (the one-chop branch reward, the farming-patch
reactivation, the prospect message) are typed `service::Task` values handed to
`Context::defer`. Service names exist for recording and comparison only.

The server's generators are services too, and each method draws from the same
one as the original: `RandomFunction.RANDOM` (`rng.shared`), `Math.random()`
(`rng.math`), `ThreadLocalRandom.current()` (`rng.threadLocal`, behind
`RandomFunction.randomDouble` and Kotlin's `Array.random()`), and the private
generator of `Collections.shuffle` (`rng.shuffle`). `random::ThreadLocalRandom`
is the JDK 11 algorithm for owners and tests. World inputs read from static
configuration are explicit: `Settings::max_players` and
`mining::State::gem_rock_gems`.

`tables.rs` holds the enum constructor arguments in declaration order and is
written by `tools/port_gathering.py` from the pinned sources; the constructor
switches are ported by hand in `nodes.rs`.

## Preserved behaviour

- `SkillingTool.checkTool` gates on the static level, then the weapon slot,
  then the inventory. The inferno adze replaces the best hatchet or pickaxe
  only when it passes that check and the *current* Firemaking level is at
  least 92. `getHarpoon` walks the butterfly-net constants against Fishing.
  `forId(13661)` is `INFERNO_ADZE`, the first of the two constants.
- Respawn duration divides by `MAX_PLAYERS / players` as doubles: an empty
  repository yields the minimum, and `0 / 0` yields zero.
- The woodcutting success roll is one thread-local draw compared with
  `getSkillSuccessChance`; the black axe halves both tier modifiers. In the
  listener Kotlin checks a null resource or tool where they are passed, before
  anything is read; the Java pulse fails only at `tool.ordinal()`, after the
  level reads and the draw.
- The pinned JDK 11 `ThreadLocalRandom.nextDouble(origin, bound)` computes
  `Math.nextAfter(bound, origin)` on rounding and discards it, so the bound can
  be returned. This is kept.
- The listener and the pulse differ and each keeps its own source: the sound
  index is drawn after (listener) or before (pulse) the local players are read;
  the adze burns on `roll(4)` versus `random(100) < 25`, with different
  experience and projectile plane; bark pays 82.5 or nothing versus 275.2 or
  the base amount; a full inventory is a message versus a dialogue; identifiers
  1, 2, 3, 4 and 6 always fall versus 1, 2, 3 and 6; only the listener reads
  `instachop`, queues the patch reactivation and starts the stump timer.
  Bark with amount zero is still added to the inventory with amount zero.
- Dramen and swaying trees reward once through a queued STRONG script and end.
- `MiningListener.checkReward` always succeeds for essence; the pulse has no
  such shortcut and re-reads the pickaxe between its two `Math.random()` draws.
  Varrock armour passes below 4, 3 and 2 in the listener and at or below 10 in
  the pulse. The Family Crest area exists only in the listener; the perfect
  gold location replacement only in the pulse.
- Gem rocks roll `MiningNode.gemRockGems`, a static list that every roll
  shuffles in place, with the `rand <= weight` comparison.
- Fishing. `FishingSpot.getOptionByName` lowers the used option with ROOT
  rules and takes the first matching option of the spot; a node that is not an
  NPC, an unknown spot and an unknown option each end with `clearScripts`.
  `rollFish` draws `randomize(100)` for the big net first (0, 50 and 90 are the
  oyster, casket and seaweed), reads the dynamic level once, adds the familiar
  boost with wrapping, skips fish above the unboosted level, asks for the
  stripy feather once per lure fish, and draws one shared `nextDouble` per
  remaining fish, compared with `<`. `hasBait` stops asking once a bait is
  held; `removeBait` tries the last bait first. The missing-tool text tests
  the tool name for "net" in any case at any UTF-16 offset and asks for the
  name a second time otherwise; the missing-bait text asks for the bait name
  twice and for the name of item 313.
- The fishing listener and the pulse differ and each keeps its own source: the
  listener checks space with `hasSpaceFor` and counts with
  `incrementAttribute` (twice on a doubled catch), rolls `roll(20)` for
  GREAT_AIM after the catch and the big fish with `roll(5000)` (10 in
  development mode, read on every catch), pays through `rewardXP`, and has
  barehand fishing (the unlock attribute, both level pairs, per-fish
  requirements, Strength experience, the Fremennik task for tuna). The pulse
  writes the tool check to `player.debug`, checks space on the container,
  rolls `random(100) <= 5` before the catch is added, reads and writes the
  counter attribute, pays with the three-argument `addExperience`, decreases
  skill tasks, and compares the spot `Location` by identity. Its first
  `reward` only changes the delay from 1 to 5.
- `FishingPulse.animate` hands a `Pulse(1)` that never finishes to the world
  pulser on every barehanded call; the body acts once, when its counter is
  five, and `RandomFunction.random(1)` there draws `nextInt(1)`, which is never
  one, so levels 70/50 and above always take the swordfish branch.
- `forId` keeps the first declared row for a repeated id in the two node enums
  and the last in `SkillingResource`; the four-argument `WoodcuttingNode`
  constructor leaves the reward amount at zero unless its switch sets it.
  The pinned rows have no repeated node or resource id and every farming row
  sets its amount, so these two rules are ported from the source but have no
  corpus evidence.

## Verification

`cargo xtask gathering-oracle` compiles the unmodified sources above, plus
`ChanceItem`, `WeightedChanceItem`, `DropFrequency`, `Pulse`, `Clocks`,
`IntType`, `StatAttributeKeys`, `EquipmentSlot`, the `Container` enum and
`Globals.kt`, with Kotlin 1.8.20 on JDK 11 against the pinned ConstLib 1.4.28
artifact (`oracle/bank/constants.lock.json`). Adapters live under
`oracle/gathering/adapters`. The fishing sources (`Fish.kt`, `FishingOption.kt`,
`FishingSpot.kt`, `FishingListener.kt`, `FishingPulse.kt`, `SkillPulse.java`,
`SkillTasks.java`, `Difficulty.java`) are compiled unmodified as well.
`fixtures/gathering/oracle.jsonl` holds **10,504 cases** and the source
hashes. The first 9,281 lines are the woodcutting/mining corpus as first
recorded, byte for byte (SHA-256 `45f37cb6…184570ff`, asserted by the test);
fishing is appended after them:

| Cases | Content |
| --- | --- |
| 88 / 391 / 481 / 36 | every `WoodcuttingNode`, `MiningNode`, `SkillingResource` and `SkillingTool` row, read from the real enum objects |
| 28 | `forId`/`isEmpty` over 1,649 keys (every id, every empty id, their neighbours, signed extremes) |
| 992 | respawn duration for each distinct range across population and cap boundaries |
| 315 | 17,878 `RandomFunction` calls: bounds, ranges, rolls, the success chance for levels -1 to 101 and extremes, thread-local doubles at unit boundaries, gem-table rolls |
| 2,952 | tool selection: every tool below, at and above its level, wielded, carried, both or in the wrong slot |
| 838 / 408 | woodcutting listener / pulse scenarios |
| 1,480 / 870 / 401 | mining listener / pulse / prospect scenarios |
| 31 / 17 / 11 + 1 | every `Fish`, `FishingOption` and `FishingSpot` row and the counts with `getAllIds`, read from the real enum objects |
| 5 | fishing lookups: `forId` over 205 keys, `forItem`, `forName`, `getSuccessChance` for every fish at eleven levels, `getOptionByName` for every spot and 19 spellings |
| 734 / 424 | fishing listener / pulse scenarios |

The scenarios are 19,809 operations with 339,468 recorded service calls, of
which fishing is 6,899 operations and 56,498 calls. The fishing scenarios
cover every spot id through each option it offers, every option catching
nothing and each of its fish by designed draws, the option and fish level
gates, requirement order and texts (tool and bait names in several cases and
scripts), the used-option spellings, non-NPC and unknown nodes, distance and
plane, the big fish with and without development mode, GREAT_AIM, the gloves,
barehand fishing around every threshold, foraging familiars, long runs until
the inventory fills or the bait runs out, the pulse members called directly
(null option, `checkFish` around each level pair, the submitted catch pulse)
and 163 injected service failures. The woodcutting and mining scenarios
cover every node row, requirement order and messages, level gates, success
draws exactly on the chance and one unit below it, designed draws for felling,
nests, bark, the adze, Varrock armour, the star bonus, the bonus gem and
jewellery, sandstone and granite sizes, essence, the clay bracelet, long runs
until the node is spent or the inventory fills, and 299 injected service
failures at successive positions of full passes.

## Binding

`binding::Host` is a `service::Context` over a player's native
`player::skills::Skills`, the inventory and equipment
`inventory::container::Container`s and the item definition registry. It
answers these requests from that state, with the pinned ContentAPI bodies
where the original goes through one, and hands every other request to the
owner's `required` context unchanged:

| Bound to | Requests |
| --- | --- |
| native skills | `skills.getLevel`, `skills.getStaticLevel`, `skills.addExperience2/3`, `api.getDynLevel`, `api.hasLevelDyn`, `api.rewardXP` |
| native inventory container | `inventory.freeSlots`, `inventory.contains`, `inventory.add`, `inventory.hasSpaceFor`, `api.freeSlots`, `api.inInventory`, `api.hasSpaceFor`, `api.addItemOrDrop`, `api.addItem` and `api.removeItem` for `INVENTORY` |
| native equipment slots (a base container of 14) | `equipment.get`, `equipment.getNew`, `api.getItemFromEquipment`, `api.addItem` and `api.removeItem` for `EQUIPMENT`, and the skills' own `containsItem` checks |
| native item definitions | `api.getItemName`, `itemDefinition.name`, `item.name` |

The callbacks the native skills and containers make themselves stay required
services of the owner: `player::skills::Context` (clock reads, packets,
level-up, XP plugins and events, appearance, combat level, news, XP log,
assist, brawling gloves, perk, tutorial flag) and
`inventory::container::Context` (listener `update`/`refresh`). A refused
`addItemOrDrop` asks the new required service `groundItemManager.create`.

**Still required services, not bound:** the script queue and clocks
(`finishedMoving`, `clockReady`, `delayClock`, `delayScript`, `keepRunning`,
`restartScript`, `clearScripts`, `queueScript`), the pulse manager and world
pulser, listener registration, attributes, messages and dialogue, animation,
audio, scenery, NPC and familiar state, perks, diaries, timers, farming,
generators, `api.inEquipment` (the original reads the item configuration's
equip slot), bank and beast-of-burden containers. The native `pulses`,
`scripts`, `interaction_listeners`, `action_locks` and `equipment`
(`EquipmentContainer` with its listener) modules are not joined: doing that
against the original needs `ScriptProcessor`, `PulseManager`, the listener
registry and `EquipmentContainer` in the same oracle, which this slice does
not have.

`fixtures/gathering/binding.jsonl` holds **362 cases** (8,794 operations,
30,285 recorded calls, 39 injected failures; 111 / 12 woodcutting listener /
pulse, 74 / 24 mining, 116 / 25 fishing). `oracle/gathering/binding.py`
compiles the same unmodified gathering sources against the complete unchanged
`Skills`, `Container`, `ContainerEvent`, `ContainerListener`, `ContainerType`,
`SortType`, `Item`, `Definition` and `BrawlingGloves`, verbatim selected
`ItemDefinition` and `Node` members, and the pinned texts of `inInventory`,
`hasLevelDyn`, `hasSpaceFor`, `freeSlots`, `addItem`, `addItemOrDrop`,
`removeItem`, `rewardXP`, `getDynLevel`, `getItemFromEquipment` and
`getItemName`. The native replay builds the same player from the case, runs
the ported bodies through `Host`, and compares after every operation all 24
dynamic and static levels and experience bits, lifepoints, prayer points,
gained experience and total level, every inventory and equipment slot (id,
amount, charge, in slot order), and the recorded calls: messages, the skills'
packets with the level and experience at send time, 86 level-ups, XP events
and plugins, the 200m news and the XP log, 644 listener updates with their
changed slots, and three ground-item hand-offs.

Limits of the binding evidence:

- Equipment is the base original `Container(14)`, not `EquipmentContainer`;
  the containers carry one recording `ContainerListener` each, not
  `InventoryListener`/`EquipmentListener`.
- No assist session and no brawling gloves exist in the corpus; the tutorial
  cap, level-ups across several levels, boosted levels and 200m are covered.
- `api.removeItem` carries only the item id, so the host removes one unit with
  the default charge. This equals the original for the single unstackable
  items the gathering sources remove; a stacked or charged equipment item
  would differ.
- `equipment.get`, `skills.addExperience2` (the same host arm as
  `api.rewardXP`) and `api.addItem` are bound but were not requested by any
  replayed body; the corpus is no evidence for them.
- No failure is injected on the two clock reads, which the native skills
  cannot fail.
- The script driver is still the modelled one, so "per tick" means per
  modelled tick.

`crates/server/tests/gathering.rs` replays both corpora. Recorded service
results are a tape: each native request must match the next recorded name and
arguments and receives the recorded result. Generator draws are not taken from
the tape; `JavaRandom` and `ThreadLocalRandom` run natively from the case seeds
and every draw is compared. Thread-local draws cannot be intercepted in the
JVM, so their position is checked through the seed recorded on each call.

```powershell
cargo test -p rs09-server --test all suite::gathering::
cargo xtask gathering-oracle --check --python PATH_TO_PYTHON --java-home PATH_TO_JDK11
python tools/port_gathering.py --check
```

## What this does not establish

- In the first corpus service results come from a simple declared world in
  the adapters (a slot model for the inventory, flat level arrays, a clock
  array). They are inputs. Only the binding corpus compares the original
  `Container` and `Skills.addExperience`; neither compares `SceneryBuilder`,
  `Animator`, dialogue, audio or event code, and no native binding to
  `scripts`, `pulses` or `interaction_listeners` exists yet.
- Fishing: the spot NPC, familiars, `Pathfinder`, `GameWorld`, skill tasks,
  the diary task and the gloves are recording adapters. `player.direction` is
  a declared step vector, not the `Direction` enum. `withinMaxnormDistance`
  and `transform(Direction)` are the pinned expressions compiled into an
  adapter `Location`. The `<` of the catch roll is not exercised at equality.
  `GameAttributes` strips "/save:" on reads; the adapters now do the same.
- Item names are declared inputs, not cache definitions. The default locale is
  pinned to en-US, where default-locale lowering equals ROOT lowering; other
  locales are the owner's `string.lowercaseDefault` service.
- The per-tick driver is modelled on `ScriptProcessor.processInteractScript`;
  it is not the original processor. Base `Pulse.update` is not driven: the
  pulse cases call `start`, `pulse` and `stop` directly.
- Generator replacement and seed access in the oracle use `Unsafe` on JDK
  internals. The mapping of Kotlin's default generator to the thread-local one
  holds for the pinned Kotlin 1.8.20 standard library on JDK 11.
- The gem-name capitalisation is verified for ASCII names only.
- The fixtures are 19.8 MB and 3.0 MB; most of the first is recorded tool
  lookups.

Remaining work: bind the script, clock, pulse, listener-registry, attribute,
scenery and `EquipmentContainer` services to their native modules and verify
that composition against the original processors; `api.inEquipment` over the
item configuration; pickaxe repair; a JVM corpus for fishing-spot movement
and barbarian fishing; the pulse's option handlers; `FruitTreeChopper` and other consumers of
`SkillingResource`; random events, diaries and familiars behind the services;
a live session. Nothing here marks a source file as replaced.
