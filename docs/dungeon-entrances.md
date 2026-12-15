# Dungeon entrances (`world::dungeon_entrances`)

Scope: the pinned option handlers, component plugins and InteractionListener classes that let a player into (and out
of) the dungeons below, each ported whole (every registration and handler of the class, not only its entrance):

- `content/region/misthalin/edgeville/handlers/EdgevilleNodePlugin.java`: the rosebushes 9261/9262/30806, 12265's
  climb, 12266's varp, the Edgeville Dungeon trapdoor 26933/26934 and the dungeon's wilderness gates 29319/29320;
- `content/region/wilderness/handlers/WildernessInterfacePlugin.java` (component 382, the wilderness warning, which
  WildernessDitchPlugin's `newInstance` defines): `handle`, `handleGate` and `handleDitch`;
- `content/region/misthalin/varrock/handlers/VarrockInteractionListener.kt`: the Varrock sewers manhole 881/882, the
  Phoenix Gang plaque, the Varrock Census, the broken cart, Guidor's door and drawers, the brass key door 1804 to the
  Edgeville Dungeon, the West bank's door;
- `content/region/misthalin/lumbridge/handlers/LumbridgeSwampHoleListener.kt`: the dark hole 5947 (the tied rope
  checked), the climbing rope 5946 back out, the warning sign 15566, the tool store 10375;
- `content/region/asgarnia/taverley/handlers/TaverleyDungeonListeners.kt`: the dusty-key gate 2623 and the jail door
  31838;
- `content/region/desert/handlers/KalphiteEntranceHandler.java`: its UseWithHandler (the rope 954 on the tunnel
  entrances 3827 and 23609) and its climbs 3828/3829/23610/3832 (the lock, the animation and a one-tick teleport
  pulse);
- `content/region/karamja/brimhaven/handlers/SanibochPlugin.java`: Saniboch's (1595) "pay", which opens his dialogue
  (docs/saniboch-dialogue.md) at stage 35 and answers false;
- `content/region/karamja/handlers/KaramjaListeners.kt`: the Karamja volcano's pot hole 492 into the Musa Point
  dungeon and its rope 1764, the pineapple plants 1408-1413, the banana tree 2078 and the leafy palm tree 2975 with
  its queued script.

| original | here |
|---|---|
| each OptionHandler's `newInstance` (`SceneryDefinition.forId(id).getHandlers().put(key, this)`) | `Class::keys` |
| `UseWithHandler.addHandler` and `NPCDefinition.forId(id).getHandlers().put` in `newInstance` | `Class::use_with`, `Class::npc_keys` |
| KalphiteEntranceHandler's UseWithHandler `handle(event)` | `use_rope` |
| `EdgevilleNodePlugin.handle` | `handle(Class::Edgeville)` |
| `getDestination` (OptionHandler's null) | `destination` |
| `WildernessInterfacePlugin.handle`, `handleDitch`, `handleGate` | `warning_button`, `handle_ditch`, `handle_gate` |
| each listener class's `defineListeners` | `Listener::registrations` (the lambdas as `Lambda`) |
| a listener lambda's body | `interact` |
| a `DialogueAction` a lambda adds (the census) | `Action`, `dialogue_action` |
| a script a lambda queues (the palm tree's), at a stage | `Queued`, `script` |

## Rules for changes

- Run `cargo xtask dungeon-entrances-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::dungeon_entrances::`; the live binding runs live_world's `edgeville`, `varrockmanhole`, `swampcaves`,
  `taverleygate`, `kalphite`, `sanibochpay` and `karamja` scenarios. Preserve the 182 cases
  (465 operations).
- Keep the original's quirks: EdgevilleNodePlugin answers true for every id, an unknown one included; 12266's
  "close" branch is unreachable (only "option:open" is registered) but kept; the trapdoor's "open" is a timed
  replacement (500 ticks) and its "close" a permanent one; the wilderness gates open the warning only for "open" and a
  player south of y 9918, every other case walks through the door; the warning closes first, then acts only on button
  18, the ditch attribute before the gate's (each read twice: once to test, once in its handler); the ditch's forced
  movement is always to plane 0. The manhole's handler reads the used option ("open" replaces with 882 for 100 ticks
  and the open sound 75, anything else with 881 for good and the close sound 74); the census action opens 794 only on
  button 6; door 1804 checks the brass key 983 in the inventory. The dark hole tests only the saved rope flag (no
  rope item); the rope out is a teleport location, not a climb; the tool store asks for two free slots, then adds the
  rake and spade in one call and replaces 10375 with 10373 for 300 ticks only if that add succeeds. The Taverley jail
  door acts only at y 9689 (out) and 9690 (in, the jail key 1591 checked); elsewhere it does nothing and answers true.
  KalphiteEntranceHandler's rope handler removes the used item with its amount and replaces the entrance with
  `id + 1` for 500 ticks only if the removal succeeds (false otherwise); its climbs ignore the option, lock for 2,
  animate 828 and set the teleport location in a one-tick pulse. SanibochPlugin answers false after opening the
  dialogue, so the live world also sends "Nothing interesting happens." as the original's InteractPlugin does (if it
  is ever reached: while BrimhavenDungeonListeners is scanned its refused "pay" listener answers first; keep that
  registration until that class is ported, or SanibochPlugin and FarmerPayOptionHandler's option-wide "pay" would
  answer in its place). The wilderness door's warning 382 is the region access binding's: keep `wildy_gate` in its
  scenery attributes, never a second plugin on 382.
  KaramjaListeners' rope registers "climb-up" while the rope's cache option is "Climb", so the listener is never
  reached from the client (the global climbing handler answers); the palm tree registers "Shake" (the registry
  lower-cases); the pineapple checks space before the empty plant 1413; the palm script's `face(player, node)` with
  a scenery faces nothing (ContentAPI's face handles only a Location or an Entity); its stage 0 answers
  `delayScript`'s false and stage 1 `stopExecuting`'s true.

## Evidence, and what it does not show

- `fixtures/dungeon-entrances/oracle.jsonl` (182 cases, 465 operations) is recorded by
  `oracle/dungeon-entrances/generate.py` (`cargo xtask dungeon-entrances-oracle`): the classes above (and IntType,
  DialogueAction, FacialExpression) compiled unchanged over recording adapters (the definitions' handler map,
  ComponentDefinition.put, InteractionListener's `on` keeping each handler under the registry's key, the ContentAPI
  members the classes call, ClimbActionHandler's `climb` and `climbLadder`, SceneryBuilder's replacements,
  ForceMovement.run, the interface manager, the player's location and attributes, the KnockAtBankDoor class).
  `tests/dungeon_entrances.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): option dispatch, the registry's own lookups, door walks,
  climbs, interfaces, dialogues, sounds, forced movement and scenery changes in a world.

## Live world

`world/live/items/dungeon_entrances.rs`: at boot, when scan.initializable names the class, the OptionHandler's handler
on each key (a handler on a definition wins over the door claims' refusal and the default door handler);
no WildernessInterfacePlugin of its own: 382 is the region access binding's (docs/region-access.md, put there when the
scan names WildernessDitchPlugin), and EdgevilleNodePlugin keeps its `wildy_gate` scenery in that binding's scenery
attributes, so the warning's "Yes" walks the wilderness door there (this library's `warning_button` and
`handle_ditch` are replayed against the corpus only); each listener class's registrations into
the world's InteractionListeners registry when scan.contentInterfaces names it; KalphiteEntranceHandler's
UseWithHandler in `UseWithHandler.HANDLERS` (handler id 87, `items::dungeon_entrances::ROPE_HANDLER`) and its teleport
pulse on the world pulser (`Round::dungeon_pulses`); SanibochPlugin as a content NPC option handler
(`run_content_npc_handler`), shadowed as in the original (below); the palm tree's script as a queued script on the player's ScriptProcessor
(`scripts::Queued::Dungeon`) (`define_dungeon_listeners`), run at
the listener's arrival (`invoke_on`). The host answers through the ported ContentAPI (`getUsedOption`, `playAudio`,
`openInterface`, the dialogue senders, `inInventory`, `lock`, `removeItem`), the player's own sound packet for
`playAudio`, ClimbActionHandler (world::global_handlers), the scene's
replacements, the door binding and the player's interpreter (`addDialogueAction`).

Refused by name: `KnockAtBankDoor` (the West bank door's DialogueFile), a dialogue key
with no ported plugin (Guidor's wife, 342), and Saniboch's "pay" while scan.contentInterfaces names
BrimhavenDungeonListeners (always, in the pinned scan): the original's PacketProcessor runs InteractionListeners before
an NPC's option handlers (and an id's listener before an option-wide one), so that class's own "pay" (his dialogue at
stage 10) answers and SanibochPlugin is never reached. That listener is not ported: the live world registers it
(`items::dungeon_entrances::BrimhavenPayRefused`, `defineListeners$6`) and refuses it by name at its arrival, so neither
SanibochPlugin nor FarmerPayOptionHandler's option-wide "pay" answers in its place. SanibochPlugin itself is checked by
the corpus only.

live_world `edgeville`, `varrockmanhole`, `swampcaves`, `taverleygate`, `kalphite`, `sanibochpay` and `karamja`
(tests/live_world/dungeon_entrances.rs):
each walks a character in through the entrance and back out (the trapdoor and its ladder 29355, the wilderness door
with the warning both ways, the manhole and the sewers' ladder 24366, the dark hole with and without the rope and the
rope back, the warning sign, the gate with and without the dusty key, the Kalphite tunnel's rope and climbs, the
Musa Point pot hole, a pineapple and a palm leaf); `sanibochpay` checks the refusal above (the coins stay, no
dialogue). The ladders out and the manhole's
`climb-down` are the existing ClimbActionHandler bindings, not this port.

## Not ported

KnockAtBankDoor (the wilderness ditch is the region access port's, docs/region-access.md). WallBeastBehavior (the swamp caves' wall beasts and
their MapArea trigger) is not ported: the caves are entered and left, their wall beasts are not. The rest of the dungeons' content (their NPCs, the
Edgeville Dungeon's other doors and ladders) is not this port.
