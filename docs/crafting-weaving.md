# Crafting: weaving at a loom (`world::crafting_weaving`)

Scope: the pinned `content/global/skill/crafting/WeaveOptionPlugin.java`
with its `WeavePulse` and `WeavingItem`, and `SkillPulse`'s `start`,
`pulse` and `stop`. Studded and snakeskin armour are
docs/crafting-armour.md; light sources and snelms are
docs/crafting-lights.md. Tanning is docs/crafting-armour.md; the rest of the
crafting package is not ported.

| original | here |
|---|---|
| `WeavingItem` (3 rows) | `WEAVING` |
| `newInstance` (`setOptionHandler("weave", this)`) | `OPTION`, the class names |
| `WeaveOptionPlugin.handle` | `handle` |
| the anonymous SkillDialogueHandler's `create`, the base `getAll` | `create` with `Target`, `get_all` |
| `WeavePulse` over `SkillPulse` | `WeavePulse` (`start`, `pulse`, `stop`) |
| `StringUtils.isPlusN` | `is_plus_n` |

The bodies are functions over `crafting_weaving::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-weaving/oracle.jsonl` (1,375 cases, about 20,000
  operations) is recorded from the unmodified source above with the
  unmodified `Pulse`, `SkillPulse`, `Plugin` and `Initializable`, with
  `StringUtils.isPlusN`, SkillDialogueHandler's `getAll`, SkillDialogue's
  constants and `forLength` and Animation's short constructors spliced
  verbatim, compiled with Kotlin 1.8.20/JDK 11
  (`oracle/crafting-weaving/generate.py`, `cargo xtask
  crafting-weaving-oracle`), and `cargo test -p rs09-server --test all
  suite::crafting_weaving::` replays every case over this module and compares each
  result and each recorded call in order. One operation compares the table
  row by row and another the registration.
- What the corpus does not establish (see `scope` in
  `fixtures/crafting-weaving/provenance.json`): the player, the inventory,
  the level, messages, the experience, the diary, SkillDialogueHandler (an
  `open` that records the handler's class, type and items) and
  `PulseManager.run` are recording adapters answered from declared case
  state. `Location.withinDistance` and the diary's `isComplete(1, 0)`
  answer declared flags. An item's name is a declared table (with per-case
  overrides), not the cache's; `Item.getName`, which the original fixes
  when the enum is initialised, is that declared name read when asked. The
  driver calls `handle`, the kept handler's `create` and `getAll`, and
  `pulse()` and `stop()` themselves, not `Pulse.update()`, the option's
  dispatch or SkillDialoguePlugin: the corpus does not show the ticks a
  pulse runs on, that a finished pulse is stopped, that a pulse stops when
  its loom goes, how the manager replaces a running pulse, or which
  amounts and indexes the dialogue passes. The generator is not in
  `oracle/ci.toml`: CI replays the committed fixture but does not
  regenerate it.
- `cargo test -p rs09-server --lib crafting_weaving`: one hand-read check.

## Kept behaviour worth knowing

- `handle` checks nothing and opens the three-option dialogue with the
  empty sack, the basket and the strip of cloth. The dialogue does not
  override `getAll`: "all" is the number of empty sacks held, whatever the
  product.
- `create` casts the option's node to a scenery before it reads the index.
- The pulse asks for the level ("You need a Crafting level of at least *n*
  in order to do this.") before the material: "You need 4 jute fibres to
  weave an empty sack.", "You need 6 willow branches to weave a basket."
  or "You need 4 balls of wool to weave a strip of cloth.". The material is
  its name in lower case with every "ball" made "balls", followed by "s"
  for the sack, "es" for the basket and nothing for the cloth; "a" or "an"
  comes from the product's name in lower case, and an empty product name
  throws.
- It animates (2270) on a run where the tick counter is a multiple of
  five, counted before that run's increment, and weaves one item on every
  fifth run ("You weave the *material* into *a product*."). It counts
  every item it tries, also one whose material could not be removed, and a
  pulse with an amount below one still weaves one.
- A basket woven at loom 8717 within the rendering distance of (3039,
  3287, 0) updates the Falador diary's task (1, 0) when it is not complete
  already, with the diary's own `updateTask`, not the manager's
  `finishTask`. A basket woven with no node throws there.

## Live world

`world/live/items/crafting_weaving.rs` runs `WeaveOptionPlugin.newInstance`
when the class scan names the plugin: the plugin is the scenery
definitions' handler of the "weave" option (a `SceneryPlugin` of the
scenery option dispatch, with OptionHandler's defaults: walk to the
object, no `getDestination`). The binding has no JVM corpus.

- The dialogue is a `dialogue_dsl::skill` handler of the THREE_OPTION type
  (chatbox 304): SkillDialoguePlugin turns a button into the amount and the
  index, and "X" into the amount prompt.
- The pulse runs on the player's pulse manager. `start()` runs inside the
  manager's `run`; `SkillPulse.stop()` (the animation reset) runs when the
  pulse finishes and when the manager stops it. The pulse does not watch
  its loom: no loom is removed in this world.
- `withinDistance` is the same plane and a Euclidean distance of at most
  15 from the player's tile. The item names are the item definitions' of
  the loaded cache. The inventory is the canonical one, the level is the
  dynamic level and the diary is the persisted one.

The live world's `gather` scenario covers it with one character.
`loomman`, at Crafting 36 with four balls of wool, six willow branches and
three jute fibres at the loom (8717) of the farm south of Falador, opens
the chatbox 304 from the loom's "weave" option, is refused an empty sack,
weaves a strip of cloth with "Make 5" (the pulse ends with "You need 4
balls of wool to weave a strip of cloth."; 12 experience) and a basket
with "Make 1" (56), which updates the Falador diary ("Well done! You have
completed a medium task in the Falador area."). No live check covers
"Make X", "all", a sack, the level's refusal, another loom or a pulse
another action interrupts.
