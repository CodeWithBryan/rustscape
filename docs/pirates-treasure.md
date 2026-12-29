# Pirate's Treasure (`PiratesTreasure`)

A port through the quest-content kit (docs/quest-kit.md). Redbeard Frank in Port Sarim trades the location of
One-Eyed Hector's treasure for Karamjan rum smuggled off Karamja in Luthas's banana crate; Wydin's back room in Port
Sarim receives the crate. Hector's key opens a chest upstairs in Varrock's Blue Moon Inn, whose note sends the player
to dig in Falador park, where a gardener objects.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `PiratesTreasure` (`content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasure.java`) | `world/content/portsarim/pirates_treasure.rs` | `quests` (docs/quests.md) |
| `RedbeardFrankDialogue` (375) | `world/content/portsarim/redbeard_frank_dialogue.rs`, live `world/live/ported/redbeard_frank_dialogue.rs` | `redbeard-frank-dialogue` (7,093) |
| `PiratesTreasurePlugin` with `TreasureDigPlugin` | `world/content/portsarim/pirates_treasure_plugin.rs`, live `world/live/pirates_treasure.rs` | `redbeard-frank-dialogue` |
| `GardenerNPC` (1217) | `world/npc_classes/classes.rs` (`Class::Gardener`), live `world/live/pirates_treasure.rs` (`GardenerClass`) | `npc-classes` (docs/npc-classes.md) |
| `LuthasDialogue` (379) | `world/content/karamja/luthas_dialogue.rs`, live `world/live/ported/luthas_dialogue.rs` | `luthas-dialogue` (1,643) |
| `WydinDialogue` (557) and `WydinDoorPlugin` (2069) | `world/content/portsarim/wydin_dialogue.rs` | `wydin-dialogue` (2,463) |
| `BananaCrateDialogue` (9682749) and `PortSarimPlugin` | `world/content/karamja/banana_crate_dialogue.rs`, `world/content/portsarim/port_sarim_plugin.rs` | `banana-crate-dialogue` (296) |
| `KaramjaBananaCrateListener` (2072) | `world/item_on_object.rs` (ported before) | none (docs/item-on-object.md) |
| `ChestKeyListener` (the key on 2079) | `world/global_items2` (ported before) | `global-items2` |

## What is ported

