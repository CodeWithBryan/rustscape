# Tutorial Island: the start and Skippy's skip (`TutorialLoginCheck`, `TutorialStage`, `SkipTutorialDialogue`, `TutorialMagicTutorDialogue`)

`Skills.addExperience` caps every skill but Hitpoints at 175 experience while `tutorial:complete` is unset, and only
Tutorial Island's own paths set it: `TutorialLoginCheck` (an account at stage 0 with an item or a total level over 33)
and Terrova's leave. Those paths, and what a new character needs to start on the island as shipped, are ported
natively and checked against the original by a JVM corpus (`tutorial-oracle`, "The corpus" below):

| Original (`content/region/misc/tutisland/` unless named) | Module (`crates/server/src/`) |
| --- | --- |
| `handlers/TutorialLoginCheck.kt` | `world/content/tutisland/mod.rs` (`login_check`) |
| `handlers/TutorialStage.kt` (`load`, `hideTabs`, `updateProgressBar`, `removeHintIcon`) | `world/content/tutisland/stage.rs` (`load`, `steps`, `hide_tabs`, `progress`, `remove_hint_icon`, `run_kept`) |
| `handlers/TutorialDialogs.kt` (`sendStageDialog`, `TutorialDialogPreserver`) | `world/content/tutisland/stage.rs` (`send_stage_dialog`, `message`, `preserver`) |
| `handlers/iface/CharacterDesign.java`, `content/global/handlers/iface/CharacterDesignInterface.java` | `world/content/tutisland/design.rs` |
| `handlers/SkippyNPC.java`, `dialogue/SkipTutorialDialogue.kt` | `world/content/tutisland/skippy.rs` |
| `dialogue/TutorialMagicTutorDialogue.kt` (the listener and `TutorialMagicTutorDialogueFile`) | `world/content/tutisland/magic_tutor.rs` |
| the live world's answers | `world/live/tutorial.rs` (`impl TutorialHost for Live`, the pulses, Skippy's tick, the design buttons) |

Everything these classes call beyond the dialogue library, the content services and the listener host is one trait,
`tutisland::TutorialHost`: the recording host of tests/tutorial.rs records each call as the oracle's stand-ins do, and
the live world answers it or skips/refuses it by name.

## What is ported and bound live

- `TutorialLoginCheck` (login listener, in the scan's `listeners.login` order): nothing once `tutorial:complete`; at
  stage 0 with a total level over 33, a banked item or a carried item, `/save:tutorial:complete`; otherwise a
  2-tick `GameWorld.Pulser` pulse that runs `TutorialStage.load(player, stage, true)`.
- `TutorialStage.load` for **every stage 0 to 71** (at login and not): the login's hooks (the six
  `TutorialEventReceivers` and `TutorialDialogPreserver`), overlay 371 with its config, the progress bar (varp 406 and
  "N% Done" on 371:1), and each stage's steps: locks, the stage-0 teleport (3094,3107) with `hideTabs` and
  `CharacterDesign.open`, the tabs, the flashing tab varbit 3756, the hint icons (on an NPC found with
  `Repository.findNPC`, or at a location), stage 32's 3-tick pulse to 33, the runTask dialogues of stages 0 and 45,
  the weapon and spell book tabs, `restoreTabs` and `sendStageDialog`.
- `sendStageDialog` for every stage (plane 372 or scroll 421 messages, made unclosable; the server name and "he/she"
  read where the original reads them; stage 14's second message without raw shrimps) and
  `TutorialDialogPreserver` (an `object` hook: `CloseHook::object`, never unhooked by its own `process`), which
  sends the stage's message again whenever a dialogue closes.
- `CharacterDesign` (interface 771): `open` (its close event closes only once `char-design:accepted` is set:
  `CloseEvent::DesignAccepted`), every button of `handleButtons` (looks, colours, gender, mouse, the two randomizers,
  confirm) with `getValue`'s wrapping and the artificial player's random head.
- `SkippyNPC.tick` (no base tick runs: `RandomFunction.random(100) < 15` sends its chat) and
  `SkipTutorialDialogue` (the unclosable offer, the options, the skip: `/save:tutorial:stage` 71, `load(71)`, the
  INSTANT teleport to 3141,3089).
- `TutorialMagicTutorDialogue`'s listener (the stage-70 no-op) and the whole `TutorialMagicTutorDialogueFile`
  (stages 67-71; the inauthentic options with `XP_RATES`/`IRONMAN`; the leave: `/save:tutorial:complete`, varbit 3756,
  varp 281, the NORMAL teleport to 3233,3230, the overlay closed, the three containers cleared, the tabs restored, the
  starter pack and 25 coins, the receivers and the preserver unhooked, the default clan (`enable_default_clan`: the
  server name, `JoinClanRequest`) and the welcome).
- Live (`world/live/tutorial.rs`): the login listener (`Live::login_listener`), the pulses (the login's and stage
  32's on `GameWorld.Pulser`, `runTask`'s on the player's pulse manager, run by identity from the world's pulse
  runner: `Live::tutorial_pulse_body`), Skippy's tick (`Live::npc_class_tick`), SkipTutorialDialogue registered when
  the class scan reaches it (`Live::install_ported`), the magic instructor's listener (`install_ported_listeners`),
  CharacterDesignInterface's buttons (the global handlers' `character_design`), the close event of 771
  (`component_objects::DesignAccepted`), the hint icons, appearance, containers, interface manager calls, locks and
  teleports over the live systems.
- The live test `live_world_tutorial_island_start_and_skip` (crates/server/tests/live_world/tutorial.rs): a brand-new
  character starts on the island in the design, accepts it, takes Skippy's skip, leaves with Terrova for Lumbridge
  with the starter pack, and (logged in again with five logs) lights them for 200 firemaking experience, past 175.
