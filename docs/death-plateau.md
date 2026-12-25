# Death Plateau (`DeathPlateau`, Burthorpe's quest dialogues and villagers)

A port of the quest-content kit (docs/quest-kit.md), partial: the quest class and the dialogues of Denulth, Eohric,
Harold, Saba, Tenzing and Dunstan are ported, with the Burthorpe villagers whose talk reads the quest; the dice game,
the drinks Harold drinks, the interaction listener (doors, the IOU, the stone mechanism, the large door) and the
secret way are not (below). The quest gates climbing boots (global_items2's equipment requirement), claws smithing
(docs/smithing.md), slayer masters' quest requirements and the Troll Stronghold paths; those checks were already
ported and read the quest's stage. Each port is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DeathPlateau` (`content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateau.kt`) | `world/content/burthorpe/death_plateau.rs` | `quests` (docs/quests.md), and run by `denulth-dialogue` |
| `DenulthDialogue` (1060) and the quest's `DenulthDialogueFile` | `world/content/burthorpe/denulth_dialogue.rs` | `denulth-dialogue` |
| `EohricDialogue` (1080) and `EohricDialogueFile` | `world/content/burthorpe/eohric_dialogue.rs` | `eohric-dialogue` |
| `HaroldDialogue` (1078) and `HaroldDialogueFile` (part) | `world/content/burthorpe/harold_dialogue.rs` | `harold-dialogue` |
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
- Harold: the plugin's own talk (the ale given or not; the plugin opens the file without returning, as written, so
  its talk follows the file's first line), stage 10 (stage 11), 11, 12 (the ale: `setQuestStage(12)`, Harold's money
  200), 13 and 14 up to the wager (the topics, the Blurberry Special handed over), 15 and 16 to 29 (the IOU or the
  combination written again, the topics, the ale), the jump stage and the `println`'s attribute read.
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

- Harold drinking the ale (the plugin's stage 5, the file's stage 12 line 5, the later stages' line 32) and the
  Blurberry Special (stage 13 line 24): `runTask` closures. The ale is taken first; the Continue after it is refused.
- Harold's wager (stage 13 line 31, stage 14 line 23: `sendInputDialogue`) and so the dice game, the winnings and
  the IOU (stage 15).
- Troll Stronghold's `DenulthDialogueFile` and `DunstanDialogueFile` (that quest at stages 1 to 99; not reachable
  while Troll Stronghold is unported).
- `addItemOrDrop` from the quest class with an amount other than 1 (live::quests).

## Not ported

- `DiceGameInterfaceListener` (interface 99, its pulses and the close callback) and Harold's file past the wager
  (13: 31 to 38, 14: 23 to 35).
- `DeathPlateauInteractionListener`: Harold's door (3747) and Tenzing's doors (3745) with
  `DeathPlateauDoorDialogueFile`, reading the IOU (`IOUNoteDialogueFile`: the combination, stage 16) and the
  combination (interface 222), the stone balls on the stone mechanism (3676, 3677: stage 19) and the large door
  (3743, locked before stage 17). docs/live-world-doors.md's claims file still lists the three doors as this
  listener's.
- `SecretWayLocation` (the map area at 2866, 3609 at stage 25: stage 26). Denulth accepts stages 24 to 26, so the
  quest finishes without it.
- `runTask` in the content kit (oracle/quest-kit/stand-ins/core/api/ContentAPI.kt records it and keeps the closure;
  no native counterpart yet) and `NPC.isWalks`/`setWalks` (recorded, unused natively).
- Ned's dialogues (Prince Ali Rescue, Dragon Slayer) and Bernald's (its Death Plateau check is commented out).

## The corpora