- `PiratesTreasure`: `Quest(PIRATES_TREASURE, 23, 22, 2, 71, 0, 1, 4)`, `newInstance` (defines
  PiratesTreasurePlugin), `drawJournal` and `finish` (the casket added through `quests::Host::inventory_add_constant`,
  the class's static `CASKET`). It is in `live::quests::PORTED`.
- `RedbeardFrankDialogue`: the quest start (stage 10), the rum for the key (20, the key dropped when the pack is
  full), a lost key replaced, and the Falador Achievement Diary's questions and reward branch
  (`AchievementDiary.canReplaceReward`, `hasClaimedLevelRewards`, `hasCompletedLevel`, `flagRewarded`,
  `grantReplacement`: this module's `Host`). Live, the three reads go through `live::subclasses::with_diaries` and
  `player_managers::diary`; `flagRewarded` and `grantReplacement` refuse by name (docs/live-world.md).
- `PiratesTreasurePlugin`: the chest's "open" (locked), the note's "read" (interface 222, `/save:pirate-read`), the
  casket's "open" (450 coins, an emerald ring and an emerald, dropped when they do not fit) and the two dig spots
  (2999,3383 and 3000,3383): at stage 20 the gardener is made beside the player, targets and attacks it, with a
  hint icon and `gardener-dug`; once `gardenerAttack` is saved the dig finishes the quest. Live: the item handlers are
  `ContentItemOption`s in the item definitions' handlers, the dig spots `NoCallback::ContentDig` registrations in
  the everyday dig registry, reached through the spade's "dig" (SpadeDigOptionPlugin, bound for this quest:
  `Live::spade_dig`, DigSpadeHandler's one-tick world pulse in `EverydayWorld.world_pulses`, dropped on logout;
  dig spots of content not installed answer "You dig but find nothing."); the plugin's `newInstance` runs from `Live::install_ported` (`LIVE_QUEST_OPTION_HANDLERS`).
- `GardenerNPC`: its tick (the attack again while fighting; the leash: inactive target or more than 16 tiles away,
  the plane ignored, a clear two ticks later), `finalizeDeath` (the target's saved `gardenerAttack`) and
  `isAttackable` (only its target). Live, its target is kept by node in `live::pirates_treasure` (the attribute store
  holds no players), the leash pulse is a clear due two ticks later run after the world runner's pulses, and a
  player's logout drops the target and makes the clear the leash would.
- `LuthasDialogue`: the job (`globalData.luthasTask`), the reminder below ten bananas, the payment at ten or more
  (30 coins, dropped at the player's location when the pack is full; `karamjaBananas` and `luthasTask` reset;
  `stashed-rum` becomes `/save:wydin-rum`). The GlobalData fields (luthasTask, karamjaBananas, wydinEmployee) are
  `luthas_dialogue::Host` (`Global`), shared by WydinDialogue; live they are `profile.saved.global`.
- `WydinDialogue`: the shop, the banana recommendation, the job with a white apron (1005) held, worn or banked
  (`wydinEmployee`), the employee's options, and the door lines (`open(557, true, true)`). `WydinDoorPlugin`: the
  apron not worn at x 3011..3018 opens the door lines, otherwise `handleAutowalkDoor`; its `getDestination`
  (DoorActionHandler's side) is the live world's door destination (`live/walk.rs`).
- `PortSarimPlugin` (all of `newInstance`'s eleven puts and every option): the crate search in Wydin's back room
  (2071: the rum when `wydin-rum` is set, else BananaCrateDialogue, a tick later), the sleeping guard (2704), the
  jail doors (9565, 9563), the Entrana monks' take-boat (their own dialogue: EntranaListeners' listener still
  answers first), Wormbrain's attack (745, Dragon Slayer stage 20), the icy cavern's exit (dialogue 238284) and
  enter (a teleport). Its `Pulse(1)`s run live from `Live::pirates_treasure_tick`.
- `BananaCrateDialogue`: a banana taken (1963, animation 832).

## Rules for changes

- Run `cargo xtask quests-oracle --check`, `cargo xtask redbeard-frank-dialogue-oracle --check`,
  `cargo xtask luthas-dialogue-oracle --check`, `cargo xtask wydin-dialogue-oracle --check`,
  `cargo xtask banana-crate-dialogue-oracle --check`, `cargo xtask npc-classes-oracle --check` (JDK 11) and
  `cargo test -p rs09-server --test all -- suite::quests:: suite::npc_classes:: suite::content_dialogues::portsarim::
  suite::content_dialogues::karamja::`, plus the live_world scenario `pirates_treasure` (tests/live_quests).
- Keep the original's quirks: the journal switches on the argument; `pirate-read` returns before the note and key
  lines; the finish removes `gardener-attack` with `removeAttribute` (the saved `gardenerAttack` flag is untouched);
  Luthas's open needs ten bananas but the stage-900 branch tests 30 (between them nothing is sent), and "Well come
  back when it is." goes on to the customs officer lines (stage 21); Wydin's door reads `getLocation().getX()` once
  per bound; PortSarimPlugin's take-boat reads the interpreter before the NPC's id; Frank at stage 10 without the
  rum ends on "Well I'll give it another shot." with stage 25, which has no case: the chatbox stays open (an
  original dead end, so the explorer has no target for it).
- Scenario and explorer expectations take the first part of a wrapped line (the live line wrap; e.g. "Well for
  example if you go and get me a bottle of"); a step after an action that locks the player (Wydin's door, the
  coffin) needs a `pause` first, or the next click is dropped as the original drops it.
- The four corpora's overlays are copies of the quest kit's (oracle/quest-kit/stand-ins) with their own additions
  (GlobalData's fields; Frank's diary statics, QuestData.gardenerAttack, Morgan's NPC, Item as a Node; Wydin's
  ContentAPI.handleAutowalkDoor and DoorActionHandler.getDestination; a Player starting at the case's "at"):
  update them when the quest kit's stand-ins change.

## Not ported

- Wormbrain's attack at Dragon Slayer stage 20 is ported but not in a corpus (Dragon Slayer's class is not compiled
  into banana-crate-dialogue; only the unregistered quest's NullPointerException is).
- Frank's diary reward grants (`flagRewarded`, `grantReplacement`) refuse live by name.

## The corpora

- `quests`: the class (journal, finish, scan, requirements).
- `redbeard-frank-dialogue`: Frank at every stage and the diary; PiratesTreasurePlugin's registration and handlers.
- `npc-classes`: GardenerNPC's tick, death and isAttackable (the `gardener_cases` batch).
- `luthas-dialogue`, `wydin-dialogue`, `banana-crate-dialogue`: as above, with unknown buttons, Continues past the
  ends, argument lists and failure sweeps.
- What the corpora do not establish: packet bytes, real interfaces or definitions. The live_world scenario
  `pirates_treasure` walks the quest in the world.
