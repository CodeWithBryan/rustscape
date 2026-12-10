# Skill-side item handlers (`world::skill_items`)

## Rules for changes

Read this section before changing this area: it lists the checks to run and
what must be preserved.

- For the skill-side item handlers (world/skill_items, their live binding
  world/live/items/skill_items.rs and the `skillitems` live_world scenario,
  tests/live_world/skill_items.rs) run `cargo test -p rs09-server --test all
  suite::skill_items::` and `cargo xtask skill-items-oracle --check` with
  Python/JDK 11 (the generator pins `-XX:hashCode=2`), and
  `RS09_LIVE_SCENARIOS=skillitems` of live_world. Preserve every case of
  the corpus (the count is in the provenance) and the original's quirks:
  PickaxeRepairPlugin removes the handle and the head and adds the pickaxe
  whatever the removals answer (an unknown head adds item 0), and removes
  the head with the event item's own amount; GraniteSplittingPlugin tests
  the used item twice (2kg, then 5kg), asks freeSlots before each removal,
  and always answers true; DragonShieldDialogue sends the hammer line
  without returning, reads `args[0]` after it, and in stage 0/10 locks and
  animates before the removals; GodswordDialogue's blade branch returns
  without setting a stage (a later Continue runs stage 0 again), the
  shard branch's `addExperience` is the two-argument overload while the
  blade's passes `true`, and a missing piece ends the dialogue before the
  message.
  AmmoMouldOnFurnace faces the furnace's center before any check, tests
  the quest, the level and the mould in that order, and its pulse
  (delay 1) has no stop of its own: ticks 0, 3, 4 and 7 act, tick 10
  ends it or starts over at tick 0, and the removal at tick 7 removes the
  event item's own amount (the cannonballs and the experience only when it
  succeeds). BarbSpearListener answers true for any bar, opens a
  one-option dialogue whose label is resent ("a Bronze Spear") with the
  prompt "What would you like to make?" and turns the hasta's model on
  either dialogue; `create` indexes the dialogue's items (an index outside
  them fails); BarbSpearPulse closes the interfaces on every requirement
  check, spends its first `reward` setting `delay = 4`, moves the stage
  from 1 to 2 only, and resets the animation (`Animation(-1, HIGH)`) when
  it stops.
  The Ectofuntus: BoneGrinderListener's `onUseWith(SCENERY, LOADER,
  *boneIDs)` registers the loader as the used item, so a bone used on the
  loader finds nothing (only "fill" grinds); `handleFill` with the bones
  held runs the auto pulse (on the player's STANDARD slot) that submits
  the fill pulse to the world's pulser and force-walks to `Location(x, y)`
  (plane 0, as the original), sets its own `delay` from the animation
  durations and ends by filling again; the hand-run pulses use the
  CUSTOM_1 slot; `handleEmpty` removes the three attributes and locks
  before its pulse, and adds the bonemeal only when the pot's removal
  succeeds. EctoplasmFillPlugin (defined by PhasmatysZone's `newInstance`)
  animates and messages before its `Pulse(3, player)`, which fills one
  bucket per run. PhasmatysZone's worship takes the first inventory slot
  holding a bonemeal (`Bones.forBoneMeal`, first row of that meal), checks
  ectoplasm and bonemeal in the original's order, and gives 4x the bones'
  experience with the three-argument `addExperience`, then counts the
  ectophial charge (`GlobalData` ecto charges).
  SpiritShieldBlessListener's altar lambda sends the Prayer-level message
  without returning (the shield is blessed anyway) and answers false when
  a removal or the addition fails; the anvil lambda's dialogue action acts
  on button 2 only (the options' first child), removes the event item with
  its own amount, adds the shield whatever the addition answers, fails on a
  sigil without a name and writes a missing product name as "null" in the
  news. GhostDiscipleDialogue casts `args[0]` to the NPC first, gives the
  tokens (charges x 5) through `hasSpaceFor` and `inventory.add` whatever
  the addition answers, keeps stage 0 when "collect" finds no room (the
  next Continue starts the fountain talk), and `npc()` with a null `npc`
  field speaks as its key 1686. TokenCollectOption answers true for every
  option and opens the dialogue with `(npc, true)` only for "collect".
  Without the amulet of ghostspeak PhasmatysZone opens the dialogue by the
  NPC's id with the NPC alone (docs/live-world-zones.md), so "Collect"
  then reaches the dialogue's Talk-to branches, not TokenCollectOption.
- CalquatKeg answers true whether or not the fruit is removed (the knife
  stays); WatermelonOnSack checks the static Farming level 23 and stops at
  the first failed removal or addition; HaySackOnSpear removes the spear
  after the stabbed sack's message, whatever that removal answers;
  OilFishingRodListener's two anonymous pulses run with delay 1 and always
  answer false (the pulse manager keeps them until something stops them):
  the oil's works on its second `pulse()` (removing the event's two items,
  then adding the vial and the oily rod), the snail's (started only with a
  sample bottle held) animates on its first and takes the snail and the
  bottle on its fourth, adding the slime whatever that answers. GodswordHiltAttachPlugin answers false on a null used
  item, on either item not held (`containsItem` with its amount) and when
  the first slot's `replace(null, slot, false)` does not give back that
  very item object (then `update()`), without trying the second slot; the
  hilt id minus 8 is the godsword, "a"/"an" is `StringUtils.isPlusN` of
  its name ("an Hilted sword"). GodswordDismantlePlugin answers true
  always, ignores a negative slot or a slot holding another id
  (`getNew(slot)`, which throws past the container), needs one free slot
  and adds the blade and the hilt in one `add(...)` whatever it answers.
- FirelighterPlugin takes the lighter from whichever item is not the logs
  (`FireLighter.forLighter`'s null, a NullPointerException, for a pair
  without a lighter), removes the lighter and the logs in one
  `remove(...)` (each removal tried) and adds the coloured logs only when
  both went. LavaScalePlugin adds `RandomFunction.random(3, 6)` shards (3
  to 5) and answers true always; the AntifireMakePlugin its `newInstance`
  defines (keyed by the shards, allowed nodes the four antifire doses)
  upgrades every potion of the used-with dose at once (`getReq`: 4, 3, 2
  or 1 shards a potion, 4 for any other id), removing shards and potions
  whatever that answers, and gives 27.5 Herblore experience per shard.
- PoisonedWeaponListeners poisons at most 5 of the base (`min(5,
  amount)`), the product chosen by the poison's index (p, p+, p++);
  only when that removal succeeds does it remove the poison (whatever
  that answers), add the product and the vial with `addItemOrDrop` and
  send "You poison the {name}." (the name lowercased; a null name throws
  after the additions). The cleaning cloth turns at most 5 poisoned items
  back into their base whatever the removal answers, and answers false
  for an item of no set.
- ImpJarCreatePlugin answers true always. On a scenery (its keys are the
  children of the still's wrapper 5908, live from the scenery definition,
  and the still 5909) only the lamps, swamp tar, imp repellent and the
  butterfly jar do anything, by the still's varp 425 (0 empty, 32 lamp
  oil, 64 repellent): the repellent and the jar replace the item in the
  event item's slot (`replace(item, slot)`, fired; a slot outside the
  inventory throws), the tar is removed, a lamp is filled only while any
  of the four unlit lamps is held (not necessarily the used one). On an
  item: a sieve (6097) as the used-with item makes anchovy oil from 8
  paste and a vial; anchovy oil as the used item on a flower removes the
  flower with the event's amount and puts the repellent in the oil's
  slot. Every other pair does nothing.
- FruitCutting: the listener's lambda answers true and opens
  FruitCuttingDialogue with ContentAPI `openDialogue` (the interpreter
  closes, then the EmptyPlugin hands the file `handle(0, -1)`); the file
  never changes its stage, so every handle resends interface 140's texts
  and items and reopens it before acting on the button the file receives
  (the clicked child less one: 1 slices, 2 dices), and the file stays open
  after a cut. A banana (chunk -1) is chopped on the first handle with no
  interface. `getItemName(fruit).lowercase()` is read for each text (a null
  name throws there); the removal is of one fruit and the slices are added
  with the enum's amount (4 pineapple rings), the chunks with 1.
- BoltPouchListener's use-with takes the first of the four slots whose
  quantity varbit (2469-2472) is 0, or whose stored id (the saved
  attribute `boltpouch-slotN`) is the bolt's with a quantity under 255,
  and removes `min(held, 255 - quantity)` of the bolt (a removal of 0 when
  none is held still succeeds, setting the same quantity and the id); with
  no slot it says the pouch is full and answers true either way. "destroy"
  sends the destroy dialogue and adds an action that acts on button 3
  only: the pouch's removal (the event's item), the sound 2381, then each
  slot with a quantity dropped as a ground item at the player's location,
  its varbit zeroed (saved) and its attribute removed. BoltPouchInterface:
  `onOpen(433)` updates the ammo slot (its name or "Nothing", the amount
  red when 0) and each pouch slot (the first slot's name is the Item's,
  the others the definition's; a stored id without a name throws there);
  remove and wield reset a slot holding a quantity without an id with the
  logged error and "ERROR: Invalid bolt ID. Please report this.", wield
  tests the bolt's requirements, adds to an equipped stack of the same
  bolt with `replaceSlot` (the sum wraps before `coerceAtMost`), else
  needs a free slot only when other ammo is worn, unequips it and adds the
  bolts with the equipment's `add(item, true, 13)`, and updates the
  interface after (also when the addition failed); unwield unequips the
  ammo. Every handler answers true.
- FurClothingInterface (`fur`): `newInstance` puts the plugin on 477's
  definition; `open` sends `ITEMS` (359 entries, each product at the slot
  `handle` maps it from, null elsewhere) with `generateItems(..., 477, 26,
  12, 33, 5000)`, then, for each `FUR_CLOTHING` in order whose fur text was
  not coloured yet, colours it (`colorize("%G...")`: GREEN, the text,
  `</col>` and a trailing space) when the fur is held (`inInventory` with
  the entry's amount). The original runs that loop in `GlobalScope.launch`
  beside the caller; the port runs it in line after the items. `handle`
  answers false for a slot with no piece, else true: opcode 196, 124, 199
  buy 1, 5, 10 (the fur checked, then the coins, each "You don't have
  enough fur for that." / "You can't afford that." as a dialogue; the coins
  removed only when the fur was; the product added; the dashing kebbit cape
  finishes the Varrock diary's task (2, 2) even when the addition failed),
  155 values (the product's name, "null" without one, and the fur's name
  lower-cased: a fur without a name throws). Live, its `open` runs from its
  only opener, AsyffDialogue's stage 20 (docs/asyff-dialogue.md).
- Every call outside a handler body is a `skill_items::Host` method with no
  default; the live host answers each through the canonical inventory, the
  packet dispatch and the synth sound, and refuses nothing it reaches.
- The use-with handler ids of this binding are 60 and up (super::milking's
  `use_handler_handle`).
- The bird nests (BirdNestScript's search and BirdNest.drop) are
  `world::global_items2`'s (docs/global-items2.md); their live binding is
  `world/live/items/everyday.rs`, played by this scenario's first part.

## What is ported

| Original | Rust | Live |
| --- | --- | --- |
| `content/global/skill/gather/PickaxeRepairPlugin.kt` | `pickaxe::handle`, `pickaxe::product`, `HANDLE`, `ALLOWED` | `UseWithHandler` on the handle 466, allowed nodes the six heads |
| `content/global/handlers/item/withitem/GraniteSplittingPlugin.java` | `granite::handle`, `KEYS`, `ALLOWED` | `UseWithHandler` on the 2kg and 5kg granite, allowed node the chisel |
| `content/global/skill/smithing/DragonShieldDialogue.java` (key 82127843) | `anvil::shield_open`, `anvil::shield_handle` | a dialogue plugin of the native interpreter (`AnvilDialogue`), opened by SmithingPlugin's handle (`items/smithing.rs`) with `(1 or 2, used)` |
| `content/region/asgarnia/trollheim/handlers/gwd/GodswordDialogue.java` (key 62362) | `anvil::godsword_open`, `anvil::godsword_handle` | the same, with the `used` field kept by the plugin's body |
| `content/global/handlers/item/withobject/AmmoMouldOnFurnace.kt` | `ammo::use_with`, `ammo::get_all`, `ammo::create`, `ammo::CannonballPulse` | `onUseWith(SCENERY, steel bar, furnaces)` in the listener registry (`CannonballUse`), the one-option skill dialogue (`dialogue_dsl::skill`), the pulse on the player's STANDARD slot (`run_content_pulse`) |
| `content/global/skill/smithing/BarbSpearListener.kt`, `BarbSpearPulse.kt` | `barb_spear::use_with`, `open`, `get_all`, `create`, `get_name`, `barb_spear::SpearPulse` (SkillPulse's start, pulse and stop) | `onUseWith(SCENERY, bars, 25349)` (`SpearUse`), the skill dialogue with the overridden `getName`, `pulseManager.run` (`start()` then the submission), the delay read back by the runner after each pulse; Otto's stages are `dialogue_dsl::otto`'s |
| `content/region/morytania/phas/handlers/BoneGrinderListener.kt` | `ecto::{fill, wind, status, empty}`, `ecto::GrinderPulse` (the four pulses), `BONES` | `on(LOADER "fill", GRINDER "wind"/"status", BIN "empty")` and the inverted `onUseWith` in the listener registry (`GrinderOn`, `GrinderUse`), the pulses on the player's STANDARD or CUSTOM_1 slot or the world's pulser (`run_ecto_pulse`) |
| `content/region/morytania/phas/handlers/EctoplasmFillPlugin.java` | `ecto::handle_fill`, `ecto::EctoplasmPulse` | `UseWithHandler` on the five slime objects (OBJECT_TYPE), allowed node the bucket, handler id 62 |
| `content/region/morytania/phas/handlers/PhasmatysZone.java` (`worship`, its `case 5282`) | `ecto::worship` | the zone's interact decision `Decision::Worship` (`content_zones.rs`), deferred to the whole world (`Deferred::EctoWorship`); the zone's other cases stay as they were |
| `content/region/morytania/phas/dialogue/GhostDiscipleDialogue.java`, `content/region/morytania/phas/handlers/TokenCollectOption.java` | `ghost::{open, handle, collect}` | the dialogue plugin `GhostDialogue` (key 1686, init in the scan's order), the handler put on NPC 1686's definition as "option:collect" (`run_content_npc_handler` -> `Live::token_collect`), PhasmatysZone's ghost branch (`Ctx::phasmatys_ghost`, items.rs, for Talk-to; `Deferred::PhasmatysGhost` from the legacy NPC arrival's zone check, ground_items.rs, for "Collect") |
| `content/global/handlers/item/withobject/SpiritShieldBlessListener.kt` | `spirit_shield::{bless, attach, attach_action}` | both `onUseWith(SCENERY, ...)` in the listener registry (`ShieldBless`, `SigilAttach`), the interpreter's `sendOptions` and `addAction` (`SigilAction`), `Repository.sendNews` |
| `content/global/handlers/item/withitem/CalquatKeg.kt`, `WatermelonOnSack.kt`, `HaySackOnSpear.kt`, `OilFishingRodListener.kt` | `withitem::{calquat, watermelon, hay_sack, oil_rod, snail}`, `withitem::ItemPulse` | each `onUseWith(ITEM, ...)` in the listener registry (`WithItemUse`), the oil and snail pulses on the player's pulse manager (`run_ecto_pulse`, delay 1) |
| `content/global/handlers/item/withitem/GodswordHiltAttachPlugin.java`, `content/global/handlers/item/GodswordDismantlePlugin.java` | `godsword::{attach, dismantle}`, `HILTS`, `BLADE`, `GODSWORDS` | `UseWithHandler` on the blade 11690 (ITEM_TYPE), allowed nodes the four hilts, handler id 63, the event's item objects compared by identity; "option:dismantle" put on the four godswords' definitions (`GodswordDismantle`, items.rs) |
| `content/global/handlers/item/withitem/FirelighterPlugin.java`, `LavaScalePlugin.java` (with its `AntifireMakePlugin`) | `usewith::{firelighter, lava_scale, antifire}`, `LIGHTERS`, `ANTIFIRES` | `UseWithHandler`s on the five lighters (allowed node the logs, handler id 64), the pestle and mortar 233 (allowed node the scale, 65) and the shards 14768 (allowed nodes the doses, 66), registered at LavaScalePlugin's place in the scan |
| `content/global/handlers/item/withitem/PoisonedWeaponListeners.kt` | `withitem::{poison, clean}`, `POISON_SETS` | both `onUseWith(ITEM, ...)` in the listener registry (`WithItemUse`), `addItemOrDrop` through the ported ContentAPI |
| `content/global/handlers/item/withitem/ImpJarCreatePlugin.java` | `impjar::handle`, `ALLOWED`, `FLOWERS` | `UseWithHandler` on the paste and the flowers (ITEM_TYPE) and on 5908's children and 5909 (OBJECT_TYPE), handler id 67; the varp through the ported ContentAPI |
| `content/global/handlers/item/withitem/FruitCutting.kt` (FruitCuttingListener, FruitCuttingDialogue) | `fruit::{use_with, handle}`, `FRUITS` | `onUseWith(ITEM, Fruit.cutable, KNIFE)` in the listener registry (`WithItemUse`), the dialogue a native DialogueFile (`FruitFile`) of the player's interpreter, interface 140's clicks reaching it through the Continue packet |
| `content/global/handlers/item/BoltPouchListener.kt`, `content/global/handlers/iface/BoltPouchInterface.kt` | `bolt_pouch::{open, destroy, destroy_action, store, on_open, button}`, `ALLOWED`, `SLOTS` | `on(9433, ITEM, "open"/"destroy")` and `onUseWith(ITEM, 9433, *bolts)` in the listener registry (`PouchOn`, `PouchUse`), the destroy action on the interpreter (`PouchDestroyAction`), `onOpen(433)` and `on(433)` in the interface listeners (`PouchInterface`); the equipment through the live equipment context (`live/equipment.rs`) |
| `content/global/handlers/iface/FurClothingInterface.kt` | `fur::{open, handle}`, `CLOTHING`, `items` | `ComponentDefinition.put(477)` (`FurPlugin` on 477's definition, `install_fur_clothing`), its `handle` from the interface's button dispatch (live/buttons.rs), its `open` after AsyffDialogue's open of 477 (world/live/ported/asyff_dialogue.rs) |
| `content/data/tables/BirdNest.java`, `BirdNestScript.kt` (library: docs/global-items2.md) | `global_items2::everyday::{search, drop_nest}` | BirdNestScript's "search" registered (`items/everyday.rs`), `BirdNest.drop` from the woodcutting pulse (`items/woodcutting.rs`) |

The live handlers are registered at boot in the class scan's order
(`Live::install_skill_items`) and reached through `UseWithHandler.run`'s
item-on-item pulse (both orders of the pair are looked up, as the original's
`HANDLERS.get(used) ?: HANDLERS.get(with)`).

## Evidence, and what it does not show

- `fixtures/skill-items/oracle.jsonl` is recorded from the unmodified
  sources over a recording world (oracle/skill-items: Player, the inventory
  as a map of amounts with a declared `free` and `room`, the packet
  dispatch, `playAudio` and `UseWithHandler.addHandler` are adapters; for
  the godsword plugins the case's `slots` stand for the inventory's slots,
  an event item being its slot's object when the slot holds its id). Its
  scope is in the provenance. It establishes each handler's calls and their
  order and what `newInstance` registers; it does not establish
  `UseWithHandler.run`, the original Container arithmetic or any live
  behaviour. For AmmoMouldOnFurnace and BarbSpearListener the listener
  registry, `SkillDialogueHandler`, the pulse managers and the attributes
  are adapters too: the driver finds the registration, calls the lambda,
  the dialogue's `create`/`getAll`/`getName` and the pulse's `pulse()` and
  `stop()` itself (the adapter's `pulseManager.run` calls `start()`). The
  skill dialogue's display, buttons and amounts and the pulse runner's
  ticks are the live world's (`dialogue_dsl::skill`, `pulses`), covered by
  their own corpora, not this one. SkillPulse is an adapter with the
  pinned constructor, `start`, `pulse` and `stop` spliced verbatim; the
  item names are the case's declared names.
- FruitCuttingDialogue is driven through a DialogueFile adapter: the
  driver's `fileNext` calls the file's `handle` with the button the file
  receives; the interpreter's own handle (its `buttonId - 1`, the
  end-of-dialogue test, topics) is the native interpreter's, covered by the
  dialogue corpus, and the live part clicks interface 140's children 2 and
  3 to reach buttons 1 and 2. It is opened by an item on an item, so the
  dialogue explorer cannot drive it either.
- The anvil dialogues are opened by an item on an anvil, not by Talk-to,
  so the dialogue explorer (crates/headless/explore) cannot drive them;
  the scenario's anvil part plays both.
- The live binding has no corpus of its own. live_world `skillitems` plays
  it: a red egg nest and a seed nest searched (egg, one of the seeds, the
  empty nests), a full inventory refused; a bronze pickaxe head used on a
  handle; a chisel used on 5kg then 2kg granite, and a refusal with three
  free slots; at the Varrock anvil 2783 the shield halves joined into a
  dragon square shield (level 60), two godsword shards joined, the joined
  shard and the third made into the blade, and the extra Continue's
  "You didn't have all the required items."; at the Al Kharid furnace
  11666 a steel bar refused without Dwarf Cannon, then (quest complete,
  Smithing 35, a mould) "Make 1" making four cannonballs with the three
  messages; at the Barbarian Village anvil 25349 (3082, 3411) a bronze bar
  refused before Otto's spear training, then (stage 1) the dialogue's
  "a Bronze Spear", "Make 1" making a bronze spear with "You make a Bronze
  spear." and the stage-2 dialogue; at the Ectofuntus a bone and a pot
  ground by "fill" on the loader 11162 (3660, 3525, 1) through the whole
  auto cycle (the three messages, the bonemeal, the refill's "You have no
  bones to grind.") and the grinder's "Status" afterwards; two buckets
  filled at the basement slime 17116 (3676, 9885, 0); a worship (bucket
  and pot back) and a refusal without ectoplasm at the Ectofuntus 5282.
  At the Lumbridge church altar 36972 a holy elixir blesses the spirit
  shield (Prayer 85); at the Varrock anvil 2783 an arcane sigil is refused
  at Prayer 89, then (Prayer 90, Smithing 85) "Yes" attaches it with the
  item dialogue.
  A ghost disciple (1686) by the Ectofuntus, with the amulet of ghostspeak
  and three ecto charges: Talk-to asks for the tokens and gives 15
  ectotokens, then "Collect" answers that none were earned; without the
  amulet Talk-to opens the fountain talk through PhasmatysZone, and so
  does "Collect". The
  dialogue explorer topic `ghost-disciple-dialogue`
  (crates/headless/explore) walks every branch on the ground floor and
  upstairs (22 paths, worst ok).
  `withitems` makes the calquat keg (fruit on knife), the stabbed hay sack
  (sack on bronze spear), the scarecrow (Farming 23, the watermelon on the
  stabbed sack), the oily fishing rod (with the vial back) and the
  blamish snail slime (thin snail on pestle and mortar), with their
  messages. `hiltman` uses the Armadyl hilt on the godsword blade ("an
  Armadyl godsword"), dismantles it (its third option) into blade and
  hilt, and uses the blade on the hilt for the godsword again.
  `lavaman` uses the red firelighter on logs (red logs) and logs on the
  green firelighter (green logs). LavaScalePlugin and AntifireMakePlugin
  are bound but not played live: the lava scale 14695, its shards 14768
  and the extended antifires (14753-14759) are past this cache's item
  definitions, so `Container.parse` drops them from a save (the part
  checks the scale it saves is not held) and nothing in the world gives
  them; their branches are the corpus's only.
  `poisoner` uses weapon poison on ten bronze arrows (five poisoned, the
  vial back, the message), then the cleaning cloth on them (the five
  arrows back).
  `impjarman` uses eight anchovy paste on the sieve with a vial (anchovy
  oil), then the oil on flowers (the imp repellent in the oil's slot).
  `stillman` stands by the still's wrapper 5908 at (2937, 3210, 0) in
  Rimmington's chemist's house and uses swamp tar on it ("You refine some
  swamp tar into lamp oil.", varp 425 to 32), an oil lamp (filled), imp
  repellent (the vial back) and a butterfly jar (an impling jar): the
  event's scenery is the wrapper's child for the player (PacketProcessor's
  `getChild`). ImpJarCreatePlugin has no `getDestination`, so it is in
  live/items/use_with.rs's `movement` list (the still's first handler).
  `fruitman` uses a pineapple on the knife (interface 140 opens with
  "Slice the pineapple"), clicks child 2 for four pineapple rings, uses
  the knife on a lemon and clicks child 3 for lemon chunks, then uses the
  banana on the knife (sliced at once), with the three messages.
  `pouchman` uses bronze bolts on the bolt pouch and the pouch on iron
  bolts (both stored), opens the pouch (interface 433 shows "Bronze
  bolts" and "Iron bolts"), wields the first slot (the ammo slot holds the
  20 bolts), removes the second (the iron bolts back), unwields the ammo,
  stores the bronze bolts again and destroys the pouch with "Yes" on the
  destroy dialogue (child 3 of 94). BoltPouchInterface's `onOpen(433)`
  runs here right after the interface manager's open returns (it needs
  the skill items host), so its texts and items follow the open packet,
  where the original's `Component.open` runs `InterfaceListeners.runOpen`
  before sending it; it is armed only by the pouch's "open" (any other open
  of 433 is refused by name).
  `furman` talks to Asyff (554) in Varrock, asks for hunting clothing
  (interface 477 opens with "Polar kebbit" and "Dashing kebbit" green), buys
  a polar camo top, values the spottier cape, is refused five tops ("You
  don't have enough fur for that."), and after talking again buys the
  spottier cape.
  The basement's slime blocks walking: the scenario stands its player next
  to the pool. `SkillcapePerks.isActive`
  answers false by name (docs/live-world.md's perks default).
- The bird nest drop is a 1 in 282 roll per log: the scenario cannot force
  it, so only the global-items2 corpus (`nestDrop`) and the binding's code
  cover it.

## Not ported

- The ectophial's "empty" teleport script is not played live:
  `EctophialListener` is bound (world/live/ectophial.rs, docs/global-items.md)
  but Ghosts Ahoy has no quest class in the original, so its requirement
  never passes; the `skillitems` part `ectophial_part` plays the refill at
  the Ectofuntus and the refusal.
- The explorer cannot set the ecto charges, so the token branches are
  covered by the corpus and the `skillitems` scenario only.

Everything else of item 6 of the skills audit is listed in the progress
report until it lands here.
