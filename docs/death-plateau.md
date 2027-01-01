# Death Plateau (`DeathPlateau`, Burthorpe's quest dialogues and villagers)

A port of the quest-content kit (docs/quest-kit.md): the quest class, the dialogues of Denulth, Eohric, Harold (his
drinks and the wager), Saba, Tenzing and Dunstan, the Burthorpe villagers whose talk reads the quest, the dice game
(DiceGameInterfaceListener), the interaction listener (the doors, the IOU, the combination, the stone mechanism, the
large door) and the secret way (SecretWayLocation). The quest plays end to end in the live world. The quest gates climbing boots (global_items2's equipment requirement), claws smithing
(docs/smithing.md), slayer masters' quest requirements and the Troll Stronghold paths; those checks were already
ported and read the quest's stage. Each port is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DeathPlateau` (`content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt`) | `world/content/burthorpe/death_plateau.rs` | `quests` (docs/quests.md), and run by `denulth-dialogue` |
| `DenulthDialogue` (1060) and the quest's `DenulthDialogueFile` | `world/content/burthorpe/denulth_dialogue.rs` | `denulth-dialogue` |
| `EohricDialogue` (1080) and `EohricDialogueFile` | `world/content/burthorpe/eohric_dialogue.rs` | `eohric-dialogue` |
| `HaroldDialogue` (1078) and `HaroldDialogueFile` | `world/content/burthorpe/harold_dialogue.rs` (live: `world/live/ported/harold_dialogue.rs`) | `harold-dialogue` |
| `DeathPlateauInteractionListener` with `DeathPlateauDoorDialogueFile` and `IOUNoteDialogueFile` | `world/content/burthorpe/death_plateau_interaction_listener.rs` | `death-plateau-interaction-listener` |
| `SecretWayLocation` (a MapArea) | `world/content/burthorpe/secret_way_location.rs` | `death-plateau-interaction-listener` |
| `DiceGameInterfaceListener` (interface 99) | `world/content/burthorpe/dice_game_interface_listener.rs` (live: `world/live/ported/harold_dialogue.rs`) | `death-plateau-interaction-listener` |
| `SabaDialogue` (1070, `content/region/asgarnia/trollheim/dialogue/`) and `SabaDialogueFile` | `world/content/trollheim/saba_dialogue.rs` | `saba-dialogue` |
| `TenzingDialogue` (1071, trollheim) and `TenzingDialogueFile` | `world/content/trollheim/tenzing_dialogue.rs` | `tenzing-dialogue` |
| `DunstanDialogue` (1082) and the quest's `DunstanDialogueFile` | `world/content/burthorpe/dunstan_dialogue.rs` | `dunstan-dialogue` |
| `BreocaDialogue` (1084), `CeolburgDialogue` (1089), `HildDialogue` (1090), `HygdDialogue` (1088), `OcgaDialogue` (1085), `PendaDialogue` (1087) | `world/content/burthorpe/<name>_dialogue.rs` over `villagers.rs` | `<name>-dialogue` each |

`world/content/burthorpe/files.rs` holds the Kotlin `DialogueFile` and ContentAPI calls the files share
(`playerl`/`npcl`, `Topic`, `stage++`, `getQuestStage`/`setQuestStage` through Rune Mysteries' `QuestCall::ApiStage`
and `ApiSetStage`, `sendItemDialogue`, `sendDoubleItemDialogue`, `sendDialogue`, `inInventory`, `addItemOrDrop`,
`removeItem(Item)`) and `HaroldDialogueFile.resetNpc`.

## What is ported

- `DeathPlateau`: `Quest(DEATH_PLATEAU, 44, 43, 1, 314, 0, 1, 80)`, `drawJournal` (the stage bands as the original
  draws them, the bread, trout and boots attributes at stage 21, "QUEST COMPLETE!" drawn after a skipped line),
  `finish` (the base body, "You have completed the Death Plateau Quest!" at 277:4, the steel claws' model at zoom
  240, the reward lines "1 Quest Point", "3,000 Attack XP", "Some Steel Claws", "Ability to make Claws",
  `addItemOrDrop(STEEL_CLAWS_3097)` and 3,000 Attack experience). It is in `live::quests::PORTED`;
  `quests::Host::api_add_item_or_drop` is new (live: an amount of 1 only, else refused by name).
- Denulth: the quest offered and accepted (0 to 4: stage 5), the reminder topics (5 to 21), the certificate (22:
  stage 23; 23: a duplicate when lost), the map and the combination (24 to 26: `finishQuest`), and once the quest is
  complete the Godric topics, whose last line calls `setQuestStage(TROLL_STRONGHOLD, 1)`; no Troll Stronghold class
  is registered, so that call fails as the original's `QUESTS[quest]!!` does. Troll Stronghold's completed branch is
  ported as written (not reached).
- Eohric: the castle talk, Harold named (5 to 9: stage 10 and `resetNpc`), the drink hint (11: stage 12), 12.
- Harold: the plugin's own talk (the ale given or not, and drunk: `end()`, the eating animation and "*burp*" 3 ticks
  on; the plugin opens the file without returning, as written, so its talk follows the file's first line), stage 10
  (stage 11), 11, 12 (the ale: `setQuestStage(12)`, Harold's money 200; drunk: stage 13 and "Arrh. That hit the spot!"
  5 ticks on), 13 (the topics; the Blurberry Special drunk: stage 14, Harold stands still, "Wow!" 4 ticks on, graphics
  80 at his location 4 later, "Now THAT hit the spot!" 6 later, walking again and `end()` 6 later; the wager: the input
  dialogue's checks, the stake taken, the warning, the dice game opened with the stored close callback, then lost,
  won, or Harold out of money: what he has and the IOU, stage 15), 14 (drunk: the wager, the dice game, one of four
  lines by `(1..4).random()`, always a win, or what he has and the IOU), 15 and 16 to 29 (the IOU or the combination
  written again, the topics, the ale), the jump stage and the `println`'s attribute read.
  `harold_dialogue::Host` has the tasks (`harold_run_task` with a `Task`, run by `run_task`), `isWalks`, the glow at
  Harold's location, the stored callback (`Resume`, run by `resume`), the dice game's open and `player.name`.
- DeathPlateauInteractionListener: Harold's door (3747: the knock from the three tiles in front of it, then through),
  Tenzing's doors (3745: the first one's knock, "No milk today!" before stage 20, let in at 20, through from 21; the
  chicken pen private before 25), the IOU read (stages 15 and 16: the combination found on its back, stage 16, then
  the combination read through `InteractionListeners.run`), the combination (interface 222's scroll), a stone ball on
  a stone mechanism (3676, 3677: laid on the plate as the player's ground item; all five in the combination's order at
  stage 16: "The equipment room door has unlocked.", stage 19) and the large door (3743: through past stage 16).
- SecretWayLocation: the one-tile area (2866, 3609) a player enters at stage 25 (the line, stage 26). Live it is a
  MapArea zone (`live/ported/listeners.rs`).
- DiceGameInterfaceListener: `onOpen(99)` (the stake's coin stack, `preRoll`'s four dice with re-rolls on a tie, the
  player's name, the dice animations, Harold's roll pulse), `on(99)` (10: the player's roll pulse; 12:
  `closeInterface` and the stored callback), `onClose(99)` and `InterfaceUpdatePulse` (seven ticks: each die, the
  outcome). `dice_game_interface_listener::Host` submits the pulse and finds the callback.
- Saba: the greeting, the Sherpa named (19: stage 20), 20 and 21 to 26.
- Tenzing: the Sherpa talk and the boots bought (as written: no check returns, and a successful `removeItem` of the
  coins says "I don't have enough coins right now." before the boots are given), his boots (20: stage 21), the boots
  lost (21 to 23), the spiked boots, bread and trout for the map (24: stage 25), the map lost (25 to 29).
- Dunstan: the default talk, his son (21: stage 22), the certificate (23: stage 24 and on to the boots in one
  conversation), the spiked boots (24), and once the quest is complete the anvil, his son and the spikes for an iron
  bar.
- The villagers: "Hi!" then a line drawn by `(1..n).toIntArray().random()` (the kit records it as `kotlinRandom`,
  natively `gardener_dialogue_plugin::Host::kotlin_random`), thankful once the quest is complete. HildDialogue's
  `newInstance` builds a `CeolburgDialogue`, as written.

## Refused by name in the live world

- Troll Stronghold's `DenulthDialogueFile` and `DunstanDialogueFile` (that quest at stages 1 to 99; not reachable
  while Troll Stronghold is unported).
