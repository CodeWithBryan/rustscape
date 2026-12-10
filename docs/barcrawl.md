# Alfred Grimhand's Barcrawl (`BarcrawlManager`, `BarcrawlType`, `BarcrawlDialogue`, the Barbarian Outpost guard)

The miniquest that opens the Barbarian Outpost agility course: `BarbarianOutpostCourse.handle` sends a player at the
gates (2115, 2116) to the guard's dialogue unless `BarcrawlManager.isFinished() && !isStarted()`. Ported natively and
checked against the original by a JVM corpus (`barcrawl-oracle`, "The corpus" below):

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

## The corpus

`oracle/barcrawl/generate.py` (`cargo xtask barcrawl-oracle`, CI's `[[check]]` in oracle/ci.toml) compiles
BarcrawlManager, BarcrawlType, BarcrawlDialogue, LoginListener, PersistPlayer and ContentInterface unchanged on JDK 11,
and inserts BarbarianGuardDialogue's text unchanged from the pinned BarbarianOutpostCourse.kt into an empty stand-in
course class (the course itself is the agility oracle's). It builds on the dialogue content kit
(oracle/content-kit/dialogue.py) with its own files, which no other port compiles or hashes: `oracle/barcrawl/stand-ins`
(the guard's course class, a GameWorld whose Pulser keeps submitted pulses, ImpactHandler, CameraContext,
CameraViewPacket, PacketRepository's camera record, the NotNull annotation), patches of kit and dialogue-dsl stand-ins
listed in generate.py's `PATCHES` (Player.lock and getImpactHandler, Skills.updateLevel, the original
PacketDispatch.sendMessages and StringUtils.isPlusN, InterfaceManager.open, a Component built by a class initialiser
left unlisted, Container.add(item, player) with GroundItemManager.create) and its actions `oracle/barcrawl/ops`:
`login`, `parse` and `save` (the PersistPlayer hooks over a JSON save), `read` (the card), `talkBar`
(NPCTalkListener's `open("barcrawl dialogue", id, BarcrawlType.forId(id))`), `bar` (a type's message or effect) and
`pulses` (the kept pulses run, the least delay first, each recorded "runPulse").

**fixtures/barcrawl: 1,882 cases** (123 designed, 1,759 failure cases: every recorded call of each designed case's
swept action failing in turn; 9,533 actions, 141,251 recorded calls). The designed cases cover the login listener and
both save hooks (no `barCrawl`, a null one, every malformed value: Cast, Null and Index, three and eleven bars, a save
without the login listener's manager), the card read (some bars, finished, no manager: a NullPointerException), every
type's start and end messages and effect (Flying Horse at 47, 99 and 6 Hitpoints), the Rising Sun's camera reset
pulse, the barcrawl dialogue for every bartender id with the coins, without them and with the pulse run, a talk with
no type (the NullPointerException at the first Continue), an unregistered dialogue, and every stage of the guard's
dialogue opened by the course (no args) and by Talk-to: the challenge (the card given, or dropped with no room), the
money, "not a barbarian", a restart that resets the bars, finished and handed in, not finished (the card in the
inventory or the bank), a lost card, the hand-in with the card in the inventory, both, or only the bank (`end()`
then the hand-in anyway), and a close mid-way.

`suite::barcrawl::replays_the_original_barcrawl` replays it against this module over the kit's recording host
(oracle/dialogue-dsl/native.rs and oracle/content-kit/hosts.rs, through `kit::replay_extended` with the oracle's
actions): the test implements `BarcrawlHost` and the `Effects` of a type for the recording host, recording what the
stand-ins record. The corpus made the port read the manager once per `getInstance` (the guard's open and stages 10 and
20), use the static constants (`BARCRAWL_CARD`, each type's coins) unrecorded, keep a null type until a stage reads
it, call `getInstance` in `parsePlayer` after the two casts (`Manager::parse_with`) and send `sendMessages` as one
`getPacketDispatch()` (`Effects::messages`).

The dialogue explorer's targets are `crates/headless/explore/barcrawl.toml` (the guard in each barCrawl state, set by
the target key `barcrawl`, and every bartender's drink).

## Not covered

- The corpus does not run the course's gates or the card's item option (the agility oracle records them), nor
  NPCTalkListener's barcrawl talk itself (the npc-classes oracle); its pulses run in order of delay, not over real
  ticks, and the Pulse's checks are not modelled.
- The pulse's `Pulse(6, player)` checks are simplified to "the player is still logged in".
- The live_world `barcrawl` scenario waits outside the gate at (2546, 3570) (2115 is on the east edge of
  (2545, 3570)) and is let in to (2545, 3570); it is teleported into the course's pen (2551, 3556) for the rope
  swing, which is entered through the obstacle pipe in the game.

## Rules for changes

- Run `suite::barcrawl::` (with the corpus replay), `cargo xtask barcrawl-oracle --check`, `suite::agility::`,
  `suite::npc_classes::`, `suite::content_dialogues::` (a change to oracle/content-kit/dialogue.rs), the live_world
  `barcrawl` scenario (`RS09_LIVE_SCENARIOS=barcrawl`), `RS09_EXPLORE=barcrawl` for a dialogue change, and the full
  live_world once for a live change.
- A change to a kit or dialogue-dsl stand-in that a `PATCHES` entry names must keep the patch applying (the generator
  refuses a patch that matches nothing); regenerate only after checking the rows.
- Keep the quirks above, the save key and order (`bars` read before `started`), the dialogue's order (`end()` before
  the coins test; the message before the coins are removed; the lock before the pulse) and the gate test
  (`!isFinished() || isStarted()` opens the guard).
- BarbarianGuardDialogue's open reads no args (the course opens 384 with none, so the interpreter passes `[384]`):
  never cast them to an NPC there.
- Never answer the manager from anything but the player's manager; a player without the login listener's manager
  gets a fresh one that is dropped.
