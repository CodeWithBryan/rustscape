# Crafting: studded and snakeskin armour (`world::crafting_armour`)

Scope: the pinned `content/global/skill/crafting/StuddedArmourPlugin.java`
(with `StuddedArmour` and `StudArmourPulse`), `SnakeSkinPlugin.java`,
`armour/SnakeSkin.java`, `armour/SnakeSkinPulse.java`,
`StitchCraftPlugin.java` and `LeatherCrafting.decayThread`, with
`SkillPulse`'s `start`, `pulse` and `stop`. Leather with a needle is
docs/crafting-leather.md; light sources and snelms are
docs/crafting-lights.md. Tanning, yak armour and the rest of the crafting
package are not ported.

| original | here |
|---|---|
| `StuddedArmour` (2 rows), `forItem` | `STUDDED`, `studded_for` |
| `SnakeSkin` (5 rows) | `SKINS` |
| the three `newInstance` (`addHandler`) | `STUDS`, `NEEDLE`, `SNAKESKIN`, `LEATHER`, the class names |
| `StuddedArmourPlugin.handle` | `studded_handle` |
| its SkillDialogueHandler's `create` and `getAll` | `studded_create`, `studded_get_all` |
| `SnakeSkinPlugin.handle` | `skin_handle` |
| its SkillDialogueHandler's `create`, `getAll` and `getName` | `skin_create`, `skin_get_all`, `skin_label` |
| `StitchCraftPlugin.handle` | `stitch_handle` |
| `LeatherCrafting.decayThread` | `decay_thread` |
| `StudArmourPulse` and `SnakeSkinPulse` over `SkillPulse` | `ArmourPulse` with `Kind` (`start`, `pulse`, `stop`) |

The bodies are functions over `crafting_armour::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-armour/oracle.jsonl` (422 cases, about 4,300
  operations) is recorded from the unmodified sources above with the
  unmodified `LeatherCrafting`, `core.api.Container`, `Pulse`,
  `SkillPulse`, `NodeUsageEvent`, `Plugin` and `Initializable`, with
  ContentAPI's `getAttribute` and `setAttribute`, SkillDialogue's
  constants and `forLength` and Animation's short constructors spliced
  verbatim, compiled with Kotlin 1.8.20/JDK 11
  (`oracle/crafting-armour/generate.py`, `cargo xtask
  crafting-armour-oracle`), and `cargo test -p rs09-server --test all
  suite::crafting_armour::` replays every case over this module and compares each
  result and each recorded call in order. One operation compares the
  tables row by row and another the registrations.
- What the corpus does not establish (see `scope` in
  `fixtures/crafting-armour/provenance.json`): the player, the inventory
  (`remove(Item...)` takes each item it can and answers whether it took
  all), the level, messages, plain dialogues, the interface manager, the
  experience, the attribute store, SkillDialogueHandler (an `open` that
  records the handler's class, type and items) and `PulseManager.run` are
  recording adapters answered from declared case state. An item's name is
  a declared table (with per-case overrides), not the cache's. The driver
  calls each `handle`, the kept handler's `create`, `getAll` and
  `getName`, and `pulse()` and `stop()` themselves, not `Pulse.update()`,
  the use-with dispatch or SkillDialoguePlugin: the corpus does not show
  the ticks a pulse runs on, that a finished pulse is stopped, how the
  manager replaces a running pulse, which amounts and indexes the dialogue
  passes, or which handler a use-with reaches. The generator is not in
  `oracle/ci.toml`: CI replays the committed fixture but does not
  regenerate it.
- `cargo test -p rs09-server --lib crafting_armour`: one hand-read check.

## Kept behaviour worth knowing

- StuddedArmourPlugin is registered under leather chaps (1095) and the
  leather body (1129) and allows steel studs (2370). Its `handle` looks the
  armour up from the event's base item (the node used with): a base item
  that is not an item, or is the studs themselves (chaps used on studs),
  throws. With exactly one piece of that armour held it creates one at
  once; otherwise it opens the one-option dialogue of the studded piece,
  whose "all" is the number of studs held and whose index is not read.
- The studded pulse asks for the level ("You need a Crafting level of at
  least *n* to do this."), the studs ("You need studs in order to make
  studded armour.") and, silently, the armour. When it starts it says "You
  use the studs with the *base item's name in lower case*.". Every fifth
  run it removes the armour and one stud each on its own (the one can go
  without the other), and when both went adds the studded piece with its
  experience and "You make a *studded name in lower case*." ("a" whatever
  the name).
- SnakeSkinPlugin is registered under the snakeskin (6289) and allows the
  needle. Its `handle` opens the five-option dialogue of the boots,
  vambraces, bandana, chaps and body, labelled "Boots", "Vambs",
  "Bandana", "Chaps" and "Body" (any other item is "Body"); "all" is the
  number of snakeskins held. An index outside the five throws.
- The snakeskin pulse asks for the level with a dialogue ("You need a
  crafting level of *n* to make this."), the needle (silently), thread
  ("You need thread to make this.") and the skins ("You need *n*
  snakeskins in order to do this."), and closes the open interface on
  every check that passes. Every fifth run it removes the skins, adds the
  product with its experience and decays the thread, with no message of
  its own. Both pulses animate (1249) on a run where the tick counter is a
  multiple of five, count every item they try, and make one item for an
  amount below one.
- StitchCraftPlugin is registered under the needle after
  LeatherCraftPlugin and allows soft leather (1741). Its `handle` puts the
  used item's id under "leatherId" and opens interface 154; a null used
  item throws.

## Live world

`world/live/items/crafting_armour.rs` runs the three `newInstance` when
the class scan names each plugin: each is in `UseWithHandler.HANDLERS`
under its keys (handlers 14, 15 and 16). The binding has no JVM corpus.

- The packet handler makes the item with the higher id the used one
  (`flipped` in `PacketProcessor`), and `UseWithHandler.run` looks the
  used item up first. So the studs (2370) are always the used item and
  the chaps or body the base item, whichever was dragged: the original's
  throw for studs as the base item is not reached from the packet. The
  snakeskin (6289) is always used on the needle, either way round. Soft
  leather (1741) used with the needle reaches the needle's list, where
  LeatherCraftPlugin comes first, allows it and always answers true, so
  StitchCraftPlugin's `handle` is never reached.
- The dialogues are `dialogue_dsl::skill` handlers of the ONE_OPTION
  (chatbox 309) and FIVE_OPTION (306) types; the snakeskin one overrides
  `getName`.
- The pulses run on the player's pulse manager. `start()` runs inside the
  manager's `run`; `SkillPulse.stop()` (the animation reset) runs when the
  pulse finishes and when the manager stops it. A pulse does not watch its
  item (a loose `Item` node is always active). The names are the item
  definitions' of the loaded cache; the inventory is the canonical one,
  the level is the dynamic level and the thread charges and the leather id
  are the player's attributes.

The live world's `gather` scenario covers it with one character.
`studman`, at Crafting 53 in Lumbridge with a needle, thread, three steel
studs, leather chaps, two leather bodies and six snakeskins, studs the one
pair of chaps with no dialogue (42 experience), studs a body from the
one-option chatbox (40), and makes a snakeskin bandana from the
five-option chatbox opened by the needle on a snakeskin (45). No live check covers
"Make X", "all", the level's or the thread's refusals, the thread running
out, the other snakeskin pieces or a pulse another action interrupts.
