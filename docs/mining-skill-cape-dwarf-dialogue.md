# The Mining Guild's dwarf (`MiningSkillCapeDwarfDialogue`)

The original `MiningSkillCapeDwarfDialogue` (`content/region/asgarnia/dwarfmine/dialogue/MiningSkillCapeDwarfDialogue.java`),
ported to `world::content::dwarfmine::mining_skill_cape_dwarf_dialogue` and checked against its own JVM corpus
(`oracle/mining-skill-cape-dwarf-dialogue`, `fixtures/mining-skill-cape-dwarf-dialogue`). Laid out by
`tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md.

## Rules for changes

- Preserve the 840 cases. The purchase (stage 48) asks `containsItem(COINS)`, then `freeSlots() < 2` (the message,
  then `end()`), then `containsItem` again, then `remove(COINS) && add(cape, hood)`: a refused remove or add says
  nothing and leaves stage 48. `add(Item...)` adds the cape, then the hood, and stops at the first refusal (the
  port's own Container overlay, `oracle/mining-skill-cape-dwarf-dialogue/stand-ins`, adds that member to the kit's
  stand-in; no other port loads it). The trimmed cape (9793) needs more than one mastered skill. Stage 41 reads the
  static Mining level each time. Option 1's player line is "What have you got in the guild?" (lower case), unlike
  the menu.

## What is ported

The dwarf (3295) at the Mining Guild: the guild, the ore pages (ending on the "Anyway, can I help you" line and the
menu), and the Skillcape of Mining: below 99 Mining the menu again, at 99 the offer, its price and the purchase of
the cape (9792, or 9793 trimmed) and hood (9794) for 99,000 coins. He sells it himself, without
`Skillcape.purchase`. His calls outside the dialogue library are the shared `tutors::Host` services (the static
level, mastered skills, `containsItem`, `freeSlots`, `remove`, `add`, `PacketDispatch.sendMessage`); `COINS` and
`ITEMS` are static constants (`constant_item`, not recorded). Live, `add(Item...)` is two inventory adds, each
sending its own container update where the original sends one at the end. Its `PORT` is live; the live_world
`miningdwarf` scenario walks the menu and the skillcape below 99, and the explorer's
`crates/headless/explore/mining-skill-cape-dwarf-dialogue.toml` buys the cape with 99 Mining and the coins and
reaches the no-coins refusal.

## The corpus

`cargo xtask mining-skill-cape-dwarf-dialogue-oracle --check` reproduces the fixture and `cargo test -p rs09-server
--test all suite::content_dialogues::dwarfmine::mining_skill_cape_dwarf_dialogue` replays it: 840 cases (40
designed, 800 injected failures), 5,730 actions, 148,729 recorded calls: every branch, the purchase with and
without coins, with one, two and 28 free slots, the trimmed cape, a refused cape or hood add, options out of range,
a close mid-way, an unregistered key and an open without an NPC. 13 failures fail the dwarf's own calls
(`staticLevel` 2, `containsItem` 4, `freeSlots` 2, `dmessage` 1, `remove` 1, `masteredSkills` 1, `add` 2); the rest
fail calls of the dialogue core. The inventory is the kit's Container stand-in (answers from the case).

## Not covered

The original Container body (only its `add(Item...)` loop is mirrored by the overlay), the one container update of
the original's `add(Item...)`, packet bytes, real interfaces or definitions.
