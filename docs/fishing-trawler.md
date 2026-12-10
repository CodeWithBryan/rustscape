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

## Not ported

- `FishingTrawlerRewardInterface` (interface 367): never registered by the
  original.
- The live binding: see "Live world" (added with the live commit).
