# Runecrafting Guild (`world::rc_guild`)

Scope: the pinned `content/region/misthalin/wiztower/handlers/rcguild` classes
`RunecraftingGuildListeners` (the Wizards' Tower and guild portal's "enter" with
its Runecrafting 50 check, the four machines' "activate", the map table's
"study" and its use-with, the bookcases' "search", the six runecrafter hats'
"goggles" and "operate"), `TokenExchangeInterface` (onOpen of 779, its buttons,
the X amount prompt, `attemptPurchase`, `ShopItem`) and `MapTableInterface`
(onOpen and onClose of the map 780, onOpen of the side tab 778 and its use and
examine buttons). The Great Orb Project (`content/minigame/greatorbproject`)
and the guild's NPC dialogues are not part of it (below).

| original | here |
|---|---|
| `RunecraftingGuildListeners.defineListeners` | `registrations`, `Handler`, `handle` |
| the map table's `onUseWith` | `use_on_map` |
| `MapTableInterface` (`onOpen(780)`, `onClose(780)`, `onOpen(778)`, `on(778)`) | `open_map`, `close_map`, `open_side`, `side_button` |
| `TokenExchangeInterface` (`onOpen(779)`, `on(779)`, `sendInputDialogue`'s lambda, `getItem`, `attemptPurchase`) | `open_exchange`, `exchange_button`, `exchange_input`, `shop_item`, `attempt_purchase` |
| `rcHats`, `rcTalismans`, the attribute names | `HATS`, `TIARAS`, `TALISMANS`, `SELECTED_ITEM`, `SELECTED_QTY`, `PURCH_PRICE` |

Every call outside the classes is a `Host` method named after the call.

## The live binding

`world/live/items/rc_guild.rs` installs the three classes in `rs09-server
--world` (boot's `install_rc_guild`, when the class scan names them): the
scenery and item options as `RcOn` listener values (live/items.rs), the map
table's use-with as `RcUse`, the interface listeners as `RcIface`
(live/inner.rs's `listener_open`/`listener_close`, live/buttons.rs) and the
exchange's X prompt as `Script::RcGuild` (live/talk.rs, `InputType.AMOUNT`).
`teleport(..., RC_GUILD)` is the teleport manager's RC_GUILD type,
`animateScenery` an AnimateObjectUpdateFlag on the clicked object's chunk
(agility's `flag_scenery_animation`), `openSingleTab`/`closeSingleTab` the
InterfaceManager's own, `generateItems` `InterfaceContainer.generateItems`,
`setComponentVisibility` the player's `sendInterfaceConfig` and `replaceSlot`
(no current item) the inventory's or equipment's `replace(item, slot)` (the
live ContentAPI binding does not bind those two members yet).

Deviations of the binding, each scoped to the live world:

- The onOpens of 779, 780 and 778 run right after this binding's
  `openInterface`/`openSingleTab` returns (778's inside 780's, as in the
  original); an open of those interfaces from anywhere else is refused by name
  ("the Runecrafting Guild's ... outside its binding's open").
- Nothing in the live world opens the exchange 779 yet: Elriss's "exchange"
  option and her dialogue belong to the Great Orb Project (not ported), so the
  exchange is covered by the library corpus only.

## Rules for changes

- Run `cargo xtask rc-guild-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::rc_guild::`. Preserve the 141 cases.
- Keep the original's quirks: `rcTalismans` holds the tiaras'
  ids (`Tiara.values().map { it.item.id }`), so only a tiara used on the map
  table is registered, and its `when` over the talisman ids takes no branch: a
  tiara does nothing and a talisman's use has no listener; the portal's direction is
  `location.y < 4000`; `face(player, scenery)` faces nothing (the API's `face`
  takes a Location or an Entity); the exchange's X amount multiplies the price
  with Java's int wrapping; examine (opcode 9) in the side tab sends the item's
  examine for any item.
- The live binding is checked by live_world's `rcguild` (`RS09_LIVE_SCENARIOS=
  rcguild`, flocked): Runecrafting 49 refused at the tower portal, Runecrafting
  50 entering the guild, the four machines' animations, a bookcase, the map
  table's study with its side tab, the air talisman used and examined there,
  a tiara on the table, the hat's goggles in the inventory and worn, and the
  portal back. Run it after changing the binding.

## Not ported

- The Great Orb Project minigame (`content/minigame/greatorbproject`: its
  lobby, sessions, rounds, orbs, barriers, bots and rewards) and Elriss's
  "exchange" NPC option, so the token exchange 779 is not reachable live.
- The guild's NPC dialogues (Elriss, Korvak, Vief, Acantha, the wizards).
- The corpus does not establish the teleport's animation and timing, the
  interfaces' contents and client scripts, or the item definitions'
  stackability and examine texts (declared in the cases).
