# JossikLighthouseDialogue

The original JossikLighthouseDialogue (`content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/jossik-lighthouse-dialogue`, `fixtures/jossik-lighthouse-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(JOSSIK_1335, NPC, "talk-to")` opening `JossikLighthouseDialogueFile`: in combat or in the fight (`dagFight`) "You are too busy to talk to Jossik."; stage 5 his story ending in `DagannothCutscene(player).start()`, after the Dagannoth (`/save:hftd:babyDag`) the mother's `DagannothBossCutscene`, and stage 100's thanks. Registered live; the cutscenes and the fights are the live binding's (`world/live/horror_from_the_deep.rs`, docs/horror-from-the-deep.md).

## The corpus

`cargo xtask jossik-lighthouse-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/jossik-lighthouse-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::lighthouse::jossik_lighthouse_dialogue` replays it natively. 30 designed cases (every stage, in combat, in the fight, both cutscene starts) and 634 failure cases: 664.

## Services

`Player.inCombat` (Host `jossik_in_combat`: the live combat state), the two cutscenes' `start` (Host `dagannoth_cutscene`, recorded by the kit's stand-ins), `getAttribute`, `sendMessage` and the quest stage.

## Not covered

The cutscenes themselves run only live (the scenario `horror_from_the_deep` walks both).

## Rules for changes

- Run `suite::content_listeners::lighthouse::jossik_lighthouse_dialogue` and `cargo xtask jossik-lighthouse-dialogue-oracle --check` (JDK 11); preserve the 664 cases.
- The quest's own rules are in docs/horror-from-the-deep.md.
