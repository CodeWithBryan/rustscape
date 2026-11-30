# The Lumbridge shopkeepers (`LumbridgeShopKeeperDialogue`)

The original `LumbridgeShopKeeperDialogue` (`content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java`),
ported to `world::content::lumbridge::lumbridge_shop_keeper_dialogue` and checked against its own JVM corpus
(`oracle/lumbridge-shop-keeper-dialogue`, `fixtures/lumbridge-shop-keeper-dialogue`). Laid out by
`tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md.

## What is ported

`LumbridgeShopKeeperDialogue`, a Java DialoguePlugin for the general store's shopkeeper (520) and shop assistant
(521): `getIds`, `newInstance`, `open` (`npc = (NPC) args[0]`, "Can I help you at all?" HAPPY, stage 0) and `handle`:
any Continue on the greeting shows the options ("Yes, please. What are you selling?", "How should I use your shop?",
"No, thanks."); option 1 calls `end()` and then `npc.openShop(player)` (its answer is not read); option 2 the
three-line HAPPY answer, whose Continue ends it; option 3 ends it; another button sends nothing and keeps the stage.

`npc.openShop(player)` is the shared `content::Services::open_shop`. The live world answers it with NPC.openShop's
body (`npc_open_shop` in `world/live/shopping.rs`, docs/live-world.md): an NPC whose name contains "assistant" opens
the shop of the keeper (`getId() - 1`) found within 16 tiles; otherwise the NPC's own shop from
`Shops.getShopsByNpc()`; then the open dialogue's `end()`. No corpus checks that body (the kit's stand-in records the
call and answers from the case).

Its `PORT` is live. Two live_world scenarios talk over the protocol, take the first option and receive the general
store's title ("Lumbridge General Store") on the shop interface (620): `lumbridgeshop` with the shopkeeper (520) and
`lumbridgeshop2` with the assistant (521), whose shop is the keeper's found nearby.

## The corpus

`cargo xtask lumbridge-shop-keeper-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib)
compiles the source unchanged over the dialogue content kit and reproduces `fixtures/lumbridge-shop-keeper-dialogue`;
`cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_shop_keeper_dialogue` replays it
natively. 411 cases: 28 designed and 383 injected failures; 1,470 actions, 27,620 recorded calls. The designed cases,
for the keeper and the assistant each: the greeting, the options, each option to its end and a Continue after it;
then `openShop` answering false, buttons that are no option, a greeting Continue with another button, talking again
after the shop, an id outside `getIds`, an unregistered key, an open without an NPC (and its shop option), a close
mid-way and registration alone. 2 failures fail the port's own call (`openShop`); the rest fail calls of the dialogue
core on its path.

## Rules for changes

- Preserve the 411 cases. Keep `end()` before `openShop`, the plugin's `npc` and `player` fields read after it,
  `openShop`'s answer ignored, buttons 1 to 3 only at stage 1 (another keeps stage 1), and stage 20 ending it.

## Not covered

NPC.openShop's own body against the original (no corpus; the live scenarios show the general store opens for both
NPCs); packet bytes.
