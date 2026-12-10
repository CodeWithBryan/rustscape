# Dragonfire and switching NPC attacks

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For dragonfire and switching NPC attacks (world/dragonfire:
  DragonfireSwingHandler, FireType, SwitchAttack, MultiSwingHandler,
  MixedSwingHandlers, ContentAPI calculateDragonfireMaxHit and
  hasDragonfireShieldProtection, Player.getDragonfireProtection,
  DragonfireShieldListener with DFSItemPlugin, ChromaticDragonNPC,
  MetalDragonNPC, ChromaticDragonBehavior, BrutalDragonNPC,
  MithrilDragonNPC, SkeletalWyvernBehavior, WaterfiendBehavior), the combat_pulse Overrides
  members they add (canSwing, addExperience, postSwing, getArmourSet and
  the four calculations) or combat_swing Handler::defence_of, run `cargo test -p
  rs09-server --test all suite::dragonfire::` and `cargo xtask dragonfire-oracle
  --check` with Python/JDK 11, plus the special_attacks, combat_swing,
  combat_pulse, spells, prayer, content_timers, npc_classes, npc_behaviour,
  equipment and consumables suites and special-attacks-oracle,
  combat-pulse-oracle, combat-swing-oracle and npc-classes-oracle. Preserve
  the 2,042 cases. Keep the virtual calls where the original makes them
  (isAccurateImpact's calculateAccuracy/calculateDefence, a switching
  handler's delegations to its current attack's handler, the mixed objects'
  defence), dragonfire's random(max + 1) against the switch's random(max),
  the next attack drawn before the current one swings, the type set from the
  current style, the 0.5/0.3 delay factors, the prayer-only 60% with additive
  shield/potion shares and the fiery-only potion message, the shield charge
  that returns before freeze and defence animation, Item's packed idHash
  charge, the icy redraw only above 10, the anonymous shield swing's order
  (varp, attribute, shield check, audio, delay, charge, uncharge in the
  shield slot, bonuses, lock) with BETTER_DFS read at construction, one
  static dragonfire per dragon class shared by its instances, and EGG_RATE
  as mutable state. Every outside call is a required Host service with no
  default. DragonClass implements npc_classes::Abstract but is not in
  npc_classes::Class; the start-up registers it through
  creatures::classes::WorldClass; `rs09-server --world` installs the
  dragons' handlers (world/live/dragons.rs; not the shield's handler and
  listener; a switching attack's `Projectile.transform` sends from the
  source's centre with the distance size << 5 for an NPC). MithrilDragonNPC's
  in-range ranged attack selects only when melee cannot reach
  (`SwitchAttack::in_range`) and its `sendImpact` caps the hit (28 melee, 18
  magic and range, then cap - 5 + random(5)) without calling super.
  SkeletalWyvernBehavior's and WaterfiendBehavior's handlers belong to the
  behaviour instance (one per class, made at its first override in the
  live world); the wyvern answers `original` without a player victim and
  its far handler at a Euclidean distance of 5 or more (victim's location
  first).
  The other creature listeners and the equipment registers are
  docs/equipment-registers.md.

## Overview

`world::dragonfire` ports, from the pinned server:

- content/global/handlers/item/equipment/special/DragonfireSwingHandler.java
  (`handler`);
- core/game/node/entity/combat/equipment/FireType.java (`fire_type`);
- core/game/node/entity/combat/equipment/SwitchAttack.java (`SwitchAttack`);
- core/game/node/entity/combat/MultiSwingHandler.kt and
  MixedSwingHandlers.kt (`multi`);
- the dragonfire protection checks: ContentAPI `calculateDragonfireMaxHit`
  and `hasDragonfireShieldProtection`, and `Player.getDragonfireProtection`
  (`api`);
- content/global/handlers/item/DragonfireShieldListener.kt with its anonymous
  `DragonfireSwingHandler` and `DFSItemPlugin` (`shield`);
- content/global/handlers/npc/ChromaticDragonNPC.java, MetalDragonNPC.java and
  ChromaticDragonBehavior.kt, and content/global/skill/slayer/BrutalDragonNPC.java,
  MithrilDragonNPC.java, SkeletalWyvernBehavior.kt and WaterfiendBehavior.kt
  (`dragons`; the behaviours as `BehaviourClass`, `behaviour_handlers` and
  `swing_handler_override`).

It is a library. `rs09-server --world` installs the dragons' handlers
(each dragon's MultiSwingHandler with its class's DragonfireSwingHandler,
the protection checks; world/live/dragons.rs, docs/live-world.md); the
dragonfire shield's handler and listener are not installed there (see
Joins). The other global creature classes and the equipment registers are
`world::creatures` and `world::equipment_registers`
(docs/equipment-registers.md).

