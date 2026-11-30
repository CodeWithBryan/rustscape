# The Lumbridge swamp archer (`LumbridgeSwampArcher`)

The original `LumbridgeSwampArcher` (`content/region/misthalin/lumbridge/dialogue/LumbridgeSwampArcher.java`), ported to
`world::content::lumbridge::lumbridge_swamp_archer` and checked against its own JVM corpus (`oracle/lumbridge-swamp-archer`,
`fixtures/lumbridge-swamp-archer`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md. It is one
of the three plain dialogues of the swamp group by the Lost City entrance (archer 649, monk 651, wizard 652;
docs/lumbridge-census.md), ported together. The warrior (650) starts Lost City and is not part of it.

## What is ported

`LumbridgeSwampArcher`, a Java DialoguePlugin for the archer (649): the player's question ("Why are you guys hanging around here?"), the archer's "(ahem)...'Guys'?", the player's two-line apology, the archer's "Well, that's really none of your business." and `end()` on the next Continue (stage 3). Every line is HALF_GUILTY. The button and interface of the
Continue packet are never read; a Continue after `end()` reaches no dialogue. It gives nothing and calls nothing
outside the dialogue library, so it has no `Host` and no live answers of its own, and no dead end.

Its `PORT` is live: the live world registers it with the other ported classes (`Live::install_ported`) and Talk-to on
the archer reaches it through NPCTalkListener. The live_world `swamparcher` scenario
(`crates/server/tests/live_dialogues/swamparcher.toml`) runs the whole conversation to the Continue that closes it.

## The corpus

`cargo xtask lumbridge-swamp-archer-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-swamp-archer`; `cargo test -p rs09-server --test all
suite::content_dialogues::lumbridge::lumbridge_swamp_archer` replays it natively. 192 cases: 17 designed and
175 injected failures; 703 actions, 15,148 recorded calls. The designed cases cover the open and every
Continue to `end()` and one past it, buttons and interfaces the class never reads, an NPC whose id is not the key, a
female player, a close at every stage followed by a Continue, an unregistered key, another, unregistered key (650), an open without
an NPC (the original's ClassCastException) and registration alone. The class makes no call of its own, so every
failure case fails a call of the dialogue core on its path (the open and each Continue are swept).

## Services

None: the scaffold found no call outside the dialogue library.

## Rules for changes

- Preserve the 192 cases. Keep the HALF_GUILTY expressions, the original's line breaks (the live line wrap,
  docs/dialogue-line-wrap.md, reflows only what is wider than the chatbox), the stage left unchanged by `end()` and the
  unread button.

## Not covered

Packet bytes, the real interfaces and definitions; the live scenario proves the binding on one path, not the whole
corpus.
