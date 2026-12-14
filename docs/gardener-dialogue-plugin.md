# GardenerDialoguePlugin

The original `GardenerDialoguePlugin` (`content/global/dialogue/GardenerDialoguePlugin.kt`), ported to
`world::content::global::gardener_dialogue_plugin` and checked against its own JVM corpus
(`oracle/gardener-dialogue-plugin`, `fixtures/gardener-dialogue-plugin`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md. The farmers' "Pay" option and FarmerPayOptionDialogue are
docs/farming.md's.

## Rules for changes

- Run `cargo xtask gardener-dialogue-plugin-oracle --check` (JDK 11), `cargo test -p rs09-server --test all --
  suite::content_dialogues::global::gardener_dialogue_plugin suite::content_registry::` and live_world's `gardener`
  and `gardenercrops` (`crates/server/tests/live_dialogues`). Preserve the 2,884 cases.
- `Farmers.forId(npc.id)!!` runs on every `handle`, before the stage switch; stage 20 reads `npc.id` again. Keep both
  reads.
- The first topics evaluate `type == TREE_PATCH && plantable != null && isGrown()` twice (the two IfTopics), short
  circuited, after one `getPatchFor`. The payment and the chop each call `getPatchFor` again.
- The advice array is built whole on every visit: `player!!.isMale` is read for line 8, then line 15, before the draw.
  The draw is Kotlin's `Array.random()` (`Host::kotlin_random`, live the ThreadLocalRandom stand-in), never
  RandomFunction.RANDOM.
- `removeItem(player, Item(COINS, n))` is the two-argument ContentAPI overload (`ItemArg::Item`, the inventory).

## What is ported

The whole class: its ids (`Farmers.values()`, the 25 farmers), the first topics (chop my tree down only for a
grown tree patch, otherwise look after my crops; advice; sell; That's all), the crop protection (a two-patch
gardener asks which allotment with his own names, Elstan and Lyra north-western/south-eastern, Dantaera and Kragen
northern/southern; then `end()` and `openDialogue(FarmerPayOptionDialogue(patch), npc)` without quick pay), the tree
chopping for 200 coins (the coins removed, then `getPatchFor(player).clear()`), the 18 advice lines and the six
items for sale (plant cure 25, compost 35, rake 15, watering can 25, trowel 15, dibber 15; "You need N gp to pay
for that." when the removal fails). Live (`live: true`) it registers through ClassScanner's DIALOGUE branch and
answers Talk-to on every farmer.

## The corpus

`cargo xtask gardener-dialogue-plugin-oracle --check` (Python, JDK 11, Kotlin 1.8.20, ConstLib 1.4.28) compiles the
source with the unchanged Farmers.kt and PatchType.kt over the dialogue content kit and reproduces
`fixtures/gardener-dialogue-plugin`: 2,884 cases, 146 designed and 2,738 injected failures. The designed cases: the
first topics for an allotment, a tree patch grown, growing and empty, a fruit tree and a hops gardener, a topic out
of range; the crop protection for each two-patch gardener and both his patches (and the file's first Continue), a
one-patch gardener and a tree gardener whose tree is not grown; the chop (declined, the price, paid, the removal
failing, too dear, too few coins); each advice line for a male and a female player, then the topics, twice; each item
for sale offered, bought, refused for want of coins and declined, both pages and Forget it; That's all; an NPC that is
not a farmer, an unregistered key, an open without an NPC and closing mid-way.

The kit's farming stand-ins (`oracle/content-kit/stand-ins/content/global/skill/farming`, files of their own) are
FarmingPatch (its constants inserted from the pinned source, `getPatchFor` recorded), Patch (`plantable`, `isGrown`,
`clear` recorded and answered from the case's "patches"), Plantable (a value only) and FarmerPayOptionDialogue
(recorded at its construction and its first handle, which ends it); `content/global/dialogue/KotlinRandom.kt` answers
`Array.random()` from the case's "kdraws".

## Services

- `Farmers`, `FarmingPatch` (its patch type) and `PatchType`: world::farming's data (`farmers::FARMERS`,
  `farmer_patches`), not calls.
- `fPatch.getPatchFor(player)`, `patch.plantable`, `patch.isGrown()`, `patch.clear()`: the port's `Host`
  (`farming_patch_for`, `patch_plantable`, `patch_is_grown`, `patch_clear`); live `Live::gardener_patch`
  (world/live/items/farmers.rs) over the player's CropGrowth patch map, each adding the patch when absent.
- `FarmerPayOptionDialogue(patch)`: `Host::farmer_pay_option_dialogue`; live the native PayFile the "Pay" option
  opens, with quick pay off.
- `advice.random()`: `Host::kotlin_random`.
- ContentAPI `removeItem`, `addItemOrDrop`, `sendMessage`, `inInventory`: the shared `content::Services` members.

## Not covered

- The real `getPatchFor`, Patch and the payment conversation are fixtures/farming's, not this corpus's.
- Live, `gardener` buys a rake from Fayeth (the coins and the rake checked) and `gardenercrops` asks Elstan to look
  after his north-western allotment and reaches the payment dialogue's empty-patch answer. The chop, the advice and
  the other sales are established by the corpus only. The explorer target
  `crates/headless/explore/gardener-dialogue-plugin.toml` walks Fayeth with and without coins and Elstan (75 paths, all
  ok).
