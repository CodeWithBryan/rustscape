# Region access handlers (`world::region_access`)

Scope: the pinned `content/region/asgarnia/taverley/handlers/TaverlyDungeonPlugin.java` and
`ArmourSuitNPC.java` (the suits-of-armour gate), and
`content/region/kandarin/gnomestronghold/handlers/GnomeStrongholdPlugin.java` and
`GnomeStrongholdLadderListener.kt` (the Gnome Stronghold's main gate, the Grand Tree's doors, the rocks and the
ladder at 2408,3435): their handlers, the keys `newInstance` puts on definitions, `getDestination`, their pulses.

| original | here |
|---|---|
| each class's `newInstance` (`SceneryDefinition.forId(id).getHandlers().put(key, this)`) | `Class::keys` |
| `TaverlyDungeonPlugin.handle` | `taverly_gate` (through `handle`) |
| `ArmourSuitNPC.init`, its `Pulse(50, this)` body, `clear` | `suit_init`, `suit_pulse`, `suit_clear` |
| `GnomeStrongholdPlugin.handle` (`openGates`, `openTreeDoor`, the rocks) | `gnome_handle` (through `handle`) |
| its two anonymous pulses (the charge back to 1000) | `charge_pulse` |
| `getDestination` (OptionHandler's null for TaverlyDungeonPlugin) | `destination` |
| `GnomeStrongholdLadderListener.handle`, its MovementPulse's `pulse` | `ladder_is_this`, `ladder_handle`, `ladder_pulse` |

## Rules for changes

- Run `cargo xtask region-access-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::region_access::`; the live binding runs live_world's `gnomestronghold` scenario and the `druidic_ritual`
  quest scenario (which walks through the Taverley gate). Preserve the 69 cases (232 operations).
- Keep the original's quirks: TaverlyDungeonPlugin answers false for ids other than 2143/2144; from the west with
  `spawned_suits` unset it recreates only the suits that are gone (none recreated: it walks through instead), each
  `NPC.create(453, spot)` stored, `init()` (ArmourSuitNPC's: `setRespawn(false)`, its 50-tick pulse), then the
  attack, then the scenery at the spot removed if there is one; the attribute and message once after the loop. The
  suit's pulse clears it only when it is neither attacking nor in combat; `clear` puts 818 back at its spawn with
  rotation 1.
- GnomeStrongholdPlugin: the gate and the tree doors guard on the clicked scenery's charge (0 for the gate, 88 for a
  tree door) and give it back after 4 ticks; the gate's walk end is chosen by the player's y against the gate's
  (strictly greater: the north tile 2461,3382 is the end, else 2461,3385), its destination by strictly less; the
  tree door walks two tiles by `y <= 3491`; the rocks check Agility 37 only after choosing the direction (the
  refusal message says "climb down" either way); ForceMovement south with the climb or descend animation, path
  speed 13, then the RESET end animation.
- GnomeStrongholdLadderListener answers only for 1747 at 2408,3435,0 and 1746 at 2408,3435,1; any other 1747/1746
  answers false so the ladder's option handler runs. A locked player (interaction, then movement) is refused with
  true.

## Evidence, and what it does not show

- `fixtures/region-access/oracle.jsonl` (69 cases, 232 operations) is recorded by
  `oracle/region-access/generate.py` (`cargo xtask region-access-oracle`): the four classes and the core's `Pulse`
  compiled unchanged over recording adapters (the definitions' handler map, AbstractNPC's mapping, NPC create,
  init, clear, setRespawn, the combat pulse's attack and isAttacking, the pulser's submit, handleAutowalkDoor,
  RegionManager.getObject, SceneryBuilder, Scenery's charge, Skills.hasLevel, ForceMovement.run,
  AgilityHandler.walk, Pathfinder.find with Path.walk, PluginInteraction and its manager, MovementPulse's
  constructor, PulseManager.run, ActionLocks, faceLocation and ClimbActionHandler.climb).
  `tests/region_access.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): option dispatch, the door walk, NPC spawning, combat,
  pulse scheduling (the delay and node checks), forced movement, path walking, the ladder's walk to its approach
  tile, and scenery changes in a world.

## Live world

`world/live/items/region_access.rs`: at boot, when scan.initializable names the class, its handler on each key (a
handler on a definition wins over the door claims' refusal and the default door handler); ArmourSuitNPC's overrides
when the scan names it (the suits are runtime NPCs, their `clear` is reached through `Live::npc_clear`); the gate
and tree door pulses are world pulses; GnomeStrongholdLadderListener as PluginInteractionManager's OBJECT plugin
step (`scenery_plugin` in live/scenery.rs): false at once for any other 1747/1746 (before, every 1747/1746 ladder
in the world was refused by name), its handle for the two ladders with the whole world, the MovementPulse as a
location motion to the approach tile.

live_world `gnomestronghold` (tests/live_world/region_access.rs): `gnomegate` walks up to gate 190 from the south
and is walked through and back; `gnometree` through the Grand Tree's door 1967 and back; `gnomelow` (Agility 36) is
refused at the rocks; `gnomerock` (Agility 37) climbs 9316 up and 9317 down; `gnomeladder` climbs 1747 up and 1746
down at 2408,3435.

Taverley: in this cache the gate in front of the Cauldron of Thunder is 31841/31844 (DoorManagingPlugin's double
door) with suits 32292 beside it; 2143/2144 and the suit scenery 818 are in no region the start-up world loads near
the cauldron, so TaverlyDungeonPlugin's handler is installed but no live check reaches it (in the original too the
suits never come to life there). The `druidic_ritual` scenario walks from the dungeon ladder through 31841.

## Not ported

Nothing else of Taverley Dungeon or the Gnome Stronghold: the agility course is world::agility's
(docs/agility.md), the Gnome Stronghold's NPCs and dialogues are elsewhere or not ported.
