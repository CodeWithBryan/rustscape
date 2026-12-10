# Mage Training Arena (`world::mta`)

Scope: the pinned `content/minigame/mta` classes that are not dialogues:
`MageTrainingArenaPlugin` (the entrance doorway, the portals' "enter",
the rewards guardian's "trade-with", the progress hat's options, the maze
guardian's "talk-to" and the statue's "observe"/"reset", `isWalk`,
`getDestination`), `MTAType` (each room's requirements, `enter`, `exit`),
`MTAZone`, `MTAShop` (with its restock pulse and `MTAShopPlugin`) and the
four rooms in `impl/`: `AlchemistZone` (the cupboards and their sessions,
the coin collector, the price pulse), `EnchantingZone` (the shape piles,
the orb hole, the private dragonstones, the bonus-shape pulse),
`GraveyardZone` (the bone piles, the food chute, the falling-bones pulse,
the death penalty) and `TelekineticZone` (the player's own copy of region
13463, the ten mazes, the statue mover, the win, the camera).

| original | here |
|---|---|
| `MageTrainingArenaPlugin.newInstance`, `handle`, `isWalk`, `getDestination` | `new_instance_order`, `configure`, `handle`, `is_walk`, `destination` |
| `MTAType.enter`, `exit`, `hasRequirement`, `forId`, `forZone` | `enter_type`, `exit_type`, `Type::for_id`, `Room::for_zone` |
| `MTAZone.enter`, `leave`, `interact`, `teleport`, `canRequest`, `incrementPoints`, `update` | `zone_enter`, `zone_leave`, `zone_interact`, `zone_teleport`, `can_request`, `increment_points`, `update` |
| `MTAShop` | `shop::{open, close, update, restock, points_pulse, buy, value, update_points, component_handle}` |
| `AlchemistZone` | `alchemist` |
| `EnchantingZone` | `enchanting` (`shape_is_bonus` answers EnchantSpell's `Shapes.forItem(item) == BONUS_SHAPE`) |
| `GraveyardZone` | `graveyard` |
| `TelekineticZone` | `telekinetic` |

Every call outside the classes is a `Host` method named after the call;
the statics (the shop's stock and viewers, each zone object's `type`, the
rooms' `PLAYERS`, guardians, the free convert, the costs, the bonus shape,
the alchemist sessions) are `mta::Statics`, held by the host.

## Rules for changes

- Run `cargo xtask mta-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::mta::`. Preserve the 169 cases. For
  `listeners.rs` run `cargo xtask modern-spells-oracle --check` and
  `suite::modern_spells::` (the 73 `mta-` cases) and live_world
  `mtaalchemy`.
- Keep the original's quirks: `RandomFunction.random(3) < 3` is always
  true, so a pulse with no free item always draws one and the next clears
  it; the alchemist session's indexer starts at 1 and cycles 0..7, with
  `getItem`'s hand-written table for indexers 4 to 7; a logout from the
  playground with coins removes **one** coin (`remove(COINS)`) after
  crediting the points; the shop's wand upgrade with neither the previous
  wand nor a master wand refuses, but with only a master wand it takes the
  points and gives nothing (`ContainerisedItem.remove` of no container is
  false); the shop slot is set to 0 when one is left, so the last item
  sells; `buy` checks every price before the Bones to Peaches flag; the
  rooms' requirement texts (ALCHEMISTS says "Telekinetic Grab"); the
  enchanting chamber's first `update` before the zone has a type is
  silent; `setNodes` destroys the old statue twice; `win` updates the
  overlay twice; a theatre left keeps its "tele-zone" attribute; the
  graveyard's death answers false after taking up to ten points.

## Evidence, and what it does not show

`fixtures/mta/oracle.jsonl` (169 cases) is recorded by
`oracle/mta/generate.py` (`cargo xtask mta-oracle`): the eight classes
compiled unchanged over recording adapters, each case in a class loader of
its own (a fresh class load of the statics); the driver runs the plugin's
handler, the zones' members, the shop's component plugin and close event,
and the submitted pulses' `pulse()` directly. Each operation's result, its
recorded calls and a snapshot of the statics (shop stock and viewers, zone
types, the rooms' players, guardians, costs, free item, bonus shape, the
dragonstone spawns, the alchemist sessions and every player's theatre) are
compared by `tests/mta.rs`. `Collections.shuffle`'s generator is seeded by
the case and its draws recorded; `RandomFunction` draws are declared.

Not established (the provenance's `scope`): the zone monitor's calls, the
pulses' scheduling, the dynamic region's content, the statue's pathing
(`Pathfinder.find` answers are declared), interfaces and packets in a
world, and the guardian dialogues (their own corpora).

`MTAListeners.kt` (`listeners.rs`: the maze guardian's "talk-to" and
destination, MTASpellListeners' playground alchemy) is checked by the 73
`mta-` cases of `fixtures/modern-spells` (`cargo xtask
modern-spells-oracle`, `suite::modern_spells::`; docs/spells.md has its
rules), because the alchemy runs through the standard book's
`SpellListeners.run`.

## Not ported

Live (`world/live/items/mta.rs`, `MtaWorld`): the arena's statics, with
the playground's prices shuffled at install when `MageTrainingArenaPlugin`
is in the scan, and MTAListeners' playground alchemy over them (live_world
`mtaalchemy`). The rest of the plugin, the zones, the shop, the pulses
and the theatre are not bound yet: `rs09-server --world` refuses them by
name; the playground's free convert stays unset while its pulse does not
run. MTAListeners' maze guardian "talk-to" is not live (the guardian lives
only in the theatre, and its destination reads the moving NPC's tile, see
docs/content-porting.md).
