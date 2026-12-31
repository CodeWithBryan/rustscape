# Imp Catcher (`ImpCatcher`, Wizard Mizgog)

A port of the quest-content kit (docs/quest-kit.md). Wizard Mizgog, on the Wizards' Tower's top floor, wants back the
four magical beads (black, red, white and yellow) that Grayzag's imps stole; the reward is 1 quest point, 875 Magic
experience and an amulet of accuracy. The quest class and the one dialogue that drives it are ported, each checked
against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `ImpCatcher` (`content/region/misthalin/wiztower/quest/ImpCatcher.java`) | `world/content/wiztower/imp_catcher.rs` | `quests` (docs/quests.md), and run by `wizard-mizgog-dialogue` |
| `WizardTowerPlugin.WizardMizgogDialogue` (706, `content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java`) | `world/content/wiztower/wizard_mizgog_dialogue.rs`, live `world/live/imp_catcher.rs` | `wizard-mizgog-dialogue` (1,286) |

## What is ported

- `ImpCatcher`: `Quest(IMP_CATCHER, 21, 20, 1, 160, 0, 1, 2)` (varp 160: 0, 1 started, 2 done; no `getConfig`
  override), `newInstance` (itself), `drawJournal` (by `getStage(player)`: 0 sends three PacketDispatch strings; 10
  lists the beads, all four held through `Container.containItems` or each crossed out when held; any other stage the
  completed lines) and `finish` (the base body, `unlock`, "The Wizard hands you an amulet.", the reward lines, the
  amulet's model at zoom 230, 875 Magic experience, Mizgog's table at (3102, 3163, 2) read through
  `RegionManager.getObject` and, unless it is 16170, replaced by 16170 for 80 ticks, a missing scenery failing at
  `getId`; then the amulet added or dropped where the player stands). It is in `live::quests::PORTED`.
- `WizardMizgogDialogue`: stage 0 (the three demands; "Give me a quest please." tells the story and offers the
  quest: "I'll try" starts it with `quest.start` and `syncronizeTab`, the other answer declines; the other two
  demands end after his retort), stage 10 (no bead, some, or all four: the beads removed with `remove(Item...)`'s
  original body, `lock(7)`, Mizgog facing his table with animation 4285 and a `Pulse(3, player)` that runs
  `quest.finish` and `syncronizeTab`) and stage 100 (his two answers). Any other stage opens with nothing said.
- `quests::Host` gained `scenery_at` (RegionManager.getObject's id) and `scenery_replace` (SceneryBuilder.replace with
  restore ticks). Live, the quest host reads the scene only when its caller holds it (`QuestHost::run_in_world`,
  used by the dialogues' quest calls, `rune_mysteries::Host::rune_quest`); a call without it refuses
  `scenery_at` by name. The replace waits in `Inner::quest_scenery` for `Live::replace_quest_scenery`, run as the
  quest call returns (and as each tick starts), through the listener host's `replace_scenery` (its restore pulse).
- The finishing pulse is kept by `world/live/imp_catcher.rs` (`ImpWorld`) with its player and tick, run once three
  ticks after submission after the world runner's pulses, and dropped when the player logs out.

## Not ported

- The rest of WizardTowerPlugin (its option handlers, WizardtowerWizardNPC, WizardTowerDialogue and Grayzag's
  dialogue) is not part of this port; Sedridor's and Aubury's dialogues are Rune Mysteries' (docs/rune-mysteries.md).
- The beads come from the imps' drop tables (world::drop_tables), not from this port; the scenario carries them.

## The corpora

- `wizard-mizgog-dialogue` (`cargo xtask wizard-mizgog-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::wiztower::wizard_mizgog_dialogue`): 1,286 cases, 47 designed and 1,239 injected failures.
  WizardTowerPlugin, ImpCatcher and RuneMysteries with the quest framework compiled unchanged over the dialogue
  content kit with this port's overlay (oracle/wizard-mizgog-dialogue/stand-ins: the quest kit's overlay copied, a
  Scenery with `transform(id)`, SceneryBuilder's three-argument `replace` and a recorded `Player.unlock`): every
  demand and answer, the start, each bead missing or held, the hand-in and the pulse run (the table replaced, kept or
  missing; the amulet added or dropped; the reward closed), the two answers after the quest, a stage without a branch
  and the quest unregistered.
- `quests` (docs/quests.md): `ImpCatcher`'s journal at every stage band (each bead held), its finish (the table
  replaced, kept or missing, the amulet dropped) and the scan.
- What the corpora do not establish: packet bytes, real interfaces or definitions, the scene's table, a live session.
  The explorer file `wizard-mizgog-dialogue` walks the dialogue live.

## The live scenario

`RS09_LIVE_SCENARIOS=imp_catcher` (tests/live_quests/imp_catcher.toml): a character carrying the four beads asks
Mizgog for a quest, accepts it (stage 10), reads the journal (all four beads held), hands the beads over and the
pulse finishes the quest (the reward screen's texts, stage 100, 1 quest point, the Magic experience, the amulet held),
then hears his answer about spells. The save keeps stage 100 and the points.

## Rules for changes

- Run `suite::quests::` and `cargo xtask quests-oracle --check`, `suite::content_dialogues::wiztower::wizard_mizgog_dialogue`
  and `cargo xtask wizard-mizgog-dialogue-oracle --check` (JDK 11), the explorer (`RS09_EXPLORE=wizard-mizgog-dialogue`)
  and the live_world `imp_catcher` scenario. Preserve the 1,286 cases.
- Keep the call orders: the dialogue's `end()` before the removal; the four removals, then `update`, then the lock,
  the face, the animation and the pulse; finish's `unlock` after the base body, the table after the experience and
  the amulet last.
- The overlay is a copy of the quest kit's: update it when the quest kit's overlay changes.
- The table replace never runs inside the quest call: it is queued in `Inner::quest_scenery`.
