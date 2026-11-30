# Seth Groats (`SethGroatsDialogue`)

The original `SethGroatsDialogue` (`content/region/misthalin/lumbridge/dialogue/SethGroatsDialogue.java`), ported to
`world::content::lumbridge::seth_groats_dialogue` and checked against its own JVM corpus (`oracle/seth-groats-dialogue`,
`fixtures/seth-groats-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

`SethGroatsDialogue`, a Java DialoguePlugin for Seth Groats (452, at the farm north of Lumbridge): `getIds`,
`newInstance`, `open` (`npc = (NPC) args[0]`, "M'arnin'... going to milk me cowsies!" HALF_GUILTY, stage 0) and
`handle`, which ends the dialogue on any Continue (neither the stage nor the button is read). It calls nothing outside
the dialogue library.

Its `PORT` is live. The live_world `sethgroats` scenario (`crates/server/tests/live_dialogues/sethgroats.toml`) talks
to Seth over the protocol and ends the dialogue with a Continue.

## The corpus

`cargo xtask seth-groats-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/seth-groats-dialogue`; `cargo test -p
rs09-server --test all suite::content_dialogues::lumbridge::seth_groats_dialogue` replays it natively. 116 cases: 9
designed and 107 injected failures; 335 actions, 5,790 recorded calls. The designed cases: the line; the end and a
Continue after it; another button and interface; talking again; an unregistered key; an open without an NPC; a close
mid-way; registration alone. All 107 failures fail calls of the dialogue core on Seth's path (he makes none of his
own).

## Rules for changes

- Preserve the 116 cases. Keep `handle` ending the dialogue whatever the stage and button.

## Not covered

Packet bytes, real interfaces or definitions (the corpus).
