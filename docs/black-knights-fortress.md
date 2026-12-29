# Black Knights' Fortress (`BlackKnightsFortress`, Sir Amik Varze)

A port of the quest-content kit (docs/quest-kit.md). Sir Amik Varze, in Falador Castle, sends a player with 12
quest points to spy on the Black Knights' fortress on Ice Mountain. Disguised in a guard's uniform (a bronze med
helm and an iron chainbody) the player gets in, overhears at the grill that the witch's invincibility potion needs a
Draynor Manor cabbage, and ruins it by dropping an ordinary cabbage down the hole above; Sir Amik pays 2500 coins.
Each part is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `BlackKnightsFortress` (`content/region/asgarnia/falador/quest/blackknightsfortress/BlackKnightsFortress.java`) | `world/content/falador/black_knights_fortress.rs` | `quests` (docs/quests.md) |
| `SirAmikVarzeDialogue` (608, same package) | `world/content/falador/sir_amik_varze_dialogue.rs` | `sir-amik-varze-dialogue` |
| `BKListenDialogue` (992752973) and `FortressGuardDialogue` (609, 4603 to 4606) | `world/content/falador/bk_listen_dialogue.rs`, `fortress_guard_dialogue.rs` | `bk-listen-dialogue`, `fortress-guard-dialogue` |
| `BKFortressPlugin` and `BKCabbagePlugin` | `world/content/falador/bk_fortress_plugin.rs`, `world/live/black_knights_fortress.rs` | `bk-listen-dialogue` |

## What is ported

- `BlackKnightsFortress`: `Quest(BLACK_KNIGHTS_FORTRESS, 14, 13, 3, 130, 0, 1, 4)`, `newInstance` (defines the
  two plugins and the dialogue), `drawJournal` by the argument stage (0 with the 12-point requirement crossed when
  met, 10, 20, 30, 100) and `finish` (the reward lines, the dossier's model). It is in `live::quests::PORTED`.
- `SirAmikVarzeDialogue`: stage 0 (under 12 points only "just looking around"; the quest offered: the danger and
  the cowering branches, the mission accepted with the dossier added and the quest started, or a full inventory),
  10 (the dossier held, banked, or lost and handed back), 20, 30 (the reward: 2500 coins added or dropped, the
  finish, the tab) and the opening at 100.
- `FortressGuardDialogue`: out of uniform ("Get lost", the guards' entrance and the uniform topics), in uniform
  ("Get back on duty!"), the door guard's two-argument opening (the high security installation) and the meeting
  room's three-argument opening (going in anyway: the door walked, the Black Knights in view attack with "Die,
  intruder!").
- `BKListenDialogue`: the grill's overheard plan (stage 20) and the cabbage's ruin (the cabbage removed, stage 30).
- `BKFortressPlugin`: the doors 73/74 (only from 3008), the guards' door 2337 (in uniform from the south, always
  from the north), the meeting room's door 2338 (the guard's dialogue from the west), the secret wall 2341, every
  fixed ladder (17148, 17149, 17160; others through ClimbActionHandler), the grill 2342 (a two-tick pulse into the
  listening) and the dossier's read (9589: the item removed, the player locked, the self-destruct pulse).
- `BKCabbagePlugin`: a cabbage (1965) or Draynor Manor's (1967, "the wrong sort") on the hole 2336 at stage 20;
  elsewhere "Why exactly would I want to do that?".

## Rules for changes

- Regenerate with `oracle/sir-amik-varze-dialogue/generate.py` `oracle/bk-listen-dialogue/generate.py` and `oracle/fortress-guard-dialogue/generate.py`
  (`--java-home <JDK 11>`), check with `python tools/run_oracles.py --check-inputs`, replay with `cargo test -p
  rs09-server --test all -- suite::quests:: suite::content_dialogues::falador::`. Preserve the
  `sir-amik-varze-dialogue` (2,638), `bk-listen-dialogue` (1,795) and `fortress-guard-dialogue` (1,418) cases.
- The live binding runs live_world's `black_knights_fortress` quest scenario
  (`RS09_LIVE_SCENARIOS=black_knights_fortress`) and the explorer's targets
  (`RS09_EXPLORE=sir-amik-varze-dialogue,fortress-guard-dialogue`; BKListenDialogue has no NPC, so `bk-listen-dialogue` has no explorer file: the scenario walks it).
- The overlay `oracle/black-knights-fortress/stand-ins` is Ernest the Chicken's with RegionManager's
  `getObject(x, y, z)` and `getLocalNPCs` recorded, ClimbActionHandler's `climb`/`climbLadder` recorded,
  `OptionHandler.isWalk(Player, Node)` and ContentAPI `allInEquipment`. Recruitment Drive's class is a compile-only
  kit stand-in (its gender attribute constant).
- Keep the original's quirks:
  - Sir Amik's quest-point check reads the repository's points, not the requirement table.
  - The cabbage's ruin removes the constant cabbage in the dialogue's stage 15, not in the use handler: a cabbage
    dropped between the use and that line leaves the stage at 20.
  - The guard dialogue's meeting room branch attacks every Black Knight (179) in view, whoever they are.

## Live world

- The quest class is in `live::quests::PORTED`; the dialogues are kit DialoguePlugins registered when the scan
  reaches the quest class (`content::DEFINED_BY`); both plugins are in `LIVE_QUEST_OPTION_HANDLERS` (their
  `newInstance` puts the options; BKCabbagePlugin's use handler is 96, `live/items/milking.rs`).
- `world/live/black_knights_fortress.rs` keeps the grill's and the dossier's pulses (run once a tick from the tick
  after their submission, dropped at logout), the dossier's lock and the guards' attack through the combat binding.
- Refused by name: Sir Amik at stage 100 past his opening line (`openDialogue(player, new
  SirAmikVarzeDialogueFile(), npc)`: Recruitment Drive's dialogue file is not ported; the dialogue closes).

## Not ported

- `BlackKnightNPC` (its `finalizeDeath` Falador diary task): the Black Knights are plain NPCs.
- `SirAmikVarzeDialogueFile` (above), Recruitment Drive's.

## The corpora

- `quests` (docs/quests.md): the class's journal at every stage, the finish, the scan.
- `sir-amik-varze-dialogue`, `bk-listen-dialogue` and `fortress-guard-dialogue` (`suite::content_dialogues::falador::`): the classes compiled
  unchanged over the dialogue content kit with the overlay above; the provenance files list the covered branches,
  with failure sweeps.
- What the corpora do not establish: the walks, the doors, the scenery and the interpreter in a world. The
  scenario covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=black_knights_fortress` (tests/live_quests/black_knights_fortress.toml), every stage with real
actions: three completed quests give 16 points; Sir Amik's mission (10, the dossier); the dossier read; in uniform
the guards' door opened; the grill listened at (20); the cabbage down the hole (30); Sir Amik's reward (100, 2500
coins, 19 points). The travel is `::tele`.

## Dialogue explorer

`crates/headless/explore/sir-amik-varze-dialogue.toml` (Sir Amik under 12 points, at 0, 10, 20 and 30) and
`fortress-guard-dialogue.toml` (the gate and door guards out of uniform).
