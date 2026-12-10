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

## Not ported

- The live binding is not part of this port yet: nothing installs these
  classes in `rs09-server --world`.
- The NPC dialogue 4287 ("claim-shield" opens it) is other content.
