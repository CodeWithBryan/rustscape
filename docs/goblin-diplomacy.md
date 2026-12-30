# Goblin Diplomacy (`GoblinDiplomacy`)

A port of the quest-content kit (docs/quest-kit.md). In the Goblin Village, General Wartface and General Bentnoze
are on the brink of civil war over the colour of their armour; the player offers to find a colour both like and
brings orange, then blue and at last brown goblin armour (goblin mail from the village's crates, dyed); Grubfoot
tries each one on in a cutscene. The quest can be started and finished live (`live_quests/goblin_diplomacy.toml`).

| Original (`content/region/asgarnia/goblinvillage/quest/goblindiplomacy/`) | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `GoblinDiplomacy.java` | `world/content/goblinvillage/goblin_diplomacy.rs` | `quests` (docs/quests.md) |
| `GrubfootDialogue.java` (4495, 4497, 4498, 4496) | `world/content/goblinvillage/grubfoot_dialogue.rs` | `grubfoot-dialogue` |
| `GDiplomacyCutscene.java` with `GoblinGeneralDialogue` (4494, 4493), `GoblinDiplomacyPlugin.java` with `GoblinMailPlugin`, `GoblinMail` and `Dyes`, `GrubFoot.java` | `world/goblin_diplomacy` (library), `world/live/gd_cutscene.rs` (live binding) | `goblin-diplomacy` |
| `GoblinGeneralDialogue`'s Lost Tribe branch and the one after the quest | `world/content/goblinvillage/goblin_general_dialogue.rs` | `goblin-general-dialogue` (docs/lost-tribe.md) |

## What is ported

- `GoblinDiplomacy`: `Quest(GOBLIN_DIPLOMACY, 20, 19, 5)`, its journal by the repository's stage (the mail held or
  not at 10 to 30, the original's line positions kept), `finish` (the reward lines, the goblin mail's model, 200
  Crafting experience, the gold bar added or dropped under the player) and its `getConfig` override (varp 62:
  10 to 1, 20 to 4, 30 to 5, 100 to 6, anything else 0). `newInstance` defines the three plugins below. It is in
  `live::quests::PORTED`.
- `GrubfootDialogue`: Grubfoot before the quest and at 10 (torn between the generals; Bentnoze, 4493, answers by
  id), at 20 in orange, at 30 in blue, at 100 lonely.
