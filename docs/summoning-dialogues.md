# Familiar dialogues and option plugins (`world::summoning::dialogues`)

Scope: the pinned `content/global/skill/summoning/familiar/` classes
`FamiliarDialoguePlugin` (the pets' "Interact" conversation),
`DismissDialoguePlugin` (the summoning tab's "Dismiss", dialogue
"dismiss_dial"), `LavaTitanDialogue` with `LavaTitanOptionPlugin`,
`SpiritKyattDialogue` with `SpiritKyattOptionPlugin` (with its scenery
options), `SpiritGraahkDialogue.kt` (`SpiritGraahkDialogue` and
`SpiritGraahkDialogueFile`) with `SpiritGraahkOptionPlugin`, and
`BeaverDialogue`.

| original | here |
|---|---|
| `FamiliarDialoguePlugin.open`, `handle`, `getIds` | `familiar_open`, `familiar_handle`, `FAMILIAR_DIALOGUE_IDS` |
| `DismissDialoguePlugin.open`, `handle`, `getIds` | `dismiss_open`, `dismiss_handle`, `dialogue_key(DISMISS_DIALOGUE)` |
| `LavaTitanDialogue`, `SpiritKyattDialogue`, `SpiritGraahkDialogue` (`open`, `handle`) | `teleporter_open`, `teleporter_handle` with `Teleporter` |
| `SpiritGraahkDialogueFile.addConversation` | `GRAAHK_FILE`, `graahk_label` |
| `BeaverDialogue.open`, `handle` | `beaver_open`, `beaver_handle` |
| the option plugins' `newInstance` | `LAVA_TITAN_OPTIONS`, `GRAAHK_OPTIONS`, `KYATT_NPC_OPTIONS`, `KYATT_SCENERY_OPTIONS` |
| the option plugins' `handle` | `lava_titan_option`, `graahk_option`, `kyatt_option` |

## Rules for changes

- Run `cargo xtask summoning-dialogues-oracle --check` (JDK 11) and `cargo
  test -p rs09-server --test all suite::summoning_dialogues::`; the live
  binding runs live_world's `familiardialogues` scenario and the dialogue
  explorer's `summoning-dialogues` targets. Preserve the 60 cases.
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

## Evidence, and what it does not show

- `fixtures/summoning-dialogues/oracle.jsonl` (60 cases) is recorded by
  `oracle/summoning-dialogues/generate.py` (`cargo xtask
  summoning-dialogues-oracle`): the nine classes above and
  FacialExpression compiled unchanged over recording adapters (the
  interpreter's `sendDialogues`/`sendOptions`/`open`, `end`, messages, the
  familiar manager, `Familiar.getOwner`/`startFollowing`, `Pet.getItemId`,
  `WildernessZone.checkTeleport`, the teleporter, `Player.teleport` and
  `animate`, the inventory's `add`, `SceneryBuilder.replace`, the
  definitions' handler maps, declared random draws, the static Summoning
  level, `openDialogue`) and a recording DialogueLabeller that lists the
  file's declarations in order with `exec` run once.
  `tests/summoning_dialogues.rs` replays every case over this module.
- What it does not establish: the dialogue paging (the dialogue library,
  dialogue-oracle), the labeller's paging of the graahk's file (the native
  DialogueLabeller, dialogue-dsl-oracle), the teleport, the dismissal and
  the scenery replacement in a world.

## Live world

`world/live/familiars/dialogues.rs`: at boot, for each class the start-up
scan names, the native DialoguePlugin (`FamiliarTalk`, whose bodies are
this module's) is registered; the option plugins put their handlers on the
NPC definitions (content NPC handlers, `ported/npc_options.rs`) and the
kyatt's on its scenery definitions (`SceneryPlugin::KyattOption`). The
familiar "interact" (FamiliarNPCOptionPlugin) opens the dialogue the
interpreter holds for the familiar's id; the tab's "Dismiss" (opcode 155)
opens "dismiss_dial". The host: the familiar manager and owner map, the
wilderness zone's `checkTeleport`, the teleporter's NORMAL teleport, the
dialogue interpreter's senders, and `SpiritGraahkDialogueFile` on the
native DialogueLabeller (`openDialogue` through `dialogue_dsl::api`).

live_world `familiardialogues`: the kyatt's Chat message and the tab's
Dismiss dialogue (Yes dismisses it); the graahk's Chat opens its file on
one of its four labels and its Teleport reaches 2786, 3002; the lava
titan's Chat message and the Lava Maze teleport. The pets' conversation
and the kyatt's scenery (28741, 28743, 14910, 14912) are checked by the
corpus only (no pet is summoned and the hunter area's objects are not
visited).

## Not ported

`KittenInteractDialogue` (the pets' "interact-with", 343823),
`MacawDialogue` with `RemoteViewDialogue` and `RemoteViewer`,
`CarvedEvilTurnipListener` and `MinotaurFamiliarNPC.fireEvent`.
