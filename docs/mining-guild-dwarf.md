# `MiningGuildDwarf`

The original `MiningGuildDwarf` (`content/region/asgarnia/falador/dialogue/MiningGuildDwarf.java`), ported to
`world::content::falador::mining_guild_dwarf` and checked against its own JVM corpus (`oracle/mining-guild-dwarf`,
`fixtures/mining-guild-dwarf`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is docs/content-porting.md.

## Rules for changes

- Run `cargo xtask mining-guild-dwarf-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all --
  suite::content_dialogues::falador::mining_guild_dwarf suite::content_registry::`. Preserve the 578 cases.
- `open` reads `args.length == 2` before the level: only the guild's door and ladder (MiningGuildPlugin's
  `open(382, NPC.create(382, ...), 1)`, docs/guild-doors.md) get the short refusal; Talk-to (one argument) always
  gets the welcome, whatever the level. The level read is the static Mining level, and the refusal is below 60.
- Stages 13, 14, 24, 30 and 69 end the dialogue on the next Continue; the options' unknown buttons do nothing.

## What is ported

The whole class: its registration (NPC 382), Talk-to (the welcome, the three options, "What have you got in the
Guild?" with the level check at its fourth page, "What do you dwarves do with the ore you mine?" and its four pages,
"No thanks, I'm fine.") and the two-argument open the guild's door and ladder make. Live (`live: true`), it registers
in scan.initializable order through `Live::install_ported`; the guild's ladder and door open it through the player's
interpreter (live_world `guilddoors`, `minelow`).

## The corpus

578 cases (22 designed, 556 failure cases; 2,310 actions, 54,333 recorded calls): talking, every option and page, the
level check at Mining 59, 60, 99 and the default level, the door's two-argument open at each of those, an option
button outside 1-3, closing mid-way and Continue after it, an unregistered key, no argument, three arguments, a null
NPC and a string NPC.

## Services

- `player.getSkills().getStaticLevel(Skills.MINING)`: `tutors::Host::static_level` (shared; the canonical skills live).
- `interpreter.sendDialogues(npc|player, expression, ...)` and `sendOptions(title, ...)`: the dialogue library.

## Not covered

The corpus does not run a live session; the scenario covers the door's refusal only (Talk-to's branches are
covered by the corpus and by `crates/headless/explore/mining-guild-dwarf.toml`).