- `GDiplomacyCutscene` ("Goblin Diplomacy Cutscene", a copy of region 11830): `start` (Grubfoot made at the base's
  (10, 55) in the form the stage reads, 4495, 4497, 4498 or 4496, set not walking; Wartface and Bentnoze at (14,
  55) and (14, 56); all three faced west and initialised; the stage read once per comparison of the nested
  ternary), `open` (the generals' dialogue opened with the cutscene, the two camera packets), `configure`,
  `register` (the generals' dialogue added for 4494 and 4493), the start location (13, 57) and no spawn
  location.
- `GoblinGeneralDialogue`'s Goblin Diplomacy branches: `open`'s common start (GrubFoot's form from varp 62, the
  random argument, the other general by `Repository.findNPC`, The Lost Tribe's and the quest's stages),
  `parseDialogue` over the four arguments (the colour substitutions evaluated for every line whether it holds
  them or not; the options at `index == DIALOGUES.length - 1`, 3, whatever the argument's length, with the
  original's "amour" typo), `handleStart` (the quest started at 38), `handleDefault`, `defaultOptions`,
  `setUpCutScene` (the cutscene's Grubfoot and Bentnoze taken), `sendGrubFoot` and its anonymous `Pulse(1,
  player)` (the changing room: the plain messages at 1 and 12, the transform and the door's animation 24 at 7
  and 11, the walk back at 13, "What do you think?" at 16) and `handleFinishDialogues` (each stage's verdict;
  at 120 the mail removed, the stage raised by 10, the cutscene stopped and varp 62 set; at 30 the quest
  finished once the brown mail is removed).
- `GoblinDiplomacyPlugin`: "wear" on the goblin mails (the message: they are too small), "search" on the four
  crates 16557, 16559, 16560 and 16561 (one goblin mail per crate every 500 ticks, `crate:<id>` attributes;
  dropped under a player with a full inventory) and `isWalk`.
- `GoblinMailPlugin`: a dye used on goblin mail (the nine colours) and two dyes mixed (orange, green, purple:
  "You mix the two dyes and make an orange one.").
- `GrubFoot`: `forConfig` (the form after varp 62's, Brown staying Brown, Normal otherwise) and `setConfig`.

## Not ported, or different live

- Live, the generals' dialogue is one native dialogue (`gd_cutscene::GdBody`) registered by the cutscene's
  `register()` after the ported classes, so it replaces the content port's registration as the original's
  replaces the scan's; it runs `open`'s start and the Goblin Diplomacy branches from the library and hands The
  Lost Tribe's branch and the one after the quest to the content port, whose fields it holds. On those two
  branches its `handle` reads the quest's stage once more than the original (a read, nothing sent).
- A changing-room pulse whose dialogue's player has left the world ends without running. Every NPC the
  cutscene makes is transient. The dyes themselves are Aggie's (not ported): the live scenario starts with them.
- Long dialogue lines are wrapped live (docs/dialogue-line-wrap.md), as everywhere.

## The corpora

- `quests` (the quest class; the three plugins its `newInstance` defines are compile-only stand-ins there),
  `grubfoot-dialogue` (3,059 cases, 102 designed; the quest kit's overlay with Goblin Diplomacy base-only).
- `goblin-diplomacy` (`cargo xtask goblin-diplomacy-oracle --check`, `--java-home <JDK 11>`; replayed by `cargo
  test -p rs09-server --test all -- suite::goblin_diplomacy`): 1,929 cases, 19,986 operations. The cutscene,
  GoblinGeneralDialogue, GoblinDiplomacyPlugin, GoblinMailPlugin and GrubFoot run unchanged over recording
  adapters (oracle/goblin-diplomacy/adapters): the cutscene's overrides (9 cases), the dialogue at every quest
  stage below 100 with each general, each random argument and the mail held or not, the wrong argument types,
  the cutscene's script and its pulse tick by tick, every stage swept (1,815), the plugin's options and crates
  (28), every dye and mail use (66) and GrubFoot's two members (11). The Lost Tribe's stage 43 and the quest's
  100 are the content port's corpus.

## Rules for changes

- Regenerate with `oracle/grubfoot-dialogue/generate.py` and `cargo xtask goblin-diplomacy-oracle`
  (`--java-home <JDK 11>`), the quest class with `oracle/quests/generate.py`; check with `python
  tools/run_oracles.py --check-inputs`, replay with `cargo test -p rs09-server --test all -- suite::quests::
  suite::content_dialogues::goblinvillage:: suite::goblin_diplomacy`. Preserve the `grubfoot-dialogue` (3,059)
  and `goblin-diplomacy` (1,929) cases.
- Changes to the content port `goblin_general_dialogue.rs` run both its corpus and the `goblin_diplomacy` and
  `lost_tribe` scenarios: the live dialogue holds its fields.
- Changes to the activity framework or the Dragon Slayer cutscene's binding (world/live/ds_cutscene.rs, whose
  entity and camera calls this binding reuses) also run the `goblin_diplomacy` scenario.

## Live checks

- `RS09_LIVE_SCENARIOS=goblin_diplomacy` (`crates/server/tests/live_quests/goblin_diplomacy.toml`): the whole
  quest with real actions: the generals' argument (each of its first three lines checked as one of the four
  arguments' lines: the draw is random), the start, crate 16560 searched three times 500 ticks apart (from
  outside the hut at 2951,3509: the hut's door is shut and crate 16559 answers "I can't reach that." from the
  generals' side), the dyes mixed and the mail dyed orange and blue, the three cutscenes with the changing room's
  pulse (their repeated lines waited for with `fresh`), the reward screen, five quest points and the journal.
  Passes, with `lost_tribe`, in about 15 minutes (the two 500-tick waits).
- The explorer (`RS09_EXPLORE=goblin-general-dialogue`): `crates/headless/explore/goblin-general-dialogue.toml`
  walks the generals before the quest, at 10, 20, 30 and 100 and at The Lost Tribe's 43: every path ok.
- The explorer (`RS09_EXPLORE=grubfoot-dialogue`): `crates/headless/explore/grubfoot-dialogue.toml` walks Grubfoot
  before the quest and at 20, 30 and 100.
