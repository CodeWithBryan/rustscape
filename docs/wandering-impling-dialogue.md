# `WanderingImplingDialogue`

The original `WanderingImplingDialogue` (`content/minigame/puropuro/WanderingImplingDialogue.java`), ported to
`world::content::minigame::wandering_impling_dialogue` and checked against its own JVM corpus
(`oracle/wandering-impling-dialogue`, `fixtures/wandering-impling-dialogue`). The recipe is docs/content-porting.md.

## Rules for changes

- Run `cargo xtask wandering-impling-dialogue-oracle --check` (Python, JDK 11), `cargo test -p rs09-server --test all
  -- suite::content_dialogues::minigame::wandering_impling_dialogue suite::content_registry::`, the live_world
  scenario `wanderingimpling` and the explorer target `wandering-impling-dialogue`. Preserve the 429 cases.
- Keep: `open` reads no argument (the `npc` field stays null, so `getIds()[0]`, 6073, speaks every NPC line); every
  button is a Continue.

## What is ported

The wandering impling (6073, in Zanaris by the crop circle and in Puro-Puro): the player's "Hello. So, what is this
place?" and nine pages, then `end()`. PuroPuroPlugin's `newInstance` defines the class (`DEFINED_BY`), so the live
world registers it when the class scan reaches PuroPuroPlugin.

## The corpus

429 cases: 15 designed (the opening, each page, the end and a Continue after it, another button, an unregistered
key, an open without an NPC argument, a close mid-way) and 414 failure cases, each failing a call of the dialogue
library (the dialogue calls nothing else).

## Services

None.

## Not covered

The live binding has no corpus; live_world's `wanderingimpling` checks the first pages and the explorer walks the
one path to its end.
