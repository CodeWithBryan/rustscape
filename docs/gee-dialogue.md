# Gee (`GeeDialogue`)

The original `GeeDialogue` (`content/region/misthalin/lumbridge/dialogue/GeeDialogue.java`), ported to
`world::content::lumbridge::gee_dialogue` and checked against its own JVM corpus (`oracle/gee-dialogue`,
`fixtures/gee-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md. It
is one of the two proof ports of the per-port layout (docs/lumbridge-census.md): it added its own files and one line
in `world/content/lumbridge/mod.rs`, and edited no other shared file.

## What is ported

`GeeDialogue`, a Java DialoguePlugin for Gee (2237, who wanders north-east of Lumbridge castle): `getIds`,
`newInstance`, `open` (`npc = (NPC) args[0]`, the greeting, stage 0) and `handle`: the three options ("What's up?",
"Are there any quests I can do here?", "Can I buy your stick?"), each exchange to its `end()`, the stick's two-line
FURIOUS answer. It calls nothing outside the dialogue library and gives nothing.

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-to (NPCTalkListener's
`DialogueInterpreter.open(2237, npc)`) opens it. The live_world `gee` scenario (`crates/server/tests/live_dialogues/gee.toml`)
talks to Gee over the protocol through the whole stick exchange. Its first FURIOUS line is wider than the chatbox, so
the line wrap (docs/dialogue-line-wrap.md) sends it reflowed as two lines; the corpus holds the original's lines.

## The corpus

`cargo xtask gee-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source
unchanged over the dialogue content kit and reproduces `fixtures/gee-dialogue`; `cargo test -p rs09-server --test all
suite::content_dialogues::lumbridge::gee_dialogue` replays it natively. 396 cases: 19 designed and 377 injected failures; 2,015
actions, 46,155 recorded calls. The designed cases: the greeting; the options; each branch line by line to its end and
a Continue after it; a button outside the options' range and one that is no option; an unregistered key; an open
without an NPC; a close mid-way; registration alone. Gee makes no call of its own outside the dialogue library, so
all 377 failures fail calls of the dialogue core on Gee's path.

## Rules for changes

- Preserve the 396 cases. Keep `open`'s stage 0 written after the greeting, options 1 to 3 only (another button sends
  nothing and keeps stage 1), and stages 13, 21 and 36 ending the dialogue.

## Not covered

Packet bytes, real interfaces or definitions (the corpus), and anything but the stick branch live.
