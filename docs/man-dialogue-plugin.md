# `ManDialoguePlugin`

The original `ManDialoguePlugin` (`content/global/dialogue/ManDialoguePlugin.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/man-dialogue-plugin`, `fixtures/man-dialogue-plugin`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask man-dialogue-plugin-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/man-dialogue-plugin`; `cargo test -p rs09-server --test all suite::content_dialogues::global::man_dialogue_plugin`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `args.length`: TODO (a service, a library call, or not a call)
- `player.getAttribute("",0)`: TODO (a service, a library call, or not a call)
- `player.setAttribute("",5)`: TODO (a service, a library call, or not a call)
- `player.setAttribute`: TODO (a service, a library call, or not a call)
- `player.getInventory().remove(CIDER) (shared: tutors::Host::inventory_remove)`: TODO (a service, a library call, or not a call)
- `player.getAchievementDiaryManager().getDiary(DiaryType.SEERS_VILLAGE).isComplete(0,6) (shared: content::Services::diary_is_complete)`: TODO (a service, a library call, or not a call)
- `player.getAchievementDiaryManager().getDiary(DiaryType.SEERS_VILLAGE).updateTask(player,0,6,true) (shared: content::Services::diary_update_task)`: TODO (a service, a library call, or not a call)
- `RandomFunction.random(0,5) (shared: content::random_between / content::random_below (RANDOM.nextInt))`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