## How the classes reach the native swing

`DragonfireSwingHandler` and `MultiSwingHandler` extend the abstract
`CombatSwingHandler` directly. A host keeps a `combat_swing::Handler` for each
instance (the mutable `type` and flags: MAGIC for dragonfire, RANGE for a
switching handler until its first swing) and the subclass's own fields in
`Subclass` (`Host::subclass`). `dragonfire::overrides` answers
`combat_pulse::Host::overrides` with every member the class overrides, and the
override table now also carries `canSwing`, `addExperience`, `postSwing`,
`getArmourSet`, `calculateAccuracy`, `calculateHit`, `calculateDefence` and
`getSetMultiplier`, so `CombatPulse`, the impact pulse and the base bodies
reach these classes exactly where the original's virtual calls do
(`combat_pulse::handler::{can_swing, add_experience, post_swing, armour_set,
calculate_accuracy, calculate_hit, calculate_defence, set_multiplier,
is_accurate_impact}`). The members the classes inherit from
`CombatSwingHandler` itself are `handler::base_adjust`,
`handler::base_add_experience`, `formatted_hit_super`, an empty `postSwing`
and a null `getArmourSet`; every kind-dependent base member is overridden,
so the `HandlerKind` a host gives these instances is never read.

The MixedSwingHandlers objects override `calculateDefence` only, which the
base `swing` reaches through `isAccurateImpact`. They are instances of the
melee or range class made with `combat_swing::Handler::mixed`, whose
`defence_of` field answers `calculateDefence` with the named singleton's
(`multi::Mixed`).

`MultiSwingHandler` keeps `current` and `next` as indices into its attacks:
the original only ever assigns elements of that array to them. Its
`isAccurateImpact` is the base method with the virtual `calculateAccuracy`
and `calculateDefence`, which answer the current attack's handler's.

## Behaviour that is easy to get wrong

- `calculateDragonfireMaxHit` asks a player's shield (elemental and mind
  shields only against wyvern fire, the anti-dragon shield only against
  dragonfire, the dragonfire shield against both), the antifire potion (never
  against wyvern fire) and the magic prayer, sends its message (the potion
  message always says fiery), and takes a non-player's 0x2/0x4/0x8 tokens
  from `getDragonfireProtection(!wyvern)`. The prayer's 60% applies only
  without shield and potion; shield 90% and potion 10% add up; the result is
  `max(unprotectable, (int) effective)`.
- `Player.getDragonfireProtection` stores its answer as `fire_resistance`;
  fire resistance only counts for dragonfire.
- `swing` draws `random(max + 1)`, sets the state's style to MAGIC and
  answers 1 in melee range, otherwise `2 + floor(distance * 0.5)` with
  `fireBreath` set to the impact tick plus 2. `adjustBattleState` puts the
  state's style back after the base adjustment; icy breath above 10 against an
  elemental or mind shield is redrawn as `random(10)` first.
- `visualizeImpact` of an NPC's breath at a player wearing a dragonfire shield
  only charges it (an uncharged shield is replaced by a charged one set to 0
  charges) by 20 while below 1000 and returns: no freeze, no defence
  animation. Item charges are the original packed `idHash`, so a negative or
  oversized charge changes the id (`Host::set_item_charge`).
- `MultiSwingHandler.swing` makes `next` current (in melee-distance mode the
  first non-melee attack when the melee singleton cannot swing), sets its own
  `type`, draws the next attack with `randomize(attacks.size)` before
  swinging, and answers the current attack's handler's swing when the attack
  uses its handler; otherwise an accuracy roll, `random(max)` (not
  `max + 1`) and `1 + ceil(distance * (0.5 magic, 0.3 otherwise))` ticks for a
  non-melee style. `canSwing` asks the range singleton in melee-distance
  mode, otherwise the next attack's handler. A single melee attack turns
  melee distance off.
- FireType's breath effects: shocking lowers `random(3)` by 5 when
  `random(10) < 3`; toxic poisons at 40 with `n[0]` as source (an empty
  array is an index failure, a null source a null failure); icy registers a
  seven-tick `frozen` timer. Every `exec` answers true.
- The dragon classes: one static dragonfire attack per class, made the first
  time the class is used and shared by every instance; each instance's own
  switching handler over two melee attacks (animations 80 and 91) and that
  attack, without melee distance for chromatic dragons (their breath is in
  melee range) and with it for metal dragons (projectile 54 from afar);
  `getSwingHandler` answers it without asking anything, and
  `getDragonfireProtection` answers every token (0x2 | 0x4 | 0x8), so a dragon
  hit by dragonfire takes `max(unprotectable, 0)`.
