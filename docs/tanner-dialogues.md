# The tanners' dialogues: `EllisDialogue`, `TannerDialogue`, `SbottDialogue`

Three content-kit ports of the tanners' Talk-to dialogues, each checked against its own JVM corpus:

| Original | Native | Corpus | Cases |
| --- | --- | --- | --- |
| `content/region/desert/alkharid/dialogue/EllisDialogue.kt` (Ellis, 2824, Al Kharid) | `world::content::alkharid::ellis_dialogue` | `ellis-dialogue` | 484 (18 designed, 466 failure) |
| `content/region/asgarnia/dialogue/TannerDialogue.kt` (the tanner, 804, upstairs in the Crafting Guild) | `world::content::asgarnia::tanner_dialogue` | `tanner-dialogue` | 484 (18 designed, 466 failure) |
| `content/region/morytania/canifis/dialogue/SbottDialogue.kt` (Sbott, 1041, Canifis) | `world::content::canifis::sbott_dialogue` | `sbott-dialogue` | 401 (15 designed, 386 failure) |

What they share is `world::content::global::tanners` (no `PORT`: a module with the shared bodies and the one
`Host` the three use). The tanning itself (TanningProduct, TanningInterface) is docs/crafting-armour.md.

## Rules for changes

- Run `cargo test -p rs09-server --test all -- suite::content_dialogues::alkharid::ellis_dialogue
  suite::content_dialogues::asgarnia::tanner_dialogue suite::content_dialogues::canifis::sbott_dialogue
  suite::content_registry::` and `cargo xtask ellis-dialogue-oracle --check`, `tanner-dialogue-oracle --check`,
  `sbott-dialogue-oracle --check` (JDK 11). Preserve the 484, 484 and 401 cases.
- The hide check walks `TanningProduct.values()` in declaration order (`crafting_tanning::PRODUCTS`, the cowhide
  twice) with one ContentAPI `inInventory(player, item)` per product until the first held; the player is read on
  every iteration. Keep the order: the corpus records every call.
- "Yes please." ends the dialogue (`end()`) before `TanningProduct.open(player, npc)`, with the dialogue's own NPC
  id (2824, 804, 1041), never the clicked NPC's.
- `open` is Kotlin's `npc = args[0] as NPC`: no argument is an index error, a null one fails the cast
  (`tanners::npc_arg`).
- The kit's stand-in `oracle/content-kit/stand-ins/content/global/skill/crafting/TanningProduct.java` carries the
  original enum table (copied unchanged) and records `open`; keep it in step with `crafting_tanning::PRODUCTS`.

## What is ported

Every stage of the three dialogues. Ellis and the guild's tanner say the same (their files differ in the greeting's
expression, FRIENDLY and NEUTRAL): the greeting, the hide check, with hides "I see you have brought me some hides..."
and the "Yes please." / "No thanks." menu (the trade, or "Very well, sir/madam, as you wish."), without hides "Can I
buy some leather?" (stage 21) and "Leather is rather weak stuff." (22 to 25). Sbott greets, lists his prices (a
four-line `npc(HAPPY, ...)`), then runs the hide check: with hides the same menu, without "No thanks, I haven't any
hides.". Live, each class registers through ClassScanner's DIALOGUE branch (`live: true`) and Talk-to on the NPC
opens it.

## The corpus

Each oracle (`oracle/<topic>/generate.py`, Python, JDK 11, the pinned reference and ConstLib 1.4.28) compiles its
source unchanged over the dialogue content kit with the kit's TanningProduct stand-in and reproduces
`fixtures/<topic>`. The designed cases: every stage, the hide check with no hides (all eight `inInventory` calls), the
first hide (cowhide), a middle one (the second snakeskin) and the last (black dragonhide), both menus' answers, the
trade (`TanningProduct.open`), "sir" and "madam", each page on leather, and the lifecycle (not registered, opened
without the NPC, closed mid-way, a button no stage handles, Continue on the options); every recorded call of the swept
action fails once in turn. The failure cases fail calls of the dialogue library under the content (the interpreter,
the chatbox) and of the content itself (`inInventory`, `TanningProduct.open`).

## Services

- ContentAPI `inInventory(player, id)`: the shared `Services::api_in_inventory` (live: content_api over the live
  binding).
- `TanningProduct.open(player, npc)`: `tanners::Host::tanning_product_open`. Live (world/live/ported/tanners.rs) it
  is the shops' `tanning` service, the same body the tanners' "trade" runs (`crafting_tanning::open`: interface 324
  opened on the player's interface manager; the npc is not read, as in the original).

## Live

live_world's data scenarios `ellis` (a cowhide: the offer and "Yes please.", whose Continue opens the tanning
interface), `sbott` (no hides: the prices and the player's refusal) and `guildtanner` (no hides: the three pages on
leather), and the explorer targets `crates/headless/explore/ellis-dialogue.toml`, `tanner-dialogue.toml` and
`sbott-dialogue.toml` (with and without a hide).

## Not covered

The tanning interface's own behaviour (fixtures/crafting-armour, live_world `tanning`). No refusals: every call has a
live answer.
