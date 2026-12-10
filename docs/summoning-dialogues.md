# Familiar dialogues and option plugins (`world::summoning::dialogues`)

Scope: the pinned `content/global/skill/summoning/familiar/` classes
`FamiliarDialoguePlugin` (the pets' "Interact" conversation),
`DismissDialoguePlugin` (the summoning tab's "Dismiss", dialogue
"dismiss_dial"), `LavaTitanDialogue` with `LavaTitanOptionPlugin`,
`SpiritKyattDialogue` with `SpiritKyattOptionPlugin` (with its scenery
options), `SpiritGraahkDialogue.kt` (`SpiritGraahkDialogue` and
`SpiritGraahkDialogueFile`) with `SpiritGraahkOptionPlugin`, and
`BeaverDialogue`, `MacawNPC`'s inner `MacawDialogue` (6851, 6852) with
`RemoteViewDialogue` ("remote-view") and `RemoteViewer`; and
`content/global/skill/summoning/pet/KittenInteractDialogue` (the pets'
"interact-with", 343823, with its chase pulse).

| original | here |
|---|---|
| `FamiliarDialoguePlugin.open`, `handle`, `getIds` | `familiar_open`, `familiar_handle`, `FAMILIAR_DIALOGUE_IDS` |
| `DismissDialoguePlugin.open`, `handle`, `getIds` | `dismiss_open`, `dismiss_handle`, `dialogue_key(DISMISS_DIALOGUE)` |
| `LavaTitanDialogue`, `SpiritKyattDialogue`, `SpiritGraahkDialogue` (`open`, `handle`) | `teleporter_open`, `teleporter_handle` with `Teleporter` |
| `SpiritGraahkDialogueFile.addConversation` | `GRAAHK_FILE`, `graahk_label` |
| `BeaverDialogue.open`, `handle` | `beaver_open`, `beaver_handle` |
| the option plugins' `newInstance` | `LAVA_TITAN_OPTIONS`, `GRAAHK_OPTIONS`, `KYATT_NPC_OPTIONS`, `KYATT_SCENERY_OPTIONS` |
| the option plugins' `handle` | `lava_titan_option`, `graahk_option`, `kyatt_option` |
| `KittenInteractDialogue.open`, `handle`, `getIds`, its `Pulse(5).pulse` | `kitten_open`, `kitten_handle`, `KITTEN_DIALOGUE`, `kitten_vermin_pulse` (`KittenHost`) |
| `MacawNPC.newInstance` (defines `MacawDialogue`), `MacawDialogue.open`, `handle`, `getIds` | `MACAW_NPC_CLASS`, `macaw_open`, `macaw_handle`, `MACAW_DIALOGUE` (`ViewHost`) |
| `RemoteViewDialogue.open`, `handle`, `getIds` | `remote_view_open`, `remote_view_handle`, `dialogue_key(REMOTE_VIEW_DIALOGUE)` |
| `RemoteViewer.startViewing`, `view`/`canView`/`sendCamera`, `reset`, `ViewType` | `start_viewing`, `view_pulse` (`ViewPulse::View`, `ViewPulse::Reset`), `ViewType` |

## Rules for changes

- Run `cargo xtask summoning-dialogues-oracle --check` (JDK 11) and `cargo
  test -p rs09-server --test all suite::summoning_dialogues::`; the live
  binding runs live_world's `familiardialogues` scenario and the dialogue
  explorer's `summoning-dialogues` targets; the kitten's binding runs
  live_world's `kittentalk`, the macaw's `macawview`. Preserve the 103
  cases.
- Keep the original's quirks: `FamiliarDialoguePlugin` draws
  `RandomFunction.random(1, 3)` (so 1 or 2; the third opening is
  unreachable but kept) and switches on the draw, then its stage 99 ends
  the dialogue before `getFamiliar().startFollowing()` (a null familiar
  fails after the end); its refusal says "follower", as the kyatt's does,
  while the lava titan's and graahk's say "familiar"; the three
  teleporting dialogues switch on the button only (no stage), so every
  later button press acts again; the graahk's Chat needs static Summoning
  67 (else the message and the end), and opens its labeller file with
  `openDialogue` (which closes the dialogue first); every Teleport checks
  `WildernessZone.checkTeleport(player, 20)` and sends a NORMAL teleport to
  the original's `Location(x, y)` (plane 0); the dismiss dialogue reads
  `getFamiliar()` again in its handle, frees a pet with
  `removeDetails(itemId)` after the player's line, ends otherwise, and
  dismisses in both cases; `BeaverDialogue` (8635) takes any NPC and no
  familiar answers it; `SpiritKyattOptionPlugin` puts 28743's handler
  twice and switches on the node id: 7365 opens 7365, 28741 and 28743
  animate (827, 828) and teleport, 14912 and 14910 give a bronze axe or
  pickaxe ("You don't have enough inventory space." when full) and replace
  the object with 14908 for 500 ticks; `asNpc` of a scenery node is the
  cast's failure.
- `KittenInteractDialogue` keeps its scan as written: every local NPC
  (`getLocalNPCs(player location, 10)`, in its order, the kitten itself
  included) whose name lacks the lower-case "rat" sets "can't" false and
  the scan goes on; a "...rat..." NPC (a "Pirate" too, never a "Rat")
  under distance 8 of the familiar (x and y only) is the prey and stops
  the scan, a farther one sets it false; an empty scan leaves "can't"
  true with a null prey, so the cat's cry is sent and the path search
  throws. "Chase vermin" ends the dialogue first. Shoo's "Yes I am."
  checks `hasFamiliar`, casts the familiar to `Pet` (a non-pet familiar
  fails after "Shoo cat!"), and runs the familiar's own `dismiss` before
  `removeDetails`. Stage 99 (after Stroke) answers "Miaow!" on every press
  while it has a familiar, then ends. The chase's pulse reads the familiar
  again when it runs (none: the pulse fails), calls it and sends "The rat
  manages to get away!".
- `MacawDialogue` keeps the plugin's `npc` field null (its familiar is a
  field of its own), so its line goes out as `sendDialogues(6851,
  FRIENDLY, ...)` for both ids; the player's answer keeps its leading
  space; Remote view and Withdraw end the dialogue first, then open
  "remote-view" with the familiar or cast it to `BurdenBeast` (a non-beast
  fails after the end). `RemoteViewDialogue` ends, then indexes
  `ViewType.values()[button - 1]` (a button outside 1..5 fails after the
  end). `RemoteViewer.startViewing` locks the player, animates the
  familiar with its view animation (the macaw's 8013), sends "You send the
  <name, lower case> to fly to the <type, lower case>..." ("directly up"
  for STRAIGHT_UP) and submits `Pulse(5)`; the view does nothing when the
  familiar is inactive, else sends POSITION and ROTATION (height 1000,
  speed 1, zoom speed 100 then 90) at the player's location ten tiles
  along the type's direction, where EAST is built with `Direction.WEST` and
  WEST with `Direction.EAST` (so "east" looks west), with every offset 0,
  and submits `Pulse(13)`; the reset calls the familiar, unlocks the
  player and sends RESET (0, 0, 1000, 1, 100).