- `ChromaticDragonBehavior.onDropTableRolled` removes every dragon egg, then a
  killer with static summoning of at least 99 who rolls `EGG_RATE` (a mutable
  static, 1000; `roll` is true for a rate of 1 or less) gets the egg of the
  dragon's colour, dragon bones for the lava dragon.
- The dragonfire shield's "operate" cancels a prepared attack (the bar's varp
  reset only when the bar is off), refuses an uncharged shield or one below 20
  charges and a recharging one, then prepares a new anonymous handler that
  swings at once while attacking within reach or replaces the next swing. Its
  `swing` (only for a player attacker) needs the charged shield worn (-1
  otherwise), spends 20 charges, replaces the shield in the shield slot with
  an uncharged one below 20, delays the player 3 ticks and locks
  `dfs_recharge` for 50 ticks with `BETTER_DFS`, 200 otherwise (read when the
  listener is made).

## Required services

Everything outside the listed classes is a method of `dragonfire::Host`
(which extends `special_attacks::Host`) or of the combat slices' hosts, called
in the original order, with no default: `hasTimerActive` by identifier and
for `DragonFireImmunity`, a non-player's `getDragonfireProtection`,
`hasFireResistance`, attributes, `EquipmentContainer.updateBonuses`,
`faceLocation`, projectile templates' `copy`/`transform` with `send`,
ContentAPI `setVarp`, `delayEntity`, `replaceSlot`, the `locks` key
members, `inventory.get`, `DropListener.drop`, `ItemPlugin.register` and the
listener registration. Plain accessors: the subclass fields, the
`CombatStyle` singletons, a new handler instance, `Item.setCharge`/
`getSlot` and `ServerConstants.BETTER_DFS`.

## Joins

- **Swing and pulse.** A world answers `combat_pulse::Host::overrides` with
  `dragonfire::overrides(subclass)` for an instance of these classes, and
  its NPCs' `getSwingHandler` with the instance (the dragon classes' own,
  `dragons::combat_action`). The test host does both.
- **NPC classes.** `dragons::DragonClass` implements `npc_classes::Abstract`:
  a world registers it with `npc_classes::registry::define` beside
  `npc_classes::Class` (a world enum over both), makes the class's
  `dragons::dragonfire` once and each constructed dragon's
  `dragons::combat_action`, answers the dragon's `getSwingHandler` and
  `getDragonfireProtection` from them, and registers
  `ChromaticDragonBehavior` for `dragons::behaviour::ids()` with its drop
  hook (`dragons::on_drop_table_rolled`). `npc_classes::Class` itself does not
  list the dragons; `world::creatures::classes::WorldClass` is that world
  enum, and the start-up world registers both dragon classes with it
  (`startup::npcs::STARTUP_NPC_CLASSES`; the start-up test's
  `npcs.subclasses` check confirms the original's 46 chromatic and 23 metal
  dragons). Their combat action and static dragonfire are made by a combat
  world, not the start-up.
- **Items.** A world registers the shield's four options on items 11283 and
  11284 (`shield::Listener::define_listeners`, `Listener::handle`) and the
  death item of 11283 (`shield::death_item`).
- **Timers.** `spawn_timer`/`register_timer` receive the frozen timers;
  `timers::content` owns `DragonFireImmunity` and `Frozen`.

## Reference tests

```powershell
cargo test -p rs09-server --test all suite::dragonfire::
cargo xtask dragonfire-oracle --check --python PATH_TO_PYTHON --java-home PATH_TO_JDK_11
```

`fixtures/dragonfire/` holds **2,042 original JVM cases (601 designed, 1,441
single injected failures) with 8,117 operations and 475,319 recorded calls**
and the hashes of every source. The oracle compiles DragonfireSwingHandler,
FireType, SwitchAttack, MultiSwingHandler.kt, MixedSwingHandlers.kt,
DragonfireShieldListener.kt, ChromaticDragonNPC, MetalDragonNPC,
ChromaticDragonBehavior.kt, BrutalDragonNPC, MithrilDragonNPC,
SkeletalWyvernBehavior.kt and WaterfiendBehavior.kt unmodified, with NodeTask, TickUtils.kt,
IntType.kt, Container.kt, Plugin, Initializable, TimerFlag and the combat
slice the combat-pulse oracle compiles (CombatPulse, ImpactHandler, Pulse, the
four swing handlers, BattleState, CombatStyle, InteractionType, Weapon,
RangeWeapon, Ammunition, ArmourSet, BoltEffect, EquipmentSlot, Direction,
Point, Path, ProjectilePathfinder, ClipMaskSupplier, ZoneType), on Kotlin
1.8.20 and JDK 11 with the published ConstLib 1.4.28. Original text inserted
at generation time: ContentAPI `calculateDragonfireMaxHit`,
`hasDragonfireShieldProtection`, `registerTimer`, `spawnTimer`,
`removeAttribute`, `visualize` and `getAttribute`,
`Player.getDragonfireProtection` and `getSwingHandler`, `Entity.isPlayer`,
`Node.asItem`, and the selections the special-attacks oracle inserts. The
stand-ins are oracle/combat-swing/adapters.txt,
oracle/combat-pulse/adapters.txt, oracle/special-attacks/adapters.txt and
oracle/dragonfire/adapters.txt in that order.

