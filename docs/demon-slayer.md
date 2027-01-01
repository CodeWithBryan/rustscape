# Demon Slayer (`DemonSlayer`)

A port of the quest-content kit (docs/quest-kit.md). Gypsy Aris in Varrock Square sees the demon Delrith in her
crystal ball and tells how the hero Wally trapped him; Sir Prysin keeps Wally's sword Silverlight in a box with three
keys (one down the palace kitchen's drain, one with Captain Rovin, one with Wizard Traiborn, who wants 25 bones for
it); in the stone circle south of the city the dark wizards summon Delrith, who is fought with Silverlight and
banished with the incantation. The quest can be started and finished live (`live_quests/demon_slayer.toml`).

| Original (`content/region/misthalin/varrock/quest/demonslayer/`) | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DemonSlayer.java` | `world/content/varrock/demon_slayer.rs` | `quests` (docs/quests.md) |
| `TraibornDialogue.java` (881) | `world/content/varrock/traiborn_dialogue.rs`, live `world/live/demon_slayer.rs` | `traiborn-dialogue` (1,394) |
| `SirPyrsinDialogue.java` (883, 4657), `DemonSlayerPlugin.java`, `DSlayerDrainPlugin.java` | `world/content/varrock/sir_prysin_dialogue.rs`, `demon_slayer_plugin.rs`, live `world/live/demon_slayer.rs` | `sir-prysin-dialogue` (7,321) |
| `DemonSlayer.CaptainRovinDialogue` (884) | `world/content/varrock/captain_rovin_dialogue.rs` | `captain-rovin-dialogue` (3,118) |
| `DemonSlayerCutscene.java` (with `DarkWizardNPC`, `DelrithNPC`, `DelrithDialoguePlugin` 8427322, `DenathDialogue` 4662), `WallyCutscenePlugin.java`, `GypsyArisDialogue.java` (882), `DSCutsceneTrigger.kt` | `world/demon_slayer` (library), `world/live/dsl_cutscene.rs` (live binding) | `demon-slayer-cutscene` (1,608 cases, 28,343 operations) |

## What is ported

- `DemonSlayer`: `Quest(DEMON_SLAYER, 16, 15, 3, 222, 0, 1, 3)`, its journal by stage (the three keys held or
  where each is, Traiborn's 25 bones once asked; the original's line numbers kept), `finish` (the reward lines,
  Silverlight's model, the four attributes removed) and the static `getIncantation`/`generateIncantation` (five
  words shuffled with `Collections.shuffle`, saved as `demon-slayer:incantation` the first time). `newInstance`
  defines the plugins below. It is in `live::quests::PORTED`.
- `TraibornDialogue`: the thingummywut and the wizard, the key branch at 20 (the bones asked for, saved
  `demon-slayer:traiborn`), the 25 bones handed in (his incantation, the closet scenery 17434 added for seven
  ticks, the third key).
- `SirPyrsinDialogue` with `DemonSlayerPlugin` and `DSlayerDrainPlugin`: the story to key hunting (10 to 20), the
  keys (20; all three held: the 13-tick `Pulse(1, player)` that moves both, animates, transforms Sir Prysin to 4657
  and back, swaps the keys for Silverlight and sets 30), Silverlight lost or sold again (30, 100); the drain's
  search (his "key" lines at 20), the bucket of water poured down it (varp 222 2660610, the saved `demonSlayer[0]`
  flag), the rusty key's take in the sewer (varp 222 4757762) and Delrith's attack (Silverlight wielded).
- `CaptainRovinDialogue`: the palace guard's questions and, at 20, the second key (or "Check your pockets").
- `WallyCutscenePlugin` ("Wally cutscene", a copy of region 12852): the Gypsy's story, Wally (4664) made at the
  base's (31, 40), his lines and incantation, the overlay and its pulse; the fade starts the quest and reopens the
  Gypsy.
- `DemonSlayerCutscene` ("Demon Slayer Cutscene", the same region): `start` (the four wizards), `open`, `enter`
  (stage 30 with Silverlight), `locationUpdate` (more than 8 tiles from the base's (27, 42) stops it; the
  activities framework gained `Content::location_update` for it), `leave`, `register`; `DarkWizardNPC` (Magic 11,
  no respawn, Wind Strike autocast); `DelrithNPC` (879's death: no drop, transformed to 880 and locked);
  `DenathDialogue` (the summoning pulse, Delrith at the base's (27, 40), varp 222 14194946, the stone table
  replaced, Denath's flight and the three wizards' attack); `DelrithDialoguePlugin` (the five words, the wrong
  incantation's collapse, the right one's 10-tick pulse that sets varp 222 5653570 and finishes the quest).
- `GypsyArisDialogue`: every stage (0's fortune for one coin and its questions, 10/20/30's advice and incantation,
  100), with the Wally cutscene's branch.
- `DSCutsceneTrigger` (Kotlin, transcribed): the MapArea (3222, 3364)-(3234, 3375) that starts the cutscene.

## Not ported

- `DelrithNPC.getWalkRadius` (3): the live NPC keeps its definition's radius.
- The Kotlin trigger is not compiled in the corpus (its reads are the cutscene's `enter` check); the live
  scenario walks it.

## The corpora

- `quests`: the journal at every stage (each key held or not, the bones asked), `finish` and the scan.
- `traiborn-dialogue`, `sir-prysin-dialogue`, `captain-rovin-dialogue`: the content kit's dialogue oracle
  (oracle/content-kit) over each dialogue with its quest and plugins compiled unchanged; every branch, the pulses
  run, injected failures.
- `demon-slayer-cutscene` (`cargo xtask demon-slayer-cutscene-oracle --check`, `suite::demon_slayer_cutscene`):
  both cutscenes, the Gypsy, Denath and Delrith's dialogues, the NPC classes and every pulse, over javac adapters
  of the activity framework (a seeded shuffle, NPCs labelled by id and serial).
- What the corpora do not establish: packet bytes, the real region copy, combat, a live session. The explorer
  files `gypsy-aris-dialogue`, `traiborn-dialogue`, `sir-prysin-dialogue` and `captain-rovin-dialogue` walk the
  dialogues live; the cutscene dialogues are the scenario's.

## The live scenario

`RS09_LIVE_SCENARIOS=demon_slayer` (tests/live_quests/demon_slayer.toml), one character through every stage: the
fortune and the Wally cutscene (10), Sir Prysin's story (20), the drain searched and poured, the rusty key taken in
the sewer, Rovin's and Traiborn's keys (25 bones), Silverlight for the three keys (30), the stone circle's
cutscene, Delrith fought until he weakens (879 becomes 880), banished with the incantation (a saved attribute: the
original draws it at random) and the quest finished (the reward screen, stage 100, 3 quest points, the journal).

## Rules for changes

- Run `suite::quests::` and `cargo xtask quests-oracle --check`; `suite::content_dialogues::varrock::traiborn_dialogue`,
  `suite::content_dialogues::varrock::sir_prysin_dialogue`, `suite::content_dialogues::varrock::captain_rovin_dialogue`
  with `cargo xtask traiborn-dialogue-oracle --check`, `sir-prysin-dialogue-oracle --check` and
  `captain-rovin-dialogue-oracle --check`; `suite::demon_slayer_cutscene` and `cargo xtask demon-slayer-cutscene-oracle
  --check` (all JDK 11); `suite::activities::`; the explorer (`RS09_EXPLORE=gypsy-aris-dialogue,traiborn-dialogue,
  sir-prysin-dialogue,captain-rovin-dialogue`) and the live_world `demon_slayer` scenario. Preserve the 1,394, 7,321,
  3,118 and 1,608 cases (28,343 operations).
- Keep the original's quirks: WallyCutscenePlugin's pulse falls from case 3 into case 4 (Wally's last line is sent
  twice); `quest.setStage` does not resend the tab config, so stage 30 shows varp 222's Silverlight value
  (5653570); Denath opens with the fourth wizard's id; the first dark wizard attacks as Denath leaves.
- The incantation is shuffled with `Collections.shuffle` over the world's generator the first time it is asked for
  and saved; the corpus seeds the shuffle, the scenario saves one.
- The cutscenes' `delrith` and `stoneTable` fields and the anonymous pulses live in `world/live/dsl_cutscene.rs`
  (`DslWorld`); a departed player's pulses end without running, are dropped at logout, and the entries of cutscenes that ended are swept then.
- A live NPC's option table is rebuilt after a transform (`interact_default`): the weakened Delrith's Banish
  depends on it.