## Evidence, and what it does not show

- `fixtures/summoning-dialogues/oracle.jsonl` (103 cases) is recorded by
  `oracle/summoning-dialogues/generate.py` (`cargo xtask
  summoning-dialogues-oracle`): the thirteen classes above and
  FacialExpression compiled unchanged over recording adapters (the
  interpreter's `sendDialogues`/`sendOptions`/`open`, `end`, messages, the
  familiar manager, `Familiar.getOwner`/`startFollowing`, `Pet.getItemId`,
  `WildernessZone.checkTeleport`, the teleporter, `Player.teleport` and
  `animate`, the inventory's `add`, `SceneryBuilder.replace`, the
  definitions' handler maps, declared random draws, the static Summoning
  level, `openDialogue`; for the kitten `Entity.face`/`animate`/`sendChat`/
  `getLocation`, `NPC.getName`, `Familiar.call`/`dismiss`,
  `hasFamiliar`, `RegionManager.getLocalNPCs` answering declared NPCs in
  order, `Pathfinder.find` with `Path.walk`, and the world pulser, whose
  kept pulse the driver runs; for the macaw and the viewer
  `Entity.graphics`/`lock`/`unlock`, `Familiar.isActive`,
  `BurdenBeast.openInterface`, `ClassScanner.definePlugin` and the camera
  packet; `Location.getDistance`, `Location.transform(direction, steps)`,
  `Direction`'s steps and `DialoguePlugin.options`/`npc`/`player` are
  copied) and a
  recording DialogueLabeller that lists the
  file's declarations in order with `exec` run once.
  `tests/summoning_dialogues.rs` replays every case over this module.
