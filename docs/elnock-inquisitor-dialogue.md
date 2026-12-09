# `ElnockInquisitorDialogue`

The original `ElnockInquisitorDialogue` (`content/minigame/puropuro/ElnockInquisitorDialogue.java`), with its nested
ComponentPlugin `ElnockExchangeInterfaceHandler` and enum `ElnockExchange`, ported to
`world::content::minigame::elnock_inquisitor_dialogue` and checked against its own JVM corpus
(`oracle/elnock-inquisitor-dialogue`, `fixtures/elnock-inquisitor-dialogue`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md.

## Rules for changes

- Run `cargo xtask elnock-inquisitor-dialogue-oracle --check` (Python, JDK 11), `cargo test -p rs09-server --test all
  -- suite::content_dialogues::minigame::elnock_inquisitor_dialogue suite::content_registry::`, the live_world
  scenarios `elnock` (coded) and `elnockscroll` (tests/live_dialogues), `puro`, and the explorer target
  `elnock-inquisitor-dialogue`. Preserve the 1,546 cases (82 designed).
- Keep: `open` reads no argument (the `npc` field stays null, so 6070 speaks every NPC line); `init` is
  `super.init()` then `ClassScanner.definePlugin(new ElnockExchangeInterfaceHandler())` (the
  `PluginBody::init` override); `hasItem` is the inventory, the active bank, then the equipment; the scroll and the
  exchanges' items are static constants (not recorded); `add(item, player)` drops what does not fit
  (GroundItemManager.create); the confirm button resets varp 1018 before any check; a refused trade for want of room
  closes the interface and forgets the selection, the other refusals keep both; IMPLING_JAR takes the first impling
  jar held in BNetTypes' order (baby to dragon), looked up twice (`hasItems`, then `getItem`); the selection lives in
  the `exchange` attribute as the enum itself.
- Elnock's "Trade" option does not reach this class, live or in the original: Shops' generic
  `on(NPC, "trade", "shop")` listener takes the option first and answers false for him (he has no shop), so
  PuroOptionHandler's `option:trade` never runs. The exchange opens through the dialogue's second option. Keep it so.

## What is ported

- The dialogue: the greeting; without the scroll the offer (taken: the scroll added or dropped and the item message;
  refused: the end); with it the menu: the lecture on catching implings (six pages), the trade (`end()` then
  `openShop`: interface 540 opened and the four exchanges' items zoomed on children 22, 25, 28 and 31) and the spare
  equipment (the first time a butterfly net, an imp repellent and six impling jars, each dropped if it does not fit,
  and ActivityData's `elnockSupplies` set; after that five impling jars for 25,000 coins).
- `ElnockExchangeInterfaceHandler`: `newInstance` sets it as 540's plugin; `handle` selects an exchange by its button
  (23, 26, 29, 32: the `exchange` attribute and varp 1018) or, on the confirm (34), trades: the required jars
  (IMP_REPELLANT, MAGIC_BUTTERFLY, JAR_GENERATOR) or one impling jar of any kind (IMPLING_JAR, for three impling jars),
  with the messages for no selection, missing jars, a second jar generator and no room.
- Registration: PuroPuroPlugin's `newInstance` defines the class (`DEFINED_BY`), so the live world registers it when
  the class scan reaches PuroPuroPlugin; its `init` defines the handler, which sets 540's ComponentPlugin
  ([`ElnockExchangePlugin`] in world/live/ported/elnock_inquisitor_dialogue.rs, run by world/live/buttons.rs).
  world::hunter::puro's `open_elnock_shop` (PuroOptionHandler's Elnock branch) now runs `open_shop` instead of a
  refusal, though nothing reaches it (above).

## The corpus

1,546 cases: 82 designed and 1,464 failure cases (one swept action per designed case). The dialogue: registration,
the greeting, the scroll offered with no scroll, a scroll banked or worn, taken (and dropped when full) or refused,
the menu, the lecture to its end and past it, the trade and its shop, the equipment given (and dropped), its lines,
given and asked again, the jars sold with enough, exactly enough and too few coins and with no room, a close mid-way.
The handler (the kit's `defineComponent` and `component` actions): no handler, another interface, every button
selected and reselected, an unknown button, confirm without a selection; each trade with its jars, short, missing
one, without room, dropped, twice; the jar generator already held, banked or worn; IMPLING_JAR with one jar of three
kinds, two kinds, none, without room, dropped; the dialogue's trade then the exchange. About 340 failure cases fail a
call of the class itself (the containers, the attributes, varp 1018, the messages, ActivityData, the interface and
its plugin) and the rest a call of the dialogue library.

The oracle compiles the class and the pinned `ComponentPlugin.java` unchanged over the kit with this port's overlay
(`oracle/elnock-inquisitor-dialogue/stand-ins`): Player with `hasItem` as original text, SavedData with its
ActivityData, Container with `add(item, player)`, `remove(Item...)` (recorded `removeAll`, as the slayer masters')
and `containsItems` as original text, GroundItemManager with `create(item, player)`, InterfaceManager with
`open(Component)` and `close()`, and a ContentAPI where the Java class reaches `setVarp` through `ContentAPIKt`. The
kit gained stand-ins no other port loads: ActivityData, ComponentDefinition (the plugin per id), BNetTypes and
ImplingNode (the ten implings' jars), and the actions `defineComponent` and `component`.

## Services

The port's own `Host`: ActivityData's `elnockSupplies` (live: the saved activity data), `ClassScanner.definePlugin`
(live: the handler's `newInstance`), `ComponentDefinition.forId(540).setPlugin` (live: 540's definition),
`InterfaceManager.open(Component)` and `close()` (live: the world's interface context, as player death's), and the
`exchange` attribute (live: the canonical attributes, holding the `Exchange` object). Shared: the containers
(`container_*`), `set_varp`, `remove_attribute_key`, the dialogue host's `send_message`, `dispatch` and
`send_item_zoom_on_interface`, `tutors::Host::constant_item`, Pikkupstix's `ground_create_player` and the slayer
masters' `inventory_remove_all`.

## Not covered

The corpus does not establish the interface's real definitions or packets. Live, `elnock` reaches the exchange through
the dialogue and trades the repellent and an impling jar (and checks that "Trade" opens nothing); `elnockscroll`
takes the scroll; the explorer walks the scroll offer, the lecture, the trade and the free equipment. Not run live:
the jars bought for coins (the explorer cannot set `elnockSupplies` in a save), MAGIC_BUTTERFLY and JAR_GENERATOR.
