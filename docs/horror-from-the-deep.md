# Horror from the Deep (`HorrorFromTheDeep`, its dialogues, listeners and fights)

A port in the quest-content kit (docs/quest-kit.md). The quest class and the four dialogue classes the quest talks
through are ported, each checked against a JVM corpus. The quest's `InteractionListener` lambdas
(`HorrorFromTheDeepListeners`), the strange wall's interface and dialogue, the bookcase's dialogue, the two
Dagannoth cutscenes and the two fights (`DagonnothBabyNPC`, `DagannothMotherNPC`) are written over the live world
in `world/live/horror_from_the_deep.rs` with the original's messages, ids, checks and their order: no corpus checks
them (see "The live binding"). What is left out is listed under "Not ported".

| Original (`content/region/fremennik/lighthouse/`, except where named) | Module (`crates/server/src/world/content/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `quest/horror/HorrorFromTheDeep` | `lighthouse/horror_from_the_deep.rs` | `quests` (docs/quests.md), and run by every corpus below | 107,302 in all |
| `dialogue/LarrissaDialogue` (1336, 1337) | `lighthouse/larrissa_dialogue.rs` | `larrissa-dialogue` (docs/larrissa-dialogue.md) | 831 |
| `fremennik/barbarianoutpost/dialogue/GunnjornDialogue` (607) | `barbarianoutpost/gunnjorn_dialogue.rs` | `gunnjorn-dialogue` (docs/gunnjorn-dialogue.md) | 672 |
| `quest/horror/JossikLighthouseDialogue` (1335, injured) | `lighthouse/jossik_lighthouse_dialogue.rs` | `jossik-lighthouse-dialogue` (docs/jossik-lighthouse-dialogue.md) | 664 |
| `dialogue/JossikDialogue` (1334, after the quest) | `lighthouse/jossik_dialogue.rs` | `jossik-dialogue` (docs/jossik-dialogue.md) | 1,375 |

The four dialogue corpora compile their source unchanged over the listener kit, the quest overlay
(`oracle/quest-kit`) and `oracle/horror-from-the-deep-kit` (its stand-ins: `Node`'s casts, `Player.inCombat`, the
two cutscenes' `start` recorded, and for JossikDialogue `GodBook`, `GlobalData`'s god book members and the
`Container`/`Item` members `GodBook.java` compiles against). Every class is registered live (`PORT.live`), and
`HorrorFromTheDeep` is in `live::quests::PORTED`.

## What is ported

- `HorrorFromTheDeep`: `Quest(HORROR_FROM_THE_DEEP, 77, 76, 2, [34, 0, 1, 10])`, its journal at every stage (the
  seven varbits of varp 351 read in the source's order, the Agility 35 requirement line), `updateVarps` (varbit 34
  from the stage, 10 from stage 10 on: no longer a named skip), `reset` (the three attributes, varp 351 at 0) and
  `finish` (the rusty casket zoomed, 2 Quest Points, 4,662 Ranged, Magic and Strength experience).
- Larrissa at every stage (the start, the bridge/key branches, inside, the lamp, the fight, the thanks); Gunnjorn's
  key (and its no-space branch); injured Jossik (the story and `DagannothCutscene`, the mother's
  `DagannothBossCutscene`, "You are too busy to talk to Jossik."); the lighthouse Jossik's shop, prayerbooks (the
  lost books returned, a damaged book sold for 5,000 coins) and the casket read as one of three gods.

## The live binding

`world/live/horror_from_the_deep.rs` (no corpus; it runs in live_world's `horror_from_the_deep` scenario):

- `HorrorFromTheDeepListeners`: the bookcase (BookcaseDialogue's three books), the iron ladders down (4383) and up
  (4412), the Dagannoth Kings' ladder up (10194, after the quest), the doorway (4577: the key and bridge checks, the
  autowalk, the teleport to the quest's lighthouse), the lighting mechanism's tar, tinderbox and molten glass (the
  lit mechanism 4587 for 200 ticks, stage 4 when all three are done), the strange walls' study (interface 142 and
  `StrangeWallInterface`'s models), the wall's items (`StrangeWallDialogue`: four runes, the 28 arrows, the six
  swords; stage 5 a tick after the sixth), the one-way strange doors, the bridge's planks (hammer, 30 nails, the
  queued hammering) and the crossing (three force movements).
- `DagannothCutscene` and `DagannothBossCutscene` over the Kotlin Cutscene utility (`world/activities/cutscene.rs`),
  their END callbacks starting the fights.
- `DagonnothBabyNPC` (1347) and `DagannothMotherNPC` (1351-1356): made per player, attacking their target every
  tick, gone when the target leaves or is more than 25 tiles away, attackable only by their target ("It's not after
  you..."); the mother's colour drawn every 30 ticks (`DagannothType.next()`: Kotlin's `values().random()`, i.e.
  `Random.Default`, the world thread's `ThreadLocalRandom.nextInt(6)`, not `RandomFunction.RANDOM`) with her chat and sound, and only
  her colour's weakness hurting her (air, water, fire or earth spells, ranged for green, melee for orange: the
  maximum hit, else none). The baby's death opens Jossik's next line; the mother's finishes the quest, teleports
  the player to 2515, 4625, 1 and gives the casket (or the `needs-casket` attribute when the inventory is full).

- ContentAPI calls whose members the live ContentAPI binding does not answer go to the live world directly, as
  the original's bodies do: StrangeWallDialogue's `sendDialogueOptions` (the live interpreter's `sendOptions`),
  the finish's `lockInteractions` (the native interaction lock) and the face towards Jossik after the Dagannoth
  (`Entity.face`, the player's face-entity mask); `setTitle`'s `sendInterfaceConfig` is bound in the ContentAPI
  binding (docs/content-api.md).

- A player who logs out during either cutscene: the "cutscene" logout listener ends it (its end pulse clears the
  cutscene's NPCs); a timed stage or the END callback that comes after is skipped for the departed player. The
  original runs them on a Player object whose session is closed and its fight NPC poofClears at its first tick, so
  nothing observable is lost (the dialogue explorer's parallel runs log out mid-cutscene).

Named deviations, in the module's header: StrangeWallInterface's `onOpen` runs right after the study's
`openInterface`; the cutscenes' ten-tick transform restores are not submitted (each cutscene clears its NPCs
first); the `NPC(1334)`/`NPC(1335)` the original makes to open a dialogue are the world's Jossik of that id; the
fights' NPCs are kept in `HftdWorld::bosses` in place of their `target` attribute, and a logout clears its player's
NPC; `DagannothMotherNPC.isSpawned` is never set by the original, so its re-attack branch never runs (kept).

The outside classes that check the quest were ported before and read the native stage: the god books' equip gate
(`ItemQuestRequirementListener`, `global_items2`), the quest tab's name (`QuestTabUtils`), the POH bookcase's
three books (`Storable`, `construction/storage.rs`), the Dagannoth slayer task (`Tasks.DAGANNOTHS`) and
`Requirement.HORROR_DEEP` (Agility 35).

## Refused by name in the live world

- The three books' "read" (`JossikJournal`, `AncientDiary`, `LighthouseManual`): `content::refused`, listed in
  docs/live-world.md's dead ends. The books themselves are given by the bookcase.
- `GodBookPlugin` and `GodBookListeners` (pages into the damaged books, preaching) are not ported: the damaged book
  Jossik gives cannot be completed yet.

## Not ported

- The god books' page insertion and preaching (above). Nothing of the quest's own path depends on them: the quest
  completes, and Jossik's casket swap and shop work.

## The live scenario

`crates/server/tests/live_quests/horror_from_the_deep.toml` plays the quest live end to end (about 7 minutes,
most of it the mother's colour draw), from Larrissa's first line to Jossik's damaged Holy Book with real actions:
Larrissa's start, both bridge halves mended (the west half crossed on its new plank), Gunnjorn's key, Larrissa
told, the doorway, Larrissa inside, the mechanism's tar, tinderbox and glass, the ladder down, the wall studied and
its six items placed, the strange door, the cavern ladder down to Jossik, Jossik's story, the Dagannoth's cutscene
and fight, the mother's cutscene and fight, the finish, and the casket read as Saradomin. Between areas it moves
with `goto` (the travel is not the quest's). A `pause` follows each cutscene's start, so the attack finds the fight's
NPC, not the cutscene's. The mother is hurt only in her orange form (melee), drawn one time in six every 30 ticks,
so her attack waits up to ten minutes (`within = 600`); the runner gained that, and a pick's `message` for the
wall's "Yes", which closes the chatbox. Her first draw can come before the attack step begins (the 15-tick pause
and her first world tick divisible by 30), so the step names all six forms (`forms`) and attacks her in whichever
she has: waiting for her spawn form (1351) alone timed out the step's 30 s view wait whenever she had left it (reproduced
alone; roughly one run in three). About 2% of runs still draw too few orange forms in the ten minutes, with half of
the swings missing (a miss's maximum hit is 0, so the original's `estimatedHit = maximumHit` stays 0); that is the
original's own draw.

Map facts the scenario and the explorer targets depend on (read from the pinned cache):

- The lighting mechanism (4588) is a solid 4x4 object at 2443, 4599, 2 (it covers 2443-2446, 4599-4602): a player
  standing inside its footprint cannot path out of it and gets "I can't reach that.", as in the original. The
  scenario stands at 2447, 4600, 2, east of it.
- The strange doors' room is on plane 1, the cavern with injured Jossik (2518, 4633, 0) and both fights on plane 0.
  The ladder between them is 4485 at 2515, 4630, 1 ("Climb", the generic ClimbActionHandler, which lands at
  2515, 4632, 0 by the ladder 4413 below). 2518, 4631, 0 has a wall on its north edge: Jossik cannot be reached
  from it.
- The strange door's autowalk locks the player: a click sent before the lock ends is dropped (the scenario pauses
  four ticks before the cavern ladder).

## Rules for changes

- Run `suite::quests::`, `suite::content_listeners::lighthouse::`,
  `suite::content_listeners::barbarianoutpost::gunnjorn_dialogue` and the oracles `quests`, `larrissa-dialogue`,
  `gunnjorn-dialogue`, `jossik-lighthouse-dialogue` and `jossik-dialogue` with `--check` (JDK 11). Preserve the
  831, 672, 664 and 1,375 cases.
- A change to `world/live/horror_from_the_deep.rs` (no corpus) runs the live_world `horror_from_the_deep` scenario
  and keeps the original's messages, ids and check order.
- `oracle/horror-from-the-deep-kit`'s `load(god_book=True)` patches only the JossikDialogue build (GodBook.java's
  static import of `isQuestComplete` moves that member from the overlay's ContentAPIContent.kt to ContentAPI.kt);
  the other three corpora build without it.
- Run the dialogue explorer on the four target files:
  `RS09_EXPLORE=larrissa-dialogue,gunnjorn-dialogue,jossik-lighthouse-dialogue,jossik-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`.
