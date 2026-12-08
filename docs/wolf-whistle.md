# Wolf Whistle (`WolfWhistle`, Pikkupstix, the training room)

The third port of the quest-content kit (docs/quest-kit.md) and the quest that unlocks Summoning. The quest class
`WolfWhistle` (`content/region/asgarnia/taverley/quest/WolfWhistle.java`, now `world::content::taverley::wolf_whistle`),
the dialogue that drives it and the training room's scenery are ported, each checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `WolfWhistle` | `world/content/taverley/wolf_whistle.rs` | `quests` (docs/quests.md), and run by `pikkupstix-dialogue` |
| `PikkupstixDialogue` (6971) | `world/content/taverley/pikkupstix_dialogue.rs` | `pikkupstix-dialogue` |
| `SummoningTrainingRoom` (the trapdoor, the ladders, the stairs, the dead body) | `world/summoning/training_room.rs` | `summoning` (its room cases, docs/summoning.md) |

The quest is gated through the quest framework: stages 10 to 20 and 50 to 60 are `FluffyCutscene`'s (the giant
wolpertinger upstairs), a `CutscenePlugin` started by `ActivityManager.start`, and the activity and cutscene
frameworks are not installed in `rs09-server --world` (docs/activities.md). Climbing the stairs at those stages is
refused by name; a player reaches stage 20 or 60 only through `::setqueststage`. Every other stage is played live.

## What is ported

