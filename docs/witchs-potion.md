# Witch's Potion (`WitchsPotion`, Hetty, the cauldron)

A port of the quest-content kit (docs/quest-kit.md). Hetty, in Rimmington, makes a potion from an onion, a rat's
tail, a piece of burnt meat and an eye of newt; drinking from her cauldron gives 325 Magic experience. This port
covers the quest class, both dialogues that drive its stages and the cauldron's listener. Each part is checked
against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `WitchsPotion` (`content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotion.kt`) | `world/content/rimmington/witchs_potion.rs` | `quests` (docs/quests.md) |
| `HettyDialogue` (307, `content/region/asgarnia/rimmington/dialogue/`) with `HettyWitchsPotionDialogue` (`quest/witchpotion/`) | `world/content/rimmington/hetty_dialogue.rs` | `hetty-dialogue` |
| `WitchsPotionListener` (`quest/witchpotion/WitchsPotionListeners.kt`) | `world/content/rimmington/witchs_potion_listener.rs` | `witchs-potion-listener` |

The rat's tail is RatNPC's drop while the quest is started: `world::npc_classes` (docs/npc-classes.md), already
ported and installed.

## What is ported

- `WitchsPotion`: `Quest(WITCHS_POTION, 31, 30, 1, 67, 0, 1, 3)` (varp 67: 0, 1 started, 3 done; no `getConfig`
  override), `newInstance` (itself), `drawJournal` (0; 1 to 39: each ingredient crossed when `inInventory` holds it;
  40 to 99; 100; any other stage draws only the base body) and `finish` (the base body, the eye of newt's model with
  ContentAPI `sendItemZoomOnInterface` at its default zoom 230, the two reward lines, 325 Magic experience). It is in
  `live::quests::PORTED`.
- `HettyDialogue`: the greeting at stage 0 with both topics (the quest: the offer, declined, accepted, or the magic
  question and its three answers with "The witch sighs." and "The witch smiles mysteriously."; the witch hunter),
  the file opened straight away between 1 and 99 with the stage as its argument, and the greeting from 100.
- `HettyWitchsPotionDialogue`: stage 0 (the ingredients named, `startQuest` then `setQuestStage(20)`), stage 20 (all
  four held or not; the ingredients removed and `setQuestStage(40)`), stage 40 (the reminder); any other argument
  shows nothing.
- `WitchsPotionListener`: "drink from" on the cauldron (2024): at stage 40 the message and `finishQuest`, otherwise
  the refusal; always true.

Quest calls go through the quest framework (world::live::quests); the dialogues and the listener reach it through
`rune_mysteries::Host::rune_quest`.

## Rules for changes

- Run `cargo xtask quests-oracle --check`, `cargo xtask hetty-dialogue-oracle --check` and `cargo xtask
  witchs-potion-listener-oracle --check` (JDK 11), and `cargo test -p rs09-server --test all -- suite::quests::
  suite::content_dialogues::rimmington::hetty_dialogue suite::content_listeners::rimmington::witchs_potion_listener`.
  Preserve the `quests` cases (docs/quests.md), the 1,033 `hetty-dialogue` cases and the 163 `witchs-potion-listener`
  cases.
- The live binding runs live_world's `witchs_potion` quest scenario (`RS09_LIVE_SCENARIOS=witchs_potion`) and the
  explorer's targets (`RS09_EXPLORE=hetty-dialogue`).
- Keep the original's quirks:
  - HettyDialogue opens the file with the quest's stage, so a stage between 1 and 99 other than 20 and 40 (none is
    set by the quest) opens a file that shows nothing: the conversation stays open with no dialogue.
  - The file removes the four ingredients in order with short circuits: a failed removal leaves the earlier ones
    removed, says nothing and stays at its stage.
  - The journal's stage-40 lines say "Hetty told me." with a full stop; the stage-0 line says "who in her house".
  - `sendItemZoomOnInterface` is ContentAPI's (zoom 230), not the PacketDispatch call other quests make.
- The content kit's `ContentAPIItemZoom.kt` stand-in (the original text of ContentAPI `sendItemZoomOnInterface`) is a
  file of its own so that only a corpus whose code calls it lists it in its provenance; keep it so.

## Live world

- The quest class is in `live::quests::PORTED`; the dialogue is a kit DialoguePlugin (`PORT` live) and the listener
  a kit listener (`LISTENER` live), both registered by the class scan.
- Nothing is refused by name.

## Not ported

- Nothing of the quest's own classes. `QuestTabUtils`/`Requirement.kt`'s table entries are the framework's;
  `RatNPC`, `ZombieRatNPC` and `RatTutorialNPC` (which name the quest for the tail) are the NPC classes' port.

## The corpora

- `quests` (docs/quests.md): `WitchsPotion`'s journal at every stage band (each ingredient held or not), its finish
  (with and without room), a second finish, `start`, `setStage`, `getConfig`, `toString`, the scan and the
  requirement checks.
- `hetty-dialogue` (`suite::content_dialogues::rimmington::hetty_dialogue`): 1,033 cases (42 designed, 991 injected
  failures). Both classes are compiled unchanged with `WitchsPotion.kt` over the dialogue content kit with the quest
  kit overlay; every topic, stage band and held set is covered.
- `witchs-potion-listener` (`suite::content_listeners::rimmington::witchs_potion_listener`): 163 cases (15 designed,
  148 injected failures) over the listener kit with the quest kit overlay: the drink at stage 40 (the finish's reward
  screen, the eye of newt, the experience) and at other stages.
- What the corpora do not establish: the option dispatch and the walk to the cauldron, the dialogue interpreter, the
  rat's combat and drop, and the quest repository in a world. The scenario covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=witchs_potion` (tests/live_quests/witchs_potion.toml), every stage with real actions, from a
fresh character with an onion, a piece of burnt meat and an eye of newt:
1. Hetty: the quest topic, the offer accepted (stage 20; the journal shows the three ingredients held and the rat's
   tail needed).
2. A rat (2682) outside her house killed; its tail taken (the journal crosses it).
3. Hetty: the ingredients given (stage 40).
4. The cauldron's "Drink from": the message, the reward screen's texts (already open: the scenario's press-less
   `reward` step), stage 100, 1 quest point, Magic experience 175 (the 325 capped: the character's save has no
   `tutorial:complete`, as in the original); the journal says "QUEST COMPLETE!" and the pack is empty.

## Dialogue explorer

`crates/headless/explore/hetty-dialogue.toml` gives Hetty at stages 0, 20 (nothing held) and 100. With
`RS09_EXPLORE=hetty-dialogue`, every target is ok.
