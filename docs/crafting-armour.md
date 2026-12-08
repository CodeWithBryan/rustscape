# Crafting: studded, snakeskin and yak-hide armour, and tanning (`world::crafting_armour`, `world::crafting_tanning`)

Scope: the pinned `content/global/skill/crafting/StuddedArmourPlugin.java`
(with `StuddedArmour` and `StudArmourPulse`), `SnakeSkinPlugin.java`,
`armour/SnakeSkin.java`, `armour/SnakeSkinPulse.java`,
`StitchCraftPlugin.java` and `LeatherCrafting.decayThread`, with
`SkillPulse`'s `start`, `pulse` and `stop`. Leather with a needle is
docs/crafting-leather.md; light sources and snelms are
docs/crafting-lights.md. Also here: `content/region/fremennik/neitiznot/
handlers/YakArmourPlugin.java` (with its `YakArmourPulse`; NeitiznotZone
defines it), `crafting/TanningProduct.java` and
`content/global/handlers/iface/TanningInterface.kt`. Not ported: the
tanners' dialogues (EllisDialogue, SbottDialogue, TannerDialogue: their
Talk-to keeps the not-ported answer) and CraftingGuildListeners (its guild
door with TheDoorDialogues; its tanner "trade" lambda is
`TanningProduct.open`, which the Shops "trade" listener already answers
for the tanner, Ellis and Sbott), and the rest of the crafting package.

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
| `YakArmourPlugin.newInstance`, `handle`, its SkillDialogueHandler's `create` and `getAll` | `YAK_CLASS`, `CURED_YAK_HIDE`, `yak_handle`, `yak_create`, `yak_get_all` |
| `TanningProduct` (8 rows), `forId`, `forItemId`, `open`, `tan` | `crafting_tanning::{PRODUCTS, for_id, for_item_id, open, tan}` |
| `TanningInterface.defineInterfaceListeners` (`on(324)`) and its input handler | `crafting_tanning::{interface, input}` |
| `StudArmourPulse`, `SnakeSkinPulse` and `YakArmourPulse` over `SkillPulse` | `ArmourPulse` with `Kind` (`start`, `pulse`, `stop`) |

The bodies are functions over `crafting_armour::Host`; every call the
original makes outside these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/crafting-armour/oracle.jsonl` (923 cases: the first 422 are
  studded, snakeskin and stitch crafting, unchanged; the last 501 yak
  armour and tanning, with `TanningProduct`, `TanningInterface` and
  `YakArmourPlugin` compiled unmodified) is recorded from the unmodified sources above with the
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

- The yak and tanning cases' adapters: `Player.sendMessage` (recorded as
  `playerMessage`), the diary manager's `finishTask` (recorded; DiaryType
  is a one-constant shell), ContentAPI `amountInInventory` and
  `sendInputDialogue` (its handler kept and called by the driver with a
  number as an Int, a string or null as given), and an InterfaceListener
  whose `on(324)` lambda the driver calls with an opcode and a button. The
  adapter inventory is a map of amounts, so negative amounts (an input of
  -2) "succeed" there; the live inventory's `contains`, `remove` and
  `add` decide them for real. Container.getAmount(null) is 0, as in the
  original.

## Kept behaviour: yak armour and tanning

- YakArmourPlugin is registered under the cured yak-hide (10820), allows
  the needle, and is defined twice by NeitiznotZone (two handlers, the
  first answers). Its dialogue is TWO_OPTION of the legs then the body;
  index 1 is the body (two hides, Crafting 46), anything else the legs
  (one hide, Crafting 43); "all" is the event's used item held (0 for a
  null used item). The pulse's refusals are dialogues ("You need a
  Crafting level of at least *n* in order to do this.", "You need some
  thread to make anything out of leather.", "You don't have the required
  amount of yak-hide in order to do this."; the needle silently), and
  every fifth run it removes the hides, adds the piece, 32 experience,
  decays the thread and says "You make *name in lower case*." through
  `Player.sendMessage`.
- `TanningProduct.tan` clamps the amount to the hides held (reading the
  amount twice when it clamps), returns at 0, says "You don't have any
  *hide* to tan." when the hides are short (only reachable for amounts the
  clamp lets through, such as negative ones), closes the interface, checks
  and takes the coins (1, 3, 15 for snake hide 6287, 20 for everything
  else) and then the hides, adds the product, says "The tanner tans your
  *hide*." or "The tanner tans *n* *hide*s for you.", and finishes
  Lumbridge diary task (1, 2) for soft leather. A button without a
  product (0, 9) throws on 155/196/124/234; 199 opens the prompt anyway
  and its answer then throws.

## Live world

`world/live/items/crafting_armour.rs` runs the three `newInstance` when
the class scan names each plugin: each is in `UseWithHandler.HANDLERS`
under its keys (handlers 14, 15 and 16), and YakArmourPlugin's twice
under the cured yak-hide (handler 30) when the scan names NeitiznotZone
(the zone itself is not ported). Tanning is
`world/live/items/crafting_tanning.rs`: TanningInterface's `on(324)` in
the InterfaceListeners registry (dispatched from `buttons.rs`), its
"Enter the amount:" prompt a numeric `talk::Script::Tan` (a text answer
is the `value as Int` cast failure), `finishTask` the live diaries'
(`Live::diary_finish_task`), and `TanningProduct.open` the Shops
listener's `tanning` service (`shopping.rs`). The bindings have no JVM
corpus.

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
live_world `tanning` trades with Ellis, tans one cowhide (155 on button
1) and two green dragonhides through the amount prompt (199 on button 5,
then 2); `yakarmour` makes a yak-hide body from the TWO_OPTION chatbox
(303, button 10).
