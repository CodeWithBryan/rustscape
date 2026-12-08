# Crafting: light sources and snelms (`world::crafting_lights`)

Scope: the pinned `content/global/skill/crafting/lightsources/`
(`LanternCrafting.kt`, `LightSourceLighter.kt`,
`LightSourceExtinguisher.kt`, `LightSources.kt`) and
`content/global/skill/crafting/SnelmCraftPlugin.java` (with
`SnelmCraftPulse`), with `SkillPulse`'s `start`, `pulse` and `stop`.
`LightSource.getActiveLightSource` is ported only as the live binding's
search (below). Studded and snakeskin armour are docs/crafting-armour.md.
Tanning and yak armour are docs/crafting-armour.md; the rest of the crafting package is not ported.

| original | here |
|---|---|
| `LightSources` (11 rows), `forId` | `LIGHTS`, `light_for` |
| `SnelmCraftPlugin.DATA` (9 rows) | `SNELMS` |
| the four `newInstance` (`addHandler`, `setOptionHandler`) | `LANTERN_ALLOWED`, `LANTERN_KEYS`, `LIGHTER_ALLOWED`, `LIGHTER_KEYS`, `EXTINGUISH`, the class names |
| `LanternCrafting.handle` | `lantern_handle` |
| `LightSourceLighter.handle` and `light` | `lighter_handle` |
| `LightSourceExtinguisher.handle` | `extinguish_handle` |
| `SnelmCraftPlugin.handle` | `snelm_handle` |
| `SnelmCraftPulse` over `SkillPulse` | `SnelmPulse` (`start`, `pulse`, `stop`) |

The bodies are functions over `crafting_lights::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-lights/oracle.jsonl` (100 cases, about 1,200
  operations) is recorded from the unmodified sources above with the
  unmodified `Pulse`, `SkillPulse`, `NodeUsageEvent`, `Plugin` and
  `Initializable`, with Animation's short constructors spliced verbatim
  and Log's constants and `LitLightSourceEvent` retyped as pinned,
  compiled with Kotlin 1.8.20/JDK 11 (`oracle/crafting-lights/generate.py`,
  `cargo xtask crafting-lights-oracle`), and `cargo test -p rs09-server --test
  all suite::crafting_lights::` replays every case over this module and compares
  each result and each recorded call in order. One operation compares the
  tables row by row and another the registrations.
- What the corpus does not establish (see `scope` in
  `fixtures/crafting-lights/provenance.json`): the player, the inventory,
  the levels, messages, the teleport, the dialogue close, the event
  dispatch, the lock, the experience, `getActiveLightSource` (a declared
  answer), the location (declared coordinates, with a declared region and
  a declared "within distance" flag rather than the arithmetic) and
  `PulseManager.run` are recording adapters answered from declared case
  state. An item's name is a declared table, not the cache's. The driver
  calls each `handle`, `pulse()` and `stop()` itself, not
  `Pulse.update()`, the use-with dispatch or the item option dispatch: the
  corpus does not show the ticks a pulse runs on, that a finished pulse is
  stopped, how the manager replaces a running pulse, or which handler a
  use-with or an item option reaches. The generator is not in
  `oracle/ci.toml`: CI replays the committed fixture but does not
  regenerate it.
- `cargo test -p rs09-server --lib crafting_lights`: one hand-read check.

## Kept behaviour worth knowing

- LanternCrafting is registered under the empty candle lantern (4527),
  the oil lantern frame (4540) and the bullseye lantern without a lens
  (4544). A candle (white 36 or black 38) fills the candle lantern ("You
  place the unlit candle inside the lantern."), an oil lamp (4525) the
  frame and a lens (4542) the bullseye lantern. A cut sapphire (1607) on
  the bullseye lantern needs Crafting 20 and makes the sapphire lantern
  (4700); below 20 it says so and still answers true. Every other pairing
  answers false. The used and the other item are each removed on their
  own.
- LightSourceLighter is registered under the tinderbox and the unlit
  lights and allows the tinderbox and the two candles. The light is the
  item that is not the tinderbox. In the damp region (11059) the tinderbox
  will not work. In the Temple of Ikov's region (10648) within 8 of the
  dark basement spot the player is teleported 23 tiles north and the
  dialogue closed before lighting. Below the light's Firemaking level it
  says "You need a Firemaking level of at least *n* to light this.";
  otherwise the unlit item is swapped for the lit one (the lit one is
  added only if the unlit one was removed) and `LitLightSourceEvent` is
  dispatched either way.
- LightSourceExtinguisher is every item definition's "extinguish" option
  handler. An item that is no light logs a warning and answers false. In
  the Temple of Ikov's region it refuses ("Extinguishing the *active light
  source's name in lower case* would leave you without a light source."),
  and with no active light source, or one without a name, it throws.
  Otherwise the lit item is swapped back for the unlit one.
- SnelmCraftPlugin is registered under each shell twice (once for each
  entry of its row) and allows the chisel. `handle` looks the used item
  up among the shells, locks the player for a tick and runs the pulse.
  The pulse checks the static Crafting level (15, "You need a Crafting
  level of at least 15 in order to do this."), then on its first run says
  "You craft the shell into a helmet.", replaces the shell's slot with the
  snelm (a slot outside the 28 throws) and adds 32.5 experience.

## Live world

`world/live/items/crafting_lights.rs` runs the four `newInstance` when
the class scan names each plugin: LanternCrafting, LightSourceLighter and
SnelmCraftPlugin are in `UseWithHandler.HANDLERS` under their keys
(handlers 17, 18 and 19), and LightSourceExtinguisher is the item
definitions' "extinguish" option handler. The binding has no JVM corpus.

- The packet handler makes the item with the higher id the used one, so
  a candle is always used with the lantern (4527 above 36 and 38), an
  unlit light with the tinderbox when its id is above 590, and a shell
  with the chisel.
- The region is the player's location's (`x >> 6 << 8 | y >> 6`), and
  "within distance" is the same plane at a Euclidean distance of at most
  8. The teleport sets the teleport location; the dialogue close is the
  interpreter's close and the chatbox close.
- `LitLightSourceEvent` is dispatched to the player's entity event hooks
  (docs/entity-events.md); no hook for it is registered in this world.
- `getActiveLightSource` searches the canonical inventory, then the
  equipment, slot by slot, for the first product of `LightSource`
  (`content.data.LightSource`: lit candles, the lit torch, the lit
  lanterns, the oil lamp, the mining helmet), and its name is the item
  definition's of the loaded cache.
- The warning goes to the server log. The lock is the action lock. The
  snelm pulse runs on the player's pulse manager; `start()` runs inside
  the manager's `run` and `SkillPulse.stop()` (the animation reset) when
  the pulse finishes and when the manager stops it. The pulse keeps the
  event's shell item and reads its slot when it runs, so a slot switch in
  between moves the snelm with it. A pulse does not otherwise watch its
  shell.

The live world's `gather` scenario covers it with one character.
`lightman`, at Crafting 20 and Firemaking 4 in Lumbridge, puts a candle
in an empty candle lantern, lights it with the tinderbox, puts it out with
its Extinguish option and chisels a blamish myre shell into a myre snelm
(32 experience shown), switching the shell with bones right after the chisel so the pulse replaces the slot the shell moved to. No live check covers the oil and bullseye
lanterns, the level refusals, the damp platform, the Temple of Ikov or a
pulse another action interrupts.
