# GunnjornDialogue

The original GunnjornDialogue (`content/region/fremennik/barbarianoutpost/dialogue/GunnjornDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/gunnjorn-dialogue`, `fixtures/gunnjorn-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(GUNNJORN_607, NPC, "talk-to")` opening `GunnjornDialogueFile` (a `DialogueLabeller`): the Horror from the Deep menu at stage 1 and above without the lighthouse key (the key given and varbit 38 set, or the no-space line), the standard menu otherwise (the course, the wall after the log balance, the rewards line, goodbye). Registered live (`PORT.live`).

## The corpus

`cargo xtask gunnjorn-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/gunnjorn-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::barbarianoutpost::gunnjorn_dialogue` replays it natively. 28 designed cases (both menus, every option, the key with and without a free slot) and 644 failure cases: 672.

## Services

`getQuestStage` (the quest service), `inInventory`, `freeSlots`, `addItem` and `setVarbit` (the content API).

## Not covered

The lap counter the original leaves as a todo ("Your lap count is only 0") is kept as written.

## Rules for changes

- Run `suite::content_listeners::barbarianoutpost::gunnjorn_dialogue` and `cargo xtask gunnjorn-dialogue-oracle --check` (JDK 11); preserve the 672 cases.
- The quest's own rules are in docs/horror-from-the-deep.md.
