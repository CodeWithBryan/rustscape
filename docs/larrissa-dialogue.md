# LarrissaDialogue

The original LarrissaDialogue (`content/region/fremennik/lighthouse/dialogue/LarrissaDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/larrissa-dialogue`, `fixtures/larrissa-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(LARRISSA_1336, LARRISSA_1337, NPC, "talk-to")` opening `LarrissaDialogueFile` (a `DialogueLabeller`), ported over `dialogue_dsl::labeller` and registered live (`PORT.live`). Every stage label: the start (stage 0 to 1, with the cousin and bridge menus), stage 1's four branches on the key and bridge varbits (38, 36, 37; to stage 2 when all are set), stage 2 outside and past the doorway (varbit 39; to stage 3), the lamp (3), the lamp fixed (4), the fight (5) and the thanks (100). Larrissa outside is 1336, inside the quest's lighthouse 1337.

## The corpus

`cargo xtask larrissa-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/larrissa-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::lighthouse::larrissa_dialogue` replays it natively. 41 designed cases (every stage and varbit combination, every option of the start's menus) and 790 failure cases (each service failing in turn): 831.

## Services

`getQuestStage`/`setQuestStage` through the quest service (the `HorrorFromTheDeep` port, docs/horror-from-the-deep.md); `getVarbit` (`quests::Host::api_get_varbit` in the quest host, the canonical variable store live).

## Not covered

The live doorway's teleport between the two Larrissas is the live binding's (docs/horror-from-the-deep.md); the corpus sets the varbits directly.

## Rules for changes

- Run `suite::content_listeners::lighthouse::larrissa_dialogue` and `cargo xtask larrissa-dialogue-oracle --check` (JDK 11); preserve the 831 cases.
- The stage numbers are the quest's (HorrorFromTheDeep's `updateVarps` writes varbit 34 from them).
- The quest's own rules are in docs/horror-from-the-deep.md.
