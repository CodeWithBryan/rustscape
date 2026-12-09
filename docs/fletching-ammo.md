# Bolts, darts, crossbow limbs, gem bolt tips and the mithril grapple (`world::fletching_ammo`)

Scope: the pinned `content/global/skill/fletching/bolts`, `darts`,
`crossbow`, `gem` and `grapple` packages with the `Feathers` object they
read.

| original | here |
|---|---|
| `BoltCraftInfo` (9 constants), `DartCraftInfo` (7), `UnfinishedCrossbowCraftInfo` (7), `GemBoltsCraftInfo` (11) and their lookups | `BOLTS`, `DARTS`, `CROSSBOWS`, `GEMS`, `for_gem`, `for_tip`, `untipped_ids` |
| the seven `onUseWith` lambdas of `BoltListeners`, `DartListeners`, `LimbingListener`, `GemBoltListeners` and `GrappleListeners`, up to their handler or script | `use_with` over a `Listener` |
| the five handlers' `create` and `getAll` | `create`, `get_all` over a `Craft` |
| `BoltCraftScript`, `DartCraftScript`, `LimbingScript`, `AttachGemTipToBoltScript`, `CutGemsIntoBoltTipsScript` (its start and its two loops) and the two grapple scripts | `script` over a `Script` |

The bodies are functions over `fletching_ammo::Host`; every call the
original makes outside these classes is a required method with no default.
The `SkillDialogueHandler`s are `dialogue_dsl::skill`'s (`ONE_OPTION` for
limbs and gem cutting, `MAKE_SET_ONE_OPTION` for bolts, darts and gem
tips).

The Zogre Flesh Eaters fletching listeners
(`content/region/kandarin/feldip/quest/zogreflesheaters/ZogreFletchingListeners.kt`)
are `world::fletching_zogre`:

| original | here |
|---|---|
| `BrutalArrows` (7 constants), `nailItemArray`, `nailItemMap` | `BRUTAL_ARROWS`, `nail_ids`, `for_nail` |
| the `onEquip(COMP_OGRE_BOW_4827)` lambda | `equip` |
| the `onUseWith(ITEM, nailItemArray, FLIGHTED_OGRE_ARROW_2865)` lambda, up to `sendSkillDialogue` | `use_with` |
| its `getMaxAmount`, the dialogue's `create` and `calculateMaxAmount`, `process` | `max_amount`, `create`, `get_all`, `process` |
| `runTask(player, 2, repeatTimes, ::process)`'s pulse | `Task::pulse` |

## Evidence, and what it does not show

- `fixtures/fletching/oracle.jsonl` (2,916 cases, about 17,900 operations;
  1,160 of the cases are this module's) is recorded from the unmodified
  Kotlin sources compiled with Kotlin 1.8.20/JDK 11
  (`oracle/fletching/generate.py`, `cargo xtask fletching-oracle`), and
  `cargo test -p rs09-server --test all suite::fletching::` replays every case over this
  module and compares each result and each recorded call in order.
- What the corpus does not establish (see `scope` in
  `fixtures/fletching/provenance.json`): everything docs/fletching-assembly.md
  lists, and when or in what order ScriptProcessor runs the two loops
  `CutGemsIntoBoltTipsScript` queues. The driver runs the script a case
  names at the stage the case names; the shared "finished" flag between the
  two loops is exercised only in the orders the cases declare.
- The ZogreFletchingListeners cases (323 of the corpus, appended after
  the others, so the earlier case ids are unchanged; the registrations
  case gained its EQUIP and ITEM rows): the equip gate at stages 0 to 100
  and an unregistered id, each nail at stages 0, 6, 7 and 8 and at levels
  below, at and above its own, both orders of the pair, eight stock pairs
  with four amounts and every pulse until the task ends, the dialogue's
  index 1 (an index failure), pulses before and between tasks and a stock
  that ran out under a task. The driver runs `onEquip`'s handler by its
  id (InteractionListeners' lookup, not EquipHandler) and a task's pulse
  body by its place in the running order (not the pulse manager): when a
  pulse runs is not established.
- `cargo test -p rs09-server --lib fletching_ammo`: one table check written
  from the same sources.
- The live world's `gather` scenario (`fletchbolt`) makes one set of ten
  bronze bolts through the make-sets dialogue (582), is refused a set of
  bronze darts with the Tourist Trap dialogue, is refused oak limbs on a
  wooden stock, attaches bronze limbs through the one-option dialogue
  (309), cuts an opal into twelve bolt tips and asks for ten sets of opal
  bolts, which stop after the first when the bronze bolts run out. No live
  check reaches a made dart, the grapple, broad bolts, a level or space
  refusal, "Make X"/"Make All", or more than one gem in a cutting loop.

## Kept behaviour worth knowing

- Brutal arrows: a pulse makes `min(6, stock)`, even 0 (two removals of 0
  succeed, "You make 0 brutal arrows." and the full experience), and the
  task runs `min(amount, stock / 6 + 1)` pulses; the equip gate needs stage
  8 and the arrows stage 7, checked before the level.

- A set is the smaller of the two stacks, at most ten; the check before
  the removal only asks for one of each item.
- Broad bolts ask the slayer unlock before the level; darts ask the level
  before the quest.
- The bolt script's message has no full stop ("You fletch 10 bolts"); the
  gem tip script's has.
- The limbing lambda answers the wrong limbs with a message; its handler's
  `getAll` counts stocks only.
- A chisel on a gem without a constant answers true and opens nothing.
- Cutting gives 12 tips, 6 for a pearl and 24 for pearls and onyx. The
  cutting loop stops on its amount by the script's stage, and tells the
  animation loop to stop through the flag they share.
- The grapple lambdas check level 59 with a message, not a dialogue, and
  queue their script without a handler.

## Live world

`world/live/items/fletching_ammo.rs` registers the seven listeners at boot
for each of the five classes in the scan, over the same host as the logs
(`items/fletching.rs`). `isBroadsUnlocked()` reads the
player's slayer flags (`world::slayer`, docs/slayer.md): broad bolts are
refused with the original's dialogue until the reward flag is set (the
rewards interface that sets it is not ported, so only a save that holds
the flag unlocks them). The Tourist
Trap stage is the one the save holds (quest index 123); nothing in this
world advances it, so darts are refused unless a save already holds stage
100. The binding has no JVM corpus.

`world/live/items/fletching_zogre.rs` registers ZogreFletchingListeners'
onEquip and onUseWith at boot when the class is in the scan. The quest
stage is `quests::api::get_quest_stage` over the live repository (the
stage the save holds for Zogre Flesh Eaters, index 40); the level is the
static Fletching level; the dialogue is `dialogue_dsl::skill`'s ONE_OPTION
handler over the product (amount 5) and `runTask` is a `Pulse(2)` on the
player's pulse manager. live_world `gather`'s `fletchzogre` is refused the
comp ogre bow at stage 7 and makes six bronze brutal arrows with "Make 1".
No live check reaches the bow at stage 8, a level refusal, more than one
pulse or the "0 brutal arrows" pulse.