| Corpus | Cases | Suite |
| --- | --- | --- |
| `quests` (with the other quest classes) | 29,819 | `suite::quests::` |
| `denulth-dialogue` | 1,776 | `suite::content_dialogues::burthorpe::denulth_dialogue` |
| `eohric-dialogue` | 1,120 | `suite::content_dialogues::burthorpe::eohric_dialogue` |
| `harold-dialogue` | 3,520 | `suite::content_dialogues::burthorpe::harold_dialogue` |
| `saba-dialogue` | 717 | `suite::content_dialogues::trollheim::saba_dialogue` |
| `tenzing-dialogue` | 2,649 | `suite::content_dialogues::trollheim::tenzing_dialogue` |
| `dunstan-dialogue` | 1,062 | `suite::content_dialogues::burthorpe::dunstan_dialogue` |
| `breoca-dialogue`, `ceolburg-dialogue`, `hild-dialogue`, `hygd-dialogue`, `ocga-dialogue` | 444 each | `suite::content_dialogues::burthorpe::<name>_dialogue` |
| `penda-dialogue` | 1,244 | `suite::content_dialogues::burthorpe::penda_dialogue` |

Each dialogue corpus compiles its plugin and file(s) unchanged with DeathPlateau, Quest and QuestRepository over
the dialogue content kit and the quest kit's overlay (oracle/quest-kit/stand-ins). `removeItem` is answered by the
case's `bank.remove` flag (true unless a case says otherwise); Denulth's finish draws the jingle from `questRandom`.
Harold's cases stop before every refused step. The overlay gained the original ContentAPI `sendItemDialogue`,
`sendDoubleItemDialogue`, `sendDialogue`, `sendPlayerDialogue`, `setInterfaceText` and `location`, a recording
`runTask` and `NPC.isWalks`/`setWalks`; the content kit gained
`stand-ins/content/region/asgarnia/burthorpe/dialogue/KotlinRandom.kt` (`IntArray.random()` for that package). The
earlier quest-kit corpora changed provenance only.

## The live scenarios

`crates/server/tests/live_quests/death_plateau.toml` plays Denulth (stage 5), Eohric (10), Harold (11), Eohric (12)
and the ale given to Harold (its drinking refused: the Continue closes the chatbox; the character ends with an
empty inventory). The dice game, the IOU, the stone mechanism, Saba and the secret way are not ported, so
`death_plateau_boots.toml` starts from a stage-20 save (the runner's `stages`) with an iron bar, the combination
(the IOU reading is not ported), ten loaves of bread and ten trout, and plays Tenzing (21), Dunstan (22), Denulth
(23), Dunstan (24, the spiked boots), Tenzing (25, the map) and Denulth's finish: the reward screen, stage 100 and 1
quest point. It ends holding the certificate (Dunstan never takes it) and the steel claws. The expected lines are
cut from the corpora at 30 characters.

## Rules for changes

- Run `suite::content_dialogues::burthorpe::` and `suite::content_dialogues::trollheim::`, `cargo xtask
  <topic>-oracle --check` for `denulth-dialogue`, `eohric-dialogue`, `harold-dialogue`, `saba-dialogue`,
  `tenzing-dialogue`, `dunstan-dialogue` and the six villagers' (`breoca-dialogue`, `ceolburg-dialogue`, `hild-dialogue`, `hygd-dialogue`,
  `ocga-dialogue`, `penda-dialogue`), `suite::quests::` and `cargo xtask
  quests-oracle --check`, the explorer (`RS09_EXPLORE=eohric-dialogue,tenzing-dialogue,denulth-dialogue,
  dunstan-dialogue`) and the live_world `death_plateau` and `death_plateau_boots` scenarios. Preserve the case counts above.
- Keep the original's quirks: Harold's plugin falls through after opening the file; Tenzing's purchase checks do
  not return; Hild builds a CeolburgDialogue; Dunstan never takes the certificate; Denulth's Godric line sets Troll
  Stronghold's stage after the line is shown.
- A step that needs `runTask`, an input dialogue or the dice game refuses with `content::refused` before it does
  anything; port `runTask` natively before un-refusing any of them, and keep Harold's cases stopping before refused
  steps until then.
- Never `set` past a ported step in the live scenario; extend the scenario when the dice game, the listener or the
  secret way is ported.
