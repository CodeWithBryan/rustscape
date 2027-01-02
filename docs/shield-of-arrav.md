# Shield of Arrav (`ShieldofArrav`)

A port through the quest-content kit (docs/quest-kit.md). Reldo (or Charlie the Tramp) points to the book on the
Shield of Arrav; Baraek names the Phoenix Gang's hideout; Straven sends a Phoenix recruit to kill Jonny the Beard for
his intelligence report, Katrine sends a Black Arm recruit to steal two Phoenix crossbows; each gang's half of the
shield is in its hideout's chest or cupboard; the Varrock Museum's curator writes half certificates for a half, the
two gangs' halves are joined, and King Roald pays 600 coins for the whole certificate.

| Original (`content/region/misthalin/varrock/quest/shieldofarrav/`) | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `ShieldofArrav` | `world/content/varrock/shield_of_arrav.rs` | `quests` (docs/quests.md) |
| `StravenDialogue` (644) | `world/content/varrock/straven_dialogue.rs` | `straven-dialogue` (2,545) |
| `KatrineDialogue` (642) | `world/content/varrock/katrine_dialogue.rs` | `katrine-dialogue` (3,964) |
| `CharlieTheTrampDialogue` (641) | `world/content/varrock/charlie_the_tramp_dialogue.rs` | `charlie-the-tramp-dialogue` (1,358) |
| `JonnytheBeardPlugin` (645) | `world/content/varrock/jonny_the_beard_plugin.rs` | `jonny-the-beard-plugin` (298) |
| `BaraekDialogue` (547, `content/region/misthalin/varrock/dialogue/`) | `world/content/varrock/baraek_dialogue.rs` | `baraek-dialogue` (3,461) |
| `WeaponsMasterDialogue` (643), `ShieldArravPlugin`, `CertificatePlugin` | `world/content/varrock/weapons_master_dialogue.rs`, `world/content/varrock/shield_arrav_plugin.rs`, live `world/live/shield_of_arrav.rs` | `weapons-master-dialogue` (1,219) |
| `CuratorHaigHalenSOADialogue` (646's topic at stage 70) | `world/content/varrock/curator_haig_halen_dialogue.rs` | `curator-haig-halen-dialogue` (1,810, docs/the-dig-site.md) |
| `KingRoaldArravDialogue` (King Roald's file) | `world/all_fired_up.rs` (`arrav_handle`) | `all-fired-up` (271, docs/all-fired-up.md) |
| `ReldoDialogue` (2660) | `world/content/varrock/reldo_dialogue.rs` | `reldo-dialogue` (docs/lost-tribe.md) |

The shared helpers of the dialogues (the gang and mission attributes, the quest's items) are
`world/content/varrock/arrav.rs`.

## What is ported

- `ShieldofArrav`: `Quest(SHIELD_OF_ARRAV, 29, 28, 1, 145, 0, 1, 7)`, `newInstance` (defines the ten plugins),
  `drawJournal` at every stage (by gang) and `finish` (both mission attributes removed, 1 quest point, 600 coins,
  the crossbow's five-argument item zoom). It is in `live::quests::PORTED`.
- The five dialogues and the weapons master at every stage the originals branch on; Straven's and Katrine's
  stage-100 branch with Heroes' Quest under way opens Heroes' Quest's dialogue files (ported with that quest).
- `ShieldArravPlugin`: the palace bookcase (2402; at stage 10 Reldo's "book" branch), the doors (2397 the Phoenix
  hideout's, 2399 the Black Arm's, 2398 the Phoenix weapon store's), the chest (2403/2404) and the cupboard
  (2400/2401) with the shield halves at stage 70, the hideout ladder (24356), the report's and the certificates'
  "read" (interfaces 222, 525, 526, 529) and a Phoenix crossbow's "take" (767: the weapons master stops anyone
  but a Phoenix; a Phoenix's take is PickupHandler's).
- `CertificatePlugin`: the Phoenix half (11173) on the Black Arm half (11174), one of each removed, the whole
  certificate (769) added (UseWithHandler 98 live).
- The curator's topic: a half held is handed over for two half certificates of its gang (11173 or 11174, two);
  without a half, the catch.
- King Roald's file: the half held (to the curator), half certificates of two (only half), the whole certificate
  (600 coins, dropped when full; the quest finished), none (the file abandoned).

## Rules for changes

- Run `cargo xtask quests-oracle --check` and the oracles `straven-dialogue`, `katrine-dialogue`,
  `charlie-the-tramp-dialogue`, `jonny-the-beard-plugin`, `baraek-dialogue`, `weapons-master-dialogue`,
  `curator-haig-halen-dialogue`, `reldo-dialogue` and `all-fired-up` with `--check` (JDK 11), and `cargo test -p
  rs09-server --test all -- suite::quests:: suite::content_dialogues::varrock:: suite::all_fired_up::`. Preserve the
  case counts in the table.
- The dialogue corpora's overlay is Reldo's (oracle/reldo-dialogue/stand-ins: the quest kit's with the five-argument
  item zoom ShieldofArrav.finish calls); the weapons master's is a copy of Black Knights' Fortress's with that zoom,
  GroundItem a Node and `DoorActionHandler.getDestination` compile-only; the curator's a copy of the Dig Site's with
  the zoom. Update the copies when their originals change.
- ShieldArravPlugin's static `MESSAGE_COMPONENT` is made when its class first loads in a JVM: the generator runs the
  designed and the failure cases in two, and the kit model (`arrav_load_class`) lists it in the first case of each.
- Live, the book's "read", Jonny the beard's death and a Phoenix crossbow's "take" are bound in
  `world/live/shield_of_arrav.rs`; run both scenarios (`RS09_LIVE_SCENARIOS=shield_of_arrav,shield_of_arrav_black_arm`)
  after changing them.

## Live

- `ShieldofArravBook` (757's "read"): the fancy book interface of the live books, its pages turned by the shared
  diary-book button handler; its last page at stage 10 sets stage 20.
- `JohnnyBeardNPC` (645's finalizeDeath): the intelligence report (761) dropped at stage 60 on the Phoenix mission.
- A Phoenix crossbow's "take" (767): the weapons master's guard, then PickupHandler's take, run after the walk.
- The quest needs one player per gang for the whole certificate; the scenarios script two characters:
  `crates/server/tests/live_quests/shield_of_arrav.toml` (the Phoenix gang: Reldo, the book, Baraek, Straven,
  Jonny's report, the Phoenix half, the curator, King Roald) and `shield_of_arrav_black_arm.toml` (Charlie, Katrine,
  the weapon store's crossbows, the Black Arm half and the whole certificate from both halves).

## Not ported

- (Heroes' Quest's `StravenDialogueFile` and `KatrineDialogueFile` are ported with that quest: docs/heroes-quest.md.)

## The corpora

- `quests`: the class (journal by gang, finish, scan).
- Each dialogue corpus: every stage branch, unknown buttons, Continues past the ends, the quests unregistered, a null
  NPC and failure sweeps.
- `weapons-master-dialogue`: the dialogue, both handlers' registration and every scenery and item option they put.
- What the corpora do not establish: packet bytes, real interfaces or definitions, the walks, a live session. The
  explorer files `straven-dialogue`, `katrine-dialogue`, `charlie-the-tramp-dialogue`, `jonny-the-beard-plugin`,
  `baraek-dialogue` and `weapons-master-dialogue` walk the dialogues live.
  Baraek's bribe at stage 30 is not an explorer target: its "no" and "richer too" answers (stages 120 and 130) and
  "Okay" without the coins send nothing in the original, a dead end the explorer reports as a hang; Jonny on the
  Phoenix mission ends with a game message, no dialogue.
