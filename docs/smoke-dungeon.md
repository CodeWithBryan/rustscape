# Smoke Dungeon (`world::smoke_dungeon`)

Scope: the pinned `content/global/skill/slayer/dungeon/SmokeDungeon.java`:
its MapZone "zmoke dungeon" (`enter` and `leave` of a player,
`configure`), the static smoke pulse `SmokeDungeon$1` and the well and rope
handler `SmokeDungeon$2` its `newInstance` defines.

| original | here |
|---|---|
| `SmokeDungeon$2.newInstance`'s handler lines, `handle` | `KEYS`, `climb`, `handle` (live: `slayer_entrances::Class::Smoke`) |
| `enter`, `leave`, `configure`'s `pulse.stop()` | `enter`, `leave`, `configure` |
| the pulse's `pulse()`, `effect`, `setDelay` | `pulse` |

## Rules for changes

- Run `cargo xtask smoke-dungeon-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::smoke_dungeon::`; the live binding runs
  live_world's `smokedungeon` scenario. Preserve the 14 cases (83
  operations).
- Keep the original's quirks: entering adds the player to `PLAYERS` again
  when already there (a second enter makes two entries, each leave removes
  one); the pulse is restarted, started and submitted only when it is not
  running; the pulse skips a player with an interface open, a chatbox or a
  movement lock before reading the delay; the effect needs the delay
  strictly below the tick and no face mask; it sets the next delay first,
  then draws `random(2)` (1: a second draw picks the chat, then the
  message), then hits for 10 whatever the draw; the pulse finishes only on
  an empty list; `leave` closes the overlay and removes the attribute even
  for a player never entered; the handler answers true for any id and
  never reads the option.

## Evidence, and what it does not show

- `fixtures/smoke-dungeon/oracle.jsonl` (14 cases, 83 operations) is
  recorded by `oracle/smoke-dungeon/generate.py` (`cargo xtask
  smoke-dungeon-oracle`): SmokeDungeon compiled unchanged over recording
  adapters (the definitions' handler map, ClassScanner.definePlugin,
  ZoneBuilder.configure, MapZone's base, the Pulse's running flag,
  GameWorld's ticks and pulser, declared `RandomFunction.random` draws,
  `hasFaceMask` and the Player members). The driver calls the pulse's
  `pulse()` directly. `tests/smoke_dungeon.rs` replays every case over
  this module.
- What it does not establish (`scope` in the provenance): the zone
  monitor, the pulse's scheduling, the overlay, the hit and the teleport in
  a world.

## Live world

`world/live/items/smoke_dungeon.rs`: the zone (registered when the scan
names SmokeDungeon) over the borders, its pulse state in the round, and the
pulse run among the tick listeners after GraveController with
Pulse.update's counting (every third tick once started; stopped when it
answers true). That place in the tick is a deviation: the original runs it
on the world pulser. The handler lines are put on 36002 and 6439 by
`items/slayer_entrances.rs` (`Class::Smoke`, the teleport location and one
message).

live_world `smokedungeon`: `smokeone` climbs down the Pollnivneach well,
sees the message, the dungeon and overlay 118, and is hit for 10 once the
delay has passed. No live check climbs the rope or wears a face mask.

## Not ported

Nothing else in the class.
