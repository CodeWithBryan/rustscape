# Crafting: leather with a needle (`world::crafting_leather`)

Scope: the pinned `content/global/handlers/iface/LeatherCraftPlugin.java`,
`content/global/handlers/iface/LeatherCraftInterface.java`,
`content/global/skill/crafting/LeatherCraftDialogue.java`,
`armour/LeatherCrafting.java` (`DragonHide`, `SoftLeather`, `decayThread`),
`armour/SoftCraftPulse.java`, `armour/HardCraftPulse.java` and
`armour/DragonCraftPulse.java`, with `SkillPulse`'s `start`, `pulse` and
`stop`. Spiky vambraces are docs/crafting-wares.md. Tanning
(`TanningProduct`, `TanningInterface`) and yak armour are
docs/crafting-armour.md (the tanners' dialogues are not ported); light
sources and snelms are docs/crafting-lights.md; the rest is
not ported; pottery is docs/crafting-pottery.md, weaving
docs/crafting-weaving.md, and studded armour, snakeskin and
`StitchCraftPlugin` docs/crafting-armour.md, and light sources and snelms
docs/crafting-lights.md.

| original | here |
|---|---|
| `LeatherCrafting.SoftLeather` (7 rows), `forButton` | `SOFT`, `soft_for_button` |
| `LeatherCrafting.DragonHide` (12 rows), `forLeather` | `HIDES`, `hide_for_leather` |
| the three classes' `newInstance`, `getIds` | `LEATHERS`, `NEEDLE`, `INTERFACE`, `DIALOGUE`, the class names |
| `LeatherCraftPlugin.handle` | `handle` |
| `LeatherCraftInterface.handle`, its amount handler | `button`, `input` |
| `LeatherCraftDialogue.open`, `handle`, its two amount handlers | `LeatherDialogue::open`, `handle`, `input` |
| `LeatherCrafting.decayThread` | `decay_thread` |
| the three pulses over `SkillPulse` | `CraftPulse` with `Kind` (`start`, `pulse`, `stop`) |
| `StringUtils.isPlusN` | `is_plus_n` |

The bodies are functions over `crafting_leather::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-leather/oracle.jsonl` (1,632 cases, about 21,000
  operations) is recorded from the unmodified sources above with the
  unmodified `core.api.Container`, `InputType`, `Pulse`, `SkillPulse`,
  `NodeUsageEvent`, `Plugin` and `Initializable`, with ContentAPI's
  `getAttribute`, `setAttribute`, `submitIndividualPulse` and Boolean
  `sendInputDialogue`, `StringUtils.isPlusN` and DialoguePlugin's Player
  constructor and `init` spliced verbatim, compiled with Kotlin 1.8.20/JDK
  11 (`oracle/crafting-leather/generate.py`, `cargo xtask
  crafting-leather-oracle`), and `cargo test -p rs09-server --test all
  suite::crafting_leather::` replays every case over this module and compares each
  result and each recorded call in order. One operation compares the two
  tables row by row and another the registrations with their classes.
- What the corpus does not establish (see `scope` in
  `fixtures/crafting-leather/provenance.json`): the player, the inventory,
  the level, messages, dialogues, the interface manager and its chatbox,
  the item models and texts, the experience, the attribute store, the
  diary, the amount prompts, the dialogue interpreter and
  `PulseManager.run` are recording adapters answered from declared case
  state. An item's name is a declared table (with per-case overrides), not
  the cache's; `Item.getName`, which the original fixes when the Item is
  constructed, is the same declared name read when asked. The driver calls
  the plugin's `handle`, the interface's `handle`, a new dialogue
  instance's `open` and the last one's `handle`, a prompt's handler (with
  an Integer or a String) and `pulse()` and `stop()` themselves, not
  `Pulse.update()` or `DialogueInterpreter.handle`: the corpus does not
  show the ticks a pulse runs on, that a finished pulse is stopped, how
  the manager replaces a running pulse, or what the interpreter does with
  a dialogue's answers. The generator is not in `oracle/ci.toml`: CI
  replays the committed fixture but does not regenerate it.
- `cargo test -p rs09-server --lib crafting_leather`: one hand-read check.

