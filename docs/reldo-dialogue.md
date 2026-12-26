# `ReldoDialogue`

The original `ReldoDialogue` (`content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/reldo-dialogue`, `fixtures/reldo-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask reldo-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/reldo-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::varrock::reldo_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.getQuestRepository().getQuest(Quests.THE_KNIGHTS_SWORD)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().getQuest(Quests.SHIELD_OF_ARRAV)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().getQuest(Quests.THE_LOST_TRIBE).getStage(player)`: TODO (a service, a library call, or not a call)
- `AchievementDiary.flagRewarded(player,DiaryType.VARROCK,level)`: TODO (a service, a library call, or not a call)
- `AchievementDiary.grantReplacement(player,DiaryType.VARROCK,level)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().getQuest(Quests.THE_LOST_TRIBE).setStage(player,42)`: TODO (a service, a library call, or not a call)
- `knightSword.getStage(player)`: TODO (a service, a library call, or not a call)
- `shieldArrav.getStage(player)`: TODO (a service, a library call, or not a call)
- `shieldArrav.setStage(player,30)`: TODO (a service, a library call, or not a call)
- `GroundItemManager.create(ShieldofArrav.BOOK,player)`: TODO (a service, a library call, or not a call)
- `shieldArrav.start(player)`: TODO (a service, a library call, or not a call)
- `knightSword.setStage(player,20)`: TODO (a service, a library call, or not a call)
- `AchievementDiary.canClaimLevelRewards(player,DiaryType.VARROCK,level)`: TODO (a service, a library call, or not a call)
- `AchievementDiary.canReplaceReward(player,DiaryType.VARROCK,level)`: TODO (a service, a library call, or not a call)
- `player.getInventory().contains(Items.BROOCH_5008,1) (shared: tutors::Host::inventory_contains)`: TODO (a service, a library call, or not a call)
- `player.getInventory().add(ShieldofArrav.BOOK) (shared: tutors::Host::add_item)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
