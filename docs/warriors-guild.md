# The Warriors' Guild (`world::warriors_guild`)

Scope: the pinned `content/region/asgarnia/burthorpe/handlers/wguild/**`:
`WarriorsGuild.java` (its NPC options "claim-shield" and "claim-tokens" and
`ClaimTokenDialogue`; its door branch is `world::guild_doors`,
docs/guild-doors.md), `WGuildListeners.kt` (the defensive shield's equip
and unequip), `dummy/DummyRoom.java`, `shot/ShotPutRoom.java` (the piles'
"throw", the shots' "take", the `shot_put` dialogue and the throw),
`shot/DustHandListener.kt`, `animator/AnimationRoom.java` (the animator's
use-with handler, the zone's `leave`) with `animator/AnimatedArmour.java`,
`cyclopes/CyclopesRoom.java` (the tokens pulse, the doors, the defender
roll, `KamfreenaDial`), `barrel/BarrelRoom.java` and
`catapult/CatapultRoom.java` (the launches, the shield's "wield",
interface 411, the zone's hooks).

| original | here |
|---|---|
| the rooms' statics (`DummyRoom.dummy`, `timeStamp`, the player lists, the static pulses, `CatapultRoom.attack`) and the AnimatedArmour instances | `Guild` |
| the submitted pulses (DummyRoom's, the three rooms' static ones, the catapult hit, the animator's, the shot put's two, the keg pick-up) with `Pulse.update` | `Pulse`, `Guild::update` |
| `ClaimTokenDialogue` | `ClaimTokens` |
| `WarriorsGuild.handle` for an NPC | `npc_option` |
| `WGuildListeners`, `DustHandListeners` | `shield_equip`, `shield_unequip`, `dust_hands` |
| `DummyRoom.handle` | `Guild::dummy_handle` |
| ShotPutRoom's OptionHandler, dialogue and `throwShotPut` | `Guild::shot_throw`, `shot_take`, `shot_put_destination`, `shot_open`, `shot_handle` |
| AnimationRoom's use-with handler and `leave`; AnimatedArmour's `init`, `clear`, `handleTickActions`, `onImpact`, `isAttackable`, `finalizeDeath` and the logout listener | `Guild::animator_use`, `animation_leave`, `armour_*` |
| CyclopesRoom's doors, `leave`, `death`, `getDefenderIndex`, logout listener; KamfreenaDial | `Guild::cyclopes_*`, `defender_index`, `kamfreena_open`, `kamfreena_handle` |
| BarrelRoom's "pick-up", `leave`, `removeBarrels` | `Guild::barrel_pick_up`, `barrel_leave` |
| CatapultRoom's "wield" and "view", interface 411, `enter`, `leave`, `locationUpdate` | `Guild::catapult_*` |
| every outside call (draws, tokens, containers, attributes, settings, locks, appearance, interfaces, dialogue senders, landscape, ground items, projectiles, pathfinder, the NPC base class, the pulser, registrations) | `Host` |

## Rules for changes

- Run `cargo xtask warriors-guild-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::warriors_guild::`. Preserve the 159
  cases (1072 operations).
- Keep the original's order and quirks: DummyRoom's pulse alternates a
  ten-tick pick (`getRandomElement`, the object replaced for 11 ticks, the
  controlled dummy's second object only while none is out) and a four-tick
  animation; a hit before the first pick is a null dereference; the style
  test is `style != dummy style && bonus != dummy bonus` (either match
  succeeds) and the turn is the pick's world tick. The shot put draws
  `randomize(25 - cost)` then, unless it is zero, `randomize(cost)` and
  `randomize(12 - mod)` with `mod` the Java `(int)` of a double; dusted
  hands make the cost zero (no draw for it); the second pulse delay is
  `1 + ceil(tiles * 0.3)`; the yards said are `tiles - 1`. AnimatedArmour
  rolls `random(180) == 1` before the drop and skips the counter for the
  destroyed piece; its `finalizeDeath(null)` (AnimationRoom.leave) only
  clears, and leaves `animated_set` set. CyclopesRoom takes ten tokens when
  the player's `cyclops_ticks` reaches a multiple of 100, and does not
  count while the player lacks them (the walk, then the door at 2847, 3541).
  The defender roll is `randomize(50) == 10`, one above the best defender
  held or worn, capped at rune. CatapultRoom adds a player on every
  `enter` on plane 1 (duplicates included) and its pulse stops only after a
  launch with nobody in the list.
- Registrations are recorded in the classes' order (`Registration`).
- The live binding (`world/live/items/warriors_guild.rs`): run live_world
  `warriorsguild` (`RS09_LIVE_SCENARIOS=warriorsguild`, release,
  `--test-threads=1`). Keep its differences named in "In the live world"
  and the scenario covering every installed room.

## Evidence, and what it does not show

- `fixtures/warriors-guild/oracle.jsonl` (159 cases, 1072 operations) is
  recorded by `oracle/warriors-guild/generate.py` (`cargo xtask
  warriors-guild-oracle`): the ten classes and Pulse compiled unchanged,
  each case in a class loader of its own (`oracle.Boot`), so every static
  starts fresh. `RandomFunction.random(int)` and `randomize(int)` answer
  the case's declared draws. The pulser is a list run in submission order
  (a pulse submitted during a tick first runs on the next). Every
  operation's trace, result and a snapshot of the players (tokens,
  inventory, equipment, run energy, location, attributes, logout listeners,
  equipment lock), the pulses, the rooms' statics, the armours and the
  dialogue stage are compared by `tests/warriors_guild.rs`. The cases: the
  registrations; the token claim (none, some, no space, negative, twice)
  and the NPC options; the shield's listeners; dusting hands at each area;
  every dummy pick with and without objects, every hit path and two
  players; the shot put's refusals, take, destination, both weights, all
  three styles, fumbles, tiredness, dusted hands and an inactive thrower;
  the animator with missing pieces, every set, a piece gone before the
  pulse, an inactive player, the logout listener, the armour's tick,
  impacts (running away or not), attackability and its death (each draw);
  the cyclopes doors, Kamfreena's lines for each defender, the token pulse
  (crumbling, the walk out, the locked exit, leaving), two players and the
  defender roll; the kegs (refusals, stacking to five, falling, movement
  locks, leaving, two players); the catapult's buttons, wield, view, every
  attack against each defence, no shield, off target, plane 0, inactive,
  re-entering, leaving with the shield and moving off the target.
- What it does not establish (`scope` in the provenance): combat, the zone
  monitor, the interpreter, the pulser, the landscape and every container
  are recording adapters.

## In the live world

`world/live/items/warriors_guild.rs` installs the classes the scans name at
boot: WarriorsGuild's NPC options ("claim-tokens" on every NPC definition,
"claim-shield" on 4287) with ClaimTokenDialogue (`wg:claim-tokens`),
DummyRoom (the board's "view", the dummies' "hit", its world pulse),
ShotPutRoom (the piles' "throw" with its getDestination, the `shot_put`
dialogue, both pulses), DustHandListeners ("dust-hands"), AnimationRoom (the
animator's use-with handler, its pulse, its MapZone's `leave`, the
`animation-room` logout listener) with AnimatedArmour (`init`, `clear`,
`handleTickActions` from the NPC tick, `onImpact` from the impact handler,
`isAttackable` from the combat host, `finalizeDeath` from the death task),
CyclopesRoom (its MapZone's `leave` and `death`, the doors,
KamfreenaDial as `defender entry`, the token pulse, the `cyclopes` logout
listener), BarrelRoom (the keg pile's "pick-up", both pulses, its MapZone's
`leave`, the equipment lock with its message), CatapultRoom (the board's
"view", the launches and hits, interface 411's ComponentPlugin, its
MapZone's `enter`, `leave` and `locationUpdate`) and WGuildListeners (the
defensive shield's `onEquip` and `onUnequip`). The guild door is
docs/guild-doors.md's.

Differences, by name:

- The classes' pulses are world pulses of the driver's pulser with delay 1
  whose body runs the library's `Pulse.update` (its own delay and tick
  count), so they run at the pulser's turn as the original's do.
- The player attributes the classes keep (`dummy_ts`, `hand_dust`,
  `animated_set`, `cyclops_ticks`, `sent_dialogue`; none is saved) are a
  side map of the binding, dropped once the player is gone.
- AnimatedArmour's `handleTickActions` runs before the NPC tick; the
  kernel's base `handleTickActions` (random walk, aggression) still runs
  after it, where the original's override replaces it.
- An animated armour (`new AnimatedArmour(...)`) is made with
  `Live::npc_new_transient` (no start-up root): once its `clear()` has
  dropped the repository's handle and `Guild.armours` has let it go,
  `Live::reclaim_transient_npcs` removes the node, its rows and AI. A
  cleared NPC that fought still holds itself through its own combat state
  (combat pulse entry with its checks, AI, masks, animator, damage log):
  once it is inactive, its combat pulse has stopped and no death task of
  it is pending, the reclaim drops that state (each is made again on
  demand) and counts again.
- `sendItemMessage(new Item(TOKEN, 100), ...)` shows the token's model; the
  amount is not drawn.
- CatapultRoom's "option:wield" handler on the shield is registered by the
  original but never reached there either (EquipHandler's "wield"
  listener answers first): the live world records the registration as a
  skip and its `wield` Host call refuses by name.

The scenario `warriorsguild` (crates/server/tests/live_world/warriors_guild.rs)
enters by the door, claims the saved tokens from Shanomi ("Claim-Tokens"),
animates and kills a bronze armour and takes its five tokens, whacks the
crush dummy with an unarmed hit, throws the 18lb shot, enters the cyclopes
room through Kamfreena's dialogue (ten tokens taken) and kills a cyclops
(the player must not die). Then on the catapult's target it wields the
defensive shield, picks the spiky ball's defence and waits for a launch
(defended or not), steps off (the shield back in the inventory), balances
two kegs from two first-floor piles (the map holds the wrappers
15669-15673, whose child 15668 carries "pick-up"; a pick-up hides that
pile for the player), sees the equipment lock's message on Remove of the
hat slot, leaves the barrel room (the kegs gone), and claims the tokens
earned since the first claim. A keg drop (the room's pulse rolls run
energy against the kegs; the scenario cannot force it) starts the
balancing over, at most four times. The defender drop is a 1-in-50 roll the
scenario cannot force (the live world has no draw hook): it is logged, not
required; the corpus covers the roll. The explorer target
crates/headless/explore/warriors-guild.toml walks ClaimTokenDialogue's
no-tokens branch (a save cannot hold earned tokens through a target
file's keys).

## Not ported

- In the live world: the shield's `onUnequip` when another shield's equip
  displaces it (the equipment container's swap path refuses content equip
  listeners by name, as before). ShotPutRoom's "option:take" on the shots is not installed
  (the live world has no item definition handlers for ground items): a
  thrown shot is taken as any ground item.
- The NPC dialogue 4287 ("claim-shield" opens it) is other content: the
  option refuses by name ("no ported plugin").
