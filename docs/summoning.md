# Summoning: creation at the obelisks, the beast of burden interface and the training room

## Rules for changes

- For pouch and scroll creation and the obelisk options
  (`world/summoning`: `creation.rs` and `data.rs`; the live binding
  `world/live/items/summoning.rs`), run `cargo test -p rs09-server --test all
  suite::summoning::`, `cargo xtask summoning-oracle --check` (JDK 11) and the
  live_world `summoning` scenario (`RS09_LIVE_SCENARIOS=summoning`); after
  touching the familiar side also the rules of docs/familiars.md. Preserve the
  2,119 cases (the first 1,904 unchanged from before the training room but
  for the registrations case; the 85 room cases next; the 69 pet cases of
  `pets.rs` next, the first 1,989 unchanged by them; the 61 incubator cases
  last). For `BurdenInterfacePlugin` (`world/summoning/burden.rs`, its
  live binding in `world/live/familiars.rs`) run the same, plus the live_world
  `familiar` scenario.
- Keep the quirks the corpus pins:
  - `CreatePulse` reads `RegionManager.getObject(2209, 5344, 0)` when it is
    made, at whichever obelisk the player stands: it animates that object
    (8509 on the first reward, 8510 after, and in `stop()`); a null object
    throws inside `reward` and again inside `stop`.
  - `checkRequirements` runs at `start()` and before every `pulse()`: it
    closes the interface first, then the static level, `amount == 0`, then
    each required item; the first reward only switches the delay to 4.
  - The reward loop makes up to `amount` (Infuse 1, 5, 10, All 28, X the
    prompt's value) and stops at the first missing item; `remove(Item...)`
    is tried for every item and a failed removal adds nothing.
  - `slot > 50 ? slot - 1 : slot`; the pouch interface's slots are
    `SummoningPouch.forSlot`, the scroll interface's `SummoningScroll.forId`
    (both the first constant of the slot); "List" (opcode 166) always looks
    the slot up as a pouch, on either interface, and reads the CS2 mapping
    1186 before the pouch (a null mapping or a missing pouch throws).
  - `DOOMSPHERE_SCROLL`'s item is -1; `ObeliskHandler.IDS` holds 28278, not
    28728 (the obelisk at [2323, 9629] takes no pouch); option names are
    compared as the original receives them ("infuse-pouch", "renew-points").
  - "renew-points" compares the dynamic and static levels with `==`: a
    boosted level is set back down.
- Bogrog (`world/summoning/bogrog.rs`, live `world/live/items/bogrog.rs`):
  run `suite::bogrog::`, `cargo xtask bogrog-oracle --check` (290 cases)
  and the live_world `bogrog` scenario. Keep `getValue`'s order (the id,
  then its `noteChange`, then the scroll's pouch with `isScroll` set
  whatever that lookup answers), `swap`'s clamp to the held amount
  (`remove` then `add` of `floor(value * amt)`, both run even for 0) and
  the dialogue's `npc.getId() > 8591` expression choice.
- `BurdenInterfacePlugin.handle`: no familiar or not a beast of burden
  answers false; 671 is the beast's container, every other component the
  inventory; the slot is read only inside the container's capacity; a null
  item answers true unless the button is 29 (then 155 is Withdraw-all and
  196/124/199/234 transfer a null item, 168 throws); 199 transfers the
  container's whole amount of the id; 234 (X) prompts and answers false, a
  text answer is a ClassCastException; any other opcode answers false.
- `SummoningTrainingRoom.handle` (`world/summoning/training_room.rs`): each
  `quest.getStage(player)` is its own `Host::quest_stage` call in the
  original's order (the `questVal` ternary reads it once at stage 0, three
  times otherwise), so the recorded reads match; "close" sets 1178 to 32989
  or `2048 + questVal`; "open" below 40 is locked, at 40 takes the key unless
  "has-key" is set (then saves `4096 + questVal`) and sets 1178 again
  unsaved; 28653's "climb-down" at stage 50 stops a running cutscene
  instead of climbing; "climb-down" and "climb" answer false away from
  2927, 3444 and 2209, 5349; the search reads `hasSpaceFor` before
  `containsItem` and adds the bones only when none are held. The stairs'
  `ActivityManager.start("fluffy cutscene")` and the ladder's
  `CutscenePlugin.stop` run the live FluffyCutscene (docs/wolf-whistle.md
  has its rules).
- Pets (`world/summoning/pets.rs`, FamiliarFeedPlugin and
  FamiliarItemOptionPlugin; live binding `world/live/familiars/pets.rs`):
  keep `FEED_FOODS` and `FEED_NPCS` the original's arrays in order (60 and
  173 ids); food on an NPC that is not a familiar is a ClassCastException,
  on a familiar that is not a pet false, on a pet `eat` then true;
  registration skips a pet whose baby definition is null but throws
  (NullPointerException) at a null grown or overgrown one after the
  earlier puts (the corpus's adapter answers null for listed ids; the
  original's `ItemDefinition.forId` never does, so the live host answers
  every definition present and a put on an id outside the map is lost on
  a fresh definition, as in the original); "drop" summons the item as a pet, "release" of 7771
  summons it, of anything else removes the item and only then says "Run
  along; I'm setting you free."; every option answers true. In the live
  world the item option handlers are installed but never reached for a
  pet: DropListener (an InteractionListener, run first) takes "drop", and
  no pet item has a "release" option in the cache (7771 has "Release",
  which is not "release"). After touching them run the summoning suite
  and oracle check and the live_world `familiar` scenario.
