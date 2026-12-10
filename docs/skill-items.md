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
| `content/data/tables/BirdNest.java`, `BirdNestScript.kt` (library: docs/global-items2.md) | `global_items2::everyday::{search, drop_nest}` | BirdNestScript's "search" registered (`items/everyday.rs`), `BirdNest.drop` from the woodcutting pulse (`items/woodcutting.rs`) |

The live handlers are registered at boot in the class scan's order
(`Live::install_skill_items`) and reached through `UseWithHandler.run`'s
item-on-item pulse (both orders of the pair are looked up, as the original's
`HANDLERS.get(used) ?: HANDLERS.get(with)`).

## Evidence, and what it does not show

- `fixtures/skill-items/oracle.jsonl` is recorded from the unmodified
  sources over a recording world (oracle/skill-items: Player, the inventory
  as a map of amounts with a declared `free` and `room`, the packet
  dispatch, `playAudio` and `UseWithHandler.addHandler` are adapters). Its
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
  spear." and the stage-2 dialogue. `SkillcapePerks.isActive`
  answers false by name (docs/live-world.md's perks default).
- The bird nest drop is a 1 in 282 roll per log: the scenario cannot force
  it, so only the global-items2 corpus (`nestDrop`) and the binding's code
  cover it.

## Not ported

Everything else of item 6 of the skills audit is listed in the progress
report until it lands here.
