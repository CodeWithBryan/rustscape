# `SigmundDialogue`

The original `SigmundDialogue` (`content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/lumbridge-sigmund-dialogue`, `fixtures/lumbridge-sigmund-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md. The quest it starts, and its rules, are in docs/lost-tribe.md.

## What is ported

The whole class: `open` (the greeting, and "Have you found out what it was?" while The Lost Tribe runs) and every
stage of `handle`. That covers who he is, his advice, the Duke's task, and the start of The Lost Tribe once Goblin
Diplomacy and Rune Mysteries are complete (stage 10, `/save:tlt-witness` = the first of `TLTNPCS`). It is registered
live for NPC 2082 (`PORT.live`). The talk path is the live world's ordinary NPC Talk-to.

## The corpus

`cargo xtask lumbridge-sigmund-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-sigmund-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_sigmund_dialogue`
replays it natively. 1,310 cases: 43 designed (each stage of the quest, the requirements met or not, both menu
choices) and 1,267 injected failures.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `getQuest(THE_LOST_TRIBE).getStage`, `hasStarted`, `isComplete` (The Lost Tribe, Goblin Diplomacy, Rune
  Mysteries) and `start`: these are quest calls through Rune Mysteries' quest service (`QuestCall`, with
  `RepositoryHasStarted` added for this port).
- `player.setAttribute("/save:tlt-witness", ...)`: the shared `content::Services` attribute members.

## Not covered

The live scenario (`lost_tribe`, docs/lost-tribe.md) walks the start, and the dialogue explorer target
`crates/headless/explore/lumbridge-sigmund-dialogue.toml` walks every state. Neither establishes the texts' parity
beyond the corpus.
