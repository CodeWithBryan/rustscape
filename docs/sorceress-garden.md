# Sorceress's Garden (`world::sorceress_garden`)

Scope: the pinned `content/minigame/sorceress` package, all seven files: GardenObjectsPlugin (its
`defineListeners` handlers on the sq'irk trees, the fountain, the shelves and the herbs, their pulses and "garden"
logout listeners, the SeasonDefinitions and HerbDefinition tables, the nested SqirkJuicePlugin, SqirkMakingDialogue
and OsmanDialogue), SorceressGardenObject (the four gates), SorceressElementalNPC (its ElementalDefinition paths,
`configure`, `canTeleport`, `tick`, `sendTeleport` and `getRespawnLocation`), SorceressApprenticePlugin,
SorceressApprenticeDialogue (with its static `teleport`), DelMontyDialogue and SorcceresDialouge. OsmanDialogue's
Prince Ali Rescue stages are ported in the library and replayed, and live since the quest's port
(docs/prince-ali-rescue.md).

| original | here |
|---|---|
| `defineListeners` | `define_listeners` (with `listeners()`), handlers `handle` |
| the handlers' anonymous pulses, `sendTeleport`'s, the expel and apprentice teleports | `Pulse` / `PulseKind` (`update`, `pulse`) |
| the "garden" logout listener | `Logout`, `logout` |
| SqirkJuicePlugin | `juice` |
| SorceressGardenObject | `gate` |
| SorceressApprenticePlugin, `SorceressApprenticeDialogue.teleport` | `apprentice_new_instance`, `apprentice_option`, `teleport` |
| SorceressElementalNPC | `configure`, `can_teleport`, `tick`, `send_teleport`, `respawn_location`, `ELEMENTALS` |
| the five dialogue classes | `Talk` (`open`, `handle`; OsmanDialogue in `sorceress_garden/osman.rs`) |
| every outside call | `Host` |

## Rules for changes

- Run `cargo xtask sorceress-garden-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::sorceress_garden::`; the live binding runs live_world's `sorceressgarden`. Preserve the 170 cases (1359
  operations).
- Keep the original's quirks: pick-fruit adds the fruit at the pulse's second run, teleports at the fourth and
  unlocks twice at the fifth; the experience is added before the pulse (Thieving, then Farming, with the player's
  modifier); a herb gives two of `HERBS_ITEMS` (`RandomFunction.random(0, size)`, so the list's repeated entries
  weigh twice) and only Farming experience; the fountain's pulse runs every tick and teleports to 3321,3141 at its
  tenth run; the gates check the static Thieving level and answer an item message (10692) below it, else
  `handleAutowalkDoor` (its answer unread); the apprentice's "teleport" needs the saved `apprentice` flag, then
  `hasRequirement(PRINCE_ALI_RESCUE)` with its message; the ladder's "climb-up" does nothing and answers true;
  `canTeleport` reads the target's location again in every clause and only compares the four straight directions
  within three tiles ahead; the elemental's tick runs `super.tick()` first and skips inactive, interaction-locked
  and dead players and those it has no clear projectile line to; the respawn is by id range (5533-5538 autumn,
  5539-5546 spring, 5547-5552 summer, 5553-5558 winter; any other id is null); SqirkJuicePlugin checks the glass
  before the fruit count, removes the fruit then the glass and adds the juice without checking either result;
  Osman's reward is every juice held times its season's experience, removed season by season; the dialogues'
  `npc(...)` speaks with the first id when no NPC was cast (FRIENDLY up to id 8591).

## Evidence, and what it does not show

- `fixtures/sorceress-garden/oracle.jsonl` (170 cases, 1359 operations) is recorded by
  `oracle/sorceress-garden/generate.py` (`cargo xtask sorceress-garden-oracle`): the seven files compiled unchanged
  with Kotlin 1.8.20/JDK 11 over recording adapters (the provenance's `scope` lists them). The cases: the class
  scan's registrations; pick-fruit in every season (with the player leaving, inactive, a full inventory, twice);
  the fountain; the shelves (with and without a free slot); every herb with its draws; each gate below, at and
  above its level; the apprentice's option and ladder; every dialogue path of the apprentice, the sorceress, Del
  Monty, SqirkMakingDialogue and Osman (the sq'irk talk at stages 0 and 100 and every quest stage); the juice per
  season without a glass, without enough fruit and with enough; Osman's reward; the elementals' construction,
  configure and respawn for every id and one outside the table; `canTeleport` over a grid in each direction; the
  tick's filters and its teleport pulse. `tests/sorceress_garden.rs` replays every case over this module.
- What it does not establish: the option dispatch, the pulse runner, the dialogue interpreter, NPC movement along
  the path, line of sight, the teleports, the interfaces or the quest repository in a world.

## Live world

`world/live/items/sorceress_garden.rs`: the handlers in the InteractionListeners registry (`GardenFn`), the gates'
and the ladder's OptionHandlers (`SceneryPlugin::Garden`, no `getDestination` override), the apprentice's
"option:teleport" as a content NPC handler (`ported/npc_options.rs`), SqirkJuicePlugin as use-with handler 69
(`items/milking.rs` dispatches it), the dialogues as native DialoguePlugins, the pulses as world pulses of
`GameWorld.Pulser` (bodies in live/host.rs's chain, stopped when their player leaves), the "garden" listeners
among the player's logout listeners. The host: the canonical inventory and skills (experience with the
modifier), the saved `apprentice` flag, the quest repository, the lock, the overlay, interface close and minimap
state, the teleport location, the dialogue interpreter, the door autowalk, the combat projectile and line of
sight, the entity visuals and the shared generators. Named deviation: the elementals are the start-up world's
spawned base NPCs of their ids; `install_sorceress_garden` applies `configure` (the path-bound movement path and
`walks`) to each, and their tick (`subclasses.rs`) runs `tick` (the base NPC tick, then the scan).

live_world `sorceressgarden`: `sgapprentice` (spoken to the apprentice, Prince Ali Rescue done) is teleported
into the garden by the apprentice and out by the fountain; `sglowgate` (Thieving 1) is refused the spring gate;
`sggate` walks through the winter gate; `sgpicker` picks a winter sq'irk (the fruit, Thieving and Farming
experience, the teleport out); `sgspotted` is caught by a patrolling winter elemental; `sgjuicer` squeezes five
winter sq'irks into juice (Cooking experience) and gives it to Osman for Thieving experience. No live check covers
the herbs, the shelves, the other seasons or the dialogues' other paths.

Dialogue explorer: `crates/headless/explore/sorceress-garden.toml` walks every path of the apprentice (before and
after Prince Ali Rescue), the sorceress and Osman (Prince Ali Rescue stages 0 and 100): 40 paths, all ok. Del Monty
has no target: the original's dialogue never ends (every Continue answers "Meow." again).

## Not ported

No live check walks OsmanDialogue's Prince Ali Rescue stages (they read the quest's stage and call
`Quest.setStage`, the repository's monotonic set, as `world/live/items/prince_ali_rescue.rs` does).
SorceressElementalNPC is not registered
as a start-up NPC class (see the deviation above); elementals constructed later would be base NPCs.
