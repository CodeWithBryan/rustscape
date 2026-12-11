# Guild doors (`world::guild_doors`)

Scope: the scenery option handlers of the pinned `MiningGuildPlugin`, `FishingGuild`, `ChefGuildDoorPlugin`,
`RangingGuildPlugin`, `WizardGuildPlugin`, `WarriorsGuild` and `HeroGuildPlugin` (their `handle`, the scenery keys
their `newInstance` puts on definitions, and the `getDestination` of ChefGuildDoorPlugin and RangingGuildPlugin)
and the `ChampionsGuildDoor` InteractionListener. The Mining Guild's dwarf (`MiningGuildDwarf`), which the door and
ladder open, is its own content-kit port (docs/mining-guild-dwarf.md).

| original | here |
|---|---|
| each class's `newInstance` scenery lines | `Guild::keys` (registered live by `Live::install_guild_doors`) |
| each class's `handle(player, node, option)` | `handle(host, guild, node, option)` |
| `ChefGuildDoorPlugin.getDestination`, `RangingGuildPlugin.getDestination` (the others: OptionHandler's null) | `destination` |
| `WarriorsGuild.canEnter` | `can_enter` |
| `ChampionsGuildDoor`'s `on(DOOR_1805, SCENERY, "open")` | `champions` (registered live by `Live::define_champions_guild_door`) |

## Rules for changes

- Run `cargo xtask guild-doors-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::guild_doors::`; the live binding runs live_world's `guilddoors` scenario. Preserve the 89 cases (1,430
  operations, 1,454 recorded calls).
- Keep each body's reads in the original's order and number: `player.getLocation()` is read again for every
  coordinate (RangingGuildPlugin's door reads it twice, ChampionsGuildDoor up to three times), the equipment's
  weapon up to three times at the targets, Attack and Strength up to twice each in `canEnter`.
- `Location.withinDistance` is Euclidean on one plane; the default distance is 15 (`MapDistance.RENDERING`).
- MiningGuildPlugin's "open" falls through to its "climb-up" test (no break); every handler answers true.
- WarriorsGuild handles every scenery 1530 in the world (a common door): away from 2837, 3549, 0 it is ContentAPI
  `handleDoor`, the ordinary door. Its main door is 15653.
- The Cooking Guild door asks the Cooking level (`getLevel`, the dynamic one) first, then the worn items; "outside"
  is y <= 3443 for 2712 and x <= 3143 for the bank door 26810.
- The registrations are the classes' only installed members here: their dialogues (the master fisher, the Wizards'
  Guild's NPCs), their NPC option handlers (462 "teleport"; WarriorsGuild's 4287 "claim-shield" and generic
  "claim-tokens" with ClaimTokenDialogue are installed by docs/warriors-guild.md's live binding) and HeroGuildPlugin's
  JewelleryRechargePlugin are not installed: those keep the answers they had. RangingGuildPlugin's dialogues,
  WarningInterface, TowerArcher and archery competition pulse are ported in `world::ranging_guild`
  (docs/ranging-guild.md).

## Evidence, and what it does not show

- `fixtures/guild-doors/oracle.jsonl` (89 cases, 1,430 operations) is recorded from the original by
  `oracle/guild-doors/generate.py` (`cargo xtask guild-doors-oracle`): MiningGuildPlugin, ChefGuildDoorPlugin and
  ChampionsGuildDoor compiled unchanged; for the five large classes their `handle` (with RangingGuildPlugin's
  `getDestination` and WarriorsGuild's `canEnter`) and `newInstance`'s SceneryDefinition lines are inserted verbatim
  from the pinned source into a shell of the same name and package (the rest of each class is other content; the
  archery competition's pulse is a recording stand-in). `tests/guild_doors.rs` replays every case over this module
  and compares each result and each recorded call in order. The cases: each class's registration; the Mining Guild's
  ladders and door from 14 tiles at Mining 59, 60 and 99 and the options' case; the Fishing Guild's door from inside
  and outside its distance at 67 and 68; both Cooking Guild doors at 31 and 32 with each accepted item, none and
  another hat, from each side, and their destination; the Ranging Guild's door from each side at 39 and 40, its
  ladders, the targets with each combination of arrows, weapon and name, and the destination with and without the
  definition's "open"; every Wizards' Guild key and option at Magic 65 and 66 with and without Rune Mysteries; the
  Warriors' Guild's doors at eight Attack/Strength pairs and the NPC options reaching a scenery; the Heroes' Guild's
  doors with and without the requirement; the Champions' Guild door from six tiles at 0, 31 and 32 Quest Points.
- What the corpus does not establish (`scope` in `fixtures/guild-doors/provenance.json`): every call outside the
  bodies (the player's reads, the interpreter, the door walks, climbing, the quest framework, the music player) is a
  recording adapter answered from the case. No option dispatch, live world, door walk or dialogue is run.
- `cargo test -p rs09-server --lib guild_doors`: withinDistance and the key table.

## Live world

`world/live/items/guild_doors.rs` puts each class's handler on its definitions' keys at boot when the class scan
names the class (a handler on a definition comes before DoorManagingPlugin's default, so these doors no longer reach
the door claims' refusal, docs/live-world-doors.md), and registers ChampionsGuildDoor's listener when
scan.contentInterfaces names it (a listener comes before any option handler). The host is the live world:
`handleAutowalkDoor`, `handleAutowalkDoorWithLocation` and `handleDoor` over the door binding (world::doors),
ClimbActionHandler over world::global_handlers::climb, the player's interpreter (`NPC.create` is a transient NPC
that only the dialogue keeps), quest points, completion and `hasRequirement` over world::live::quests, the music
unlock over the zones' music player. `getDestination` runs in the walk host. The core's SimpleDialoguePlugin (70099)
is now registered live (world/live/ported/mod.rs), so ChampionsGuildDoor's and CowMilkingPlugin's "steal-cowbell"
messages open.

The Ranging Guild's targets read the profile's archery targets and start the competition pulse, and its tower
ladder 2511 sets the "ladder" attribute and opens WarningInterface 564 (both in world/live/items/ranging_guild.rs,
docs/ranging-guild.md). Refused by name: a dialogue key with no ported plugin.

live_world `guilddoors` (coded): below the requirement `minelow` (the dwarf's "Sorry, but you need level 60 Mining
to go in there."), `cooklow`, `fishlow`, `rangelow`, `wizlow`, `warlow`, `herolow` (hasRequirement's message) and
`champout` (SimpleDialoguePlugin's line and the Quest Points message) get the original's lines and stay outside;
`minehigh` climbs down to 3021, 9739, `cookhat` (Cooking 32, chef's hat), `fishhigh`, `rangehigh` (to 2659, 3437),
`wizhigh`, `warhigh` (Attack 99) and `champin` (from inside) walk through. No live check covers the Heroes' Guild
with the quest done, the bank door 26810, the Wizards' Guild ladder and zombie gates, the other 1530 doors, the
Ranging Guild's ladders (live_world `rangingguild` covers the tower ladder) or a guild left from inside except
the Champions'.
