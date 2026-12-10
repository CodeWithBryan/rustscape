# Raw ingredients (`world::ingredients`)

Scope: the pinned `SoftclayPlugin` (clay with a bowl, bucket or jug of water), `FieldPickingPlugin` (its 63
`PickingPlant` rows: wheat, cabbages, potatoes, onions, flax, bananas, nettles, pineapples and the rest, and the
budding branch's "take-cutting") and `MillingListener` (grain and sweetcorn in a windmill's hopper, its controls and
the flour bin).

| original | here |
|---|---|
| SoftclayPlugin's constructor and `newInstance` (allowed node 434, ITEM_TYPE on 1921, 1929, 1937) | `CLAY`, `WATERS` (registered live by `Live::install_ingredients`) |
| `SoftclayPlugin.handle(event)` | `softclay_handle` |
| its SkillDialogueHandler's `create(amount, index)` and `getAll(index)` | `softclay_dialogue_create`, `softclay_dialogue_get_all` |
| the `Pulse(2, player)` the dialogue runs, and `create(player, event)` | `ClayPulse::pulse`, `softclay_create` |
| `PickingPlant` and FieldPickingPlugin's `newInstance` | `PLANTS`, `plant_for`, `picking_options` |
| `FieldPickingPlugin.handle(player, node, option)` | `pick` |
| the world pulse it submits, and `handleFlaxPick` | `PickPulse::pulse`, `flax_pick` |
| `MillingListener.defineListeners` | `MILL_INTERACTIONS`, `MILL_USES` (registered live by `Live::define_milling_listener`) |
| `useHopperControl`, `fillHopper`, `fillPot` | `mill(host, Mill, used)` |

## Rules for changes

- Run `cargo xtask ingredients-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::ingredients::`; the live binding runs live_world's `ingredients` scenario. Preserve the 635 cases (2,668
  operations).
- Keep the original's quirks: SoftclayPlugin picks the water by three `if`s in the order bucket, bowl, jug (the last
  match wins) and reads `getUsedItem().getId()` before `getBaseItem().getId()` (either null is a
  NullPointerException); it checks the clay before the water, and `Objects.requireNonNull` of no water throws only
  after the clay is held. One clay is made at once; any other amount (none included) opens the dialogue. The Lumbridge
  diary task (0, 6) is asked before the region (12341).
- FieldPickingPlugin answers true for a delayed, inactive, full or slotless pick, false only for an id outside its
  table. The flax delay is 2 ticks, every other 3. A potato is a potato seed (5318) when `random(10)` is 0. Nettles
  read the hands slot three times and sting unless the worn item's name contains "glove" (a null name throws). Flax
  is never made inactive by the handle; the pulse depletes it when the charge is above `1000 + random(2, 8)`, resets
  the charge to 1000 and removes it for 30 ticks. Banana tree 2077 is replaced by 2073 and then 2073 by 2078 for
  300 ticks; the three bloom plants become their id minus one, permanently swapped.
- MillingListener's controls take one hopper load at a time, capped at 30 minus the other milled kind; a hopper
  holding something else still plays the sound and sets varp 695. The flour bin takes the pot before it looks at the
  bin, so an empty bin eats the pot (and sets the varp to 0). `fillHopper` names the hopper's contents with
  `getItemName`, so a failed removal with an empty hopper says "There is already dwarf remains in the hopper." (item
  0) in the original.

## Evidence, and what it does not show

- `fixtures/ingredients/oracle.jsonl` (635 cases, 2,668 operations) is recorded from the original by
  `oracle/ingredients/generate.py` (`cargo xtask ingredients-oracle`): the three classes, Pulse, NodeUsageEvent and
  IntType compiled unchanged over recording adapters; ContentAPI's `animate`, `getAttribute`, `setAttribute`,
  `inInventory` and `getItemName` and RandomFunction's two `random`s are spliced verbatim. `tests/ingredients.rs`
  replays every case over this module and compares each result and each recorded call in order. The cases: the
  registrations; each water from each side at and away from Lumbridge with and without the diary task, one clay with
  no water, and dialogue creates of 1, 3, 5, 0 and -1 over held clay and water with the pulse run to its end; two
  clays, clay with coins and no used item; the world changing under the pulse; every plant picked active and
  inactive with its pulse, and refused by a full inventory; nettles with leather gloves, gauntlets, grey gloves and an
  unnamed item; the delay attribute around the tick; an unknown id; no space and no free slot; the potato's draw;
  flax at eight charges and three draws and picked three times; each hopper control with nine hopper and bin states;
  each flour bin by option and by a pot, with eight pot and bin states and a refused add; each hopper with grain and
  sweetcorn, held and not, empty and full; a whole windmill run.
- What the corpus does not establish (`scope` in `fixtures/ingredients/provenance.json`): every call outside the
  bodies is a recording adapter answered from the case, item names are a declared table, and the driver calls the
  handlers and pulses directly: no option dispatch, interaction script, pulse timing, scenery replacement in the
  world, container arithmetic or persistence is run.
- `cargo test -p rs09-server --lib ingredients`: the plant table.

## Live world

`world/live/items/ingredients.rs`: at boot, when scan.initializable names the class, SoftclayPlugin's handler
(`use_handlers`, handler id 35, reached through `UseWithHandler.run`'s item-on-item pulse) and FieldPickingPlugin on
the 64 definition keys (a handler on a definition comes before the generic options); when scan.contentInterfaces names
MillingListener, its two interactions as `defineInteraction` metadata (executed by the player's script processor,
`Interaction::Milling` in world/live/scripts.rs, as the gathering listeners are) and its two use-with lambdas. The
host is the live world: the canonical inventory and equipment, item names from the definitions, messages, the synth
sound, `setVarp` with save, the attribute store, the Lumbridge diary, the region, the tick count, the scenery node's
`active` and `charge`, `Scenery.transform` and `SceneryBuilder.replace` over the cache scene, the lock, the
animator, the ResourceProducedEvent, the manual poison hit and `RandomFunction.RANDOM`. The skill dialogue is
`dialogue_dsl::skill` (ONE_OPTION); the clay pulse runs on the player's pulse manager, the pick pulse on the world
pulser, and each ends when its player leaves or is inactive.

live_world `ingredients` (coded): `clayone` (one clay and a bucket of water), `claytwo` (two clay and jugs through
the dialogue's "Make 1"), `cabbage`, `flaxpick`, `millgrain` (grain in the Lumbridge windmill's hopper, then its
controls) and `millflour` (a saved milled grain into a pot at the bin). No live check covers the other plants, the
respawns, nettles, the diary task, sweetcorn or the other windmills.