The corpus covers every protection combination (seven shields, potion,
prayer, fire and wyvern, message, unprotectable minimum, the sixteen
non-player tokens, extreme maximums, `getDragonfireProtection` with fire
resistance), every dragonfire handler member called directly (the six- and
seven-argument `get`, the handler-less constructor, melee range, icy breath)
at players and NPCs at four distances with four shields, shield charging from
uncharged, empty, nearly full, full and beyond the packed range, the freeze
draw with and without immunity or a timer, the icy redraw bounds, the
chromatic and metal dragons' switching tables at four distances with scripted
next-attack draws, a table with projectiles, a fixed maximum hit, the style
constructor and a mixed handler, single-attack and null-handler tables, the
three mixed handlers through `CombatPulse.swing`, the four breaths' effects,
the shield's four options at five charges, operate's refusals and cancels,
the prepared attack in whole fights at three distances with and without
`BETTER_DFS`, the shield taken off or emptied in between, 28 whole fights
where `CombatPulse` reaches switching and dragonfire handlers, and the dragon
classes (five chromatic and metal ids, their ids, tokens and handlers, 60
whole fights against three shields with and without antifire, two dragons of
a class sharing its breath), the brutal and mithril dragons (48 fights at
2, 3, 5 and 8 tiles with and without a shield, the mithril dragon's capped
hits and its ranged attack out of melee reach, a mixed fight of both), the
skeletal wyvern and waterfiend behaviours (no victim, players at each side
of five tiles straight and diagonal against four shields, an NPC victim,
two wyverns sharing one instance) and the egg drops (nine dragons, summoning 98/99,
three draws, every egg removed, rates 1, 2, 0 and -3 kept between calls). In
marked operations every recorded call and draw fails once in turn. Expected rows hold the result, the
error class, the ordered calls and draws, the battle state and every pulse,
impact handler, queued pulse, settings field, equipment and inventory item
(packed id and charge), handler type, switching index and stored attribute
whenever an operation changed them. The native test replays every row and
compares it whole; there is no pinned gap. 25 of 25 deliberate breaks of the
port fail the replay: the prayer share, the anti-dragon shield and the potion
against wyvern fire, the fire resistance token, the breath delay, the shield
charge cap, the freeze draw, the icy redraw bound, dragonfire's and the
switch's hit bounds, the next attack kept, the melee-distance fallback, the
switch's 0.3 delay factor (first missed: the corpus then had no gap of 3 or 8
tiles, now added), the switching handler's postSwing dispatch, the shock
chance (first missed: no first draw of 3, now added), the recharge lock, the
uncharge threshold, the mixed handlers' defence, the canSwing override
dispatch, chromatic melee distance, the egg colour, the
summoning level, the dragons' tokens, the chromatic breath graphic (first
missed: no chromatic dragon fought within melee range, now added) and the egg
removal.

## Differences from the original

- Projectiles are recorded calls: `copy` and `transform` with `send` are one
  service each (`DragonProjectile`); the original's in-place change of a
  shared template by `transform` is not modelled.
- `SwitchAttack.canSelect` is the base class's `true` except for
  MithrilDragonNPC's `InRangeSwitchAttack` (`in_range`); no other content
  subclass overrides it among the ported classes.
- A `MultiSwingHandler` swing with a null state is not supported (the
  original's `state!!` fails only on the non-handler path); the corpus only
  swings a dragonfire handler with a null state.

## Not ported

The dragon classes elsewhere (KBD, Elvarg, the wyverns' other classes)
that use these handlers. The brutal and mithril dragons are bound live
(live_world `slayerdragons`: each dragon's magic projectile 500 seen by its
attacker), and so are the skeletal wyvern and waterfiend behaviours (live_world
`slayerswitching`). (The other creature classes and the
equipment registers are docs/equipment-registers.md.)
