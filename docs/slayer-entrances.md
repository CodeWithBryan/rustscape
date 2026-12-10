# Slayer Tower doors and slayer dungeon entrances (`world::slayer_entrances`)

Scope: the pinned `content/global/skill/slayer/SlayerTowerPlugin.java` and
`SlayerPlugin.java`: their scenery option handlers, the keys `newInstance`
puts on definitions, SlayerPlugin's `getDestination` and its eight Bryne dig
actions. The slayer dungeons' own classes (`slayer/dungeon/*`) and
`SlayerTowerZone` are not this port (see "Not ported").

| original | here |
|---|---|
| `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key, this)` lines | `Class::keys` |
| `SlayerTowerPlugin.handle`, `switchStatue` | `handle(Class::Tower)` |
| `SlayerPlugin.handle` | `handle(Class::Slayer)` |
| `SlayerPlugin.getDestination` (OptionHandler's null for the tower) | `destination` |
| `BRYNE_DIGS` and the `DigAction`s `newInstance` registers | `BRYNE_DIGS`, `bryne_dig` |

## Rules for changes

- Run `cargo xtask slayer-entrances-oracle --check` (JDK 11) and `cargo test
  -p rs09-server --test all suite::slayer_entrances::`; the live binding runs
  live_world's `slayerentrances` scenario. Preserve the 49 cases (147
  operations).
- Keep the original's quirks: both handlers answer true for every id, an id
  they do not name included; the tower's "close" on 4492 is registered but
  does nothing; each door use walks the door, then reads each statue tile and
  replaces whatever object is there with 5116 if it is 5117 and with 5117
  otherwise (any other id becomes 5117; no object, nothing); the Cabin Fever
  requirement (`hasRequirement`, message on) is asked only for 15767 and a
  refusal still answers true; only 23157 and 23158 have a destination
  (the cave's inside, [2690, 10124, 0]).

## Evidence, and what it does not show

- `fixtures/slayer-entrances/oracle.jsonl` (49 cases, 147 operations) is
  recorded by `oracle/slayer-entrances/generate.py` (`cargo xtask
  slayer-entrances-oracle`): SlayerTowerPlugin, SlayerPlugin and DigAction
  compiled unchanged over recording adapters (the definitions' handler map,
  DigSpadeHandler.register, handleAutowalkDoor, hasRequirement,
  RegionManager.getObject, SceneryBuilder.replace, which writes the new id
  into the case's objects, Player.teleport and sendMessages).
  `tests/slayer_entrances.rs` replays every case over this module. The cases:
  both registrations; each tower door twice over six statue states (both
  open, both closed, mixed, one missing, none, other ids); an unknown id and
  "close" on a door; each class's destination; each SlayerPlugin id and an
  unknown one with and without the requirement; the eight dig actions.
- What it does not establish (`scope` in the provenance): option dispatch,
  the door walk, the teleport, the quest framework, the dig option and the
  scenery replacement in a world.

## Live world

`world/live/items/slayer_entrances.rs`: at boot, when scan.initializable
names the class, its handler on each key (a handler on a definition wins
over the door claims' refusal and the default door handler), and
SlayerPlugin's eight Bryne digs in DigSpadeHandler's registry
(`NoCallback::BryneDig` in items/everyday.rs, run by the spade's dig
option). The host: handleAutowalkDoor over the door binding,
RegionManager.getObject and SceneryBuilder.replace over the cache scene,
the teleport location, messages and `hasRequirement` (world::live::quests).
`getDestination` is asked by the walk host (live/walk.rs).

live_world `slayerentrances`: `towerdoor` (through the Slayer Tower's door
4487). The caves' exits (23157, 23158, 15811, 15812), the entrance 15767 and
the ladder 8785 are not in the start-up world's map, so no live check
reaches them; none checks the statues. The Bryne digs are registered, but
the spade's dig option (SpadeDigOptionPlugin) is not bound in this world (a
spade's "dig" is the default "Nothing interesting happens."), so no player
reaches them yet: binding it needs DigSpadeHandler's world pulse, its lock
and a refusal at the dig locations of the content not installed
(MapClueScroll, BarrowsCrypt, GiantMoleNPC, PiratesTreasurePlugin,
PlagueCityListeners' `onDig`).

## Not ported

SlayerTowerZone and the slayer dungeons' other classes: AncientCavern (the
whirlpool's handler, which opens WhirlpoolWarningDialogue, the log ride
and the skeletons) and FremennikDungeon. SmokeDungeon's well and rope
handler (`SmokeDungeon$2`) is installed through this module's `Class::Smoke`
(docs/smoke-dungeon.md). StrongholdSlayerCave is commented out whole in
the pinned source and LumbridgeDungeon (the wall beasts) carries no
`@Initializable` and is defined by no scanned class: the original never
loads either, so neither has anything to port.
