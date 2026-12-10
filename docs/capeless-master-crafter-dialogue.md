# The master crafter without a cape (`CapelessMasterCrafterDialogue`)

The original `CapelessMasterCrafterDialogue` (`content/region/asgarnia/dialogue/CapelessMasterCrafterDialogue.kt`),
ported to `world::content::asgarnia::capeless_master_crafter_dialogue` and checked against its own JVM corpus
(`oracle/capeless-master-crafter-dialogue`, `fixtures/capeless-master-crafter-dialogue`). Laid out by
`tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md.

## Rules for changes

- Preserve the 173 cases. The plugin overrides neither `open` nor `getIds` beyond 2732: DialoguePlugin.open runs
  `handle(0, 0)`, and `handle` reads no stage, so every Continue that reaches it says the line again before the
  interpreter's END_DIALOGUE close; keep the FRIENDLY npcl line word for word.

## What is ported

The master crafter of the Crafting Guild (2732): one `npcl(FRIENDLY, ...)` welcome, then `stage = END_DIALOGUE`. It
calls nothing outside the dialogue library. Its `PORT` is live; the live_world `capelessmastercrafter` scenario
(`crates/server/tests/live_dialogues/capelessmastercrafter.toml`) talks to him in the guild, and the explorer's
`crates/headless/explore/capeless-master-crafter-dialogue.toml` walks the one path.

## The corpus

`cargo xtask capeless-master-crafter-dialogue-oracle --check` reproduces the fixture and `cargo test -p rs09-server
--test all suite::content_dialogues::asgarnia::capeless_master_crafter_dialogue` replays it: 173 cases (8 designed,
165 injected failures), 397 actions, 7,184 recorded calls: the line, Continue after the end, another button, a close
mid-way, an unregistered key, an open without an NPC and a world without settings. Every failure fails a call of
the dialogue core (the plugin makes none of its own).

## Not covered

Packet bytes, real interfaces or definitions.
