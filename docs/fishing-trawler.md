# Fishing Trawler (`world::fishing_trawler`)

Scope: the pinned `content/minigame/fishingtrawler/**`: the waiting room
(`FishingTrawlerActivity`: its configure pulse, `addPlayer`, `removePlayer`,
`start`), the game (`FishingTrawlerSession`: `start`, `initHoles`,
`initMurphy`, `tickMurphy`, `initGulls`, `spawnHole`, `repairHole`,
`repairNet`, `updateOverlay`, `swapBoatType`, `TrawlerPulse`,
`SwapBoatPulse`, the `ft-logout` listener), the listeners of
`FishingTrawlerInteractionHandler` (the planks, the leaks, the nets, the
reward net, the barrels, the full bucket's "empty", the bucket's
"bail-with") with `NetLootDialogue` and `NetRepairDialogue`,
`FishingTrawlerOverlay.sendUpdate` and `TrawlerLoot` (`getLoot`,
`addLootAndMessage`).

| original | here |
|---|---|
| FishingTrawlerActivity.kt's file-level state | `Trawler` (`waiting`, `sessions`, `next_start`; every session in `all`) |
| `configure`, the pulse, `addPlayer`, `removePlayer`, `start` | `configure`, `world_pulse(Waiting)`, `add_player`, `remove_player`, `activity_start` |
| FishingTrawlerSession and its members | `Session`, `start`, `tick_murphy`, `spawn_hole`, `repair_hole`, `repair_net`, `update_overlay` |
| `TrawlerPulse`, `SwapBoatPulse` | `world_pulse(Trawler)`, `world_pulse(Swap)` |
| the logout listener | `logout` |
| `defineListeners` and its pulses | `LISTENERS`, `handle`, `player_pulse` |
| NetLootDialogue, NetRepairDialogue | `dialogue_open`, `dialogue_handle` |
| FishingTrawlerOverlay.sendUpdate | `send_overlay` |
| TrawlerLoot | `get_loot`, `add_loot_and_message` |

Murphy has no talk dialogue in the pinned source (no DialoguePlugin or
listener for NPCs 462-464; NPCContactInterface's Murphy is a `TODO`): what he
says is `tickMurphy`'s and the pulses' overhead chat, ported here.

## Rules for changes

- Run `cargo xtask fishing-trawler-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::fishing_trawler::`. Preserve the 75 cases
  (639 operations).
- Keep the original's quirks: `initHoles` compares the local tile against
  the base-transformed ones, so holes can repeat (any base but 0,0);
  `spawnHole` rotates by the absolute y against the local 26 (always 3);
  `ArrayList.remove(Object)` removes the first equal hole; the murphy
  locations are never cleared (the sunk boat's eight are added to the
  first eight); `SwapBoatPulse` reads the first player of the session's own
  list and its session through that player's attribute (an empty list
  throws); `NetRepairDialogue.open` throws on a player without a session
  (the instance stays the interpreter's); its "No" leaves the options open
  until the next click ends it; NetLoot gives experience for any button;
  `addLootAndMessage` fills its maps with `HashMap.merge`, which puts a new
  key at the head of its bin (`MergeMap`); the ultimate ironman skips the
  bank and the closing message; the rolls are `ceil(fish / players)`.
- A session is never dropped from `Trawler::all` (a player's attribute
  keeps the original's object alive).

## Evidence, and what it does not show

- `fixtures/fishing-trawler/oracle.jsonl` (75 cases) is recorded by
  `oracle/fishing-trawler/generate.py` (`cargo xtask
  fishing-trawler-oracle`): the five Kotlin files compiled unchanged with
  Fish, DialUtils, WeightedChanceItem, StatAttributeKeys, Globals and
  TickUtils, over recording adapters (scope in the provenance). Kotlin's
  `Random.Default` draws the case's declared values through a shadowed
  `kotlin.internal.jdk8.JDK8PlatformImplementations` placed before the
  standard library on the class path (the sources are unchanged).
  `tests/fishing_trawler.rs` replays every case over this module.
- Not established: pulse scheduling, the dynamic region copy, NPC
  movement, scenery replacement, interfaces and the bank in a world.

## Live world

`world/live/items/fishing_trawler.rs` binds the module when the class scan
names its classes: FishingTrawlerActivity's MapArea (the waiting boat's
borders) and its `configure` (the waiting pulse on `GameWorld.Pulser`),
FishingTrawlerSession's MapArea zone (registered on each session's copied
region), the eight listeners of FishingTrawlerInteractionHandler (their
pulses on the player's pulse manager), NetLootDialogue and
NetRepairDialogue, the "ft-logout" listener (run by `Player.clear`) and
MiscCommandSet's `::rolltrawlerloot` (`TrawlerLoot.addLootAndMessage`). A
player's "ft-session" attribute is the session's index kept by node beside
the attributes (the attribute map holds no live objects); "/save:ft-rolls"
and the stats counters are saved attributes. Joined: `DynamicRegion.create`
(regions 8011 and 7755), runtime NPCs (Murphy, the gulls), SceneryBuilder,
overlay 366 and component 368 with varp 391, the inventory and bank, the
action locks, the appearance's render animations (`setDefaultAnimations`)
and Kotlin's `Random.Default` (the world thread's ThreadLocalRandom,
`nextInt` and `nextBoolean`). Dev mode waits 30 ticks for the boat
(`WAIT_TIME_DEV`). Deviation: a passenger who logs out while waiting
leaves `waiting` with its live slot (`Live::trawler_forget` from
`round_logout`); the original keeps the logged-out Player in
`waitingPlayers` and starts the session with it, which the live world,
having no player without its slot, cannot do.

live_world `trawler` plays one whole game as players would, with a crew of
two (a leak opens about every ten ticks: one player filling and bailing
alone sinks): the gangplank, the waiting boat, the session's start for both
(the copy, the overlay and tutorial component, Murphy and the gulls), then
the ten minutes: leaks filled with swamp paste, the water bailed and the
buckets emptied, the ripped net repaired with rope up the ladder (once; a
hole the player cannot reach, walled in by others on the deck's edge, is
left to the bucket); the end's teleport to Port Khazard with the saved
rolls, the reward net ("Skip Junk Items?", the bank and the Fishing
experience) and, with no rolls left, the guilty dialogue. The binding has
no JVM corpus of its own. Not exercised live: the sinking (SwapBoatPulse,
the barrels to the shore) and a logout during a game (the library's cases
cover them).

## Not ported

- `FishingTrawlerRewardInterface` (interface 367): never registered by the
  original.
