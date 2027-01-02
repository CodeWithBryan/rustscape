# `RoavarDialogue`

The original `RoavarDialogue` (`content/region/morytania/canifis/dialogue/RoavarDialogue.kt`), Roavar (1042), the
bartender of The Hair Of The Dog in Canifis, ported to `world::content::canifis::roavar_dialogue` and checked against
its own JVM corpus (`oracle/roavar-dialogue`, `fixtures/roavar-dialogue`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md.

## What is ported

The whole class: the greeting, the four topics (beer, gossip, Creature of Fenkenstrain's food topic, nothing), the
Moonlight Mead for 5 coins (the options, the coins check, the mead given or dropped, the message without the coins),
the gossip and "nothing" replies, and the unreachable silver sickle stages (30, 31, 42) as written. The food topic is
an `IfTopic` shown only at Creature of Fenkenstrain's stage 2 (`getQuest(...).getStage(player) == 2`) that opens
`RoavarDialogueFile(1)`, ported in world::content::morytania::fenkenstrain_files (docs/creature-of-fenkenstrain.md):
the pickled brain for 50 coins.

Live, the plugin is registered by the content registry (`PORT.live`) and opened by Talk-to on Roavar; the
`creature_of_fenkenstrain` live scenario buys the brain through it.

## Rules for changes

- Run `cargo test -p rs09-server --test all suite::content_dialogues::canifis::roavar_dialogue` and `cargo xtask
  roavar-dialogue-oracle --check`; keep the 3,341 cases.
- The file it opens is fenkenstrain-files': a change there runs that corpus too
  (`suite::content_listeners::dialogue_files`).

## The corpus

`cargo xtask roavar-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the class
with RoavarDialogueFile and CreatureOfFenkenstrain unchanged over the dialogue content kit with the quest kit overlay
and reproduces `fixtures/roavar-dialogue`; `cargo test -p rs09-server --test all
suite::content_dialogues::canifis::roavar_dialogue` replays it natively. 3,341 cases (206 designed, 3,135 failure
cases): every topic at quest stages 0, 2, 3 and 100 and unregistered, the beer with 5, 40, 4 and no coins (removed or
not), declined, with a full inventory, the food topic's file with 50, 120 and 49 coins (removed or not), not hungry
and a full inventory, closes mid-way, opening with an id or nothing, unlisted buttons and failure sweeps.

## Services

- `getQuest(Quests.CREATURE_OF_FENKENSTRAIN).getStage(player)`: Rune Mysteries' shared quest service
  (`QuestCall::Stage`).
- `inInventory`, `removeItem`, `addItemOrDrop`, `sendMessage`, `freeSlots`, `sendDialogue`: the shared ContentAPI
  services (`content::Services`). It has no `Host` of its own.

## Not covered

Stages 30 and 42 (the silver sickle) have no way in: they are ported as written but no case walks them. Packet bytes
and real interfaces are not in the corpus.