## Kept behaviour worth knowing

- The plugin opens the soft interface when either item is leather, the
  "hard" dialogue when either is hard leather, and otherwise the "dragon"
  dialogue with the id of the item that was used. When the dragon leather
  is the item used with (the needle is the one used), the dialogue is
  opened with the needle's id: it shows three models of item 0 with item
  0's name and every one of its buttons answers false.
- The soft interface runs its pulse without checking anything: an opcode
  that is none of the four is the amount 0, and a pulse with an amount
  below one still crafts once. "Make X" submits its pulse with
  `submitIndividualPulse`; the others use the pulse manager directly.
- A soft pulse refuses a level with "You need a crafting level of *n* to
  make a *name*." in lower case; for a name that takes "an" the sentence
  ends after "an" and names nothing. It ends silently without a needle or
  leather, and asks for thread in a dialogue. The hard pulse is the same
  for level 28 and the hardleather body. A dragon pulse asks for the
  level, the needle, the thread and the leather, each in a dialogue, and
  names the product with its capitals.
- Every pulse closes the interface each time its requirements hold,
  animates (1249) on a run where the tick counter is a multiple of five,
  counted before that run's increment, and crafts on every fifth run.
- A soft or hard pulse counts every craft it tries, also one whose leather
  could not be removed; a dragon pulse counts only the crafts it made.
- Gloves, boots and vambraces are "a pair of *name*"; a dragon vambrace is
  "a pair of *name*'s". The other dragon messages choose "a" or "an" from
  the name in lower case.
- A reel of thread has five uses, kept in `/save:threadCharges`: each
  craft takes one, and when none is left a thread is removed ("You use a
  reel of your thread.") and the count is five again. Without a thread to
  remove the count goes below zero and is stored.
- A pair of leather gloves finishes the Lumbridge diary's task (1, 3).
- The hard dialogue's buttons are 6 (one), 4 (five), 3 (the prompt) and 2
  (all the hard leather held); any other button runs the pulse with 0. The
  dragon dialogue's are 4 to 7 for the body, 8 to 11 for the vambraces and
  12 to 15 for the chaps (the prompt, ten, five, one); a button outside
  them answers false after the chatbox was closed.
- A prompt answered with a text throws a ClassCastException.

## Live world

`world/live/items/crafting_leather.rs` adds LeatherCraftPlugin to
`UseWithHandler.HANDLERS` under the needle for the six leathers (the
eleventh handler there), puts LeatherCraftInterface on 154 as its
component plugin and registers LeatherCraftDialogue in
`DialogueInterpreter.PLUGINS` under 48923 (the second dialogue plugin
there, beside SkillDialoguePlugin), each when the class scan names it. The
binding has no JVM corpus.

- The dialogue is a `dialogue::PluginBody` over the live world: the
  interpreter makes a new instance for the player on `open` and gives it
  the chatbox's buttons.
- The pulses run on the player's pulse manager. `start()` runs inside the
  manager's `run`; `SkillPulse.stop()` (the animation reset) runs when a
  pulse finishes and when the manager stops it.
- The interface's and the hard dialogue's Make-X are the input prompt with
  `InputType.NUMERIC`, the dragon dialogue's with `InputType.AMOUNT`; an
  answer in text is the ClassCastException, reported as the handler's
  failure.
- The item names are the item definitions' of the loaded cache, also for
  the soft products, whose Items the original names when the enum is
  initialised. The inventory is the canonical one, the level is the
  dynamic level, the thread charges are the player's attribute and the
  diary is the persisted one.

The live world's `gather` scenario covers it with one character.
`hideman`, at Crafting 30 with a needle, a thread, two leather, a hard
leather and three green dragon leather, opens 154 with the needle on
leather, is refused a coif in a dialogue, makes two pairs of gloves with
"Make All" (27.6 experience, the thread kept), opens the hard dialogue and
makes a hardleather body with its button 6 (35), and opens the dragon
dialogue, whose body button refuses the level in a dialogue. No live check
covers Make-X, a reel of thread running out, the diary task, the other
products, a dragonhide craft or a pulse another action interrupts.
