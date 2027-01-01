# Nature Spirit (`NatureSpiritQuest`, its dialogues and files, `NSListeners`, `MorytaniaListeners`, the ghasts)

The original Nature Spirit (`content/region/morytania/quest/naturespirit`): the quest class, the nature spirit's
and Filliman's dialogue plugins, Drezel's `NSDrezelDialogue` (opened by Priest in Peril's
`DrezelMonumentDialogue`), the journal's and Filliman's completion DialogueFiles with their pulses, and, in the
live world only, the quest's listeners, the swamp gate, the warning interface, the blessed sickle's bloom,
`FillimanTarlockNPC` and `MortMyreGhastNPC`. Playable end to end in the live world:
`tests/live_quests/nature_spirit.toml` walks every stage on the way (0 to 100) with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `NatureSpiritQuest.kt` | `world::content::morytania::nature_spirit` | the quests corpus |
| `NatureSpiritDialogue.kt` (with `SickleBlessPulse`) | `world::content::morytania::nature_spirit_dialogue`, the pulse in `world/live/nature_spirit.rs` | `nature-spirit-dialogue` (1,366 cases) |
| `NSTarlockDialogue.kt` (with its `Pulse(4)`) | `world::content::morytania::nstarlock_dialogue`, the pulse in `world/live/nature_spirit.rs` | `nstarlock-dialogue` (4,561 cases) |
| `NSDrezelDialogue.kt` (with `BlessingPulse`), `NSListeners.kt`'s `NSJournalDialogue`, `FillimanCompletionDialogue` (with `CompleteSpellPulse`) | `world::content::morytania::nature_spirit_files`, the pulses in `world/live/nature_spirit.rs` | `nature-spirit-files` (2,190 cases) |
| `DrezelMonumentDialogue`'s Nature Spirit branches | `world::content::misthalin::drezel_monument_dialogue` (docs/priest-in-peril.md) | `drezel-monument-dialogue` (990 cases) |
| `NSUtils.kt` | the quest class's helpers (`has_placed_fungus`, `has_placed_card`, `cleanup_attributes`), `castBloom`, `activatePouch` and the ghast count in `world/live/nature_spirit.rs` | the corpora, the live scenario |
| `NSListeners.kt`, `MorytaniaListeners.kt` with `warningInterface`, `SilverSicklePlugin.java`'s "cast bloom", `FillimanTarlockNPC.kt`, `MortMyreGhastNPC.kt` | `world/live/nature_spirit.rs` | the live scenario |

The dialogues' corpora run on the nature-spirit kit (`oracle/nature-spirit-kit/kit.py`: the quest kit's overlay
with Nature Spirit's patches and stand-ins: `ContentAPINatureSpirit`, `NSUtils`, `NSListeners` with the two
DialogueFiles and `CompleteSpellPulse` as `ORIGINAL_METHOD` copies, a compile-only `MortMyreGhastNPC`). The pulses'
submissions are recorded (`lockAll`, `submitPulse`, `pulseRun`); their bodies have no corpus and run live.

## The live binding

`world/live/nature_spirit.rs` runs the dialogues' services (the locks, the location-to-location projectiles and
the four pulses) and installs, in the source's order:

- MorytaniaListeners: the swamp gates' (3506, 3507) "open": from the swamp side (y 3457) the autowalk door, the
  message, the swamp decay timer's removal and Ulizius's chat; from outside with the quest started the gate kept for
  the warning interface (580); otherwise Ulizius's refusal. The grotto exits (3525, 3526) teleport outside.
  `warningInterface`: button 17 walks through the kept gate, 18 closes, both forget the gate.
- NSListeners: the grotto tree's look-at and search (the journal once, `/save:ns:grotto_searched`), the entrance
  (below 55 Filliman's spirit made at 3440, 3336; then the grotto's two planes), the grotto altar's search at 55
  (FillimanCompletionDialogue), the three stones' search, the wishing well (shop 241 after Nature Spirit and Wolf
  Whistle), the journal's read, the washing bowl's take (the mirror left under it) and the mirror's
  (`/save:ns:mirror_taken`), the druidic spell's cast (castBloom), the druid pouch's fill (pears, stems, fungi from
  stage 75), the silver sickle on the altar of nature, the pouch on a ghast (activatePouch), the used spell and the
  fungus on their stones.
