# Pirate's Treasure (`PiratesTreasure`) — the quest class only

A partial port of the quest-content kit (docs/quest-kit.md). Redbeard Frank in Port Sarim trades the location of
One-Eyed Hector's treasure for Karamjan rum smuggled off Karamja; Hector's key opens a chest upstairs in Varrock's
Blue Moon Inn, whose note sends the player to dig in Falador park, where a gardener objects. This port covers the
quest class only:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `PiratesTreasure` (`content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasure.java`) | `world/content/portsarim/pirates_treasure.rs` | `quests` (docs/quests.md) |

**The quest cannot be played in the live world yet**: nothing that moves its stage is ported (see "Not ported").
The class answers the quest tab, the journal, the points and the requirement checks of a saved stage, and its
`finish` runs if something finishes it.

## What is ported

- `PiratesTreasure`: `Quest(PIRATES_TREASURE, 23, 22, 2, 71, 0, 1, 4)` (varp 71: 0, 1 started, 4 done; no
  `getConfig` override), `newInstance` (`ClassScanner.definePlugin(new PiratesTreasurePlugin())`, then itself),
  `drawJournal` (a switch on the argument stage: 0 through PacketDispatch `sendString`, not `line`; 10 by whether
  the Karamjan rum (431) is held; 20 by `pirate-read` (read through `getAttributes().containsKey`, with the note
  (433) held or banked), then the note held, then the key (432) held or lost; 100; any other stage only the base
  body) and `finish` (the base body, the reward lines and title, the casket's (7956) model at zoom 230, the
  `gardener-attack` and `pirate-read` attributes removed, the casket added or dropped for the player). It is in
  `live::quests::PORTED`.
- `getAttributes().containsKey(key)` is a new `quests::Host` service (`attribute_present`): the quests corpus's
  Entity adapter records it as "attributes_contains_key"; the live world reads the player's attribute store.

## Rules for changes

- Run `cargo xtask quests-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all suite::quests::`.
  Preserve the `quests` cases (docs/quests.md).
- Keep the original's quirks: the journal switches on the argument (not `getStage`); stage 0's lines are plain
  `sendString`s (no `line` colouring); stage 10's two branches start on different lines (11 and 12); `pirate-read`
  returns before the note and key lines; the finish removes `gardener-attack` with `removeAttribute` (the saved
  quest data's `gardenerAttack` flag, which the dig reads, is untouched).
- PiratesTreasurePlugin is a compile-only stand-in in the quests corpus (recorded by `definePlugin`, never run);
  the live world's `define_plugin` registers nothing for it, as for every unported defined plugin.

## Not ported

Everything that moves the quest's stage, so the quest is not completable live:

- `RedbeardFrankDialogue` (375, Port Sarim): starts the quest (stage 10), takes the rum for the key (20), replaces a
  lost key; it also has the Falador Achievement Diary's reward branch (`AchievementDiary.canReplaceReward` and the
  rewards), a service the kit does not have yet.
- The rum's way off Karamja: `LuthasDialogue` (379, the banana plantation), `KaramjaBananaCrateListener` and
  `BananaCrateDialogue`, `PortSarimPlugin`'s banana crate search in Wydin's back room (2071) and `WydinDialogue`
  (557). (`CustomsOfficerDialogue`, which confiscates rum, is ported: docs/ships.md.)
- `PiratesTreasurePlugin`: the Blue Moon chest's "open" (2079), the note's "read" (433, interface 222 and
  `/save:pirate-read`), the casket's "open" (7956, the treasure) and the two dig spots in Falador park
  (`TreasureDigPlugin`: the gardener's attack, then the finish once `gardenerAttack` is saved).
- `ChestKeyListener` (the key on chest 2079: the note) and `GardenerNPC` (1217: its target, leash, `isAttackable`
  and the `gardenerAttack` flag on death).

## The corpora

- `quests` (docs/quests.md): `PiratesTreasure`'s journal at every stage branch (the rum held or not; at 20
  `pirate-read` with the note lost, held or banked, the note held, the key held or lost; the argument and the save
  disagreeing), its finish (with and without room, both attributes saved), a second finish, `start`, `setStage`,
  `getConfig`, `toString`, the scan (its `definePlugin`) and the requirement checks.
- What the corpus does not establish: the class in a world. With no stage-moving content ported there is no live
  scenario; the class's registration is covered by the live world's boot (`live::quests::PORTED`).
