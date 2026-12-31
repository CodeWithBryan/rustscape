# Scorpion Catcher (`ScorpionCatcher`, its three dialogues and its two listeners)

The original Scorpion Catcher (`content/region/kandarin/quest/scorpioncatcher/`): the quest class, the three
DialogueFiles and the DialoguePlugins that open them (`ThormacDialogue`, `SeerDialogue`, `PeksaDialogue`), the old
wall's listener and the cage's use listener. Playable end to end in the live world:
`tests/live_quests/scorpion_catcher.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `ScorpionCatcher.kt` | `world::content::kandarin::scorpion_catcher` | the quests corpus (`oracle/quests`, the "scorpion" group) |
| `ThormacDialogue.kt` (389) with `SCThormacDialogue.kt` | `world::content::kandarin::thormac_dialogue` | `thormac-dialogue` (3,699 cases) |
| `SeerDialogue.kt` (388) with `SCSeerDialogue.kt` | `world::content::seers::seer_dialogue` | `seer-dialogue` (3,099 cases) |
| `PeksaDialogue.kt` (538) with `SCPeksaDialogue.kt` | `world::content::barbvillage::peksa_dialogue` | `peksa-dialogue` (951 cases) |
| `SCWallListener.kt` (old wall 2117, "search") | `world/live/scorpion_catcher.rs` | the live scenario |
| `ScorpionCatcherUseListener.kt` (cages 456 to 463 on the Kharid scorpions 385, 386, 387) | `world/live/scorpion_catcher.rs` | the live scenario |

The quest class: `Quest(SCORPION_CATCHER, 108, 107, 1, 76, 0, 1, 6)`; `drawJournal` reads the three caught
attributes first, then draws by its stage argument (0 with the Prayer requirement through `skills.staticLevels`,
the quests framework's new `quests::Host::static_levels`, recorded as "static_levels"; 10 the Seers; 20 with and
without the first scorpion; 30 and 40 by the barbarian's and the monk's scorpions; 100 complete) and `finish` (one
quest point, 6,625 Strength experience, the full cage's item zoom). It is in `live::quests::PORTED`.

The dialogues: Thormac before the quest is complete opens his file with the stage (the offer, the cage given with
`startQuest` or a full inventory refused, a lost cage replaced with the attributes removed, the full cage taken back
with the attributes removed and `finishQuest`); afterwards his thanks and the battlestaff enchanting (component 332,
Elnock's `open_component`). The Seer reads the stage on every handle; between stages 1 and 99 he offers the quest
topic (at 10 the three entries into his file and `setQuestStage(20)`; at 20 with the first scorpion, the other two
and `setQuestStage(30)`; otherwise his good luck). Kotlin's non-short-circuit `and` is kept: the Taverley attribute is
read whatever the stage. Peksa's scorpion topic is an `IfTopic` shown at stage 30; his file sets 40.

## The live binding

`world/live/scorpion_catcher.rs` installs, when the class scan names them:

- SCWallListener: the old wall's search between stages 20 and 99 walks the player through
  (`handleAutowalkDoor`; from the outer tile 2875, 9799 with "You've found a secret door"); otherwise "You search
  the wall but find nothing."
- ScorpionCatcherUseListener: each of the eight cages on each scorpion: the scorpion already held ("You already have
  this scorpion in this cage."), else the cage removed and the one holding one more added ("You catch a scorpion!",
  the `/save:` attribute set) and, two ticks later, the scorpion's respawn tick set to now plus its respawn delay
  (60 in npc_configs; 34 without one), which freezes it (NPC.tick returns early) and moves it to its spawn two
  ticks before the end.

Named deviations:

- The two listeners are listener-registry lambdas of the same ids and options, dispatched by
  `world/live/items.rs`.
- `runTask(player, 2)` is this module's world task, run after the world's pulses; a player leaving drops it (the
  player's queue goes with the player).
- `SeerDiaryDialogue` (the Seer's achievement diary topic) is not ported: the corpus compiles an inert stand-in
  whose first handle ends the dialogue (oracle/seer-dialogue/stand-ins), and the port does the same, live too.

## Rules for changes

- Run `suite::quests`, `suite::content_dialogues::kandarin::thormac_dialogue`,
  `suite::content_dialogues::seers::seer_dialogue` and `suite::content_dialogues::barbvillage::peksa_dialogue`;
  `cargo xtask thormac-dialogue-oracle --check`, `seer-dialogue-oracle --check`, `peksa-dialogue-oracle --check`
  and the quests corpus (JDK 11). Preserve the case counts above.
- The three dialogue corpora build over the quest kit's overlay with oracle/scorpion-catcher-kit's stand-ins
  (Skills with `getStaticLevels`, InterfaceManager with the original `openComponent`), which replace the overlay's
  in these builds only: a change there regenerates all three.
- Every `quests::Host` implements `static_levels` (oracle/content-kit/hosts.rs refuses it: no kit dialogue draws
  the journal).
- The live steps are walked by `tests/live_quests/scorpion_catcher.toml` (`RS09_LIVE_SCENARIOS=scorpion_catcher`,
  docs/live-world.md); keep it passing.
- The explorer targets (`crates/headless/explore/thormac-dialogue.toml`, `seer-dialogue.toml`,
  `peksa-dialogue.toml`) cover the dialogues' states.

## Not ported

- `SeerDiaryDialogue` (above) and Thormac's enchanting interface (332): it opens, its buttons are not ported.
- The Jan 2010 journal lines (commented out in the original).

## Not covered by a corpus

The live binding: no JVM corpus checks SCWallListener or ScorpionCatcherUseListener; the scenario walks them. The
corpora do not establish packet bytes, real interfaces, scenery or definitions, the walks or a live session.