- SilverSicklePlugin's "cast bloom" (stage 75 or later: animation 9021 and castBloom).
- FillimanTarlockNPC's tick (the spirit the entrance makes goes, `poofClear`, after 100 ticks; never walks) and
  MortMyreGhastNPC's tick (a sleeping ghast's life siphon on a random player within 5 not in combat, one roll in
  35: the pouch, else the first food rotted, else a miss or a 3-6 hit; a woken ghast out of combat for over 10
  ticks sleeps again) and finalizeDeath (after NPC's: a woken ghast sleeps again, its player killer's count goes up
  with its message and 30 Prayer experience).

Named deviations:

- The pulses (SickleBlessPulse, BlessingPulse, Filliman's `Pulse(4)`, CompleteSpellPulse, activatePouch's world
  pulse) run as this module's pulses each tick, not in the Pulser or the player's PulseManager; a player who
  leaves drops theirs. SickleBlessPulse's `locs.random()` draws from the world's RandomFunction.
- SilverSicklePlugin's "cast bloom" (an OptionHandler) is installed as an item listener on 2963; its "operate"
  stays refused (docs/skillcapes.md).
- MortMyreGhastNPC's MovementPulse to the player is not run: the siphon's animation and body run at once.
  The constructor's `isAggressive` (by id) is not set: the NPCs keep their definitions' aggression.
- FillimanTarlockNPC and MortMyreGhastNPC are matched by the NPC (the entrance's spirits) and by id (1052, 1053).
- `swampgate` is kept in this module's state, not as a player attribute (it holds a scenery node).
- The journal opens with `openDialogue` (the interpreter's open of a DialogueFile with no NPC).
- NatureSpiritDialogue's stage 201 ("The nature spirit gives you an empty pouch.", stage 75) is an item dialogue
  only: the original adds no pouch, and neither does the port. The scenario's save holds the empty pouch.
- MortMyreGhastNPC.attemptLifeSiphon runs NSUtils.activatePouch first, so a ghast that siphons within the three
  ticks after the pouch is used on it is transformed twice (`transform(id + 1)`: 1054, Ulizius), as in the
  original. The scenario's attacks wake another ghast then (`wake`, tests/live_quests/README.md). The transformed
  NPC is still a MortMyreGhastNPC (the tick is dispatched by its original id, 1052), so Ulizius returns to sleep
  out of combat after 10 ticks as the original's handleTickActions does. Every siphon spends a pouch charge, so
  the scenario blooms the swamp six times and fills the pouch to 18 before it wakes the three ghasts (nine charges
  ran out once in a full live_world run).

## Explorer targets

`crates/headless/explore/nature-spirit-dialogue.toml` (the nature spirit, every stage it reads) and
`nature-spirit-files.toml` (Drezel's files at the monument) were run. NSTarlockDialogue has no target file:
Filliman (1050) has no spawn (the grotto entrance makes him and he goes after 100 ticks), so the explorer cannot
reach him; the `nature_spirit` live scenario walks his dialogue from stage 10 to 55 and the nstarlock-dialogue
corpus checks every branch.

## Not ported (refused by name in the live world)

- The grotto bridge's "jump" (3522, MorytaniaListeners: `AgilityHandler`'s jump and fall into the swamp): the
  listener answers the refusal; the scenario moves by goto.
- The secateurs on the nature spirit (NSListeners: Fairytale I - Growing Pains's requirement and the magic
  secateurs).
- SilverSicklePlugin's "operate" (docs/skillcapes.md).
- `SwampDecayTimer` (MorytaniaListeners removes it by its identifier; the timer itself is not ported).

## Rules for changes

- Run `suite::quests`, `suite::content_dialogues::morytania`, `suite::content_dialogues::misthalin::drezel` and
  `suite::content_listeners::dialogue_files`; `cargo xtask nature-spirit-dialogue-oracle --check`,
  `nstarlock-dialogue-oracle --check`, `nature-spirit-files-oracle --check`, `drezel-monument-dialogue-oracle
  --check` and the quests corpus (JDK 11).
- The live binding is walked by `tests/live_quests/nature_spirit.toml` (`RS09_LIVE_SCENARIOS=nature_spirit`,
  docs/live-world.md); keep it passing. Its swamp steps wait for the stacks they `has`, never the whole inventory:
  a ghast may rot the pies at any time.
- The kit's stand-ins copy the original with `ORIGINAL_METHOD`; never hand-copy a method into them.
