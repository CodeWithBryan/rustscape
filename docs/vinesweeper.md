# Vinesweeper (`world::vinesweeper`)

Scope: the pinned `content/minigame/vinesweeper` classes. They are:

- `Vinesweeper`: the listener class and its `VinesweeperMapArea` enter and leave. Its options are the portal with the Entrana check, the four signs, the holes' dig, flag and inspect, the spade and flag used on a hole, the rabbits' feed and the ogleroot used on them, and Winkin's and Blinkin's options. It also covers the reward shop 686 by every opcode.
- Its companion: `populateSeeds`, `dig` with its flood, `plantFlag`, `feedRabbit`, `sendPoints`, `scheduleNPCs`, `buy`, `sendUpdatedPoints`, and `VinesweeperTeleport` with its pulse.
- `VinesweeperNPC`: `handleTickActions` with the rabbits' and farmers' seed and flag handlers and their pulses, `farmerClear`, and `getMovementDestination`.
- `restoreOriginalHole`.
- The `BlinkinDialogueFile` and `WinkinDialogueFile`: every stage, the flag purchase, the spade, and the roots' amount prompt.

| original | here |
|---|---|
| `defineListeners` (its `on`/`onUseWith`/`on(IntType.SCENERY ...)` calls, in order) | `registrations`, `Registration`, `handle`, `spade_on_hole`, `flag_on_hole`, `root_on_rabbit`, `shop_button` |
| `VinesweeperMapArea.areaEnter`/`areaLeave` | `area_enter`, `area_leave` |
| `SEED_LOCS`, each NPC's `seedDestinations` | `Farm` (`seeds`, `destinations_of`) |
| the pulses submitted by the classes | `Pulse` values, run by the caller through `pulse` |
| `VinesweeperNPC.handleTickActions`, `getMovementDestination` | `npc_tick` (true when `super.handleTickActions()` follows), `movement_destination` (None for `super`'s) |
| `BlinkinDialogueFile`, `WinkinDialogueFile` | `dialogue` over `Chat`, `blinkin`, `winkin`, `roots_input` |

Every call outside the classes is a `Host` (or `Chat`) method named after the call.

## The live binding

`world/live/items/vinesweeper.rs` installs the classes in `rs09-server --world`
(boot's `install_vinesweeper`, when the class scan names them):

- `Vinesweeper`: `populateSeeds` at install. The scenery and NPC options are
  `VsOn` listener values (live/items.rs), the three `onUseWith` lambdas `VsUse`,
  and `on(686)` a button callback (live/buttons.rs). The MapArea is a zone over
  region 6473 whose enter and leave run `area_enter`/`area_leave`.
- `VinesweeperNPC`: its own part of `handleTickActions` runs right before the
  NPC tick kernel (live/npcs.rs), and `getMovementDestination` is answered in
  the NPC walk host.
- The pulses run on the world pulser and are looked up by identity
  (live/host.rs's pulse body chain).
- The Blinkin and Winkin DialogueFiles are native DialogueFiles of the
  player's interpreter. The roots prompt and the shop's Buy-X are
  `Script::Vinesweeper` (live/talk.rs).
- `VinesweeperTeleport.teleport` answers the tool leprechauns' "teleport"
  option (live/items/leprechaun.rs) and the leprechaun dialogue's farm option
  (live/ported/tool_leprechaun_dialogue.rs).

The calls the live ContentAPI does not bind are answered by the binding:

- `hasTimerActive` reads the player's timer manager.
- `playAudio` queues the AudioPacket.
- `openOverlay`/`closeOverlay` use the InterfaceManager.
- `findLocalNPCs` uses `RegionManager.getLocalNpcs`.
- `Projectile.create(npc, player, id).send()` uses the live projectile sender.
- `sendNPCDialogue` uses the interpreter's `sendDialogues`.
- `sendInterfaceConfig` queues the frame.

Deviations of the binding, each scoped to the live world:

- `VinesweeperNPC.handleTickActions`' own part runs before the kernel's
  `handleTickActions`. When the NPC is locked, the original returns before
  `super.handleTickActions()`. Here the kernel's own part still runs, and it
  moves nothing while the NPC is locked.
- The "flag" option's MovementPulse is refused by name. It runs only for a
  player standing on the hole.
- `RegionManager.getLocalPlayers(loc)` is the world's players within 15 tiles
  on the plane, in node order.
- A player's logout (`Live::vinesweeper_logout`, from the world's player
  collection in live/server.rs): the player's `Pulse(delay, player)` and
  `MovementPulse` (flag walk, flag planting, rabbit feeding, teleport) stop,
  as `Pulse.hasInactiveNode` stops them. The farmers' and rabbits'
  destinations and the "inspect" pulse keep the departed Player object in
  the original. Here they name a stand-in node (`DEPARTED_BASE` onward) that
  keeps the player's name, static Farming level and location. Its writes
  (points, the returned flag, the varbit, the dialogue) go nowhere, as the
  saved Player's changes are lost in the original, and no live slot is
  looked up for it.

live_world `vinesweeper` plays it end to end:

1. `vsone` starts with 100 points in the save. A tool leprechaun teleports
   them to the farm, where the overlay 689 and varbit 4449 show the points.
2. Mrs. Winkin's "buy flags" gives the ten stored flags, then says no more
   are needed.
3. Blinkin's "buy-roots" sells three ogleroots for 30 coins through the
   amount prompt.
4. `vsone` climbs the farmyard's west stile (StileShortcut) into the field and digs a hole. Either a number appears and the points go up, or a
   seed is dug up and ten points are lost.
5. `vsone` uses a flag on a hole. A farmer walks to it and clears it. Either
   the farmer finds a seed (points and the flag back) or keeps the flag.
   Then `vswatch` logs in beside `vsone`, `vsone` plants another flag and logs
   out at once: the farmers still clear it, `vswatch` gets half the points on
   a seed, and `vsone` relogs with its points and flags unchanged.
6. An ogleroot fed to a rabbit gives "Squeak!" and Hunter experience.
7. Back over the stile, Mrs. Winkin sells the missing flags back at 500 coins each.
8. Her reward shop 686 sells a tomato seed for ten points. The rest of the
   points are traded for Farming experience, which leaves 0.
9. The portal takes `vsone` back to the leprechaun. The leftover roots are
   refunded at 10 coins each, and the flags are collected.

The seeds are shuffled at boot, so steps 4 and 5 accept either outcome and
check the points of the outcome that happened.

Dialogue explorer: `crates/headless/explore/vinesweeper.toml` (Blinkin and
Mrs. Winkin on Talk-to: with the ten stored flags, and with none, with 5000
coins and with none; 6 targets, 43 paths, all ok). The tool leprechauns'
targets (`tool-leprechaun*-dialogue.toml`) now take the farm trip through
this binding: all ok. The explorer found the leprechaun dialogue's farm
option passing the leprechaun as the player (a panic on the player slot):
`ported/tool_leprechaun_dialogue.rs` now passes `teleport(npc, player)` in
the library's order.

## Rules for changes

- Run `cargo xtask vinesweeper-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::vinesweeper::`. Preserve the 146 cases.
- A change to the live binding runs live_world's `vinesweeper`
  (`RS09_LIVE_SCENARIOS=vinesweeper`, flocked).
- The corpus is built from fixed inputs:
  - The field is a 5x5 block of holes at chunk (2, 2) of region 6473.
  - `Collections.shuffle` (in `populateSeeds`) runs on a `java.util.Random` that each case seeds. The oracle sets it by reflection, so `generate.py` passes `--add-opens java.base/java.util=ALL-UNNAMED`. The replay's `Host::shuffle` is Collections.shuffle's own loop over `JavaRandom`.
- Keep the original's quirks:
  - `buy` takes a purchase only when the cost is `in 1 until points`. A purchase that costs exactly the player's points is refused with "You don't have enough points for that.".
  - `buy` checks the `vinesweeper:points` attribute but takes the cost from `/save:vinesweeper:points`. The adapters strip `/save:`, so the two name one attribute.
  - Winkin's flag purchase (stage 222) sets `stage = 22` and then `END_DIALOGUE`, so stage 22 is never reached.
  - The flag purchase charges `500 * (10 - flags)` coins and gives `10 - flags` flags. When the flags cannot be added, it refunds the coins.
  - `getMovementDestination` sorts the NPC's destinations by `getDistance(...).toInt()` (a stable sort) and walks to the first.
  - `handleTickActions` looks up its destination before checking the locks, then returns early when the NPC is movement- or interaction-locked. When it finds a destination, it removes it from every region NPC that is walking somewhere.
  - Prices and point sums use Java's int wrapping.
- The oracle's `Node.location` is private, so that the Kotlin `location` reads the declared location, as the live NPC's moving location would. The adapters are named in `generate.py`'s scope text.

## Not ported

- The "flag" option's MovementPulse, for a player standing on the hole (refused by name in the live world).
- The corpus does not establish these:
  - the pulses' scheduling and the engine's NPC tick
  - walking and MovementPulse's path
  - the interfaces' contents and the client's overlay
  - the item definitions (declared in the cases)
