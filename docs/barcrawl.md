# Alfred Grimhand's Barcrawl (`BarcrawlManager`, `BarcrawlType`, `BarcrawlDialogue`, the Barbarian Outpost guard)

The miniquest that opens the Barbarian Outpost agility course: `BarbarianOutpostCourse.handle` sends a player at the
gates (2115, 2116) to the guard's dialogue unless `BarcrawlManager.isFinished() && !isStarted()`. Ported natively,
**without a JVM corpus** (see "Not covered"):

| Original | Module (`crates/server/src/`) |
| --- | --- |
| `content/region/kandarin/barcrawl/BarcrawlManager.java` | `world/content/kandarin/barcrawl.rs` (`Manager`, `read`, `completions`, `save`, `parse`), live `world/live/barcrawl.rs` |
| `content/region/kandarin/barcrawl/BarcrawlType.java` | `world/content/kandarin/barcrawl.rs` (`BARS`, `message`, `effect`, `is_plus_n`) |
| `content/region/kandarin/barcrawl/BarcrawlDialogue.java` | `world/content/kandarin/barcrawl.rs` (`BarcrawlDialogue`) |
| `BarbarianOutpostCourse.BarbarianGuardDialogue` (384) | `world/content/kandarin/barcrawl.rs` (`BarbarianGuardDialogue`) |

## What is ported and bound live

- `BarcrawlManager`: the login listener (a new manager per player), the PersistPlayer hook (`barCrawl`: `started`
  and the ten `bars`, written and read in the original's order; a save without `barCrawl` reads nothing, more than
  ten bars fail with the index exception after the first ten), `getInstance` (a fresh manager, dropped, for a
  player the login listener never reached), `isFinished`, `isCompleted`, `complete`, `reset`, `setStarted` and
  `read()` (too drunk once finished; otherwise interface 220 and its eleven strings).
- `BarcrawlType`: the ten constants (NPC ids, coins, drink, lines), `forId`, `message(start)` and `effect` of each,
  with the quirks kept: FORESTERS_ARMS's `addBonus(player, Skills.ATTACK, ...)` lowers by 0 (ATTACK is the amount)
  over DEFENCE, FLETCHING, FIREMAKING and WOODCUTTING; BLUEBERRY_BAR's start sends "You buy a a Fire Toad Blast."
  (the default's "a " plus the article); FLYING_HORSE_INN hits `(int) (hitpoints level * 0.15)`; the Rising Sun's
  start shakes the camera (CameraContext SHAKE 4, 4, 1, 4, 4) and resets it 3 ticks later.
- `BarcrawlDialogue` ("barcrawl dialogue", opened by NPCTalkListener's barcrawl talk with the NPC id and the type):
  the player's line, the type's one or two NPC lines, then `end()`, the coins test, `message(true)`, the coins
  removed, the bar completed, `player.lock(6)` and a 6-tick pulse running `message(false)` and `effect`.
- `BarbarianGuardDialogue`: every stage (the challenge, the card handed out with `reset` and `setStarted(true)`, a
  lost card, "not finished", and the hand-in: `setStarted(false)`, the card removed from the bank and the
  inventory). Its open's second branch (`isFinished && !isStarted` after `!isStarted`) is unreachable, as in the
  original.
- Live bindings: NPCTalkListener's barcrawl talk (`world/live/subclasses.rs`: the manager's answers and the type
  passed as an `Arg::Object`), the outpost gates and the card's "read" (`world/live/items/agility.rs`: the card is
  an item definition option handler dispatched by `world/live/items.rs`), the guard's dialogue registered by
  `define_guard_dialogue` and BarcrawlDialogue registered when the class scan reaches it
  (`world/live/ported/mod.rs`). The pulses (`GameWorld.Pulser`) run at the start of the tick they are due
  (`Live::barcrawl_pulses`); a player gone drops them. The player's manager and pending pulses are removed at
  logout (`Live::round_logout`, after the final save), as the original's manager goes with its Player.

## Not covered

- No JVM corpus: the manager, the types and both dialogues are ported by reading the sources; `suite::barcrawl::`
  pins the data, the manager, the save hooks, the messages and the effects against the original text, and the
  live_world `barcrawl` scenario plays the whole miniquest. A corpus (the dialogues over the content kit with the
  manager and the types compiled unchanged) needs kit stand-ins for LoginListener, PersistPlayer, json-simple,
  ImpactHandler, `Skills.updateLevel`, the camera packet and a way to run submitted pulses; it is still to do.
- The pulse's `Pulse(6, player)` checks are simplified to "the player is still logged in".
- The live_world `barcrawl` scenario waits outside the gate at (2546, 3570) (2115 is on the east edge of
  (2545, 3570)) and is let in to (2545, 3570); it is teleported into the course's pen (2551, 3556) for the rope
  swing, which is entered through the obstacle pipe in the game.

## Rules for changes

- Run `suite::barcrawl::`, `suite::agility::`, `suite::npc_classes::` and the live_world `barcrawl` scenario
  (`RS09_LIVE_SCENARIOS=barcrawl`), and the full live_world once for a live change.
- Keep the quirks above, the save key and order (`bars` read before `started`), the dialogue's order (`end()` before
  the coins test; the message before the coins are removed; the lock before the pulse) and the gate test
  (`!isFinished() || isStarted()` opens the guard).
- BarbarianGuardDialogue's open reads no args (the course opens 384 with none, so the interpreter passes `[384]`):
  never cast them to an NPC there.
- Never answer the manager from anything but the player's manager; a player without the login listener's manager
  gets a fresh one that is dropped.