- New characters start on the island as shipped: the template's `new_player_location` (3094,3107) is kept by
  `cargo xtask play-world` (docs/play-locally.md); `--lumbridge-start` is the old shortcut.
- Dialogue explorer: `crates/headless/explore/tutorial.toml` (Skippy at stage 0, Terrova at stages 67, 69, 70 and 71;
  5 targets, 7 paths, all ok): `RS09_EXPLORE=tutorial cargo test -p rs09-headless --test dialogue_explorer`.

## Not ported

- **The rest of the tutorial**: `TutorialEventReceivers` (the stage progression on button, interaction, resource,
  use-with, fire and kill events), `TutorialListeners`, `TutorialArea`, `RatTutorialNPC` and the other instructors'
  dialogues (RuneScape guide, survival expert, master chef, quest guide, mining and combat instructors, financial
  advisor, Brother Brace). The live world answers the receivers' hook and unhook with a named skip ("TutorialStage.load's
  TutorialEventReceivers hook ..."): nothing advances a stage, so a player who does not take Skippy's skip stays at
  stage 0. `TutorialStage.load` and `sendStageDialog` are ported for every stage, so those classes can be layered on
  (implement the receivers over `TutorialHost::tutorial_hook`).
- `RulesAndInfo.openFor` and the magic instructor's queued relock (reached only with `RULES_AND_INFO_ENABLED`, shipped
  `false`) are refused by name.
- Differences of the live world: `RandomFunction.random` for Skippy's chat is the live world's random source; a
  player who logs out before a submitted pulse runs drops it (the original would run it on the stale player); the
  `TutorialDialogPreserver` hook is not saved (as in the original: the login re-hooks it).

## The corpus

`oracle/tutorial/generate.py` (`cargo xtask tutorial-oracle`, CI: a `[[check]]` in `oracle/ci.toml`) compiles the classes
in its `SOURCES` unchanged on JDK 11 over the dialogue content kit with the listener kit, with its own stand-ins
(`oracle/tutorial/stand-ins`), `PATCHES` of kit stand-ins (setVarp/setVarbit moved from ContentAPIShared.kt into
ContentAPI.kt, among others) and actions (`oracle/tutorial/ops`: `login`, `pulses`, `stage`, `design`, `designButton`,
`skippyTick`, `preserve`).

**fixtures/tutorial: 6,905 cases** (215 designed, 6,690 failure cases: every recorded call of each designed case's
swept action failing in turn; 685,938 recorded calls). The designed cases cover the login check (complete, total
level 33 and 34, banked and carried items, stage 5 with items, stage 71), `TutorialStage.load` at every stage 0-72
at login and not, the stage 0, 32 and 45 pulses and tasks, the weapon interface, stage 14 with and without shrimps, a
missing guide, a female player, another server name, null settings, the hint slots, the preserver at stages 0, 39,
71 and 99, the character design (open, every look and colour button, genders, wraps, the mouse button, both
randomizers, an artificial player), Skippy's tick draws, the skip (with and without Terrova, "No, thanks", a close
after the skip) and Terrova at stages 12, 67, 69, 70 and 71 (the leave with and without the default clan, with
rules, "not yet", every XP rate and ironman option).

`suite::tutorial::replays_the_original_tutorial` replays it against the module over the kit's recording host
(`kit::replay_extended` with the oracle's actions; `impl TutorialHost for Model` records what the stand-ins record).
Two kit quirks are mirrored there: the kit's `setAttribute` stores "/save:" keys raw (so the skip's progress bar reads
the old stage in the corpus; the live world strips the prefix, as the original does), and every `Component(id)`
construction is recorded after the interface manager read.

## Rules for changes

- Run `suite::tutorial::` (with the corpus replay), `cargo xtask tutorial-oracle --check`, `suite::dialogue_dsl::`
  and `cargo xtask dialogue-dsl-oracle --check` (a change to `CloseHook` or `CloseEvent`), `suite::content_listeners::`
  (a change to oracle/content-kit/listener.rs), the live_world test `live_world_tutorial_island_start_and_skip`
  (`cargo test --release -p rs09-server --test live_world tutorial_island`, a world of its own) and the full
  live_world once for a live change.
- Every stage's steps (`stage::steps`) and messages (`stage::message`) are the original's tables: change them only
  against the corpus. Keep the order of `load` (the login's hooks, overlay and config before the progress bar, the bar
  before the steps) and of the leave (complete, varbit, varp, teleport, overlay, clears, tabs, items, hint, unhooks,
  clan, welcome).
- `TutorialDialogPreserver` is one `object` hook: keep `CloseHook::object` (same by name, not unhooked by `process`).
  The design interface's close event must keep reading `char-design:accepted`.
- Never answer `tutorial_hook`/`tutorial_unhook` with anything but the named skip until the receivers are ported, and
  never set `tutorial:complete` anywhere but the two original paths.
- The live_world harness: the shared world (and the other live test worlds: live_agent, the dialogue explorer,
  live_content_api, live_npc_timers, live_spell_effects, the test-world kit's in-process worlds) boot with the test-only
  `Options::skip_tutorial_login`, which leaves `TutorialLoginCheck` out of the login listeners as if the class scan had
  not reached it: their scenarios' fresh characters (traceone and every save copied from it) predate the port and
  would otherwise start stage 0 (the character design, the tabs hidden) and, with an item, be marked complete.
  `rs09-server` never sets it. A scenario that needs the tutorial boots its own world without it, as
  `live_world_tutorial_island_start_and_skip` does.
