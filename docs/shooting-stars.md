# Shooting stars (`world::shooting_star`)

Scope: the pinned `content/global/activity/shootingstar/**`:
`ShootingStar.kt` (with `ShootingStarType`), `ShootingStarMiningPulse.kt`,
`ShootingStarPlugin.kt` (the world-event tick listener, the noticeboard,
the star's "mine" and "prospect", the ring of the star sprite's "rub" and
"operate" with its teleport DialogueFile, the login news and the
`::tostar`, `::submit` and `::resetsprite` commands), `StarBonus.kt`,
`StarChartPlugin.java` and `StarSpriteDialogue.kt`.

| original | here |
|---|---|
| `ShootingStar` (the star, its layers, the sprite, the bots' notifications) | `Star` |
| `ShootingStarPlugin`'s companion (the star, `tickDelay`, the scoreboard) and its listeners, commands and `tick` | `Stars` |
| the ring's local `RingDialogue` | `RingDialogue` |
| `ShootingStarMiningPulse` (with SkillPulse's start, pulse and stop and Pulse.update) | `MiningPulse` |
| `StarBonus.run`, `save`, `parse` | `bonus_run`, `bonus_save`, `bonus_parse` |
| `StarSpriteDialogue.open`, `handle` | `sprite::open`, `sprite::handle` |
| every outside call (draws, ServerStore, SceneryBuilder, the NPC, the bots, news, the player) | `Host` |

## In the live world

`world/live/items/shooting_star.rs` binds the library in `rs09-server
--world`: the library's `Host` is the live world itself. Installed when the
class scans name the classes: ShootingStarPlugin's companion (the star made
at boot with Kotlin's `Random.Default` stand-in) and StartupListener, its
tick listener (the first of the scan's tick listeners, before
FarmingPatchZone), its login listener, its four `on` listeners (the
noticeboard's "read", the stars' "mine" and "prospect", the ring's "rub" and
"operate") and its three commands (`::tostar`, `::submit`, `::resetsprite`,
admin or dev mode); ShootingStarMiningPulse on the player's pulse manager
(the star's active flag checked before each body, `stop()` when a manager
stops it); StarSpriteDialogue on the native interpreter (key 8091); the
ring's DialogueFile; the StarBonus content timer
(`timers::content::Kind::StarBonus`, docs/content-timers.md), which the
mining bodies read (docs/gathering.md); StarChartOptions ("look-at" on the
six charts, interface 104). The telescope (docs/construction.md) reads the
star's ticks. News goes through `Repository.sendNews` (nothing when
`enable_global_chat` is off, as in the shipped development configuration).

Answered differently, by name:

- ServerStore: the three archives the classes use (`shooting-star`,
  `daily-star-ring`, `daily-shooting-star`) are the live world's, in memory:
  they start empty (the live world reads no start-up store) and are never
  saved (archive writes are not ported). A restarted world fires a new
  first star and forgets who took the day's reward and the ring's
  teleport.
- The star sprite: the original's one `NPC(8091)` is moved and
  re-initialised for every star; here each spawn makes a new runtime NPC at
  the star's location and each clear removes it. It is made with
  `Live::npc_new_transient`, so `Live::reclaim_transient_npcs` removes the
  node, its rows and AI once the clear has dropped it.
- The ring's `openDialogue(player, RingDialogue(star))` runs the file's
  first handler at once, and that handler reads the star. The live world
  lends the companion out for one call (`with_stars`), so `ring` only notes
  the file to open and it is opened as soon as the companion is back (the
  open was the lambda's last step). Opening it inside the call failed on
  "ShootingStarPlugin's companion is in use".
- ShootingStarBot (bots are not ported): `ShootingStarBot.new()` is a named
  skip, and a star's three bots are placeholders that are never idle and
  never mining, so nothing activates or sleeps them.
- StarChartPlugin's ComponentPlugin on interface 104 (its `handle` answers
  true for every button and does nothing) is not installed (a named skip at
  boot).

The live_world scenario `shootingstar` (crates/server/tests/live_world/
shooting_star.rs) plays it: a saved level 99 miner with a rune pickaxe gets
the login news of the star the timer dropped at the world's first tick,
then, as a test hook, uses the original's admin commands `::submit` and
`::tostar` until a star of level 4 or less lands outside the wilderness
(the dev delay is 200 ticks, but the location and level are random);
prospects it, mines every layer (one stardust each in dev mode, the
discovery bonus of 75 x 99), sees the star removed and the sprite appear,
and takes the sprite's reward (the stardust for cosmic and astral runes,
gold ore and coins); then it rubs the ring of the star sprite ("The star
sprite has already been freed.", the teleport question, No). The live_world drive's login-tick comparison takes
the star's login message out of the native entries: the trace's new
character logs in before the world's first tick. The explorer targets are
crates/headless/explore/star-sprite.toml (the sprite has no spawn: a run
finds it only where a star was mined).

## Rules for changes

- Run `cargo xtask shooting-star-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::shooting_star::`. Preserve the 126
  cases (896 operations).
- Keep the original's order and quirks: the first tick fires a star at
  once (`firstStar`), restoring the `shooting-star` archive when it is not
  empty (a stored `spriteSpawned` spawns the sprite instead); the next star
  comes at `tickDelay` (200 in dev mode, else 25000) only while no sprite is
  out, and a sprite is cleared after `tickDelay * 4 / 3` ticks; `fire` makes
  three bots only when the star was not spawned and wakes the idle ones
  above level 5 (every `isIdle` asked before the first `activate`); the
  discovery bonus (`75 * static Mining`) is given before the level check;
  `reward` runs every fourth pulse, sets the dust to one in dev mode, adds a
  stardust only under 200 held plus banked and lowers the dust after the
  experience; each layer replaces the scenery object, so the pulse's node
  check stops the miner at every layer; the sprite's reward reads the
  inventory amount twice when it is 200 or less.
- Live: run the live_world scenario `shootingstar` and the full
  `--test live_world` (the star fires at the world's first tick and every
  200 ticks in dev mode, in every scenario's world). Keep the drive's
  login-tick filter of the star's login message.

## Evidence, and what it does not show

- `fixtures/shooting-star/oracle.jsonl` (126 cases, 896 operations) is
  recorded by `oracle/shooting-star/generate.py` (`cargo xtask
  shooting-star-oracle`): the six classes, Pulse, DialogueConst, Globals and
  TickUtils compiled unchanged; SkillPulse's members, RandomFunction.roll,
  ServerStore's getters and the SkillingTool constants spliced verbatim.
  Each case runs in a class loader of its own (`oracle.Boot`), so the
  companion object starts fresh; Kotlin's `Random.Default` answers the
  case's declared draws (Boot writes `Random.defaultRandom`), and
  `Math.random()` is the JDK's generator seeded with the case's `mathSeed`
  (the replay uses java.util.Random with the same seed). Every operation's
  trace, result and a snapshot of the star, the dialogue stages, the bonus
  timer and the pulse are compared by `tests/shooting_star.rs`. The cases:
  the first tick at each level, with the bots' states and a stored star
  (Long, Double, String, unknown location, bad level), the next star and
  the sprite's expiry in dev and live delays, login, startup, the
  commands, prospecting, mining (before the star lands, the discovery,
  too low, no pickaxe, the adze, a full inventory with and without dust,
  layers in dev and live mode, the last layer and the sprite, bonus xp,
  the stardust cap, a familiar's boost, the ring blueprint roll, stopping,
  artificial players), the ring's every location condition, the sprite's
  every path and reward (dust amounts, room, each ring bonus, the
  blueprint), StarBonus and StarChartPlugin.
- What it does not establish (`scope` in the provenance): the scene,
  SceneryBuilder's clipping, the NPC, the bot scripts, the interpreter and
  its line split, the timer manager, containers, the teleport and the quest
  checks are recording adapters.

## Not ported

- `ShootingStarBot` (the bot scripts are not ported).
- The ServerStore archives' persistence across restarts and the daily
  clears of `daily-star-ring` and `daily-shooting-star` (in the live world
  the archives live in memory only).
- StarChartPlugin's ComponentPlugin on interface 104 in the live world.
