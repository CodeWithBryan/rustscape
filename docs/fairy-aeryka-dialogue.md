# `FairyAerykaDialogue`

The original `FairyAerykaDialogue` (`content/minigame/puropuro/FairyAerykaDialogue.java`), ported to
`world::content::minigame::fairy_aeryka_dialogue` and checked against its own JVM corpus
(`oracle/fairy-aeryka-dialogue`, `fixtures/fairy-aeryka-dialogue`). The recipe is docs/content-porting.md.

## Rules for changes

- Run `cargo xtask fairy-aeryka-dialogue-oracle --check` (Python, JDK 11), `cargo test -p rs09-server --test all --
  suite::content_dialogues::minigame::fairy_aeryka_dialogue suite::content_registry::`, the live_world scenario
  `fairyaeryka` and the explorer target `fairy-aeryka-dialogue`. Preserve the 304 cases.
- Keep: `open` overrides the base without reading its arguments, so the plugin's `npc` is null and every `npc(...)`
  line is spoken by `getIds()[0]` (6072); a button the menu (stage 6) does not list keeps the stage.

## What is ported

Fairy Aeryka (6072, by the crop circle in Zanaris): "It's still here.", the crop circle talk, and the menu "What's in
Puro-Puro?", "So what are these implings then?", "I've heard I may find dragon equipment in Puro-Puro?" and "No,
bye!", each to its `end()`. The class is not in the class scan: PuroPuroPlugin's `newInstance` defines it
(`ClassScanner.definePlugin`), so `DEFINED_BY` names PuroPuroPlugin and the live world registers it when the scan
reaches that class. Talk-to opens it on the NPC.

## The corpus

304 cases: 15 designed (the greeting, each page, the four options to their end, a button the menu does not list,
Continue on the options, an unregistered key, an open without an NPC argument, a close mid-way) and 289 failure
cases, every one failing a call of the dialogue library under it (the dialogue calls nothing else).

## Services

None: the dialogue calls nothing outside the dialogue library.

## Not covered

The live binding has no corpus; the live_world scenario `fairyaeryka` plays the first option to its end and the
explorer walks every branch.
