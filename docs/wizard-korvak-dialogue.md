# WizardKorvakDialogue

The original WizardKorvakDialogue and WizardKorvakDialogueFile
(`content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt`), a listener port
(docs/content-porting.md, "The listener kit") in `world::content::wiztower::wizard_korvak_dialogue`, checked
against its own JVM corpus (`oracle/wizard-korvak-dialogue`, `fixtures/wizard-korvak-dialogue`).

## Rules for changes

- Run `cargo xtask wizard-korvak-dialogue-oracle --check` (JDK 11), `cargo test -p rs09-server --test all --
  suite::content_listeners::wiztower::wizard_korvak_dialogue suite::content_registry::` and live_world's `korvak`
  and `korvakowned` (`crates/server/tests/live_dialogues`). Preserve the 1,972 cases.
- The conversation is a DialogueLabeller: `addConversation` runs on every pass, so `player!!.isMale` is read twice per
  pass (the omni-tiara's two lines) whatever the label. Keep that order.
- `removeItem(player, Item(COINS, n))` (the repairs and the sales) is the two-argument ContentAPI overload (an Item,
  the inventory): `ItemArg::Item`. The omni makes remove by id (`ItemArg::Id`). Keep each as the source binds it.
- The sale with exactly the price and no free slot swaps the coins for the pouch without a space check; any other
  amount checks `inInventory`, then `hasSpaceFor` and the removal, in that order (a failed removal says "You need at
  least one free inventory space.").
- `pouchManager.repair(id)` is the port's own `Host` call; live it repairs that one pouch
  (`Live::pouch_repair`, world/live/items/runecrafting.rs). Never answer it with a fixed value.

## What is ported

WizardKorvakDialogue's `defineListeners` (talk-to on 8029: `DialogueLabeller.open(player, file, npc)`) and the whole
WizardKorvakDialogueFile: the greeting, the two option lists (with the omni-talisman in the inventory a fourth option),
the pouch repair pages and the two repairs (9,000 and 12,000 coins, then `pouchManager.repair(5513 or 5515)`), the
sale of a large (25,000) or giant (50,000) pouch, one per size per player owned anywhere (`hasAnItem(id, true)` over
the inventory, the equipment, the active and the inactive bank), the free medium pouch for a player who had one
(`/save:med-pouch-obtained`) and owns neither medium pouch, the omni-tiara and omni-talisman staff, "Why are you so
jumpy?" and "Never mind". Live (`live: true`) it registers in the InteractionListeners registry from the class scan.

## The corpus

`cargo xtask wizard-korvak-dialogue-oracle --check` (Python, JDK 11, Kotlin 1.8.20, ConstLib 1.4.28) compiles the
source unchanged over the listener kit with the port's overlay (`oracle/wizard-korvak-dialogue/stand-ins`: the kit's
Player with a `pouchManager` field) and reproduces `fixtures/wizard-korvak-dialogue`: 1,972 cases, 67 designed and
1,905 injected failures; 23,758 actions, 775,526 recorded calls. The designed cases: the registration, both option
lists, every branch of the sale (owned in each container hasAnItem searches, the inactive primary bank, never
obtained, exact coins with no slot, no room, too few coins, a failed removal), both repairs (paid or not, a pouch
needing repair or not, too few coins, the other pouch), both omni makes (male or not, an item missing, no room), the
long "jumpy" talk, Never mind, closing mid-way and continuing after the end, the client's case, an unregistered
option, before registration, the player as the node and a second definition. Of the failure cases, 131 fail a
ContentAPI call of the content itself, 18 the two-argument removeItem, 7 its sendMessage and 4 `pouchManager.repair`;
the rest fail a call of the dialogue library or the listener kit under it.

## Services

- ContentAPI `inInventory`, `amountInInventory`, `freeSlots`, `hasSpaceFor`, `addItem`, `removeItem`, `getAttribute`,
  `sendMessage`: the shared `content::Services` members.
- ContentAPI `hasAnItem(player, id, checkInactiveBank, checkPOH)`: the shared `api_has_an_item`, added for this port
  (kit stand-in `oracle/content-kit/stand-ins/core/api/ContentAPIHasAnItem.kt`; live, the ported
  `content_api::items::has_an_item` over the canonical containers, whose `Container.containItems` the binding now
  answers). It answers the found id, not the container.
- `player.pouchManager.repair(targetPouchId)`: `Host::player_pouch_manager_repair_pouch` (recorded
  `pouchManager.repair` with the id; the kit's PouchManager stand-in gained the overload and answers the case's
  `pouchRepair`).

## Not covered

- hasAnItem's POH search (`checkPOH`, StorageContainer.contains) is not used by this class; live it stays refused
  by the ContentAPI binding ("ContentAPI member StorageContainer.contains (not bound live)": the member carries no
  player).
- The repair's effect on the pouches is world::runecrafting's corpus, not this one. Live, `korvak` makes an
  omni-tiara (the talisman and tiara in, the omni-tiara out) and `korvakowned` is refused a second large pouch
  (hasAnItem over the live containers finds the one held; nothing taken). A completed sale, the repairs and the medium
  pouch are established by the corpus only (the sale ends without a line after its exec, which the data-driven
  format cannot wait on). The Runecrafting Guild itself (its entry, other wizards, the token exchange) is not
  ported. The explorer target
  `crates/headless/explore/wizard-korvak-dialogue.toml` walks four states (nothing held, the omni items, 50,000 coins,
  a degraded large pouch with 12,000 coins: 24 paths, all ok, the sales and the repair's coins among them).
