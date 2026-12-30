# Waterfall Quest (`WaterfallQuest`, its dialogues and listeners)

The original Waterfall Quest (`content/region/kandarin/quest/waterfall`): the quest class, Almera's, Hadley's and
Golrie's dialogues, Hudon's file, the listeners that carry the quest (`WaterfallListeners`) and the Book on Baxtorian
(`BaxtorianBook`). Playable end to end in the live world: `tests/live_quests/waterfall_quest.toml` and
`waterfall_quest_cave.toml` walk every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `WaterfallQuest.kt` | `world::content::kandarin::waterfall_quest` | the quests corpus (`oracle/quests`, the "waterfall" group) |
| `AlmeraDialogue.kt` | `world::content::kandarin::almera_dialogue` (docs/almera-dialogue.md) | `almera-dialogue` |
| `HadleyDialogue.kt` | `world::content::kandarin::hadley_dialogue` (docs/hadley-dialogue.md) | `hadley-dialogue` |
| `GolrieDialogue.kt` | `world::content::kandarin::golrie_dialogue` (docs/golrie-dialogue.md) | `golrie-dialogue` |
| `HudonDialogueFile.kt` | `world::content::kandarin::hudon_dialogue_file` (docs/hudon-dialogue-file.md) | `hudon-dialogue-file` |
| `WaterfallListeners.kt`, `BaxtorianBook.kt`, Golrie's queued scripts | `world/live/waterfall_quest.rs` | the live scenarios |

The quest class: the journal (every stage's lines, the struck-through ones, the item and location reads: the player's
tile through the new `quests::Host::location`, `getLocation`), `finish` (the reward scroll, the diamond's zoom, the
experience and the items), `setStage` (the base, then `updateVarps`) and `updateVarps` (varp 65 to the stage over ten).
The quests corpus covers it in its "waterfall" group.

## The live binding

`world/live/waterfall_quest.rs` installs every WaterfallListeners registration (Hudon's talk-to with its message and
HudonDialogueFile; the raft; swimming; the rope on the rock and its crossing; the dead tree climbed or roped; the
barrel; the tourist centre's stairs and bookcases; the gnome cave's crate and gate with the key and Golrie's door
labels; Glarial's tombstone read and its pebble with the stricter-than-Entrana frisk; the tomb's chest and coffin; the
waterfall ledge's door, the cave's exit, crate and doors with the key; the rune pedestals' bitmask attribute
`waterfall:runes-placed`; the statue with the amulet; the chalice's take and the urn, finishing the quest) and both
destination overrides (Hudon's island; the rocks' "swim to" and "use"), BaxtorianBook's read and the two scripts
GolrieDialogueFile's `afterClose` bodies queue (`golrie_dialogue::Host`). Each `queueScript` is a `Queued::Waterfall`
script with the original's delay, strength, stages, messages, ids and check order. Named deviations:

- `removeScenery(Scenery(ROPE_1998, loc, 10, 0))` removes the rope the world holds at that tile; a player who logs out
  mid-crossing has the ropes, the river tile and the rock's form cleared at once (`waterfall_quest_logout`), where the
  original leaves them in the world.
- The Book on Baxtorian opens on its first page set (BookInterface's `openBook` page 0 and `pageSetup` with
  pagination, over `world::books::page_setup`) and sets stage 30 from 20; the page-turning buttons (BookInterface's
  component listener and the stored `::display` callback) are not ported, and `storeBookInHouse` answers false.
- `forceMove` at the end of the rope crossing is the force movement library's run in the direction of the larger delta
  with animation 819 (ContentAPI's defaults).

## Refused by name in the live world

`MithrilSeedsListener` (planting the reward's mithril seeds): the listener answers the refusal and the seeds stay
held (docs/live-world.md, "Dead ends").

## The live scenarios

`waterfall_quest` walks the start (Almera), the raft, Hudon (20), the rope crossing, the tree, the flooded ledge, Hadley's
tour, the archives' book read (30), the gnome cave's key, the gate (Golrie's door talk, then the key), Golrie's junk
search and pebble, and Glarial's tomb (amulet and urn). `waterfall_quest_cave` starts at stage 30 with the amulet, the
urn and the runes (which the tombstone's frisk forbids in the first file): the ledge's door, the cave's key and doors,
the eighteen runes on the six pedestals, the statue, the chalice and the reward (100, one quest point).

## Rules for changes

- Run `suite::quests::`, `suite::content_listeners::kandarin::` and `suite::content_listeners::dialogue_files`, and the
  oracles `quests`, `almera-dialogue`, `hadley-dialogue`, `golrie-dialogue` and `hudon-dialogue-file` with `--check`
  (JDK 11). Preserve the 509, 828, 1,055 and 429 cases.
- A change to `world/live/waterfall_quest.rs` (no corpus) runs the live_world `waterfall_quest` and
  `waterfall_quest_cave` scenarios and keeps the original's messages, ids and check order.
- `oracle/kandarin-quests-kit` is shared by the Kandarin quest ports of its docstring: a change to its stand-ins
  regenerates every corpus built over it.
- Run the dialogue explorer on the three listener ports:
  `RS09_EXPLORE=almera-dialogue,hadley-dialogue,golrie-dialogue cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`.
