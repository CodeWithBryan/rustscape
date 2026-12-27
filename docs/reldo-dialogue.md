# `ReldoDialogue`

The original `ReldoDialogue` (`content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/reldo-dialogue`, `fixtures/reldo-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md. It was ported for The Lost Tribe, and its rules are in docs/lost-tribe.md.

## What is ported

The whole class (Reldo, 2660 and 2661), registered by ShieldofArrav's `newInstance` (`content::DEFINED_BY`) and live
(`PORT.live`). It covers:

- Shield of Arrav's start (`start`), its stage 10 (the book's whereabouts) and stage 20 (Baraeck, `setStage(30)`).
- The Knight's Sword's Imcando dwarves at its stage 10 (`setStage(20)`).
- The Lost Tribe's brooch at stage 40 with the brooch held (`setStage(42)`).
- The Varrock Achievement Diary's level 1 reward.
- His small talk.

## The corpus

`cargo xtask reldo-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/reldo-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::varrock::reldo_dialogue`
replays it natively. There are 788 cases: 158 designed and 630 injected failures. The corpus has its own overlay,
which is the quest kit's plus AchievementDiary's statics (`DiaryType.VARROCK`), ShieldofArrav's plugin stand-ins and
the five-argument `sendItemZoomOnInterface`.

## Services

- The quest calls (The Knight's Sword, Shield of Arrav, The Lost Tribe: `getStage`, `setStage`, `start`) go through
  Rune Mysteries' quest service.
- `AchievementDiary.canClaimLevelRewards`, `canReplaceReward`, `flagRewarded`, `grantReplacement`: the port's
  `Host::reldo_varrock_diary`. Live, they refuse by name (diary rewards are not ported), and the dead-end rule
  closes the dialogue (`world/live/ported/reldo_dialogue.rs`).
- `GroundItemManager.create(ShieldofArrav.BOOK, player)`: the shared ground-item service.
- `player.getInventory().contains(BROOCH_5008)` and `add(ShieldofArrav.BOOK)`: the shared `tutors::Host` members.

## Not covered

The diary option refuses live. The live scenario (`lost_tribe`) walks only The Lost Tribe's branch, and the
explorer target `crates/headless/explore/reldo-dialogue.toml` walks the rest.
