# The team cape merchants (`CapeMerchantDialogue`)

The original `CapeMerchantDialogue` (`content/region/wilderness/dialogue/CapeMerchantDialogue.java`), ported to
`world::content::wilderness::cape_merchant_dialogue` and checked against its own JVM corpus
(`oracle/cape-merchant-dialogue`, `fixtures/cape-merchant-dialogue`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md.

## Rules for changes

- Preserve the 360 cases. `npc = (NPC) args[0]` before the greeting (no argument, a null or a non-NPC fail as in
  Java); an option outside 1-3 leaves stage 1; "Yes please!" ends the dialogue before `npc.openShop(player)`, which
  reads the stored NPC (null fails after the end); the original's "accidently" is kept.

## What is ported

The ten team cape merchants (1778-1787: William, Ian, Larry, Darren, Edward, Richard, Neil, Edmond, Simon, Sam): the
greeting, three options, the capes explained in two pages, the shop, or no thanks. Its one outside call,
`npc.openShop(player)`, is the shared `content::Services::open_shop` (live: `Live::npc_open_shop`, docs/live-world.md).
It does not sell skillcapes. Its `PORT` is live; the live_world `capemerchant` scenario talks to Richard (1783) in
Edgeville through the two pages, and `crates/headless/explore/cape-merchant-dialogue.toml` walks every path (the
shop included).

## The corpus

`cargo xtask cape-merchant-dialogue-oracle --check` reproduces the fixture and `cargo test -p rs09-server --test all
suite::content_dialogues::wilderness::cape_merchant_dialogue` replays it: 360 cases (31 designed, 329 injected
failures), 1,529 actions, 35,313 recorded calls: the greeting for each id, each option to its end and past it, the
shop answered either way, an option out of range, a close mid-way, an unregistered key, and opens without an NPC,
with a null, an int or no argument. One failure fails the merchant's own `openShop`; the rest fail calls of the
dialogue core.

## Not covered

The shops themselves (fixtures/shops), packet bytes, real interfaces or definitions.
