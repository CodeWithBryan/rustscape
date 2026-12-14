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
  `mtaalchemy`. For the live binding (`world/live/items/mta.rs`, the
  `Decision::Mta` of `world/live/content_zones.rs`, `Grounds::mta_stones`
  and `mta_statues`) run `suite::zone_claims::` and live_world
  `mtaarena`, `mtashop`, `mtatheatre`, `mtahat` and `mtaalchemy`.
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

## Live, and not ported

Live (`world/live/items/mta.rs`: `MtaWorld`, `Arena` as `mta::Host`,
`MtaArea` as the rooms' MapZone behaviour), installed when
`MageTrainingArenaPlugin` is in the scan:

- the arena's statics, with the playground's prices shuffled at install
  (EnchantingZone's class load first), and MTAListeners' playground
  alchemy over them (live_world `mtaalchemy`);
- `newInstance`'s option handlers in its order: the entrance doorway
  10721 (`AgilityHandler.walk` through `content_agility_walk`), the four
  portals' "enter" (`MTAType.enter`), the rewards guardian's "trade-with"
  and the maze guardian's "talk-to" (super::ported::npc_options' deferred
  call), the progress hat's "destroy"/"talk-to", the statue's
  "observe"/"reset";
- the Alchemists' Playground, the Enchantment Chamber and the Creature
  Graveyard as zones of the live monitors (`ZoneBuilder.configure`: their
  borders, enter, leave, teleport, the graveyard's death), and their
  `interact`: a scenery option through super::content_zones'
  `Decision::Mta` (deferred with the whole world, like BrimhavenArena), an
  inventory item through super::items' zone check (the playground's
  "isn't yours to wield");
- the rooms' pulses (prices and free item, the bonus shape, the falling
  bones) and the dragonstones' respawn pulses on the content tick, after
  the smoke dungeon's (`mta_tick`): `Pulse.update`'s counting, not at the
  pulser's turn, the deviation docs/smoke-dungeon.md names;
- the private dragonstones as ground items whose `isAutoSpawn`, `isActive`
  and `respawn` overrides are answered from `Grounds::mta_stones`
  (`respawn` queues the stone in `mta_respawned` for the tick); a stone
  whose owner logged out still respawns: its private construction packet
  is dropped (the original writes it to the closed session), live_world
  `mtaarena` logs out in the chamber and reads the log tap until the
  respawn has run;
- EnchantSpell's `Shapes.forItem` and `incrementPoints` (super::magic_plugins),
  refused by name only when the arena is not installed;
- `MTAShop`: the rewards guardian's "trade-with" (its fourth option) and
  RewardsGuardianDialogue's open reach `shop::open`: the shop's own
  Component(197) with `ShopPlugin` (MTAShopPlugin: value 155, buy 196 through
  super::super::buttons) and `ShopClose` (the viewers' close event, queued in
  `Inner::mta_shop_closed` because the interfaces' context has no arena, and
  drained before every `MTAShop.update` caller reads the viewers), the
  items through `InterfaceContainer.generateItems` (super::super::banks, a
  new key per update as in the original), the points pulse (`Pulse(1,
  player)`) and the restock pulse (`Pulse(100)` from install) on the
  content tick;
- the Telekinetic Theatre: `configure` builds a copy of region 13463
  (`dynamic_region::create`, the static ZONE's at install, then one per
  `setZone`) with its own MapZone (`MtaArea(Room::Telekinetic)`, uid the
  name's `hashCode`) registered on the copy's region, the zone object in
  `MtaWorld::theatres` (the "tele-zone" attribute, dropped with the
  theatre zone at every logout by `Live::mta_logout`, also after an exit
  by the portal), the
  copy's region id in `Walk::mta_theatres` so MTAZone's `interact` takes
  its exit portal (super::content_zones), the statue a private ground
  item whose `isActive` is `!isRemoved()` (`Grounds::mta_statues`), its
  "observe"/"reset" through super::ground_items' `MtaGround` (isWalk false
  for the statue), TelekineticGrabSpell's `moveStatue` (super::magic_plugins)
  with the mover pulse (`Pulse(1, player)`, the player under
  `player.lock()`'s indefinite lock until the mover's stop) on the content tick and
  `Pathfinder.find` over the live walk, the camera packets, the guardians
  as runtime NPCs and the five-maze dialogue action.

live_world `mtaarena` plays the entrance, the playground (the wield
refusal, a cupboard, the collector's deposit with its points, experience
and earnings, the exit's bank reward and item clean-up) and the chamber
(the private dragonstone taken and cleaned on the way out). live_world
`mtashop` opens the rewards shop with its stock and points, values the
beginner wand, buys it, buys the apprentice wand as its upgrade and is
refused a second one it cannot afford. live_world `mtatheatre` enters
the theatre (a random maze of the player's own copy, the overlay 198,
the statue), grabs the statue from the maze's side (it slides until
blocked), uses the statue's options, resets the observe camera with
`::reset` (TelekineticZone's `parseCommand`, the theatre MapZone's
`parse_command`) and leaves by the maze's exit portal. A statue the mover
destroyed leaves `Grounds::mta_statues` at the next statue's construction
once the registry holds its last handle (a still-referenced one keeps its
`isActive` override).

The dialogues `handle` opens with its node (the maze guardian's talk-to,
the hat's "destroy") get the option's node (`OptionNode`, the NPC or the
inventory item); the hat's "destroy" is reached only through DropListener
first, as in the original (docs/mta-dialogues.md). No scenario solves a
maze, so the win, the maze guardian and his next-maze `setUp` run live
without one. Refused by name in the live world: `MTAZone.canRequest` (no
request asks a zone here). The guardians' dialogues open only where their own ports are
live (docs/content-index.md). An NPC option's `getDestination` is
OptionHandler's null here, so the maze guardian's tile beyond it is not
used (the guardian lives only in the theatre). MTAListeners' maze guardian
"talk-to" is not live (its destination reads the moving NPC's tile, see
docs/content-porting.md). The binding has no JVM corpus of its own (the
library's is fixtures/mta).
