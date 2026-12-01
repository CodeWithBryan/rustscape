# Barfy Bill (`BarfyBill`)

The original `BarfyBill` (`content/region/misthalin/lumbridge/dialogue/BarfyBill.java`), ported to
`world::content::lumbridge::barfy_bill` and checked against its own JVM corpus (`oracle/barfy-bill`,
`fixtures/barfy-bill`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md. A
plain port of the Lumbridge wave (docs/lumbridge-census.md): it added its own files and one line in
`world/content/lumbridge/mod.rs`.

## What is ported

`BarfyBill`, a Java DialoguePlugin for Ex Sea Captain Barfy Bill (3331, by the River Lum near the Lumbridge canoe
station): `getIds`, `newInstance`, `open` (`npc = (NPC) args[0]`, the player's "Hello there.", stage 0) and
`handle`: his answer, the options "Who are you?" and "Can you teach me about Canoeing?", the canoe lesson (stages 24,
26, 27), his story (1000 to 1009, 69) and the second options "Yes" (560, into the lesson) and "No" (the end). Its lines
use DialoguePlugin's `npc(String...)` (FRIENDLY, his id is below 8591) and `player(String...)` (a null expression); the
options are `interpreter.sendOptions("Select an Option", ...)`. It calls nothing outside the dialogue library and
gives nothing.

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-To (the cache's spelling; NPCTalkListener's
`DialogueInterpreter.open(3331, npc)`) opens it. The live_world `barfybill` scenario
(`crates/server/tests/live_dialogues/barfybill.toml`) talks to him over the protocol through the canoe lesson to the
Continue that closes it. The lesson's first line is wider than the chatbox, so the line wrap
(docs/dialogue-line-wrap.md) sends it reflowed; the corpus holds the original's lines.

## The corpus

`cargo xtask barfy-bill-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source
unchanged over the dialogue content kit and reproduces `fixtures/barfy-bill`; `cargo test -p rs09-server --test all
suite::content_dialogues::lumbridge::barfy_bill` replays it natively. 587 cases: 27 designed and 560 injected
failures; 5,863 actions, 177,116 recorded calls. The designed cases: the greeting, his answer and the first options;
the canoe lesson line by line to its end and a Continue after it; the story line by line to the second options; "Yes"
into the lesson to its end and past it; "No" and a Continue after it; buttons outside both option sets' range and a
button that is no option; an unregistered key; an open without an NPC (`args[0]` is not an NPC: the original's
ClassCastException, after which a Continue still answers from stage 0); a close mid-way; registration alone. Barfy
Bill makes no call of its own outside the dialogue library, so all 560 failures fail calls of the dialogue core on
his path.

## Rules for changes

- Preserve the 587 cases. Keep `open` speaking as the player, stage 0 written after the line; buttons 1 and 2 only at
  stages 2 and 504 (another button sends nothing and keeps the stage); stage 560 repeating the lesson's first line
  and going to 24; stage 27 and "No" ending the dialogue.

## Not covered

Packet bytes, real interfaces or definitions (the corpus), and anything but the canoe branch live.
