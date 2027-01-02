# Troll Stronghold (`TrollStronghold`, its dialogue files, `DadDialogue`, `TrollStrongholdListener` and its NPC classes)

The original Troll Stronghold (`content/region/asgarnia/burthorpe/quest/trollstronghold`): the quest class, the two
files Denulth and Dunstan open while it is under way, the troll champion Dad's dialogue and files, the listener and
the four NPC classes (`DadNpc`, `TrollGeneralsNpc`, `TwigNpc`, `BerryNpc`). Denulth starts it once Death Plateau is
complete (stage 1); opening the arena's entrance meets Dad (3), who is challenged (4) and beaten below 30 life points
(5); a troll general's prison key unlocks the prison (8); the cell keys from the guards Twig and Berry (pickpocketed
or dropped) free Mad Eadgar and Godric (9 or 10, then 11); Dunstan rewards his son's rescuer (100). Playable in the
live world: `tests/live_quests/troll_stronghold.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `TrollStronghold.kt` | `world::content::burthorpe::troll_stronghold` | the quests corpus (`oracle/quests`, the "troll" group) |
| `DenulthDialogueFile.kt`, `DunstanDialogueFile.kt` (this quest's) | `burthorpe::troll_stronghold_files`, opened by Death Plateau's `denulth_dialogue` and `dunstan_dialogue` | `denulth-dialogue`, `dunstan-dialogue` (the "troll" cases, TrollStronghold registered) |
| `DadDialogue.kt`, `DadDialogueFile.kt`, `DadNpc.kt`, `TrollGeneralsNpc.kt`, `TwigNpc.kt`, `BerryNpc.kt`, `TrollStrongholdListener.kt` | `world/live/troll_stronghold.rs` | the live scenario |

The quest class: the journal (before the start: Death Plateau, Agility 15, Thieving 30 and the all-met line; under
way: the climbing boots from stage 5 or held in either bank, the inventory or the equipment, each step's line by
stage) and `finish` (the title, the lamp's model, three reward lines, two Mysterious lamps by `addItemOrDrop`). Its
journal's `inBank` is the quests::Host service `api_in_bank` (the first stack of the id in the primary bank plus the
first in the secondary bank, as `getAmountInBank`).

The Denulth and Dunstan corpora compile this quest's files and TrollStronghold.kt beside Death Plateau's under the
quest kit's overlay; their "troll" cases register both quests.

## The live binding

`world/live/troll_stronghold.rs` installs TrollStrongholdListener's registrations in the source's order, DadDialogue
on NPC 1125 (the talk registry) and the NPC classes by id (`TrollStrongholdClass`, combat/behaviour.rs; the death
and tick hooks in subclasses.rs and npcs.rs):

- the arena entrance (3782/3783): DadDialogueFile(1) at stage 1 (stage 3), then through for a started quest, else
  "You need to start the Troll Stronghold quest."; the arena exit (3785/3786): DadDialogueFile(1) below stage 5 (it
  sets stage 3 again, as the original does at stage 4), else through;
- the prison door (3780 "unlock"): through from stage 8; else with the prison key stage 5 moves to 8, the key is
  removed and the door walked ("You unlock the prison door."); else "The prison door is locked.";
- Twig's (1128) and Berry's (1129) "pickpocket": the player locked (`lock()`: ActionLocks `lock_forever`), then a world pulse: level 30 Thieving (current)
  or the message (the player stays locked, as the original's); on its fourth run the original's roll
  (`ceil((level * 50 - 30) / 30 / 3 * 4) >= RandomFunction.random(99)`): the cell key at stages 8 to 10, else "You
  find nothing"; a failure is the guard's chat, its awake form for 50 ticks and its attack; the player unlocked;
- the cell doors (3765 Mad Eadgar's, 3767 Godric's; "unlock" or the cell key used): with the key (kept) the stage
  moves on (8 to 9 or 10, the other to 11), the prisoner's line, and his walk home (a `Pulse(0)`: to the cell door,
  through it, the two further walks, then out of sight and `startDeath(null)` to respawn; Godric's pulse alone
  counts its 100-tick failsafe, as the original's);
- the exit (3761: to 2827, 3646) and the secret door (3762: back in from stage 8, else "The door is locked.").

DadDialogue (stages 3 and 4: the challenge, Dad's attack with his life points reset, stage 4; from stage 5 "He
doesn't seem interested in talking right now.") and DadDialogueFile (1: the arena's warning, stage 3; 2: the
challenge; 3: his surrender, leaving or attacking him again, stage 5). DadNpc: `isAttackable` after NPC's (stage 3:
file 2, refused; 5 to 100: "You don't need to fight him again."), `checkImpact` after NPC's (under 30 life points
both combat pulses stop, stage 4 to 5, file 3 two ticks later), `finalizeDeath` (stage 4 to 5 after NPC's),
`handleTickActions`' `RandomFunction.roll(35)` (drawn, nothing done). TrollGeneralsNpc drops the prison key for a
killer at stages 1 to 7, TwigNpc and BerryNpc their cell key at 8 to 10 (before NPC's death); a sleeping guard wakes
when attacked and falls asleep again returning to its spawn, its life points kept.

A player's pickpocket pulse and Dad's surrender pulse are dropped at the player's logout; the prisoners' walks and the
guards' restores hold no player and run on.

Named dead ends (docs/live-world.md's list):

- the Dunstan file's spiked boots (its stage 41) lead to stage 42, which has no case: the chatbox stays open, the
  original's own end (the explorer reports the path as a hang);
- TrollheimPlugin (content/region/asgarnia/trollheim/handlers/TrollheimPlugin.java: the climbing rocks between Death
  Plateau and the arena, the stronghold's entrances, its stairs) is not ported: the scenario reaches the arena and
  the stronghold's floors with `goto` (the original's `::tele`). No ported action sets stage 7 (the original has
  none either).

## Rules for changes

- Run `suite::quests`, `suite::content_dialogues::burthorpe::`; the quests corpus and the denulth-dialogue and
  dunstan-dialogue corpora (`cargo xtask <topic>-oracle --check`, JDK 11).
- The live steps are walked by `tests/live_quests/troll_stronghold.toml` (`RS09_LIVE_SCENARIOS=troll_stronghold`,
  docs/live-world.md); keep it passing. The explorer targets are `crates/headless/explore/denulth-dialogue.toml`,
  `dunstan-dialogue.toml` and `dad-dialogue.toml`.
- Registering TrollStronghold (world/live/quests.rs' PORTED) changes what reads its stage elsewhere (the God Wars
  entrance, Desert Treasure's requirement, farming): they now see a real quest.