- What it does not establish: the dialogue paging (the dialogue library,
  dialogue-oracle), the labeller's paging of the graahk's file (the native
  DialogueLabeller, dialogue-dsl-oracle), the teleport, the dismissal and
  the scenery replacement in a world; the kitten's local NPC scan, path
  search and pulse timing in a world; the camera packets' encoding
  (camera-oracle) and the beast of burden interface (summoning-oracle).

## Live world

`world/live/familiars/dialogues.rs`: at boot, for each class the start-up
scan names, the native DialoguePlugin (`FamiliarTalk`, whose bodies are
this module's) is registered; the option plugins put their handlers on the
NPC definitions (content NPC handlers, `ported/npc_options.rs`) and the
kyatt's on its scenery definitions (`SceneryPlugin::KyattOption`). The
familiar "interact" (FamiliarNPCOptionPlugin) opens the dialogue the
interpreter holds for the familiar's id (none: nothing opens, the
original's `open` answering false after it stops the NPC's walk and
pulses); the tab's "Dismiss" (opcode 155)
opens "dismiss_dial"; a pet's "interact-with" opens 343823
(`KittenInteractDialogue`); the macaw's "Interact" opens `MacawDialogue`,
registered when the scan names `MacawNPC` (its `newInstance` defines it).
The host: the familiar manager and owner map, the
wilderness zone's `checkTeleport`, the teleporter's NORMAL teleport, the
dialogue interpreter's senders, and `SpiritGraahkDialogueFile` on the
native DialogueLabeller (`openDialogue` through `dialogue_dsl::api`). For
the kitten: the familiar's `face`, `animate` and NPC chat, the player's
ForceChat mask, `RegionManager.getLocalNPCs` (`Live::local`), the NPC
definition's name, `Pathfinder.find(familiar, prey)` (SMART, near) and its
walk, `Familiar.call` and `Familiar.dismiss`; the chase's `Pulse(5)` is a
world-tick queue (`FamiliarWorld::dialogue_pulses`, run by `Live::familiar_dialogue_pulses` at
the start of each tick, five ticks after the press; a player gone drops
it, where the original's node-less pulse would still run and fail on the
missing familiar). For the macaw and the viewer: the dialogue's own
`familiar` field (`FamiliarTalk`'s), `sendDialogues(npcId, ...)`,
`DialogueInterpreter.open(name, familiar)`, the familiar's class
(`getViewAnimation`: 8013 for the macaw, else null, refused by name),
`BurdenBeast.openInterface`, the player's indefinite lock and unlock,
`node_active`, and `CameraViewPacket` (`command_packets::camera`, as the
barcrawl's camera); the view's `Pulse(5)` and the reset's `Pulse(13)` are
the same world-tick queue.

live_world `familiardialogues`: the kyatt's Chat message and the tab's
Dismiss dialogue (Yes dismisses it); the graahk's Chat opens its file on
one of its four labels and its Teleport reaches 2786, 3002; the lava
titan's Chat message and the Lava Maze teleport. live_world `kittentalk`:
a dropped kitten's "Interact-with" (its fourth option) opens the three
options; Stroke's line and its continue, "Chase vermin" with no rat in
reach ("Your cat cannot get to its prey."), and Shoo away's "Yes I am."
("The cat has run away.", the kitten gone and not given back). The pets'
`FamiliarDialoguePlugin` conversation, the kitten's chase of a rat (with
its pulse) and the kyatt's scenery (28741, 28743, 14910, 14912) are
checked by the corpus only. live_world `macawview`: a summoned macaw's
"Interact": Chat's two lines and the end; Remote view, East: the message,
the camera's POSITION and ROTATION, then its RESET; Withdraw from an empty
macaw: "Your familiar is not carrying any items that you can withdraw.";
`macawexpire`: a saved macaw with 75 ticks left vanishes between the view
and the reset pulse, and the reset still calls it, unlocks the player and
resets the camera (the live view pulses keep RemoteViewer's familiar
object, `Pending::View`, so `call()` reaches a dismissed familiar as the
original's pulse does).

## Not ported

`MinotaurFamiliarNPC.fireEvent` (it answers null, and no caller in the
pinned source reaches a familiar's `fireEvent`: only `GodwarsBossNPC`
fires "set_boss"). `CarvedEvilTurnipListener` is
docs/carved-evil-turnip-listener.md.
