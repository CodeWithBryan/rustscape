# Wolf Whistle (`WolfWhistle`, Pikkupstix, the training room)

The third port of the quest-content kit (docs/quest-kit.md) and the quest that unlocks Summoning. The quest class
`WolfWhistle` (`content/region/asgarnia/taverley/quest/WolfWhistle.java`, now `world::content::taverley::wolf_whistle`),
the dialogue that drives it and the training room's scenery are ported, each checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `WolfWhistle` | `world/content/taverley/wolf_whistle.rs` | `quests` (docs/quests.md), and run by `pikkupstix-dialogue` |
| `PikkupstixDialogue` (6971) | `world/content/taverley/pikkupstix_dialogue.rs` | `pikkupstix-dialogue` |
| `SummoningTrainingRoom` (the trapdoor, the ladders, the stairs, the dead body) | `world/summoning/training_room.rs` | `summoning` (its room cases, docs/summoning.md) |
| `SummoningTrainingRoom.FluffyCutscene` and its `FluffyDialogue` (392932) | `world/summoning/fluffy.rs`, bound in `world/live/activities.rs` | `fluffy-cutscene` |

Stages 10 to 20 and 50 to 60 are `FluffyCutscene`'s (the giant wolpertinger upstairs), a `CutscenePlugin` started
by `ActivityManager.start` when the stairs are climbed. The activity framework is installed in `rs09-server --world`
for it (docs/activities.md), so the whole quest is played live, start to finish, with no `::setqueststage`.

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

## FluffyCutscene in the live world

- The stairs (28572) at stage 10, or at 50 with the pouch and scroll held and no familiar, run
  `ActivityManager.start(player, "fluffy cutscene", false)`: a new instance copies region 11573
  (`DynamicRegion.create`, its NPCs copied), the fade's StartPulse moves the player to `base.transform(46, 50, 1)`
  and `open()` opens FluffyDialogue with the cutscene, sets "wolf-dial" and "in-cutscene" (the cutscene object) and
  locks the player. FluffyDialogue creates the wolpertinger (6990), moves the camera and runs its six pulses on the
  world pulser (`world/live/activities.rs`, `Live::activity_pulse_body`).
- Stage 10 ends with `end()`, the cutscene's `stop(true)` and stage 20; stage 50's dialogue lifts the lock at
  its stage 5, sets "in-cutscene" again at -5 and closes. `SummonFamiliarPlugin` then summons the spirit wolf (an
  unfinished quest may summon while "in-cutscene" is set); the wolf keeps the cutscene (`SpiritWolfNPC.cutscene`,
  kept per familiar NPC in `ActivityWorld::wolves`): it spawns at `base.transform(44, 52, 1)` facing
  `base.transform(42, 53, 1)`, does not follow and `call()` answers true. Its Howl on 6990 runs the "wolf-dial"
  dialogue's `handle(0, 0)` (any other NPC: "You can't do this right now."); the dialogue takes one howl scroll,
  plays the wolpertinger's death, and at its end dismisses the wolf, sets stage 60 and stops the cutscene.
- `GroundItemManager.create(item, player)` inside `WolfWhistle.finish` (the 275 charms on a full inventory) is
  still refused by name: the quest host holds no ground item manager. Pikkupstix's own drops work.

## Not ported

The familiar special moves in combat are docs/familiars.md's and docs/summoning.md's; the Kotlin `Cutscene`
utility's services stay refused (docs/activities.md), and FluffyCutscene uses none of them.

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
- `fluffy-cutscene` (`cargo xtask fluffy-cutscene-oracle --check`, replayed by `suite::fluffy_cutscene::`): 232
  cases, 4,594 operations. `SummoningTrainingRoom.java` compiled unchanged with `Pulse.java`, `Plugin.java` and
  `Initializable.java` over recording adapters (oracle/fluffy-cutscene/adapters): FluffyCutscene's `newInstance`,
  `configure`, `register`, `open`, `end`, spawn and start locations; FluffyDialogue's `open` (no argument, another
  object, the cutscene), every stage of both quest stages, the six pulses tick by tick with the checked nodes, the
  howl scroll held or not, the familiar present or not, and nulls and failures injected along the way.

## The live scenarios

- `RS09_LIVE_SCENARIOS=wolf_whistle` (tests/live_quests/wolf_whistle.toml): a character with two wolf bones, a spirit
  wolf pouch and a howl scroll hears Pikkupstix's story and starts the quest (stage 10), hears the reminder, then
  from stage 30 (`set`) hands over the bones for the supplies (40), shows the pouch and scroll (50), and from stage
  60 (`set`) hears the rest and finishes with the reward screen and the point; the save keeps stage 100.
- `RS09_LIVE_SCENARIOS=wolfwhistleplay` (tests/live_world/wolf_whistle.rs): a fresh character plays the quest start
  to finish with no `::setqueststage`: the story (10), the stairs' first cutscene through every FluffyDialogue line
  (20), Pikkupstix (30), the dead body's wolf bones at 2853, 3473, the supplies and key (40), the trapdoor, two
  spirit wolf pouches infused and ten howl scrolls made at the cellar obelisk (28716), the pouch and scroll shown
  (50), the second cutscene with the wolf summoned and its Howl on the wolpertinger (one scroll taken, 60), and the
  finish; the save keeps stage 100.
- `RS09_LIVE_SCENARIOS=wolf_whistle_shop`: with the quest done, Pikkupstix's "Can I buy some Summoning supplies?"
  opens his shop (620).
- The `summoning` scenario's training room part: the trapdoor locked at stage 10;
  at stage 40 the trapdoor opened with the key, the climb to the obelisk cellar and back, and the trapdoor closed.

Both quest scenarios use the runner's `configs` rows, since WolfWhistle overrides `getConfig`. Logging in sends
varp 1178 natively, so the login-tick comparison counts 61 native quest tab entries.

## Rules for changes

- Run `suite::content_dialogues::taverley::pikkupstix_dialogue`, `cargo xtask pikkupstix-dialogue-oracle --check`,
  `suite::quests::` and `cargo xtask quests-oracle --check`, `suite::summoning::` and `cargo xtask
  summoning-oracle --check` for the training room, and the live_world `wolf_whistle`, `wolf_whistle_shop`,
  `wolfwhistleplay` and `summoning` scenarios. Preserve the 2,058 Pikkupstix cases, the quests corpus's 107,302 and the summoning corpus's
  1,989.
- Keep each stage's call order: the stage set before the supplies are given (30), the key checked in the inventory,
  then the bank, then the attribute (40), the supplies' `taken-summoning-supplies` set before each item (50), and
  `end()` before `finish` (60). The dialogue reads `getStage` again for each test, as the original does.
- `WolfWhistle.getConfig` reads varp 1178 itself; keep its completion values (32989, 28893) and the open bit.
- FluffyCutscene and FluffyDialogue: run `suite::fluffy_cutscene::`, `cargo xtask fluffy-cutscene-oracle --check`
  (preserve the 232 cases and 4,594 operations), `suite::activities::`, `suite::familiars::` and the live_world
  `wolfwhistleplay` scenario. Keep FluffyDialogue's `close()` as the plugin's (the interpreter keeps the dialogue),
  `quest` assigned only once `open` gets past the cast of `args[0]` (`handle` fails as a null `quest` before),
  the pulses' checked nodes (`player, fluffy` and `player, fluffy, wolf`), and the Howl taking no scroll itself.
