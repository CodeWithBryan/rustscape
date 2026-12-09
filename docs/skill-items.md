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
  and always answers true.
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
  behaviour.
- The live binding has no corpus of its own. live_world `skillitems` plays
  it: a red egg nest and a seed nest searched (egg, one of the seeds, the
  empty nests), a full inventory refused; a bronze pickaxe head used on a
  handle; a chisel used on 5kg then 2kg granite, and a refusal with three
  free slots.
- The bird nest drop is a 1 in 282 roll per log: the scenario cannot force
  it, so only the global-items2 corpus (`nestDrop`) and the binding's code
  cover it.

## Not ported

Everything else of item 6 of the skills audit is listed in the progress
report until it lands here.
