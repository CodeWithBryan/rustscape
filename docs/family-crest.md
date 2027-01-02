# Family Crest (`FamilyCrest`, its dialogues and its interactions)

The original Family Crest (`content/region/misthalin/varrock/quest/familycrest`): the quest class, Dimintheis',
Caleb's, Avan's, Boot's and Johnathon's dialogues, the Al Kharid gem trader's (GemTraderDialogue), the
"perfect-jewelry" dialogue, SwapGauntletsHelper, the crest combining, perfect gold smelting and perfect jewelry
use-with handlers, Johnathon's antipoison, the Witchaven levers and doors, Chronozon's cave zone and ChronozonNPC.
Dimintheis starts it (stages 1 to 10); Caleb takes five fish for his piece (11, 12), the Al Kharid gem trader's lead
(13) goes to Avan (14), Boot names the Witchaven dungeon (15), Avan takes a perfect gold ruby ring and necklace for
his piece (16), Johnathon is cured with an antipoison (17, 18) and names Chronozon (19), killed by the four blasts
(20), the three pieces are combined and returned (100; the family gauntlets). Playable in the live world:
`tests/live_quests/family_crest.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `FamilyCrest.kt` | `world::content::varrock::family_crest` | the quests corpus (`oracle/quests`, the "crest" group) |
| `DimintheisDialogue.kt` | `varrock::dimintheis_dialogue` | `dimintheis-dialogue` |
| `CalebDialogue.kt`, `SwapGauntletsHelper.kt` | `varrock::caleb_dialogue`, `varrock::fc` | `caleb-dialogue` |
| `AvanDialogue.kt`, `SwapGauntletsHelper.kt` | `varrock::avan_dialogue`, `varrock::fc` | `avan-dialogue` |
| `BootDialogue.kt` | `varrock::boot_dialogue` | `boot-dialogue` |
| `JohnathonDialogue.kt`, `SwapGauntletsHelper.kt` | `varrock::johnathon_dialogue`, `varrock::fc` | `johnathon-dialogue` |
| `GemTraderDialogue.kt` (content/region/desert/alkharid/dialogue) | `alkharid::gem_trader_dialogue` | `gem-trader-dialogue` |
| `PerfectJewelryHandler.kt` | `varrock::perfect_jewelry_handler` | `perfect-jewelry-handler` |
| `CrestCombiningInteration.kt`, `PerfectGoldSmeltingHandler.kt`, `PerfectJewelryOnUseHandler.kt`, `JohnathonAntiPoisonInteraction.kt`, `WitchavenLeverInteraction.kt`, `ChronozonCaveZone.kt`, `ChronozonNPC.kt` | `world/live/family_crest.rs` | the live scenario |

The quest class: the journal (before the start the four skill requirements crossed by level; each stage's lines;
from stage 20 the gauntlets' line; stage 100's lines and QUEST COMPLETE) and `finish` (the gauntlets' model, four
reward lines, the gauntlets added, with the original's error log when the inventory is full, and the
`/save:family-crest:gauntlets` attribute set to 778). The attribute's integer is the quests::Host service
`api_set_attribute_int` (the ContentAPI `setAttribute` of an Int).

The seven corpora compile their dialogue with SwapGauntletsHelper.kt, FamilyCrest.kt and the quest framework under
Reldo's overlay (`oracle/reldo-dialogue/stand-ins`: the quest kit plus the Container's `containItems`,
`remove(Item...)` and `add`), so the swap's fee, the crest pieces' removal and the gauntlets' exchange are compared.
`varrock::fc` holds the shared helpers: the senders, the gauntlet swap stages (6000 to 6002) and SwapGauntletsHelper.

## The live binding

`world/live/family_crest.rs` installs, from the scanned classes:

- CrestCombiningInteraction (use-with handler on 779, 780 and 781, ITEM_TYPE): with all three pieces held the three
  are removed and the crest (782) added; the handler answers false, as the original's does;
- PerfectGoldSmeltingHandler (446 on the 13 furnaces of `SmeltUseWithHandler.furnaceIDS`): a 2-tick pulse: the ore
  removed, the animation, the perfect gold bar and 22.5 Smithing experience;
- PerfectJewelryOnUseHandler (2365 on the 18 furnaces): the "perfect-jewelry" dialogue (the ruby ring and necklace
  made at the crafting levels);
- JohnathonAntiPoisonInteraction (antipoison doses on Johnathon, 668): at stage 17 the dose taken (the next dose or
  the vial given back), stage 18 and Johnathon's dialogue; else "Nothing interesting happens.";
- WitchavenLeverInteraction: the levers' "pull" (the player's attribute flipped, the messages, the down or up
  animation) and the doors' "open" (the RSC formulae over the three levers; the door walked one step with
  `force_movement_run`, or "The door is locked.");
- ChronozonCaveZone (3079, 9927 to 3095, 9944, plane 0): a player entering at stages 19 to 99 without Johnathon's
  piece spawns Chronozon (667) at 3086, 9936 for them, unless he is already there; he is cleared when no player is
  within 5 of his spawn after a player leaves;
- ChronozonNPC (`ChronozonClass`, combat/behaviour.rs): `checkImpact` neutralizes a hit while any of the four blast
  totals (wind, water, earth, fire, by the spell id) is 0 and the hit is not a blast or would kill him ("Chronozon
  weakens..." when a blast lands); `finalizeDeath` sets stage 20 for his target (subclasses.rs) before NPC's.

The dialogues are PORT live, on their NPCs by the talk registry. A player's smelting pulse is dropped at their logout
and the player leaves the cave's tracking (ChronozonCaveZone's `leave` with logout true).

Differences, each named in docs/live-world.md's dead-end list:

- the levers' per-player ConstructScenery/ClearScenery (the lever's other position shown to that player alone) is
  not sent: the live world has no per-player scenery packets yet; the attribute and the doors work as the original's;
- the zone's `enter`/`leave` are detected each tick from the player's location (the live world has no MapZone
  borders); the spawn holds a new Chronozon each time rather than the zone's one object (its totals reset as
  `init()` does). A live Chronozon away from his spawn (another player pulled him more than 5 tiles off) is cleared
  first, so only one ever exists and the new player is his target, as the original's re-init of its one object;
- ChronozonNPC's `player.debug` lines are not written.

## Rules for changes

- Run `suite::quests`, `suite::content_dialogues::varrock::` (the six replays) and
  `suite::content_dialogues::alkharid::gem_trader_dialogue`; the quests corpus and the seven corpora
  (`cargo xtask <topic>-oracle --check`, JDK 11).
- The live steps are walked by `tests/live_quests/family_crest.toml` (`RS09_LIVE_SCENARIOS=family_crest`,
  docs/live-world.md); keep it passing. The explorer targets are `crates/headless/explore/dimintheis-dialogue.toml`,
  `caleb-dialogue.toml`, `avan-dialogue.toml`, `boot-dialogue.toml`, `johnathon-dialogue.toml` and
  `gem-trader-dialogue.toml`.
- Registering FamilyCrest (world/live/quests.rs' PORTED) changes what reads its stage elsewhere (the requirement
  table's Family Crest rows, the gauntlet swaps of other plugins): they now see a real quest.
