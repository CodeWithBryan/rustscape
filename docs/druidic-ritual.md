# Druidic Ritual (`DruidicRitual`, Kaqemeex, Sanfew, the Cauldron of Thunder)

The fourth port of the quest-content kit (docs/quest-kit.md) and the quest that unlocks Herblore: HerbCleanListener
and the Herblore pulses refuse a player who has not completed it ("You must have completed the Druidic Ritual quest
before you can use Herblore.", docs/herblore.md). The quest class, the two dialogues that drive it and the cauldron
the meats are dipped in are ported, each checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DruidicRitual` (`content/region/asgarnia/taverley/quest/DruidicRitual.kt`) | `world/content/taverley/druidic_ritual.rs` | `quests` (docs/quests.md), and run by `kaqemeex-dialogue` |
| `KaqemeexDialogue` (455) | `world/content/taverley/kaqemeex_dialogue.rs` | `kaqemeex-dialogue` |
| `SanfewDialogue` (454) | `world/content/taverley/sanfew_dialogue.rs` | `sanfew-dialogue` |
| `CauldronOfThunderListener` (`content/global/handlers/item/withobject/`, scenery 2142) | `world/content/taverley/cauldron_of_thunder_listener.rs` | `cauldron-of-thunder-listener` |

## What is ported

- `DruidicRitual`: `Quest(DRUIDIC_RITUAL, 48, 47, 4, 80, 0, 3, 4)` (varp 80: 0, 3 started, 4 done; no `getConfig`
  override), `newInstance` (itself), `drawJournal` (the base body, then each stage band's lines; the last line
  `"the !!Heblore skill??."` is drawn without advancing the line counter, as the original's `line(...)` call does),
  `finish` (the base body, "You have completed the Druidic Ritual Quest!" at 277:4, the clean guam's model at zoom
  230, the reward lines "4 Quest Points", "250 Herblore XP", "Access to Herblore skill", `rewardXP(HERBLORE, 250)`
  and `closeChatbox`) and `questCloseEvent` (`queueScript(player, 1, SOFT)`: the lesson script, which creates
  Kaqemeex at the player's location, opens his dialogue with `(npc, true)` and stops). It is in
  `live::quests::PORTED`.
- `KaqemeexDialogue`: the greeting and the three topics (not started), the quest offered, declined or accepted
  (start: stage 10), the reminder (10), the finish (99: `end()` then `finish`), the lesson (opened with a second
  argument: stages 1000 to 1014), and after the quest the topics and, at Herblore 99, the skillcape
  (`Skillcape.isMaster`, `Skillcape.purchase`).
- `SanfewDialogue`: nothing to say (0), the four meats explained (10, stage 20), "not yet" (20 without the four
  enchanted meats) and the hand-in (20 with them: `containItems(522, 523, 524, 525)`, `remove` of the four,
  stage 99, `syncronizeTab`); "lad" or "lass" from the appearance.
- `CauldronOfThunderListener`: one use-with registration of the raw beef, rat meat, bear meat and chicken (2132,
  2134, 2136, 2138) on scenery 2142: `removeItem(player, used)` (false when refused, nothing else), animation 833,
  the enchanted meat (522 to 525) added, "You dip the <name lowercased> in the cauldron."; true.

Quest calls go through the quest framework (`rune_mysteries::Host::rune_quest` and `quest_value`), never the save.
The quest's close-event script goes through `quests::Host::queue_script` (docs/quests.md).

## Refused by name in the live world

Nothing of these dialogues: Kaqemeex's `Skillcape.purchase(player, HERBLORE)` is world::skillcapes' (docs/skillcapes.md).

## Not ported

The rest of Taverley Dungeon's content is out of scope. `TaverlyDungeonPlugin` and `ArmourSuitNPC` (the
suits-of-armour gate 2143/2144) are ported in world::region_access (docs/region-access.md), but in this cache the gate
in front of the cauldron is 31841/31844 with suits 32292, which DoorManagingPlugin opens as an ordinary double door
(both leaves, no autowalk); 2143/2144 and the suit scenery 818 are not in the map, so in the original too no suit
comes to life there.

## The corpora

- `kaqemeex-dialogue` (`cargo xtask kaqemeex-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::taverley::kaqemeex_dialogue`): 595 cases, 35 designed and 560 injected failures; 2,743
  actions. `KaqemeexDialogue` with `DruidicRitual`, `Quests`, `Quest`, `QuestRepository` and `Requirement.kt`
  compiled unchanged over the dialogue content kit with the quest kit overlay: every topic, the offer declined and
  accepted, each stage's branch, the quest unregistered, the finish with its reward screen, the lesson's thirteen
  pages, and the skillcape (the price, `Skillcape.purchase` answering true or false, declined).
- `sanfew-dialogue` (`suite::content_dialogues::taverley::sanfew_dialogue`): 571 cases, 23 designed and 548 injected
  failures; 2,144 actions. Every stage, each of the four meats missing, the hand-in, and the male and female forms.
- `cauldron-of-thunder-listener` (`suite::content_listeners::taverley::cauldron_of_thunder_listener`): 32 cases, 10
  designed and 22 injected failures; 62 actions. The registration, each meat dipped, the removal refused, a meat
  the listener does not know, another scenery, two dips in a row, and firing before registration.
- `quests` (docs/quests.md): `DruidicRitual`'s journal at every stage band, its finish and its close event (the
  script queued, then run).

## The live scenario

`RS09_LIVE_SCENARIOS=druidic_ritual` (tests/live_quests/druidic_ritual.toml): a character carrying the four raw
meats and a grimy guam asks Kaqemeex for a quest and accepts it (stage 10, the journal names Sanfew), hears from
Sanfew about the meats (20), is told "not yet", goes to the Taverley dungeon ladder (`goto` to its top only), climbs
down it (20987, `scenery`), walks to the gate in front of the cauldron, opens it (31841: the open leaf 31842 is
added), walks through and dips each meat (`use`: the message and the inventory after each), hands the enchanted meats to Sanfew (99, the four
removed), and Kaqemeex finishes the quest (the reward screen's texts, stage 100, 4 quest points, the Herblore
experience). Closing the reward screen runs the close event: Kaqemeex appears beside the player and his lesson is
read to its end. Then the grimy guam is cleaned (`click`: "You clean the dirt from the guam leaf.", the clean guam
held), which the gather scenario's herb part shows refused without the quest. The save keeps stage 100 and the
points. The Herblore experience the skill packet shows is 175: traceone's save has not finished the tutorial,
which caps experience there (the Cook's Assistant scenario shows the same).

## Rules for changes

- Run `suite::content_dialogues::taverley::kaqemeex_dialogue` and `sanfew_dialogue`,
  `suite::content_listeners::taverley::cauldron_of_thunder_listener`, `cargo xtask kaqemeex-dialogue-oracle --check`,
  `sanfew-dialogue-oracle --check` and `cauldron-of-thunder-listener-oracle --check`, `suite::quests::` and `cargo
  xtask quests-oracle --check`, the explorer (`RS09_EXPLORE=kaqemeex-dialogue,sanfew-dialogue`) and the live_world
  `druidic_ritual` scenario. Preserve the 595, 571 and 32 cases and the quests corpus's 102,230.
- Keep the call orders: Kaqemeex's `isComplete` before the two `getStage` reads, `end()` before `finish`; finish's
  experience before `closeChatbox`; Sanfew's four `Item`s built before any is removed, then `update`, the stage,
  then `syncronizeTab`; the cauldron's removal before the animation, the item and the message.
- Keep the journal's last line drawn without advancing the counter, and "Heblore" as the original spells it.
- The close event's script is queued, never run inside the quest call; the lesson opens Kaqemeex's dialogue with a
  second argument (stage 1000).
- The scenario walks from the dungeon ladder through the 31841/31844 gate; never teleport it past the gate again.
  The gate is DoorManagingPlugin's (docs/live-world-doors.md), not TaverlyDungeonPlugin's: no suit comes to life.