- `addItemOrDrop` from the quest class with an amount other than 1 (live::quests).

## How the live world runs them

- Harold's tasks (`runTask(npc, delay)`) wait in `HaroldWorld` and run on their tick (`Live::harold_tasks`, each
  tick after Lost City's pulses). A new task on the same NPC replaces one still waiting, as the NPC pulse manager's
  `run` replaces its standard pulse; nothing else on Harold's pulse manager is modelled.
- When the player a task talks to leaves (at logout, `Live::harold_forget`, or found gone when it is due), the task is
  dropped. If it is part of the Blurberry Special's chain (Wow, Glow, NowThat, Sober), Harold walks again, as the
  chain's last task would have made him: the original's NPC pulse outlives the player. The chain's chat, graphics and
  lines are not sent. The dice game's stopped walking is left as it is, because the original restores it only from the
  close button's callback, and logout's `close()` does not run that callback.
- The dice game's roll pulses (`submitWorldPulse`) run each tick from the tick after they are submitted until done.
- The dice game's button listener runs with the live world as its host (`live/buttons.rs`). Its open and close
  listeners are reached from the interface manager (`live/inner.rs`), which has no live host, so each is noted and
  run by `Live::dice_drain`: right after HaroldDialogueFile opens the game (`harold_open_dice`, before the name is
  set, as the original's onOpen runs within `openInterface`), right after the close button closes it, and at the
  start of each tick for any other close.
- The stored close callback is kept per player beside the attributes (a Kotlin function object is not an attribute
  value here) and is not saved, as the original's unsaved attribute is not.

## Not ported

- Ned's dialogues (Prince Ali Rescue, Dragon Slayer) and Bernald's (its Death Plateau check is commented out).
- The Blurberry Special and the Asgarnian Ale are not bought or made in the live scenario (it starts with them).

## The corpora

| Corpus | Cases | Suite |
| --- | --- | --- |
| `quests` (with the other quest classes) | 107,302 | `suite::quests::` |
| `denulth-dialogue` | 1,776 | `suite::content_dialogues::burthorpe::denulth_dialogue` |
| `eohric-dialogue` | 1,120 | `suite::content_dialogues::burthorpe::eohric_dialogue` |
| `harold-dialogue` | 5,835 | `suite::content_dialogues::burthorpe::harold_dialogue` |
| `death-plateau-interaction-listener` (with SecretWayLocation and DiceGameInterfaceListener) | 2,597 | `suite::content_listeners::burthorpe::death_plateau_interaction_listener` |
| `saba-dialogue` | 717 | `suite::content_dialogues::trollheim::saba_dialogue` |
| `tenzing-dialogue` | 2,649 | `suite::content_dialogues::trollheim::tenzing_dialogue` |
| `dunstan-dialogue` | 1,062 | `suite::content_dialogues::burthorpe::dunstan_dialogue` |
| `breoca-dialogue`, `ceolburg-dialogue`, `hild-dialogue`, `hygd-dialogue`, `ocga-dialogue` | 444 each | `suite::content_dialogues::burthorpe::<name>_dialogue` |
| `penda-dialogue` | 1,244 | `suite::content_dialogues::burthorpe::penda_dialogue` |

Each dialogue corpus compiles its plugin and file(s) unchanged with DeathPlateau, Quest and QuestRepository over
the dialogue content kit and the quest kit's overlay (oracle/quest-kit/stand-ins). `removeItem` is answered by the
case's `bank.remove` flag (true unless a case says otherwise); Denulth's finish draws the jingle from `questRandom`.
Harold's cases run every kept task (the kit's `runTask` action) and the stored callback (`attrCall`). The listener
corpus is built over the listener kit with the quest overlay and the port's own Node (the original's casts); its
cases drive the dice game with the listener kit's `iface` action (`defineInterfaceListeners`, then
InterfaceListeners' runOpen, runClose or run) and the kit's `pulse` action, the dice from the case's `kdraws`. The
overlay gained the original ContentAPI `sendItemDialogue`,
`sendDoubleItemDialogue`, `sendDialogue`, `sendPlayerDialogue`, `setInterfaceText` and `location`, a recording
`runTask` and `NPC.isWalks`/`setWalks`, then `sendItemOnInterface`, `setComponentVisibility`,
`sendAnimationOnInterface` and `submitWorldPulse` (original text), a Pulser that keeps its pulses (KitPulses),
`NPC.getLocation` (the case's `npcAt`), `setAttribute` recording a function value as "fn" and the original
`produceGroundItem(owner, id, amount, location)` over its GroundItemManager; the listener kit gained a recording
`getScenery(x, y, z)` (`listener-stand-ins/core/api/ContentAPIScenery.kt`, answered from the case world's scenery),
`InteractionListeners.run` for an ITEM listener, MapArea and ZoneBorders; the content kit gained
`stand-ins/content/region/asgarnia/burthorpe/dialogue/KotlinRandom.kt` (`IntArray.random()` for that package). The
earlier quest-kit corpora changed provenance only.

## The live scenarios

`crates/server/tests/live_quests/death_plateau.toml` walks the quest from a fresh character with real actions (no
`set` and no saved stage): Denulth (5), Eohric (10), Harold (11), Eohric (12), the ale (13: Harold's line 5 ticks
on), the Blurberry Special (14: his drunk line, left open by the task's `end()` as in the original: the file had already ended, so the step's Continue closes it), the wager of 250 coins and the dice game
(the roll and close buttons; the outcome and Harold's line after it are drawn, and the steps accept each), Harold's
200 coins and the IOU (15), the IOU read (16) and the scroll, the five stone balls taken from the floor and laid on
their plates (19), Saba (20), Tenzing's door, Tenzing (21), Dunstan (22), Denulth (23), Dunstan (24), Tenzing (25),
the secret way (26) and Denulth's finish: the reward screen, stage 100 and 1 quest point. The character starts with
the ale, the Blurberry Special, 300 coins, an iron bar, ten loaves of bread and ten trout, and ends with 250 coins,
the certificate (Dunstan never takes it) and the steel claws. The runner gained `press = "prompt"`, `input`,
`button`, `wait` and `take` steps, and `expect` on `use`, `click` and `scenery` (live_quests/README.md).
The expected lines are cut from the corpora at 30 characters.

## Rules for changes

- Run `suite::content_dialogues::burthorpe::` and `suite::content_dialogues::trollheim::`, `suite::content_listeners::burthorpe::`, `cargo xtask
  <topic>-oracle --check` for `denulth-dialogue`, `eohric-dialogue`, `harold-dialogue`,
  `death-plateau-interaction-listener`, `saba-dialogue`,
  `tenzing-dialogue`, `dunstan-dialogue` and the six villagers' (`breoca-dialogue`, `ceolburg-dialogue`, `hild-dialogue`, `hygd-dialogue`,
  `ocga-dialogue`, `penda-dialogue`), `suite::quests::` and `cargo xtask
  quests-oracle --check`, the explorer (`RS09_EXPLORE=eohric-dialogue,tenzing-dialogue,denulth-dialogue,
  dunstan-dialogue,harold-dialogue`; Harold's target stops at stage 12: from stage 13 his menu offers the
  gamble, whose wager is an input prompt the explorer cannot answer) and the live_world `death_plateau` scenario.
  Preserve the case counts above.
- Keep the original's quirks: Harold's plugin falls through after opening the file; Tenzing's purchase checks do
  not return; Hild builds a CeolburgDialogue; Dunstan never takes the certificate; Denulth's Godric line sets Troll
  Stronghold's stage after the line is shown.
- Keep the tasks' order and delays (3, 5, and 4, 4, 6, 6 ticks), the Blurberry chain's `end()` on its last task,
  stage 14's always-win, the `(1..4).random()` jump read from the file's stage when the callback runs, the dice
  game's re-rolls (five at most) and `getAttribute<Boolean>`'s null failing the player's last tick.
- Every dice case defines the listener first: InterfaceListeners is a Kotlin object, so in the JVM a registration
  outlives its case.
- Never `set` or start the live scenario from a saved stage.
