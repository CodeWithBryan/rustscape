# BrotherOmadListener

The original BrotherOmadListener (`content/region/kandarin/ardougne/quest/monksfriend/BrotherOmadNPC.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/brother-omad-dialogue`, `fixtures/brother-omad-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(BROTHER_OMAD_279, NPC, "talk-to")` opening `BrotherOmadDialogue()` with `NPC(279)`, ported as a `FileBody` and registered live (`LISTENER.live`): every quest-stage branch (0 with the quest started and the tab synchronised; 10 with the child's blanket 90 handed over, stage 20; 20 with Cedric asked after, stage 30; 30, 40, 41/42; 50 with the law runes line and the finishing party; 100 the party alone) and `commenceMonkParty`.

## The corpus

`cargo xtask brother-omad-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/brother-omad-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::ardougne::brother_omad_dialogue` replays it
natively. 26 designed cases and 474 failure cases (each service failing in turn): 500.

## Services

`commenceMonkParty` is the module's `brother_omad_dialogue::Host`: `monks_friend_region_npc` (`RegionManager.getNpc`, recorded "getNpc" [tile, id, 6] by the Kandarin quest kit's RegionManager stand-in and answered null) twice, then `monks_friend_party` (`Pulser.submit(Pulse(1))`, recorded "submitPulse" [1] and never run). The party's body (the chats and dances, the quest finished at count 25) is the live world's (world/live/monks_friend.rs), walked by the scenario.

## Not covered

The party pulse's body (above).

## Rules for changes

- Run `suite::content_listeners::ardougne::brother_omad_dialogue` and `cargo xtask brother-omad-dialogue-oracle --check` (JDK 11); preserve the 500 cases.
- The quest's own rules are in docs/monks-friend.md.
