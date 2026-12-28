# Doric's Quest (`DoricsQuest`, Doric)

A port of the quest-content kit (docs/quest-kit.md). Doric, north of Falador, lets the player use his anvils for six
clay, four copper ore and two iron ore; he pays 180 coins and 1300 Mining experience. This port covers the quest
class and both dialogues that drive its stages. Each part is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DoricsQuest` (`content/region/asgarnia/falador/quest/doricsquest/DoricsQuest.kt`) | `world/content/falador/dorics_quest.rs` | `quests` (docs/quests.md) |
| `DoricDialogue` (284, `content/region/asgarnia/falador/dialogue/DoricDialogue.kt`) with `DoricDoricsQuestDialogue` (`quest/doricsquest/`) | `world/content/falador/doric_dialogue.rs`, `world/live/ported/doric_dialogue.rs` | `doric-dialogue` |

The outside gate is SmithingPlugin's: Doric's anvil (2782) says "Property of Doric the Dwarf." until the quest is
complete (`world::smithing`, already ported; it reads the quest through the framework, so the registered class
answers it).

## What is ported

- `DoricsQuest`: `Quest(DORICS_QUEST, 17, 16, 1, 31, 0, 1, 100)` (varp 31: 0, 1 started, 100 done; no `getConfig`
  override), `newInstance` (itself), `drawJournal` (0; 1 to 99: each material crossed when `inInventory` holds its
  amount; 100; any other stage draws only the base body) and `finish` (the base body, the steel pickaxe's model with
  ContentAPI `sendItemZoomOnInterface` at zoom 230, the four reward lines, 1300 Mining experience, 180 coins with
  `addItemOrDrop`, `doric-angy-count` removed). It is in `live::quests::PORTED`.
- `DoricDialogue`: the greeting at stage 0 with its five topics (the anvils and the whetstone open the quest file;
  the rude topic, shown until `pre-dq:doric-calm`, counts `pre-dq:doric-angy-count` and at 10 starts the `PDC`
  cutscene; the landscape sets `pre-dq:said-hi` to false; what Doric makes, with `GameWorld.settings!!.name`), the
  file opened between 1 and 99, and the greeting from 100 (the Nurmof hello: 5 Mining experience once).
- `DoricDoricsQuestDialogue`: argument 10 and 20 (the anvils' or the whetstone's offer, accepted with `startQuest`
  and a bronze pickaxe when none is held, or declined), argument 30 (the materials: all held, removed with short
  circuits, "You hand the clay, copper, and iron to Doric." and `finishQuest`; or the reminder and where to find
  them); any other argument shows nothing.

Quest calls go through the quest framework (world::live::quests); the dialogue reaches it through
`rune_mysteries::Host::rune_quest`.

## Rules for changes

- Run `cargo xtask quests-oracle --check` and `cargo xtask doric-dialogue-oracle --check` (JDK 11), and `cargo test
  -p rs09-server --test all -- suite::quests:: suite::content_dialogues::falador::doric_dialogue`. Preserve the
  `quests` cases (docs/quests.md) and the 1,732 `doric-dialogue` cases.
- The live binding runs live_world's `dorics_quest` quest scenario (`RS09_LIVE_SCENARIOS=dorics_quest`) and the
  explorer's targets (`RS09_EXPLORE=doric-dialogue`).
- Keep the original's quirks:
  - The dialogue counts `pre-dq:doric-angy-count`; the quest's finish removes `doric-angy-count`, so the count
    survives the quest.
  - The rude topic is an IfTopic that skips the player's line, and the count is compared with 10 before it is
    increased: the eleventh rude reply starts the cutscene.
  - The landscape topic sets `pre-dq:said-hi` to false; Nurmof (not ported) reads it.
  - The materials are removed in order with short circuits: a failed removal leaves the earlier ones removed, says
    nothing and stays at its stage.
- The content kit's `core/game/activity/Cutscene.kt` stand-in records `start()` as "cutscene.start" with the
  subclass's simple name and throws for every other member; it is not `const`, so only corpora that use it list
  it in their provenance.

## Live world

- The quest class is in `live::quests::PORTED`; the dialogue is a kit DialoguePlugin (`PORT` live), registered by
  the class scan.
- Refused by name: `PDC(player).start()` (the cutscene of Doric's lesson in manners, `ported/doric_dialogue.rs`):
  the Kotlin Cutscene utility's `PDC` is not ported, so the eleventh rude reply closes the dialogue with the
  refusal, and `pre-dq:doric-calm` (which the cutscene's end sets) is never set live. The quest is unaffected.

## Not ported

- `PDC`, DoricDialogue's cutscene (above), and `NurmofDialogue` (the Dwarven Mine's pickaxe seller, which reads
  `pre-dq:said-hi`; it does not check the quest). `QuestTabUtils`/`Requirement.kt`'s table entries are the
  framework's.

## The corpora

- `quests` (docs/quests.md): `DoricsQuest`'s journal at every stage band (each material held or not, short
  amounts), its finish (with and without room, both angry counts saved), a second finish, `start`, `setStage`,
  `getConfig`, `toString`, the scan and the requirement checks.
- `doric-dialogue` (`suite::content_dialogues::falador::doric_dialogue`): 1,732 cases (54 designed, 1,678 injected
  failures). Both classes are compiled unchanged with `DoricsQuest.kt` over the dialogue content kit with the quest
  kit overlay; every topic, stage band, angry count and held set is covered.
- What the corpora do not establish: the dialogue interpreter, the reward screen and the quest repository in a
  world. The scenario covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=dorics_quest` (tests/live_quests/dorics_quest.toml), every stage with real actions, from a
fresh character holding the six clay, four copper ore and two iron ore (mining them is Mining's, not the quest's):
1. Doric: the anvils topic, the offer accepted (stage 10, a bronze pickaxe given; the journal crosses every
   material).
2. Doric: the materials given: the reward screen's texts, stage 100, 1 quest point, Mining experience 175 (the 1300
   capped: the character's save has no `tutorial:complete`, as in the original); the journal says "QUEST
   COMPLETE!" and the pack holds the pickaxe and 180 coins.

## Dialogue explorer

`crates/headless/explore/doric-dialogue.toml` gives Doric at stages 0, 10 (nothing held) and 100. With
`RS09_EXPLORE=doric-dialogue`, every target is ok.
