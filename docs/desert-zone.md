# Desert heat (`world::desert_zone`)

Scope: the pinned `content/region/desert/handlers/DesertZone.java`: its
MapZone "Desert Zone" (`enter` and `leave` of a player, `configure` with
the borders 3063,2725 to 3544,3115 and their ten exceptions), the static
heat pulse `DesertZone$1` (a `Pulse(3)`), `effect`, `getDelay`,
`evaporate` and `drink`.

| original | here |
|---|---|
| `configure`'s borders, exceptions and `pulse.stop()` | `BORDERS`, `EXCEPTIONS`, `configure` (live: `install_desert_zone`) |
| `enter`, `leave` | `enter`, `leave` |
| the pulse's `pulse()`, `effect`, `getDelay` | `pulse`, `delay` |
| `evaporate`, `drink` | `evaporate`, `drink` |

## Rules for changes

- Run `cargo xtask desert-zone-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::desert_zone::`; the live binding runs
  live_world's `desertheat` scenario. Preserve the 30 cases (134
  operations).
- Keep the original's quirks: `enter` of a player past tutorial stage 71
  answers true without the delay, the list or the pulse (a player who
  skipped or finished the tutorial is at 71 or below, so this only spares
  an odd save); entering adds the player to `PLAYERS` again when already
  there (each leave removes one entry); the pulse is restarted, started
  and submitted only when it is not running; `leave` removes the attribute
  even for a player never entered; the pulse skips a player without
  `tutorial:complete`, with an interface open, a chatbox or a movement
  lock, before reading the delay; the effect needs the delay strictly below
  the tick; it sets the next delay first (116 ticks plus 17 per desert
  shirt, robe or boots worn), evaporates every full vessel held (one of
  each, in `VESSILS` order, with its lower-cased name less "of water"),
  then drinks from the first waterskin with water (the skin two ids up,
  animation 829, the message, sound 2401); with nothing drunk it gives the
  empty-skin advice or the get-a-waterskin advice and hits for
  `random(1, 12)` south of y 2990, else `random(1, 8)` (so 1 to 11 or 1 to
  7), then the thirst message; the pulse finishes only on an empty list.

## Evidence, and what it does not show

- `fixtures/desert-zone/oracle.jsonl` (30 cases, 134 operations) is
  recorded by `oracle/desert-zone/generate.py` (`cargo xtask
  desert-zone-oracle`): DesertZone compiled unchanged over recording
  adapters (ZoneBuilder.configure, MapZone's base, ZoneBorders with its
  exceptions, the Pulse's running flag, GameWorld's ticks and pulser,
  declared `RandomFunction.random(a, b)` draws, ItemDefinition names,
  ContentAPI `impact` and `playAudio`, and the Player members). The driver
  calls the pulse's `pulse()` directly. `tests/desert_zone.rs` replays
  every case over this module.
- What it does not establish (`scope` in the provenance): the zone
  monitor and the exceptions' effect on it, the pulse's scheduling, the
  hit, the animation and the sound in a world.

## Live world

`world/live/items/desert_zone.rs`: the zone (registered with its
exceptions when the scan names DesertZone), its pulse state in the round,
and the pulse run among the tick listeners after SmokeDungeon's with
Pulse.update's counting (every third tick once started; stopped when it
answers true). That place in the tick is a deviation: the original runs it
on the world pulser. ContentAPI `impact` is `manualHit` then the hurt
sound; `playAudio` is the synth sound with delay 0 and one loop.

A player already cleared at logout (`finishClear`: `Entity.clear`, then
the zone monitor's logout leave) does not enter: here its walk can still
finish a region move in the same tick, and an enter then would keep a
departed player in PLAYERS (the pulse then reads a slot that is gone; the
region-access dialogue explorer's carpet and Shantay targets found it).

live_world `desertheat`: `deserthot` (a jug of water and a full waterskin)
and `desertdry` (nothing held) step inside the desert; after the delay the
jug evaporates and `deserthot` drinks, `desertdry` hears the advice and
takes the thirst's hit. No live check wears the desert robes, crosses an
exception or stands south of y 2990.

## Not ported

Nothing else in the class.