- `WolfWhistle`: `Quest(WOLF_WHISTLE, 146, 145, 1)` with no base configs, `newInstance` (itself), `drawJournal` (the
  lines of every stage band drawn from the stage argument, with the held-item lines read through `inInventory`, the
  trapdoor key's line through the "has-key" attribute and stage 60's through the Summoning levels), `finish` (the
  base body, the reward screen's "1 Quest Points", "276 Summoning XP", "Access to the Summoning", "skill.", "275 gold
  charms.", the spirit wolf pouch's model at zoom 230, 276 Summoning experience, 275 gold charms, "searched-body"
  removed, varbit 4280 set, `syncronizeTab` and `openInfoBars`) and `getConfig` (varp 1178: 0 before the quest, 5 during it plus 4096 while the trapdoor is open,
  and on completion 32989 from 0 or 5, 28893 from 4101, otherwise the varp's value). It is in `live::quests::PORTED`.
- `PikkupstixDialogue`: the story and the start (stage 0), the reminder (10), the wolpertinger explained (20, to
  30), the wolf bones taken for the gold charms, pouches, spirit shards and the trapdoor key (30, to 40), the
  obelisk explained, the key given again when it is not in the inventory, the bank or "has-key", the pouch and the
  howl scroll shown (40, to 50), the supplies given again once (50, "taken-summoning-supplies", the key skipped
  while the trapdoor is open), drained or refreshed and the finish (60), and after the quest the topics, the shop
  (`NPC.openShop`), the skillcapes and the cape purchase (99 Summoning, 99,000 coins: the cape, trimmed when more
  than one skill is mastered, and the hood). Items that do not fit are dropped where the player stands
  (`Container.add(item, player)`: `pikkupstix_dialogue::Host::ground_create_player`).
- `SummoningTrainingRoom.handle` and its seven handler keys (docs/summoning.md has the rules): the trapdoor at
  2927, 3444 (object 4039, whose varp 1178 child is 28675 closed or 28676 open) opened with the key at stage 40,
  closed, and climbed down to the obelisk cellar at 2209, 5348; the cellar ladder (28714) back to 2926, 3444; the
  stairs (28572) and the ladder down (28653); the dead body (28586) giving two wolf bones once at stage 30.

Quest calls go through the quest framework (`rune_mysteries::Host::rune_quest` and `quest_value`, any quest), never
the save.

## Refused by name in the live world

- `ActivityManager.start(player, "fluffy cutscene", false)`: the stairs at stages 10 and 50 (with no familiar and,
  at 50, the pouch and scroll held). Logged as `not ported in the live world: ActivityManager.start("fluffy
  cutscene") (FluffyCutscene: the activity framework is not installed)`; nothing else happens.
- `CutscenePlugin.stop(true)` (the ladder down at stage 50 inside the cutscene): unreachable, since only
  `FluffyCutscene.open` sets "in-cutscene".
- `GroundItemManager.create(item, player)` inside `WolfWhistle.finish` (the 275 charms on a full inventory): the
  quest host holds no ground item manager, so a full inventory at the finish is refused by name. Pikkupstix's own
  drops (the supplies, the key, the cape) work.

## Not ported

`FluffyCutscene` and `FluffyDialogue` (the dynamic region, the giant wolpertinger and the spirit wolf's howl), the
activity framework they need, and familiar special moves in combat (the spirit wolf's Howl is not performed: the
familiar classes' `specialMove` bodies are refused, docs/familiars.md).

## The corpora

- `pikkupstix-dialogue` (`cargo xtask pikkupstix-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::taverley::pikkupstix_dialogue`): 2,058 cases, 56 designed and 2,002 injected failures;
  10,413 actions. `PikkupstixDialogue`, `WolfWhistle`, `Quests`, `Quest`, `QuestRepository` and `Requirement.kt`
  compiled unchanged over the dialogue content kit with the quest kit overlay (docs/quest-kit.md lists what the
  overlay gained for it). Every stage band, the bones missing or held, the supplies given or dropped, the key from
  the inventory, the bank or the attribute, the finish with its reward screen, and every after-quest branch.
- `quests` (docs/quests.md): `WolfWhistle`'s journal at every stage band (with the items, the attribute and the
  levels that change it), its finish (the charms fitting or not), its start and every branch of its config.
- `summoning` (docs/summoning.md): 85 training room cases.

## The live scenarios

- `RS09_LIVE_SCENARIOS=wolf_whistle` (tests/live_quests/wolf_whistle.toml): a character with two wolf bones, a spirit
  wolf pouch and a howl scroll hears Pikkupstix's story and starts the quest (stage 10), hears the reminder, then
  from stage 30 (`set`) hands over the bones for the supplies (40), shows the pouch and scroll (50), and from stage
  60 (`set`) hears the rest and finishes with the reward screen and the point; the save keeps stage 100.
- `RS09_LIVE_SCENARIOS=wolf_whistle_shop`: with the quest done, Pikkupstix's "Can I buy some Summoning supplies?"
  opens his shop (620).
- The `summoning` scenario's training room part: the trapdoor locked and the stairs' cutscene refused at stage 10;
  at stage 40 the trapdoor opened with the key, the climb to the obelisk cellar and back, and the trapdoor closed.

Both quest scenarios use the runner's `configs` rows, since WolfWhistle overrides `getConfig`. Logging in sends
varp 1178 natively, so the login-tick comparison counts 61 native quest tab entries.

## Rules for changes

- Run `suite::content_dialogues::taverley::pikkupstix_dialogue`, `cargo xtask pikkupstix-dialogue-oracle --check`,
  `suite::quests::` and `cargo xtask quests-oracle --check`, `suite::summoning::` and `cargo xtask
  summoning-oracle --check` for the training room, and the live_world `wolf_whistle`, `wolf_whistle_shop` and
  `summoning` scenarios. Preserve the 2,058 Pikkupstix cases, the quests corpus's 6,444 and the summoning corpus's
  1,989.
- Keep each stage's call order: the stage set before the supplies are given (30), the key checked in the inventory,
  then the bank, then the attribute (40), the supplies' `taken-summoning-supplies` set before each item (50), and
  `end()` before `finish` (60). The dialogue reads `getStage` again for each test, as the original does.
- `WolfWhistle.getConfig` reads varp 1178 itself; keep its completion values (32989, 28893) and the open bit.
- The cutscene start and stop stay refusals by name until the activity framework is installed; never advance a
  stage in their place.
