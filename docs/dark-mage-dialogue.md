# `DarkMageDialogue`

The original `DarkMageDialogue` (`content/global/skill/runecrafting/abyss/DarkMageDialogue.java`), ported to
`world::content::global::dark_mage_dialogue` and checked against its own JVM corpus (`oracle/dark-mage-dialogue`,
`fixtures/dark-mage-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md. The abyss itself (AbyssPlugin, which defines this class) is docs/runecrafting.md.

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::content_dialogues::global::dark_mage_dialogue` and
  `cargo xtask dark-mage-dialogue-oracle --check` (JDK 11). Preserve the 200 cases.
- Keep `open`'s two shapes: `open(npc)` (Talk-to) says "Hello there."; `open(npc, anything)` (AbyssPlugin's
  "repair-pouches", `args.length >= 2`) repairs at once and jumps to the end stage (30).
- `pouchManager.repair()` is the only outside call; live it runs `world::runecrafting::pouch::repair` over every
  persisted pouch. Never answer it with a fixed value.

## What is ported

`DarkMageDialogue` (the Dark mage, 2262, at the centre of the abyss): `open` (the NPC from `args[0]`; the repair
shortcut with a second argument, its two answers from `repair()`'s result) and every stage of `handle`: "Quiet!", the
four options, "Why not?" (10 to 13), "What are you doing here?" (20 to 24), "Can you repair my pouches?" (50, 51:
`repair()` is called and its answer ignored, "There, I've repaired them all.") and "Ok, Sorry". AbyssPlugin's
`defineListeners` defines the class (`DEFINED_BY`), so it registers live when the class scan reaches AbyssPlugin.

## The corpus

`cargo xtask dark-mage-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib 1.4.28) compiles the
source unchanged over the dialogue content kit with its overlay (`oracle/dark-mage-dialogue/stand-ins`: the kit's
Player with a `pouchManager` field; the kit's `PouchManager` stand-in records `pouchManager.repair` and answers the
case's `pouchRepair`) and reproduces `fixtures/dark-mage-dialogue`. 200 cases: 8 designed and 192 injected failures;
905 actions, 22,151 recorded calls. The designed cases: each talk branch to its end, the repair asked in the talk and
through `open(npc, true)` with a pouch repaired and with none, and a close mid-way.

## Services

- `player.pouchManager.repair()`: `Host::player_pouch_manager_repair` (live: `Live::pouch_repair_all`,
  `world/live/items/runecrafting.rs`, the player's persisted pouches taken out of the profile for the call).

## Not covered

The repair's effect on the pouches is world::runecrafting's corpus (`repair` of every pouch), not this one. No
live_world scenario talks to the Dark mage; `crates/headless/explore/dark-mage-dialogue.toml` explores the talk.
