# Grand Exchange Tutor (`GrandExchangeTutor`)

The original `GrandExchangeTutor` (`content/region/misthalin/varrock/dialogue/GrandExchangeTutor.java`), ported to
`world::content::varrock::grand_exchange_tutor` and checked against its own JVM corpus (`oracle/grand-exchange-tutor`,
`fixtures/grand-exchange-tutor`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

`GrandExchangeTutor`, a Java DialoguePlugin for the Grand Exchange Tutor (6521, south of the Grand Exchange):
`getIds`, `newInstance`, `open` (`npc = (NPC) args[0]`, "How can I help?", stage 0) and `handle`: the three options
(the second reads "Where can I found out more info?", the player then says "Where can I find more info?"), the
four-step explanation (`getRed()`, `<col=8A0808>`, before each step; two of its lines with a null
FacialExpression; step 4 ends with the server's name, `GameWorld.getSettings().getName()`), the pointer to Brugsen
Bursen and "Fair enough.", each to its `end()`. It gives nothing.

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-to opens it.

## The corpus

`cargo xtask grand-exchange-tutor-oracle --check` reproduces `fixtures/grand-exchange-tutor`; `cargo test -p
rs09-server --test all suite::content_dialogues::varrock::grand_exchange_tutor` replays it natively. 892 cases: 34
designed and 858 injected failures; 6,837 actions, 207,885 recorded calls. The designed cases: the open, the
options, the explanation line by line to its end and a Continue after it, step 4 with another server name, each
other branch to its end, no settings (the dialogue core fails in the open, so step 4's own NullPointerException is
reached only by the failure sweep of its read), a button outside the options and button 1, `open` without an NPC,
with no arguments, null and a string, an unregistered key, closes, registration alone. Of the 858 failures, 2 fail
the content's own `GameWorld.settings` read; the rest fail calls of the dialogue core.

## Services

`GameWorld.getSettings().getName()` is the shared `content::Services::settings_name` (a null settings is a
NullPointerException); `getRed()` is the class's own constant. No `Host` of its own.

## Live

The live_world `getutor` scenario (`crates/server/tests/live_dialogues/getutor.toml`) walks the whole explanation;
its long lines arrive reflowed by the line wrap (docs/dialogue-line-wrap.md), so its steps expect their first words.
The explorer target is `crates/headless/explore/grand-exchange-tutor.toml`.

## Rules for changes

- Preserve the 892 cases. Read the server's name before step 4's line is sent; keep stages 15, 18 and 19 with a null
  FacialExpression and stage 20 going to 31.

## Not covered

Packet bytes, real interfaces or definitions (the corpus).
