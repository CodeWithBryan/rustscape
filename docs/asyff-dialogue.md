# `AsyffDialogue`

The original `AsyffDialogue` (`content/region/misthalin/varrock/dialogue/AsyffDialogue.kt`), ported to
`world::content::varrock::asyff_dialogue` and checked against its own JVM corpus (`oracle/asyff-dialogue`,
`fixtures/asyff-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md.
The interface its second option opens, FurClothingInterface (477), is world::skill_items::fur (docs/skill-items.md).

## Rules for changes

- Run `cargo xtask asyff-dialogue-oracle --check` (Python, JDK 11), `cargo test -p rs09-server --test all --
  suite::content_dialogues::varrock::asyff_dialogue suite::content_registry::`, the live_world scenarios `asyff`
  (tests/live_dialogues) and `skillitems` (its `furman` part buys through interface 477), and the explorer target
  `asyff-dialogue`. Preserve the 619 cases (28 designed).
- Keep: `open` casts `args[0]` as Kotlin does (a null argument throws, the Kotlin-cast helper
  `global::tanners::npc_arg`); every `.also { stage... }` runs after its call returns; stage 4 ignores a button that
  is no option; stages 10 and 20 call `end()` first, then `npc.openShop(player)` (its answer not read) or
  `player.interfaceManager.open(Component(477))`; stage 42's line leads to the shop (stage 10).
- The port's one Host member is `open_fur_component` (`open_component` is ElnockInquisitorDialogue's, a
  different binding: both are members of the `content::Host` union). Live, it opens the interface with the world's
  interface context, then runs FurClothingInterface's `open` when 477's definition holds its plugin (Component.open's
  `plugin.open`, after the open packet; world/live/inner.rs leaves that plugin's open to this opener).

## What is ported

- The dialogue: the greeting (HAPPY), the player's question (ASKING), two laughs, the four options and each answer:
  the shop (`end()`, then the shared `content::Services::open_shop`), the hunting clothing (`end()`, then interface
  477 and FurClothingInterface's open: its items and the names of the furs held coloured green), leaving (`end()`),
  and the two pages on materials, the player's line and the shop.
- Registration: ClassScanner's DIALOGUE branch (`PORT`, `live: true`), keyed by NPC 554.

## The corpus

619 cases: 28 designed and 591 failure cases (one swept action per designed case). The greeting, each stage to the
options, each option and its continuation (the shop and the shop refused, the interface, leaving, the materials to
the shop), buttons that are no option, a Continue with any button on the greeting, talking again, not registered,
another id, opened without the NPC, closed mid-way, a female player.

The oracle compiles the class unchanged over the kit with this port's overlay (`oracle/asyff-dialogue/stand-ins`):
the dialogue-dsl InterfaceManager plus `open(Component)`, recorded as `openComponent` (the quest kit's). NPC.openShop
is the kit's recording stand-in.

## Services

- `npc.openShop(player)`: the shared `content::Services::open_shop`.
- `player.interfaceManager.open(Component(477))`: this port's `Host::open_fur_component`.

## Not covered

- FurClothingInterface itself: fixtures/skill-items (world::skill_items::fur) has its corpus; the live `furman` part
  and the `asyff` scenario show it reached through this dialogue.
- The shop's own contents and interfaces (world::shops).
