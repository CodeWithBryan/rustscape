# Crafting: pottery (`world::crafting_pottery`)

Scope: the pinned `content/global/skill/crafting/PotteryPlugin.java` (with
its inner `FireOvenPlugin` and `FireUseHandler`), `pottery/PotteryItem.java`,
`pottery/PotteryPulse.java` and `pottery/FirePotteryPulse.java`, with
`SkillPulse`'s `start`, `pulse` and `stop`. Cooking's
`FireOptionPotteryPlugin`, light sources, snelms and the rest
of the crafting package (tanning: docs/crafting-armour.md) are not ported; weaving is
docs/crafting-weaving.md and studded and snakeskin armour
docs/crafting-armour.md, and light sources and snelms
docs/crafting-lights.md.

| original | here |
|---|---|
| `PotteryItem` (5 rows), `forId` | `POTTERY`, `for_id` |
| the three classes' `newInstance` | `WHEELS`, `OVENS`, `UNFIRED`, `SOFT_CLAY`, the class names |
| `PotteryPlugin.handle` | `wheel_handle` |
| `FireOvenPlugin.handle`, `FireUseHandler.handle` | `oven_handle` |
| the two anonymous SkillDialogueHandlers' `create`, `getAll` | `create`, `get_all` with `Dialogue` |
| `PotteryPulse`, `FirePotteryPulse` over `SkillPulse` | `Pulse` (`start`, `pulse`, `stop`) |
| `StringUtils.isPlusN` | `is_plus_n` |

The bodies are functions over `crafting_pottery::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-pottery/oracle.jsonl` (1,677 cases, about 27,000
  operations) is recorded from the unmodified sources above with the
  unmodified `Pulse`, `SkillPulse`, `NodeUsageEvent`, `Plugin` and
  `Initializable`, with `StringUtils.isPlusN`, SkillDialogue's constants
  and `forLength` and Animation's short constructors spliced verbatim,
  compiled with Kotlin 1.8.20/JDK 11 (`oracle/crafting-pottery/generate.py`,
  `cargo xtask crafting-pottery-oracle`), and `cargo test -p rs09-server --test
  all suite::crafting_pottery::` replays every case over this module and compares
  each result and each recorded call in order. One operation compares the
  table row by row and another the registrations with their classes and
  order.
- What the corpus does not establish (see `scope` in
  `fixtures/crafting-pottery/provenance.json`): the player, the inventory,
  the level, messages, the experience, the attribute store, the diary,
  SkillDialogueHandler (an `open` that records the handler's class, type
  and items) and `PulseManager.run` are recording adapters answered from
  declared case state. `Location.withinDistance` answers a declared flag,
  not a distance. An item's name is a declared table (with per-case
  overrides), not the cache's; `Item.getName`, which the original fixes
  when the enum is initialised, is that declared name read when asked. The
  driver calls the three `handle`s, the kept handler's `create` and
  `getAll`, and `pulse()` and `stop()` themselves, not `Pulse.update()`,
  `UseWithHandler.run`, the option's dispatch or SkillDialoguePlugin: the
  corpus does not show the ticks a pulse runs on, that a finished pulse is
  stopped, how the manager replaces a running pulse, or which amounts and
  indexes the dialogue passes. The generator is not in `oracle/ci.toml`:
  CI replays the committed fixture but does not regenerate it.
- `cargo test -p rs09-server --lib crafting_pottery`: one hand-read check.

## Kept behaviour worth knowing

- The wheel's handle checks nothing: it opens the five-option dialogue
  with the five unfired items, and the oven's with the five products. The
  oven's dialogue is the same from the "fire" option and from any unfired
  item used on it: the item that was used does not choose the product.
- The wheel's "all" is the soft clay held, whatever the item; the oven's
  is the amount of the chosen product's unfired item.
- A spin pulse asks for soft clay ("You need soft clay in order to do
  this.") before the level ("You need a crafting level of *n* to make
  this."); a fire pulse asks for the level ("... in order to do this.")
  before the unfired item, which it names by the constant in lower case:
  "You need a pot", "a dish", "a bowl", "a plant" or "a lid in order to do
  this."
- Each pulse animates (896 at the wheel, 899 at the oven) on a run where
  the tick counter is a multiple of five, counted before that run's
  increment, and makes one item on every fifth run. It counts every item
  it tries, also one whose material could not be removed, and a pulse with
  an amount below one still makes one.
- The spin message chooses "a" or "an" from the unfired item's name ("You
  make the soft clay into an unfired bowl."). The fire messages are "You
  put the *unfired name* in the oven." and "You remove a *product name*
  from the oven.", always with "a".
- A bowl spun within the rendering distance of (3086, 3410, 0) sets
  `/save:diary:varrock:spun-bowl`; a bowl fired within it of (3085, 3408,
  0) with that attribute finishes the Varrock diary's task (0, 9), and a
  pot fired there the Lumbridge diary's task (0, 7).

## Live world

`world/live/items/crafting_pottery.rs` runs `PotteryPlugin.newInstance`
when the class scan names the plugin: FireOvenPlugin on the "fire" option
of the four ovens (a `SceneryPlugin` of the scenery option dispatch, with
OptionHandler's defaults: walk to the object, no `getDestination`),
FireUseHandler in `UseWithHandler.HANDLERS` under the four ovens for the
five unfired items and PotteryPlugin under the four wheels for soft clay
(the thirteenth and twelfth handlers there). Neither handler overrides
`getDestination`, so both are admitted to the use-with walk. The binding
has no JVM corpus.

- The dialogues are `dialogue_dsl::skill` handlers of the FIVE_OPTION type
  (chatbox 306): SkillDialoguePlugin turns a button into the amount and the
  index, and "X" into the amount prompt.
- The pulses run on the player's pulse manager. `start()` runs inside the
  manager's `run`; `SkillPulse.stop()` (the animation reset) runs when a
  pulse finishes and when the manager stops it.
- `withinDistance` is the same plane and a Euclidean distance of at most
  15 from the player's tile. The item names are the item definitions' of
  the loaded cache. The inventory is the canonical one, the level is the
  dynamic level, the spun-bowl flag is the player's attribute and the
  diaries are the persisted ones.

The live world's `gather` scenario covers it with one character. `potman`,
at Crafting 8 with three soft clay in the Crafting Guild, uses clay on a
wheel (2642), reads the five names in chatbox 306, is refused a pot lid,
spins a bowl with "Make 1" and two pots with "Make 5" (the pulse ends with
"You need soft clay in order to do this."; 30.6 experience), fires the
bowl from the oven's (2643) "fire" option and the two pots from an unfired
pot used on the oven with "Make 10" (27.6 more; "You remove a empty pot
from the oven."). No live check covers the two diaries or the spun-bowl
attribute at the Barbarian Village potter's house, a multiway area (the
zone's overlay was refused there until PR #63, and no scenario logs in
there yet). Nor does one cover
"Make X", the dish, the plant pot, the other wheels and ovens, or a pulse
another action interrupts.
