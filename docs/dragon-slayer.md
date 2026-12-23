# Dragon Slayer (`DragonSlayer`)

The quest that gates the rune platebody (Oziach's shop and ItemQuestRequirementListener's equip check), Crandor and
the anti-dragon shield. Ported in parts; this document says exactly which.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DragonSlayer` (`content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt`) | `world/content/varrock/dragon_slayer.rs` | `quests` (docs/quests.md) |

## What is ported

- `DragonSlayer`: `Quest(DRAGON_SLAYER, 18, 17, 2, 176, 0, 1, 10)` (varp 176: 0, 1 started, 10 done; no `getConfig`
  override). `newInstance` (`definePlugins` of its eighteen plugins, then itself), `drawJournal` (the base body, then
  the block of `getStage(player)` read again: 0 with the 32 quest points line, 10, 15, 20 with each map piece and the
  shield in the inventory or the bank, the ship bought and repaired, 30, 40 with the "demon-slayer:memorize"
  attribute and Elvarg's head in the inventory, 100; the magic piece's "Mountain." drawn at line 25, where the
  Wormbrain block draws next, as the original does), `finish` (the base body, the four reward lines at 277:10 to 13,
  the completion text again, Elvarg's head (11279) at zoom 230, 18,650 Strength then Defence experience, both hooks
  removed), `setStage` (the base body, then at 20 `hook(SpellCast)` and `hook(PickedUp)`) and the `LoginListener`'s
  `login` (the two hooks at stage 20). It is in `live::quests::PORTED`.

Quest calls go through the quest framework. The journal's bank reads are `quests::Host::bank_contains`, its saved
attributes `quests::Host::dragon_slayer_attribute` (the player's saved quest data, player/saved_data).

## Not ported, or skipped live

- The two event hooks' bodies (`SpellCastHook`, `PickedUpHook`): each only posts a Discord alert
  (`Discord.sendToOpenRSC`, which returns at once while `DISCORD_OPENRSC_HOOK` is empty, the default) and unhooks
  itself. The live world has no Discord integration, so `quests::Host::hook`/`unhook` are named skips there (logged
  "Skipped: player.hook(...)"). The corpus records both calls.
- The login listener is not installed live: it only adds those hooks (and the original runs login listeners before
  the save is parsed, when the stage still reads 0).
- `handleMagicDoor` (the companion's magic door body): see the magic door below.

## The corpora

- `quests` (docs/quests.md): `DragonSlayer`'s journal at every stage with each branch's inputs, the finish with its
  reward screen and close, `setStage` at 20 and another stage, `login` at 20 and other stages, the scan
  (`newInstance`'s eighteen `definePlugin` records; the plugins are empty stand-ins there) and the config.

## Rules for changes

- Run `suite::quests::` and `cargo xtask quests-oracle --check` (JDK 11). Preserve the quests corpus's 12,159 cases.
- Keep the journal's order: the inventory read before the bank, each piece's block in source order, the ship's
  attribute before the repair's; "Mountain." at 18 + 7.
- Keep finish's order: the reward lines, the completion text, the model, Strength before Defence, then the two
  unhooks.