- The incubator (`world/summoning/incubator.rs`: IncubatorEgg,
  IncubatorTimer, IncubatorHandler; live binding
  `world/live/items/incubator.rs` and the `Farmed` timers context of
  `world/live/farming.rs`; live_world `incubator`): its 61 cases are the
  summoning corpus's last (2,119 in all; the first 2,058 unchanged). Run
  the summoning suite and oracle check, and the live_world `incubator` and
  `farming` scenarios after touching the timer context. Keep: the egg map's
  `HashMap<Int, ...>` order (bucket by bucket of the table, which grows past
  12 entries; a replaced region keeps its place) for `save`, `onRegister`
  and `run`; `registerEgg`'s `onRegister` (through `registerTimer`) before
  its own `setVarbit`, both saved; `ticksToSeconds(time * 100) * 1000` in
  `Int` arithmetic; `isDone` as `endTime < now`, read once per unfinished
  egg; the "hatched" message through `colorize` (the trailing `</col> `);
  `parse` keeping the eggs read before a failure, `toBoolean()` ignoring
  case, a missing or non-array `eggs` read as nothing; `isPlusN` ("an
  hatchling", "a h", an empty name throws); "take-egg" answering false
  without an egg and removing the egg (varbit 0) before `addItem`, whose
  refusal loses it; no Summoning level check (the eggs' levels are never
  read). The original's clock is `System.currentTimeMillis`, the corpus's
  an adapter object of that name in the incubator's package.
- The live world installs the classes the class scan names: the component
  plugin of 669 and 673, ObeliskHandler as `UseWithHandler` 28 on the seven
  ids, ObeliskOptionPlugin through `SceneryDefinition.setOptionHandler`, and
  decodes `CS2Mapping.forId(1186)` from the cache's archive 17 at boot.
  `SummoningPointsRechargeEvent` is dispatched; no hook of this world listens
  for it (the Fremennik diary's is not ported).
- For the combat familiar classes (`world/summoning/specials.rs`:
  `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`,
  `SpiritLarupiaNPC` and the six minotaurs of `MinotaurFamiliarNPC`; the
  live binding `world/live/familiars/specials.rs`), run `cargo test -p
  rs09-server --test all suite::familiar_specials::`, `cargo xtask
  familiar-specials-oracle --check` (JDK 11) and the live_world
  `familiarcombat` and `familiar` scenarios, plus the familiars rules of
  docs/familiars.md. Preserve the 373 combat cases (the first 373 lines). Keep each class's super
  call (ticks, pouch, cost, attack style, a beast's container size), its
  boosts in order, the `isPoisonImmune` (the snail, every minotaur) and
  `getCombatStyle` (MELEE for the steel and adamant minotaurs only)
  overrides; the order of every call in each `specialMove`; Howl's
  instanceof NPC test before the walk radius (> 20 refuses) and the
  cutscene branch before `canAttack`; `(Entity) special.getNode()` of a
  plain node is a cast failure; Slime Spray's pulse delay `2 +
  floor(distance * 0.5)` read after the projectile, `setNextAttack(4)` and
  its own hit pulse (randomize(8) only when accurate, MAGIC, graphic 1387);
  `bullRush` draws `random(maxHit)` for the hit and, except bronze and rune,
  `random(10) < 6` for the stun pulse; the arctic bear's projectile speed
  25; the jelly and larupia drain the target's static level minus 3 / 1.
- The skilling familiar classes share that module and corpus
  (`AlbinoRatNPC`, `GraniteCrabNPC`, `GraniteLobsterNPC`, `IbisNPC`,
  `MagpieNPC`, `EvilTurnipNPC`, `SpiritKyattNPC`); also run the live_world
  `familiarskill` scenario. The corpus has 665 cases: the 373 combat cases
  first and unchanged, the 292 skilling cases after them. Keep: a forager's
  items and `getRandom` (11; the magpie 14, the turnip 20); the kyatt's
  prototype id 7366 (its `getIds` starts with 7365); each
  `handlePassiveAction`'s chance draw before the item draw (the crab
  `random(4) == 1` and 5.5 Fishing experience only for cod and pike, the
  lobster `random(40) == 1` and a tenth of the fish's experience, the ibis
  `random(15) < 4` and `Forager.produceItem()`); the ibis's `produceItem`
  override (10 Fishing experience for a swordfish it produced, also when
  `Forager`'s tick produced it: `familiars::Host::produced`); the crab's and
  the magpie's `visualizeSpecialMove` overrides (the magpie raises Thieving
  by 2 there, not in its special; `familiars::Host::visualize_override`);
  Fish Rain's pulse drawing `random(2), random(2)` for the tile before
  `RegionManager.getObject` and the fish draw only for a free tile; the
  rat's lock and visualize only after a successful production.
- The other familiar classes (`world/summoning/specials/other.rs`, the
  same corpus; live_world `familiarclasses`): the corpus has 1,638 cases,
  the first 665 unchanged and the 719 cases of these classes after them,
  then the 254 cases of `specials/support.rs` (live_world
  `familiarsupport`; keep the leech's 24-skill loop reading the static
  level again for the amount and the maximum, `random(1, 5)` before its
  self-hit; the unicorn's `(Player)` cast of the node (an NPC or plain node
  throws ClassCastException, none NullPointerException) and its 7660/1298
  owner visualize; the Tz-Kih's loop reading index `i` while the list
  holds at least `i` entities, so a list of exactly one throws
  IndexOutOfBoundsException after its first target; the smoke devil
  removing only the first occurrence of itself and of its owner and
  calling `canCombatSpecial(e, false)`).
  Then the 408 cases of `specials/combat.rs` (2,046 in all; live_world
  `familiarvoid`): keep the locust's loop over the target's inventory
  stopping at its first item (an item with no `Consumables` entry throws
  NullPointerException); the scorpion's special answering false after it
  charges (the scroll is kept) and its `adjustPlayerBattle` reading
  `isCharged()` (with its message) before the weapon, so a null weapon
  throws only when charged, and comparing `new Item(id + 6).getName()`
  with `startsWith`; the chinchompa removing the first occurrence of the
  owner then of itself from `getLocalEntities(owner, 6)`, its pulse
  dismissing it after the hits, and `onAttack` casting at `random(20) ==
  10`; the forge regent's `instanceof Player` refusal before
  `canCombatSpecial`, then free slots, then the empty-handed refusal, and
  its `random(2)` draw repeated while it picks an empty slot;
  `callToArms` locking the owner with `lock()`, its pulse visualizing at
  the first run and unlocking, teleporting to 2659, 2658 and visualizing at
  the third; the shifter's `(int) (static Hitpoints * 0.10)` compared with
  the lifepoints; the spinner's `healDelay` (0 at construction) read
  against `GameWorld.getTicks()`, reread for the new delay.
  Then the 171 cases of `specials/drops.rs` (2,217 in all; live_world
  `familiardrops`): keep the spider's `eggDelay` field initializer (its
  `getTicks()` runs for the class scan's prototype and again for each
  instance, after the super call), its tick drawing `random(25)` only once
  the delay has passed, `createEggs` drawing `random(8)` tries and each
  `getEggLocation` drawing the coin flip before each offset (`-random(2)`
  on 1) and refusing the owner's tile, a tile `isTeleportPermitted`
  refuses and a tile with an object; the macaw's `specialDelay` refusal
  (message, false) before its `random(15)` herb, its pulse dropping the
  herb on the macaw's tile five ticks later and its `getRandom` of 40; the
  fruit bat reading the owner's "fruit-bat" attribute (false while it is
  above the ticks), its three draws (the third `random(10)` only when the
  good draw failed), `animate(8321, 3)`, `lock(4)`, and its pulse
  shuffling the eight tiles with `Collections.shuffle`'s own
  `java.util.Random` (the oracle seeds it from the case's `shuffleSeed`;
  the native replay ports the JDK's loop) before the papaya, then each
  `rollWeightedChanceTable(FRUIT_FALL)` drawing `random(17)` before its
  own shuffle and a tile only for a fruit that is not the empty entry (a
  ninth tile throws IndexOutOfBoundsException). The live world draws the
  shuffles from the world's random.
  Then the 132 cases of `specials/items.rs` (2,349 in all; live_world
  `familiaritems`): the four item classes take the 662 packet's
  inventory item as the special's node and item (`items::Node::Item`,
  `specials::special_move_on_item`; live, the framework's special carries
  it as its item with no entity node). Keep the cobra's and pyre lord's
  `(Item) special.getNode()` (an entity throws ClassCastException, null
  NullPointerException at the first read) and the yak's and bunyip's
  `special.getItem()` (null for an entity node: NullPointerException);
  `Container.replace(product, slot)` in the egg's own slot; the yak's
  winter storage scroll answering false without a message, the BANKABLE
  refusal, a noted item removing one of the noted id and banking one of
  `getNoteChange()`, `addItem(BANK)` before `removeItem(INVENTORY)`, the
  bank removal and `PlayerMonitor.log` when the inventory removal fails,
  and every banked or failed attempt answering true; the bunyip's
  `Consumables.getConsumableById(id + 2)` (raw shrimps 317 give 319,
  anchovies: the original's arithmetic, not the cooked fish), a missing
  entry throwing before the Cooking check, `CookableItems.forId` read
  again for the message, `getHealthEffectValue` read twice when positive
  and a manual hit of the value otherwise, its `lastHeal` set in the
  constructor (the prototype's too) and its `tick()` heal of 2 with
  graphics 1507 (delay 1) after `super.tick()` when `lastHeal` is below
  the ticks (live: after the familiar's NPC tick, whichever way it
  returned); the pyre lord's `lock(1)`, its animation 8081, the owner's
  1463 and `JewelleryCrafting.open`.
  Then the 73 cases of `specials/kotlin.rs` (2,422 in all; live_world
  `familiarkotlin`): the two Kotlin classes, compiled by the pinned Kotlin
  1.8.20 compiler (the oracle's `core.api` adapter is Kotlin,
  `ContentAPI.kt`, so the Java classes call it as `ContentAPIKt` and the
  Kotlin classes as top-level functions). Keep the titan's `isAllowed`
  refusal of anything but 1436 and 7936 before `BurdenBeast`'s; its four
  amounts read in order (inventory rune, pure, beast rune, pure), the
  "no essence" refusal on a zero total, one `bank.hasSpaceFor(rune,
  pure)` of the totals, then each `removeItem` of the inventory amount
  (even 0) followed by `addItem(BANK)` only when it answered true, then
  the beast's `container.remove` likewise, and the message of the totals
  whatever was banked (true); the titan's visualize (owner 7660/1316, then
  itself 7694/1457). The graahk's `special.target` cast (a plain node or
  an inventory item throws ClassCastException, null answers false) before
  `canCombatSpecial`, then `combatPulse.attack`; its `getText` drawing
  `random(2)` each time (the construct reads it once).
  Then the 58 cases of `specials/plugins.rs` (2,480 in all; live_world
  `familiaruse`): the giant ent's and the bunyip's `configureFamiliar`
  use-with handlers, each added with `UseWithHandler.addHandler` on the
  first id only (6800, 6813; the anonymous handler's `newInstance` never
  runs, and `configureFamiliar` runs once per id, so the key holds the
  handler twice). Keep the ent's `lock(1)` and `random(9) < 4` (earth
  rune, else nature) before the removal of the used item, the rune added
  and the message only when it was removed (`getName().toLowerCase()`
  after "a"); the bunyip's `Fish.forItem` (a non-fish throws), the
  consumable of id + 2 (a missing entry throws, a null consumable answers
  true before the lock), `lock(1)`, `random(1, getHealthEffectValue)`
  before the removal, then animation 2779, `Projectile.create(player,
  bunyip, 1435)` (heights 40/36, delay 41, speed `46 + distance * 5`),
  the water runes and the message. Neither checks whose familiar it is;
  every call answers true.
  Then the 34 cases of the option handlers (2,514 in all; live_world
  `familiaroptions`): `DesertWyrmNPC`'s "burrow", `UnicornStallionNPC`'s
  "cure", `SmokeDevilNPC`'s "flames" and `VoidTorcherNPC`'s "strike".
  Keep where each goes: the wyrm's, unicorn's and torcher's through
  `ClassScanner.definePlugin` (its `newInstance` puts the handler under
  `"option:<name>"` into both of the class's NPC definitions), the smoke
  devil's through `NPCDefinition.setOptionHandler("flames")` (every NPC
  with that option; `newInstance` never runs). Keep the burrow's
  `getClosestRock(player)` before the owner check (the four cardinal lines
  up to 6 tiles out, the player's own tile read four times, objects named
  exactly "Rocks"; of those the first with the highest `MiningNode`
  ordinal below `SILVER_ORE_0` and above 0, so `COPPER_ORE_0` and silver
  and above are never mined), then `isOwner` (the manager's "This is not
  your familiar." for a player with another familiar), the familiar's
  movement lock (true, silently), the no-rocks message, `player.lock(9)`,
  `familiar.lock(8)`, the visualize 7800/1412 and `Pulse(1, player,
  familiar)`: invisible at its fourth run, `call()` and the rock's ore on
  the ground at the familiar for the player at its eighth. The cure reads
  the owner's Magic level (`< 2`: "You don't have enough summoning points
  left"), then `isPoisoned`, the sound 4372, the visualize 8267/1356,
  `curePoison` and `updateLevel(SUMMONING, -2, 0)`. Flames and strike do
  nothing past `isOwner` (the original's `// TODO:`). Every call answers
  true.
  Then the 58 cases of the firemake handlers (2,572 in all; live_world
  `familiaroptions`): `ForgeRegentFiremake` and `PyreLordFiremake` (one
  body). Keep that `newInstance` loops over `getIds()`, which in the inner
  class is the familiar class's (`UseWithHandler` has none), so the
  handler goes on both NPC ids of its class, and each `configureFamiliar`
  call (one per id) adds a new handler object to both keys: a refusal
  (answering false) is said once per handler and then "Nothing
  interesting happens.". Keep `Log.forId` and the animation's
  `getDurationTicks` before `isOwner`; the refusal "You can't light a
  fire here." on an object under the familiar or in a "bank" zone;
  `familiar.lock(ticks)`, the animation 8085, then only when the log left
  the inventory the log on the ground under the familiar for the player
  and `Pulse(ticks, player, familiar)`: nothing once that ground item is
  gone, else the fire object made at the familiar's tile, `moveStep`, the
  ground item destroyed, Firemaking experience of the log's + 10,
  `faceLocation` of the fire seen from the familiar's tile, the fire
  added for the log's life with its ashes, and the Seers' Village diary
  task (1, 9) when the player stands in region 10806.
  Then the 147 cases of `specials/handlers.rs` (2,719 in all; live_world
  `familiarhandlers`): `DreadfowlNPC`, `IronTitanNPC` and `SteelTitanNPC`
  with their own swing handlers (the driver's "canswing" and "swing" ops
  call the handler `setCombatHandler` kept). Keep the dreadfowl's Farming
  +1 and STYLE_CAST; its special's `(Entity)` cast, `canAttack`, the
  owner's `isAttacking` and `inCombat` ("Your familiar can only attack
  when you're in combat."), then `specialMove = true` and
  `combatPulse.attack(target)` when its next attack is after the ticks or
  the magic handler's `canSwing` answers NO_INTERACT, else the visualize
  5387 (HIGH)/1523, `Projectile.magic(1318, 40, 36, 51, 10)`,
  `setNextAttack(4)` and `Pulse(2 + floor(distance * 0.5))`: a magic
  accuracy roll and `randomize(3)`, the owner as the hit's source. Its
  handler (one object for every dreadfowl) answers the magic handler's
  `canSwing` while the flag is set, and its `swing` runs the special's
  body on the victim (no scroll) and answers -1 then, otherwise draws
  `randomize(10) == 0` into the flag before the melee swing. The titans'
  special: "Your familiar is already charging its attack." (false) while
  charged, else the flag and the visualize 8183 with 1450 (iron) or 1449
  (steel); each titan's own `MultiSwingHandler` swing, then while charged
  2 (iron) or 3 (steel) more states on the victim, each its own
  `isAccurateImpact` (the handler's type), `calculateHit(1.0)` as the
  maximum, `random(max)` (the iron titan sets the estimate twice) and the
  current attack's style, as the swing state's targets after itself, and
  the flag cleared.
  Keep: each class's super call (a beast's container size, a forager's
  items; `AbyssalParasiteNPC` and `StrangerPlantNPC` take the default
  STYLE_DEFENSIVE); the boosts (lava titan Mining and Firemaking +10,
  golem Mining +7, wolpertinger Hunter +5, desert wyrm Mining +1);
  `getText` (kalphite, golem, honey badger); the owner-only
  `visualizeSpecialMove` overrides (7660 with 1296, 1295, 1310, 1306,
  1399); the lurker's and parasite's `isAllowed` refusal before
  `BurdenBeast`'s (`familiars::Host::allowed_override`); the honey badger's
  own `isCharged` message; the specials that answer false (the kalphite's
  is commented out in the original; the stranger plant answers false after
  its hit, so no scroll is used); the geyser titan reading
  `getBonuses()` once per index 5..10 and the visualize before the null
  target throws; the elemental titans passing `(int)(1.125 * level)` as
  the update amount (not a difference) and healing past the maximum
  (`healNoRestrictions`); `petrifyingGaze` submitting its pulse with a
  null target (the pulse throws), the Saratrice draining 3 prayer points
  in place of a level. `SpiritPengatriceNPC` is not `@Initializable` (the
  cockatrice class of 6883 is the one installed).

## Overview

| Original | Native |
| --- | --- |
| `SummoningCreator` (`open`, `configure`, `create`, `list`, `CreatePulse`, `SummoningNode`) | `creation` (`open`, `configure`, `create`, `list`, `CreatePulse`, `SummoningNode`) |
| `SummoningCreationPlugin.handle`, `getItemAmount`, the Infuse-X lambda | `creation::handle`, `item_amount`, `input` |
| `SummoningCreationPlugin.ObeliskHandler` | `creation::obelisk_use`, `OBELISKS`, `OBELISK_ITEMS` |
| `ObeliskOptionPlugin.handle` | `creation::obelisk_option` |
| `SummoningPouch` (slot, pouch, level, create experience, items; `forSlot`, `get`) and `SummoningScroll` (`forId`, `forItemId`, `forPouch`) | `data` (the familiar members of `SummoningPouch.get` stay in `live/familiars/pouches.rs`) |
| `familiar/BurdenInterfacePlugin` (665 and 671) | `burden::handle`, `burden::input` |
| `CS2Mapping.load` | `live::items::summoning::decode_cs2` (no corpus) |
| `SummoningTrainingRoom` (`newInstance`'s seven handler keys, `handle`) | `training_room::OPTIONS`, `training_room::handle` (`FluffyCutscene`: `fluffy`, docs/wolf-whistle.md) |
| `familiar/FamiliarFeedPlugin` (`newInstance`, `handle`) | `pets::FEED_FOODS`, `pets::FEED_NPCS`, `pets::feed` |
| `familiar/FamiliarItemOptionPlugin` (`newInstance`, `handle`) | `pets::register_item_options`, `pets::item_option` |
| `pet/IncubatorEgg`, `pet/IncubatorTimer` (`parse`, `save`, `onRegister`, `run`, the companion), `pet/IncubatorHandler` | `incubator::Egg`, `incubator::Incubator`, `incubator::{egg_for, register_egg, remove_egg, varbit_for_region}`, `incubator::{inspect, take_egg, egg_on_incubator}` |
| `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`, `SpiritLarupiaNPC`, `MinotaurFamiliarNPC` (constructors, `getIds`, overrides, `specialMove`, the pulses they submit) | `specials::Class` (`construction`, `special_move`, `pulse`) |

Every outside call is a `creation::Host` method: interfaces, run scripts,
access masks, messages, the Summoning levels, the inventory, experience,
locks, the animator and graphics, audio, `RegionManager.getObject`, the
scenery animation, the recharge event, the CS2 mapping, examine texts, the
amount prompt and the pulse manager.

## Oracle

`cargo xtask summoning-oracle --check` (oracle/summoning, JDK 11) compiles
SummoningCreator, SummoningCreationPlugin, ObeliskOptionPlugin,
SummoningPouch, SummoningScroll, BurdenInterfacePlugin, SummoningTrainingRoom, InputType, Event, Pulse, SkillPulse,
NodeUsageEvent, Plugin and Initializable unchanged over recording adapters
(the scope string in fixtures/summoning/provenance.json lists them). The
fixture holds 2,058 cases: the registrations (with the training room's
seven handler keys) and both enums constant by
constant with every slot lookup and `SummoningScroll.forPouch` of every
pouch; renew and infuse over levels; every opcode
on both interfaces around the slots; every pouch and scroll made, below its
level, short of one item and with nothing; the amounts against what is held;
Infuse-X and Transform-X with numbers and strings; the missing or other
object at 2209, 5344; the world changing under a running pulse; and "List"
over a mapping, a missing key, a null mapping and a null map; and
BurdenInterfacePlugin with no familiar, a plain one and a beast of burden,
every opcode on 665, 671 and others with buttons 0, 28 and 29 around the
slots, and Store-X / Withdraw-X with numbers and strings (the familiar,
the containers and BurdenBeast's `transfer` and `withdrawAll` are
adapters; world/familiars' own corpus covers those); and 85 training room
cases: the trapdoor opened, closed, reopened and climbed at every stage band
with and without the key or "has-key", the climbs away from their tiles and
an unknown option, the stairs, the ladder down and the body at every band
with and without a familiar, the pouch and scroll, and a running cutscene,
the cutscene's start answering false, and the search with the bones held,
one bone, no space and already searched. The cutscene classes are compiled
over adapters (ActivityManager records `activityStart`, a cutscene's `stop`
`cutsceneStop`, ClimbActionHandler `climbLadder` and `climb`) and never run.
The last 69 cases are the pets: FamiliarItemOptionPlugin's registration
with every definition present and with a missing baby (1555, 12522) or
grown (1561) definition and a missing 7771, food (a cat's, a dog's, coins,
-1) on a pet, a familiar and another NPC, and "drop", "release", "Release"
and "examine" on kittens, cats, 7771, 7772, a puppy and coins, held and
not, and a release of a stack of two. FamiliarFeedPlugin,
FamiliarItemOptionPlugin and Pets are compiled unchanged (Pet and
SystemLogger only observed): `ItemDefinition.forId` answers null for the
case's missing definitions and records `getHandlers().put`, and
FamiliarManager's `eat` and `summon` are recorded (world/familiars' corpus
covers them).
`tests/summoning.rs` replays every operation's result, failure class and
recorded calls.

## The live world

`rs09-server --world` binds the library (`world/live/items/summoning.rs`, no
corpus of its own): "Infuse-pouch" and "Renew-points" on every obelisk whose
definition has them (`SceneryPlugin::Obelisk`, walk true, no destination
override), the buttons of 669 and 673 (`buttons.rs`), the Infuse-X prompt
(`Script::Summoning`, `talk.rs`), ObeliskHandler (handler 28, the
two-argument MovementPulse), CreatePulse on the player's pulse manager with
`setDelay(4)` copied to the pulse object and `stop()` also when the manager
stops it, the obelisk animation as an AnimateObjectUpdateFlag on the chunk of
the object at 2209, 5344 (the shared `Live::flag_scenery_animation`), and
`InterfaceManager.close()` inside an amount prompt's handler removing the
`runscript` attribute (the interface context's `remove_runscript`, which this
world did not answer before). The live_world `summoning` scenario renews
points, infuses two spirit wolf pouches with Infuse-5, transforms one into
ten howl scrolls with a pouch used on the obelisk, and is refused by Infuse-X
without the items and by the thorny snail's level. With Wolf Whistle done in
its save it then summons from the made pouches through the familiar port
(docs/familiars.md): the thorny snail pouch is refused by its level ("You need
a Summoning level of 13 to summon this familiar."), the made spirit wolf
pouch summons NPC 6829 and spends one point (10 to 9), and Renew-points
refills it.

The training room is live (`SceneryPlugin::TrainingRoom`, installed by
`install_training_room` on the seven per-id keys of the definitions; the
trapdoor at 2927, 3444 is object 4039, whose varp 1178 child is 28675 or
28676): the quest stage is the save's Wolf Whistle stage, the climbs are the
global handlers' `climbLadder` and `climb`. `ActivityManager.start("fluffy
cutscene")` (the stairs at stages 10 and 50) starts FluffyCutscene through
the activity framework installed live (docs/wolf-whistle.md, played by the
live_world `wolfwhistleplay` scenario); its "in-cutscene" makes the ladder's
`stop` reachable. The live_world `summoning` scenario's training room part:
at stage 10 the trapdoor is locked; at
stage 40 "Open" takes the key and sets 1178 to 4101, "Climb-down" reaches the
obelisk cellar at 2209, 5348, the cellar ladder climbs back to 2926, 3444 and
"Close" sets 1178 to 2053. Pikkupstix and the quest are docs/wolf-whistle.md.

Charm drops are not part of this area: the drop tables' charm sections
(`NPCDropTable` charm drops, 183 of the 444 tables in `drop_tables.json`) are
ported and live with the drop tables (docs/drop-tables.md) and NPC death
(docs/npc-death.md).

The beast of burden interface is live (`world/live/familiars.rs`): "Store"
and "Withdraw" on a beast of burden run `BurdenBeast.openInterface` (671 with
its close event, the 665 store tab, the keyed `generateItems` of both grids,
the container refresh), `BurdenInterfacePlugin` is the component plugin of
665 and 671 with its X prompt, and `isAllowed` reads the item definitions
(value, tradeable, `BANKABLE`, the name). `SummoningScroll.forPouch` answers
the familiar framework, so a special move's checks (special points, the
scroll held, the distance) run; the familiar classes' `specialMove` bodies
are still refused by name. The live_world `familiar` scenario stores a log
and 40 coins (Store-1, Store-X) in a thorny snail, withdraws them (Withdraw-1,
Withdraw-all), is refused the tab's special move without a scroll and
dismisses the snail with the interface open.

## Combat familiar special moves

`world/summoning/specials.rs` ports eleven combat familiar classes: their
constructor arguments and boosts, `getIds`, the `isPoisonImmune` and
`getCombatStyle` overrides, the `specialMove` bodies (Howl, Slime Spray,
the arctic bear's Arctic Blast, the jelly's Dissolve, the larupia's Rending
and the minotaurs' Bull Rush) and the pulses they submit (the howled NPC
running three tiles away along `Direction.getLogicalDirection`, the
snail's magic hit, the minotaurs' stun). The framework members the bodies
call (`canCombatSpecial`, `canAttack`, `sendFamiliarHit`,
`visualizeSpecialMove`, `projectile`) are `world::familiars`' and reached
through `specials::Host`.

Oracle: `cargo xtask familiar-specials-oracle --check`
(oracle/familiar-specials, JDK 11, `-XX:hashCode=2`) compiles the six
class files, `FamiliarSpecial`, `SkillBonus`, `Pulse`, `Plugin` and
`Initializable` unchanged over recording adapters (the Skills ids,
WeaponInterface's styles and `getLogicalDirection` spliced verbatim;
`Familiar` and `BurdenBeast` are adapters recording the super call and the
framework members). 373 cases: each class constructed with both ids; the
special refused, against a player, a plain node and null; against an NPC on
seven tiles around the familiar with accurate and inaccurate impacts; five
draw sequences (the minotaurs' hit and stun draws); two specials in a row;
four target levels; and for the wolf the walk radius 0/20/21/100, the
cutscene with NPC 6990 or another, with and without the wolf dialogue and
`canAttack`, and `canAttack` false on every tile. After each special the
submitted pulses run in order (a pulse with none submitted is the driver's
index failure). `tests/familiar_specials.rs` replays every operation's
value, failure class and recorded calls.

The live world (`world/live/familiars/specials.rs`) installs the eleven
classes from the class scan (`MinotaurFamiliarNPC.newInstance` defines its
six in order) and answers `specialMove` with them. Joined with it:

- the familiar combat rules: the live combat sees a familiar's NPC as
  `Kind::Familiar` (the zones as `EntityKind::Familiar`); a familiar
  victim answers `Familiar.isAttackable` (the owner's "betray" message, the
  Wilderness and multicombat checks for a player attacker, then
  `NPC.isAttackable`); a familiar attacker's `continueAttack` is
  `Familiar.continueAttack` (through the zones' `continueAttack`); its swing
  handler is `Familiar.getSwingHandler`. The framework's `combat_attack`,
  `setNextAttack`, the combat pulse's style, `SkullManager.isWilderness`,
  `NPC.isAttackable` and `NPC.getSwingHandler` are answered, so a combat
  familiar assists its owner in a multicombat zone (`Familiar.handleTickActions`).
  A familiar killed in combat finishes its death with `Familiar.finalizeDeath`
  (`dismiss()`: the owner's manager, the summoning tab and varps, a beast of
  burden's drop; no drop table and no respawn), dispatched in
  `subclasses::npc_finalize_death` before the NPC classes.
- the special move packet: a scroll used on an NPC or player from 662
  (`executeSpecialMove(new FamiliarSpecial(target, iface, child, item))`);
  the tab's special button passes the owner.
- `sendFamiliarHit`'s pulse and the classes' pulses run on the world pulser
  (`Submitted::Familiar`); `Entity.faceTemporary(entity, reset, ticks)`
  faces `reset` afterwards (`Submitted::FaceTo`); BattleState,
  `isAccurateImpact` of the style's swing handler, `handleImpact`,
  `Projectile.magic`/`ranged` (speed by distance, or `setSpeed`), the stun
  (`ContentAPI.stun`), `Pathfinder.find(...).walk`, `RandomFunction.random`,
  `random(a, b)` and `randomize`, and the owner's special visualization.

## Skilling familiars: forager production, passives, boosts

The same module ports seven skilling familiar classes: the foragers
`AlbinoRatNPC` (Cheese Feast: four cheese into its container, then a lock
of the owner), `GraniteCrabNPC` (Fishing +1; Stony Shell: Defence +4),
`GraniteLobsterNPC` (Fishing +4; Crushing Claw, a ranged hit of up to 14),
`IbisNPC` (Fishing +3; Fish Rain: two fish on free tiles around the owner
after three ticks), `MagpieNPC` (Thieving +3; Thieving Fingers: Thieving +2
from its `visualizeSpecialMove`) and `EvilTurnipNPC` (Evil Flames, a magic
hit of up to 10 that drains a Magic level), and `SpiritKyattNPC` (Hunter +5;
Ambush: `isOwnerAttackable`, then `call`). A forager's `handlePassiveAction`
(the crab's, lobster's and ibis's fish) runs from the fishing listener and
pulse; `Forager.handleFamiliarTick` (world::familiars) produces one of its
items every 100 to 440 ticks with a chance of 4 in `getRandom`.

The corpus is the familiar-specials one (cases 373 to 664): each class
constructed with each id; `getRandom`; `visualizeSpecialMove`;
`Forager.produceItem()` with five draws and both production answers; the
passive with every chance and item draw (out-of-range items included);
the special for every production, `isOwnerAttackable` and
`canCombatSpecial` answer, against a player, a plain node and null and on
seven tiles; two specials in a row; Fish Rain's pulse with four object
layouts and four draw sequences, and with too few draws. `Forager` is an
adapter keeping `produceItem()`, `handlePassiveAction` and `getRandom` as
the original's text; its `produceItem(item)` records and answers from the
case (world/familiars' corpus covers its body). The `Fish` and `Gems`
constants are spliced from the pinned `Fish.kt` and `Gems.java`.

Live (`world/live/familiars.rs`, `familiars/specials.rs`,
`items/woodcutting.rs`): the seven classes are installed from the class
scan; a forager is constructed as `Shape::Forager` (a container of 30);
`Container.hasSpaceFor` and `getRandom` are answered, so the forager tick
produces; the boosts are on the objects (`FamiliarManager.getBoost`, which
fishing, woodcutting and mining read). The gathering host answers
FishingListener's forager services: `player.direction`, `Pathfinder.find`
and `path.walk` (the forager steps ahead of the player) and
`forager.handlePassiveAction`. The live_world `familiarskill` scenario
(Draynor's net fishing spot, Summoning 99, every special from the tab's
special button): the rat's Cheese Feast and the tab's withdraw-all of the
four cheese; the crab's Stony Shell (Defence 1 to 5) and net fishing with
the crab out until shrimps are caught (the crab's passive runs at every
roll; what it produces is random and only logged); the magpie's Thieving
Fingers (Thieving 1 to 3); the ibis's Fish Rain (fish on the ground around
the player). No live check covers the lobster, the turnip or the kyatt.

The live_world `familiarboosts` scenario checks two things the brief asked
for. A Hunter boost (arctic bear +7, spirit larupia +5) does not let a
Hunter 22 player lay a box trap (level 27): the original's Hunter never
reads `FamiliarManager.getBoost` (only the mining, woodcutting and fishing
success rolls do) and checks the static level, so the scenario pins the
refusal ("You need a Hunter level of at least 27 ...") with each familiar
out. Then a granite crab is summoned at Draynor's net fishing spot and the
player nets until the forager tick says "Your familar has produced an
item." (dropping the catch when the inventory fills); the tab's
withdraw-all moves the produced item (raw cod, raw pike, seaweed or an oyster)
into the inventory.

The live_world `familiarcombat` scenario (Lumbridge chicken pen, Summoning
54, Wolf Whistle done): the wolf's Howl on a chicken uses a howl scroll
and the chicken runs; Howl from the tab's
special button (the owner as the node) is refused; the snail's Slime Spray
out of combat is refused ("Your familiar cannot fight whilst you are not in
combat.") without using a scroll; after the player attacks a chicken, Slime
Spray uses a scroll. Then (Summoning 54) the abyssal parasite's Abyssal
Drain and the spirit saratrice's Petrifying Gaze each use a scroll on a
chicken in combat, and the world keeps running. The scrolls' experience is
not checked there (the base save has not finished the tutorial, so Skills
caps it).

## Other familiar classes

`world/summoning/specials/other.rs` ports 32 more classes (live from the
class scan; `CockatriceFamiliarNPC.newInstance` defines its seven in
order):

- beasts of burden: `AbyssalLurkerNPC` (Abyssal Stealth: Agility and
  Thieving +4; holds only unnoted essence), `AbyssalParasiteNPC` (Abyssal
  Drain: a hit of up to 7 and 1 to 3 prayer points), `BullAntNPC`
  (Unburden: run energy, refused at 100), `SpiritTerrorbirdNPC` (Tireless
  Run: Agility +2 and run energy), `WarTortoiseNPC` (Testudo: Defence +9),
  `SpiritKalphiteNPC` (its special answers false, as in the original);
- specials that answer false: `KaramthulhuOverlordNPC`, `LavaTitanNPC`,
  `PrayingMantisNPC`, `SpiritDagannothNPC`, `SwampTitanNPC`,
  `TalonBeastNPC`, `GiantEntNPC` (a forager of oak logs);
- owner boosts: `ObsidianGolemNPC` (Strength +9), `WolpertingerNPC`
  (Magic +7), `FireTitanNPC`, `IceTitanNPC`, `MossTitanNPC`
  (`ElementalTitanNPC`: Defence by an eighth, up to 8 lifepoints past the
  maximum);
- combat: `BarkerToadNPC`, `GeyserTitanNPC`, `HoneyBadgerNPC` (charge),
  `VampireBatNPC` (a manual hit, sometimes healing the owner),
  `SpiritMosquitoNPC` (an attack), `DesertWyrmNPC` (a forager without
  items), `StrangerPlantNPC` (poison; a forager of strange fruit) and the
  seven cockatrices (`petrifyingGaze` and its one-tick pulse, which the
  live world runs on the familiar object of its NPC).

The new `specials::Host` services (levels, lifepoints, prayer points, run
energy, `random(a, b)`, the attack animation, bonuses, the combat pulse's
`attack`, `applyPoison`, `manualHit`, the `charged` field) are answered by
the live combat libraries in `familiars/specials.rs`. An NPC's
`Skills.decrementPrayerPoints` (Abyssal Drain or the saratrice's gaze on a
monster) is skipped by name: NPC prayer points are not kept in the NPC rows
and nothing reads them (as the spell host does). The corpus drives
each class with `getText`, `visualizeSpecialMove`, `isCharged`,
`isAllowed` (the burdens), the special against every target kind and
answer, the draws, bonus arrays, run energy and lifepoint states the
bodies read, and the pulses. The adapters that only let `DesertWyrmNPC`'s
and `GiantEntNPC`'s `configureFamiliar` bodies compile (`OptionHandler`,
`UseWithHandler`, `NPCDefinition`, `FarmingPatch`, ...) are
never run there (the ent's use-with handler and the wyrm's "burrow" are
driven since, see "Two use-with handlers" and "Option handlers");
`GiantEntNPC.modifyFarmingReward` is the farming port's
(`farming::actions::giant_ent_reward`, docs/farming.md).

The live_world `familiarclasses` scenario (Draynor, Summoning 99) uses
the tab's special button: Testudo (Defence +9), Volcanic Strength
(Strength +9), Tireless Run (Agility +2), Titan's Constitution
(lifepoints +8), Abyssal Stealth (Thieving +4; Agility capped at its
static level plus 4), each using a scroll, and the lurker's "Store" refusing a log. The combat specials of
these classes have no live check (from the tab their node is the owner).

## Pets: feeding and the item options

`pets::feed` is FamiliarFeedPlugin's handle (UseWithHandler 29 on the 60
foods and 173 pet NPCs in the live world, `use_handler_handle` in
`live/items/milking.rs`): the NPC's familiar is looked up through the
familiar manager (`UsedWith`), and a pet eats through
`familiars::manager::Manager::eat` ("Your pet happily eats the ..." or
"Nothing interesting happens."). `pets::register_item_options` and
`pets::item_option` are FamiliarItemOptionPlugin: the live world puts its
"drop" and "release" handlers on the pets' item definitions at boot, and
`handler_handle` in `live/items.rs` dispatches them, though no pet item
reaches them (see the rules). Growing, hunger, running away, dropping a
pet (DropListener) and picking it up are world/familiars (`pet`,
`manager`) and were live already.

The live_world `familiar` scenario uses bones on the dropped kitten
("Nothing interesting happens.", the bones kept) and raw shrimps (eaten,
"Your pet happily eats the Raw shrimps."). The Falador diary task of an
ibis summoned on Port Sarim's jetty (`SummonFamiliarPlugin`) is bound
too, with no live check.

## The incubator

`incubator` ports `IncubatorEgg` (the eleven eggs: egg, level, incubation
time, product), `IncubatorTimer` (`PersistTimer(500, "incubation")`, first
run 50 ticks after registration; its `incubatingEggs` map is
[`Incubator`], kept on the timer as `Timer::content`) and
`IncubatorHandler` ("inspect" and "take-egg" on 28550, 28352 and 28359,
and the eleven eggs used on them). An egg used on an incubator is taken
from the inventory and registered for the player's region (`registerEgg`:
the end time is the clock plus `ticksToSeconds(time * 100) * 1000`, 30 or
60 minutes; the region's varbit, Taverley 4277 or Yanille 4221, is set to
1 and saved; any other region's is -1). The timer's run finishes each egg
past its end time with "Your <product> egg has finished hatching." (red)
and stops when it holds no egg; "take-egg" hands the product over.

Corpus: the summoning one (cases 2,058 to 2,118): the tables and the
registrations; each egg's whole life in Taverley; Yanille, a region with
no varbit and every incubator id; no egg held, too many, an item that is
not an egg; three incubators at once with a refused `addItem`; the
article of eight names (and a null and an empty one); the companion over
seventeen regions (the map's order across a resize, replacement in place,
removal), an NPC's run and `onRegister`; `parse` of saved rows, numbers,
the boolean's spellings, repeated regions and every failure; `isDone`'s
boundary. The adapters are the timer base classes without a manager (one
timer slot for the player), the recorded `InteractionListener`, the clock
(a `System` object in the incubator's package), the location, item names,
`freeSlots`, `addItem`, `removeItem` (the original's body) and a recorded
`setVarbit`.

Live (`world/live/items/incubator.rs`): `IncubatorHandler` is installed
from the class scan (the scenery listeners and the use-with pair); its
handlers take the running timer's eggs out of the timer for the call and
register a timer `registerEgg` starts in place (its `onRegister` runs
then). The timer runs beside the engine timers through
`world/live/farming.rs`'s `Farmed` context (resolved by its identifier
when a save is parsed, saved with the other timers); while a save is
parsed its `onRegister` writes the varbit into the save's projected varps
(the farming varbit layouts carry 4277 and 4221; the varp itself is in
the file, so it stays saved). The cache's map places only one incubator:
28352 at 2581, 3079 in Yanille (a varbit wrapper: 28336, no options, at 0;
28359, "Take-egg" and "Inspect", at 1). The live_world `incubator` scenario
there: a penguin egg used on it (varbit 1), "Inspect" and "Take-egg"
answered, the logout save's row and end time; a save whose egg is due:
the parse sets the varbit, the first run says it hatched, "Inspect" says
so, and "Take-egg" hands over the baby penguin. The second player starts
west of the incubator (2580, 3079, where the egg's use walks the first):
an option clicked from 2581, 3081 stops the walk at 2578, 3081 without
arriving, which is not investigated here (the walk, not the incubator).

## Four support classes

`world/summoning/specials/support.rs` ports `BloatedLeechNPC` (Blood
Drain: `curePoison`, `removeTimer(owner, "disease")`, every drained skill
raised by a fifth of its static level up to it, then a manual hit of
`random(1, 5)` on the owner), `UnicornStallionNPC` (Healing Aura on the
player node: a heal of 15% of the maximum lifepoints; owner visualize
7660/1298), `SpiritTzKihNPC` (Fireball Assault: up to two hits of 7 on
the local entities within 8 of the owner) and `SmokeDevilNPC` (Dust
Cloud: a manual hit of `random(6)` on every entity within 1 of it that
`canCombatSpecial(e, false)` allows). The new `specials::Host` services
are `cure_poison` and `remove_timer` (the live timer manager),
`local_entities` (the special attacks' `RegionManager.getLocalEntities`)
and `can_combat_special_quiet` (`world::familiars`). The unicorn's "cure"
and the smoke devil's "flames" `configureFamiliar` plugins: "Option
handlers". The live_world `familiarsupport` scenario (tutorial
complete, since `handleImpact` misses every hit on a player who has not
finished it): Blood Drain raises Attack 2 to 4 and hits the owner, Healing
Aura heals 3 of 20, Dust Cloud out of combat is refused with the
owner-attackable message, and Fireball Assault with only the owner and
the familiar around keeps its scroll.

## Eight combat classes

`world/summoning/specials/combat.rs` ports `RavenousLocustNPC` (Famine),
`SpiritScorpionNPC` (Venom Shot and its `adjustPlayerBattle`),
`GiantChinchompaNPC` (Explode, its pulse and `onAttack`),
`ForgeRegentNPC` (Inferno) and the four classes `VoidFamiliarNPC`
defines (`VoidRavagerNPC`, a forager of five ores with Mining +1,
`VoidShifterNPC` with its `adjustPlayerBattle`, `VoidSpinnerNPC` with its
`handleFamiliarTick`, `VoidTorcherNPC`; all four cast `callToArms`). The
new `specials::Host` services: `send_chat`, `execute_special_move` and
`dismiss` (world::familiars), `set_charged`, `lock_indefinitely` and
`unlock` (the action locks), `set_teleport_location`, `ticks`, the class
int fields (`field`/`set_field`, kept on the familiar object), the
player's inventory and equipment (`inventory`, `inventory_remove`,
`inventory_add`, `free_slots`, `equipment`, `equipment_remove`),
`consumable` (the live `Consumables` table) and `item_name`; a
`Projectile.create` projectile kind; `specials::familiar_tick`,
`adjust_player_battle` and `on_attack` are joined to the framework's
`familiar_tick` and `adjust_player_battle` and to the live `onAttack`
(`live/subclasses.rs`). A familiar pulse that answers false is kept and
runs again (`live/combat.rs`; Call to Arms counts to three). Inferno's
weapon or shield goes from the equipment to the inventory as the same
object: `equipment_remove` removes the equipped item with its own charge
and the following `inventory_add` of it keeps that charge (a dragonfire
shield is not recharged to 1000). The forge
regent's `configureFamiliar` plugin (logs on it): "Firemake handlers";
the void torcher's "strike": "Option handlers". The live_world `familiarvoid` scenario: Venom Shot keeps its
scroll and a second cast says the scorpion is already charging, Explode
out of combat is refused, and the void spinner's Call to Arms uses its
scroll and teleports the owner to 2659, 2658.

## Three dropping classes

`world/summoning/specials/drops.rs` ports `SpiritSpiderNPC` (Egg Spawn
and its `handleFamiliarTick`), `MacawNPC` (a forager of the fifteen grimy
herbs, `getRandom` 40; Herbcall and its pulse) and `FruitBatNPC` (a
forager of eight fruits; Fruitfall and its pulse). The new
`specials::Host` services: `positioned_graphic`
(`PacketDispatch.sendPositionedGraphic`), `teleport_permitted`,
`animate_delayed` (`Entity.animate(animation, delay)`: a world pulse of
that delay on the entity, `FamiliarPulse::Animate`, then the animation with
delay 0; Fruitfall's 8321 follows 8320 three ticks later), the owner's int attributes (`attribute_int`,
`set_attribute_int`) and `shuffle_draw` (one draw of
`Collections.shuffle`'s generator); `specials::constructed` runs a class's
field initializers when the live world constructs it. `MacawDialogue` ("Interact": chat, `RemoteViewer`,
withdraw) is docs/summoning-dialogues.md. The live_world
`familiardrops` scenario: Herbcall uses a scroll and drops a herb, a
second cast within the minute is refused with the original's message and
keeps the scroll; Fruitfall uses a scroll and a second cast within five
ticks keeps it, and the bat's masks carry 8320 then 8321, each with
delay 0; Egg Spawn uses a scroll.

## Four item classes

`world/summoning/specials/items.rs` ports `SpiritCobraNPC` (Ophidian
Incubation: the seven cockatrice-family eggs become their familiar eggs
in place), `PackYakNPC` (a beast of burden of 30, "Baroo!"; Winter
Storage: one of the item to the bank), `BunyipNPC` (poison immune;
Swallow Whole: a raw fish eaten as the consumable of its id + 2; its
`tick()` heals the owner by 2 every 25 ticks) and `PyreLordNPC`
(Firemaking +3; Immense Heat: a gold bar opens the jewellery interface).
The pack yak and the bunyip have the owner-only `visualizeSpecialMove`
(7660 with 1316). The special move packet (662 on an inventory item,
`live/items/component_use.rs`) now passes the item; the new
`specials::Host` services are `inventory_replace`, `bankable`,
`unnoted`, `note_change`, `bank_add` and `container_remove` (the live
ContentAPI's `addItem`/`removeItem`), `dupe_alert` (the server log),
`close_dialogue`, `cooked_consumable` and `health_effect` (the live
`Consumables` table, `Live::consumable_health_value`), `cook_level`
(`world::cooking`) and `open_jewellery` (`Live::jewellery_open`);
`specials::ticked` is joined after the familiar's NPC tick
(`familiar_npc_tick`). The pyre lord's `configureFamiliar` plugin:
"Firemake handlers" (the bunyip's: "Two use-with handlers").

The live_world `familiaritems` scenario (Summoning 99, lifepoints 5):
the cobra refuses a log and turns the penguin egg into the pengatrice egg
in its slot; the pack yak banks a log; the bunyip refuses a log, swallows
raw shrimps (a scroll used, lifepoints up) and then heals 2 from its
tick; the pyre lord refuses a log and opens the jewellery interface
(446) for a gold bar. Each special uses its scroll.

## Two Kotlin classes

`world/summoning/specials/kotlin.rs` ports `AbyssalTitanNPC` (a beast of
burden of 7 holding unnoted essence only; Essence Shipment sends the
rune and pure essence of the inventory and of the beast to the bank) and
`SpiritGraahkNPC` (Hunter +5; Goad sets the graahk on the target;
"Howl!" or "Rowr!"). The new `specials::Host` services are
`inventory_amount` (ContentAPI's `amountInInventory`), `burden_amount`
and `burden_remove` (the beast's container) and `bank_has_space`
(`player.getBank().hasSpaceFor(items...)`, the bank in use);
`container_remove` now removes any amount (`new Item(id, amount)`).
`specials::text` takes the host (the graahk draws its text from the
world's random) and `special_move_on_item` runs both classes (neither
reads the item: the titan ships as from the tab's button, the graahk's
cast fails). The graahk's "Interact" (`SpiritGraahkOptionPlugin` and
`SpiritGraahkDialogue`) is ported in docs/summoning-dialogues.md.
The live_world `familiarkotlin` scenario (by Lumbridge's chickens):
Essence Shipment banks 5 rune and 3 pure essence with the original's
message and uses a scroll, a second cast is refused ("You have no
essence to send to the bank.") and keeps it; Goad from the tab's button
(the owner as the target) keeps its scroll, Goad on a chicken the owner
attacks uses one.

## Two use-with handlers

`world/summoning/specials/plugins.rs` ports the `configureFamiliar`
use-with handlers of `GiantEntNPC` (pure essence on the giant ent: an
earth or a nature rune) and `BunyipNPC` (a raw fish on the bunyip: water
runes). The live world adds them where the class's `configure` runs (one
handler object per id, as the original's `configureFamiliar` does), as
use-with handler 34 (`live/familiars/specials.rs`, `familiar_use_with`;
the player is the event's, the familiar the NPC's). The live_world
`familiaruse` scenario: pure essence on a summoned giant ent becomes an
earth or nature rune with the original's message, raw shrimps on a
summoned bunyip become water runes.

## Firemake handlers

`world/summoning/specials/plugins.rs` ports `ForgeRegentNPC`'s and
`PyreLordNPC`'s `configureFamiliar` use-with handlers
(`ForgeRegentFiremake`, `PyreLordFiremake`): a log used on the familiar
is dropped under it and lit after the animation's duration. The live
world adds them as use-with handler 34 on the class's two NPC ids (each
`configure` call adding one handler object to both keys, as the
original). The new `specials::Host` services are `animation_ticks`,
`in_zone` (the zone monitor), `move_step` (`Live::entity_move_step`,
shared with firemaking), `face_location`, `ground_item_kept`,
`ground_active` and `ground_destroy` (the log's ground item, kept by token
in `FamiliarWorld::kept_grounds`: a finished firemake pulse releases its
token whether or not it destroyed the log, so a log picked up before the
fire is not kept; a pulse stopped before its run, its player or familiar
gone, leaves its entry until the next `ground_item_kept`, which forgets
every token whose ground item is no longer active; a forgotten token
answers `ground_active` false), `add_fire` (`Live::firemaking_add_fire`, shared with
firemaking: the fire and its ashes) and `finish_diary`. The live_world
`familiaroptions` scenario: a log on the forge regent and oak logs on the
pyre lord (summoned away from the first fire) are lit, a fire 2732
appears and Firemaking experience rises by 50 and 70.

## Option handlers

`world/summoning/specials/plugins.rs` also ports the `configureFamiliar`
option handlers of `DesertWyrmNPC` ("Burrow", option 3: the wyrm digs
into the best rock on the owner's cardinal lines and comes back with its
ore on the ground), `UnicornStallionNPC` ("Cure", option 5: the owner's
poison cured for 2 summoning points), `SmokeDevilNPC` ("Flames") and
`VoidTorcherNPC` ("Strike"), the last two doing nothing past the owner
check as in the original. The live world installs them where the class's
`configure` runs: the per-id ones as content NPC handlers in the NPC
definitions (`Live::put_content_npc_handler`), the smoke devil's as the
global "flames" handler (`Live::set_content_npc_option_handler`); the
legacy arrival's deferred call reaches `familiar_option`
(`live/familiars/specials.rs`). The new `specials::Host` services are
`is_owner` (`FamiliarManager.isOwner`, `world::familiars`),
`movement_locked`, `is_poisoned` (the live timers), `set_invisible` and
`scenery_at` (`RegionManager.getObject` with the definition's name); the
burrow's pulse is `SpecialPulse::Burrow` (its `call()` runs on the
familiar object). The oracle compiles `MiningNode` unchanged. The
live_world `familiaroptions` scenario (Lumbridge swamp mine, a saved
poison): the unicorn's Cure takes 2 summoning points and a second Cure
says "You are not poisoned."; the wyrm's Burrow leaves tin ore on the
ground; the smoke devil's Flames does nothing (no "Nothing interesting
happens.").

## Three classes with their own swing handler

`world/summoning/specials/handlers.rs` ports `DreadfowlNPC` (Dreadfowl
Strike) and `IronTitanNPC` and `SteelTitanNPC` (Iron Within, Steel of
Legends: the next swing hits 3 or 4 times), each setting its own combat
handler. The live world makes the handler where the class is constructed
(`live/familiars/handlers.rs`): the dreadfowl's one `MeleeSwingHandler`
subclass slot (made with the first dreadfowl) with its `canSwing` and
`swing` as overriding members, and each titan's `MultiSwingHandler`
(`world::dragonfire::multi::new` over the class's attacks: the iron
titan's melee 8183, the steel titan's ranged and magic 8190 with
`Projectile.create(null, null, 1445, 60, 36, 41, 46)` and melee 8183)
with the titan's `swing` in place of the base one; `Familiar.swing_handler`
answers it. The overriding members run on a `SpecialHost` of the
attacking familiar whose `handler` is the slot (the `super` calls:
`combat_pulse::handler::base_can_swing`, the base instance's swing,
`multi::swing`, the handler's `isAccurateImpact`, `calculateHit` and
current attack's style). The new `specials::Host` services are
`is_attacking`, `in_combat` (the owner's "combat-time"),
`next_attack_tick`, `magic_can_swing`, `super_can_swing`, `super_swing`,
`handler_accurate_impact`, `handler_calculate_hit`,
`handler_current_style`, `set_maximum_hit`, `set_style` and
`set_targets` (the swing state's targets, itself first); the strike's
pulse is `SpecialPulse::Dreadfowl`. The live_world `familiarhandlers`
scenario (Al Kharid's palace, multiway, against the warriors): Iron
Within takes a scroll, a second press while charged is refused with the
original's message and keeps it, and once the titan has swung at the
owner's warrior the charge is spent and Iron Within takes a scroll
again; Dreadfowl Strike out of combat is refused ("Your familiar can only
attack when you're in combat.", no scroll) and in combat takes a scroll.

## Three scenery classes

`world/summoning/specials/scenery.rs` ports `BeaverNPC` (a forager of
logs; Multichop on a tree whose name is one of `TREE_NAMES`, within 5
tiles of the beaver: it walks beside the tree, both are locked and the
chop runs for eleven ticks, a log or plank of `ITEMS` one time in three
from the fourth tick and one at the eleventh unless one came; its
`startFollowing` does nothing meanwhile, the `multiChop` class field),
`CompostMoundNPC` (a forager of seeds, poison immune; Generate Compost on
an empty "Compost Bin" fills the owner's bin with fifteen potatoes, or
pineapples one time in ten, and closes it) and `HydraNPC` (Regrowth on a
farming patch regrows the owner's tree stump). A familiar special's node
may now be a scene object: `NodeKind::Scenery` (`world::familiars` and
`specials`), whose `(Entity)` cast fails as any other non-entity's does;
`live/items/component_use.rs` passes a scene object or a ground item as
its canonical node (a ground item is the special's item too). The
compost mound's `configureFamiliar` adds `CompostBucketPlugin` (an empty
bucket on the mound, 6871 and 6872: the owner's bucket becomes a bucket
of compost and the mound takes a 2 hit from its owner) through `plugins`'
use-with handlers, then registers `CompostMoundDialogue` (the "Interact"
dialogue: Chat, Withdraw (the forager's interface) and Farming boost,
`1 + static * 0.02` levels unless already boosted) unless 6872 has a
dialogue; `live/familiars/compost.rs` is that native DialoguePlugin, and
the familiar "interact" option opens a dialogue the interpreter holds for
the familiar's id (the dialogues of docs/summoning-dialogues.md are
registered too; an id without a registered dialogue is still refused by
name). The farming reads are `Live::familiar_patch`,
`familiar_regrow`, `familiar_bin` and `familiar_bin_fill`
(`live/items/farming.rs`), and `familiarManager.familiar is GiantEntNPC`
/ `is WolpertingerNPC` now read the summoned familiar's class, so
`GiantEntNPC.modifyFarmingReward` (`farming::actions::giant_ent_reward`)
runs on a harvest or pick with a giant ent. The corpus drives the three
classes' specials against every target kind, the beaver's pulses and
`startFollowing`, the bucket handler directly and through
`configureFamiliar`, the dialogue's every stage, and every earlier
class's special on a scenery target. The live_world `familiarscenery`
scenario: a beaver's Multichop on the Lumbridge tree patch is refused
with the original's two messages and keeps its scroll; the hydra's
Regrowth on the patch's saved oak stump regrows the oak (its varbit and
the save); the beaver's Multichop on the tree east of Lumbridge castle
chops a log into the inventory; the compost mound's Generate Compost on
the Falador bin is refused ("This scroll can only be used on an empty
compost bin.", the scroll kept) as in the original, whose
`object.getName().equals("Compost Bin")` no compost bin of the cache
passes (the fill and close are played by the corpus only); an empty
bucket on the mound becomes a bucket of compost and the mound takes a 2
hit, and
"Interact"'s Farming boost raises Farming 40 to 41.

## Bogrog's pouch swap

`BogrogPlugin` (Gu'Tanoth's Bogrog, 4472: the "swap" option, `openSwap` and
the inner `BogrogDialogue`) and `BogrogPouchSwapper` (the item select's
callback: Value, Swap 1/5/10/X; a pouch's value is its shards times 0.7
rounded up, a scroll's that divided by 20; a noted pouch is valued as the
pouch) are `world/summoning/bogrog.rs`, checked against the unchanged
sources by the `bogrog` corpus (290 cases, 2,118 operations;
`cargo xtask bogrog-oracle --check`, `suite::bogrog::`).

Live (`world/live/items/bogrog.rs`): `newInstance` runs at boot when the
class scan names the plugin ("option:swap" on 4472 as a content NPC
handler; BogrogDialogue registered as a native DialoguePlugin under 4472,
so Talk-to opens it with the NPC). `sendItemSelect` is
`Live::send_item_select` (`world/live/global.rs`): the item select (12)
opened as the single tab (its `onOpen` pulse runs), `runcs2(150, ...)`,
the interface settings, and "itemselect-callback" set to a
`LiveObject::BogrogSwap` object attribute that GenericItemSelect's `on(12)`
(the ported global handler) runs through `GHost::item_select_invoke`; the
keep-alive is true, so the tab stays open between swaps. Swap X's
`sendInputDialogue(AMOUNT)` is `talk.rs` `Script::Bogrog` (a text answer
is the `value as Int` ClassCastException). The dialogue's `npc.openShop`
is `Live::npc_open_shop` (Bogrog's Summoning Shop, 142). Played by the
live_world `bogrog` scenario (the level refusal, the shop branch, the swap
branch into the item select, Value, Swap 1, Swap 5 with two held, Swap X
of 20 howl scrolls, and the NPC's "Swap").

## Not ported

Here: every familiar class but the seventy-seven of `specials`
(summoning a pouch without a class, the phoenix's, answers `Invalid
familiar`; `SpiritPengatriceNPC` is not `@Initializable` and is never
scanned). Of the seventy-seven, the "Interact" dialogues other than the compost
mound's and those of docs/summoning-dialogues.md (the pets', the lava
titan's, the kyatt's, the graahk's, `BeaverDialogue`, the macaw's
`MacawDialogue` with `RemoteViewer`; the kitten's "interact-with"
`KittenInteractDialogue` is there too, and the carved evil turnip listener
is docs/carved-evil-turnip-listener.md) are every familiar dialogue the
pinned source has; an "Interact" with no dialogue opens nothing, as there.
Of the eleven combat classes: `MinotaurFamiliarNPC.fireEvent`, and a special on an
inventory item for a class other than the four item classes (refused by
name: the original runs those classes' bodies with an item node, most
failing their entity cast). The minotaurs'
`isPoisonImmune` is answered through the familiar's
`poison_immune_override`, which the live poison reads. A Java exception inside
`CreatePulse.pulse` stops the pulse as `Pulse.update` does; the exception the
original's `stop()` would then throw escapes as a binding error (it cannot
happen in this world: the object at 2209, 5344 is in the cache).
