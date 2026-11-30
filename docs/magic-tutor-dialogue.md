# `MagicTutorDialogue` (Mikasi)

The original `MagicTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java`), ported to
`world::content::lumbridge::magic_tutor_dialogue` and checked against its JVM corpus (`oracle/magic-tutor-dialogue`,
`fixtures/magic-tutor-dialogue`), which also compiles `GameInstructorPlugin` (docs/ranged-tutor-dialogue.md). The
three combat tutors together are docs/combat-tutors.md.

## What is ported

`MagicTutorDialogue`, the DialoguePlugin of Mikasi (NPC 4707), the Lumbridge magic tutor. Talk-to: the three options,
the basics (six pages, back to the options), making runes (one page, back to the options), Goodbye. Claim (`open` with
two arguments): the half-hour cooldown, then stage 99 and:

1. the scan of the 16 x 16 tiles from the player's location (x outer, y inner): per tile
   `GroundItemManager.get(558, player.getLocation().transform(x, y, 0), player)` and the same for 556, then
   `ground != null && ground.droppedBy(player) || second != null && second.getDropper() != null &&
   second.getDropper() == player`; a hit says "Someone seems to have dropped some (air or mind) runes on" / "the
   floor, perhaps you should pick them up to use them." (mind whenever a mind rune is on the tile);
2. fewer than two free inventory slots: `end()`, then "Not enough inventory space.";
3. mind runes in the inventory or the bank (not worn): "You have some mind runes already!", stage 69, whose Continue
   gives the 30 air runes unless air runes are held too; air runes: stage 70, the mirror;
4. `add(true)`, `add(false)`: 30 mind runes (558) and 30 air runes (556), each a game message ("Mikasi gives you 30 mind
   runes.") and the claim time `now + 1800000` when its add succeeds; then stage 99.

Kept quirks: two location reads per tile; `droppedBy` stores the player as the dropper; `getDropper()` is read twice;
the claim with no rune held opens no dialogue at all (only the two messages; the plugin stays open at stage 99 until
another dialogue replaces it or a Continue ends it); stages 69 and 70 end the dialogue after giving; "wil" is the
original's text.

## The corpus

`cargo xtask magic-tutor-dialogue-oracle --check` (Python, JDK 11) reproduces the fixture; `cargo test -p rs09-server
--test all suite::content_dialogues::lumbridge::magic_tutor_dialogue` replays it natively. 835 cases: 36 designed and 799 injected
failures; 2,860 actions, 407,329 recorded calls (a full scan is 1,024 of them). A claim that scans every tile is swept
over its last 24 calls only (the kit's `sweepLast`), so the scan's 1,024 repeated calls do not each make a failure case;
claims whose scan stops on the first tiles are swept whole.

The designed cases: Talk-to, the basics and making runes back to the options, Goodbye; the option's registration; the
cooldown; Claim and its Continue; at the claim time; runes the player dropped (mind at the first tile, air at the first
and the last tile, both on one tile), runes of another player and without a dropper, runes outside the scan; one free
slot; mind or air runes held or banked, both held, worn runes (not checked); no room after holding either, no room, room
for one; Talk-to on cooldown; the option or the dialogue not registered; Claim closed; opened without arguments; an
unhandled button.

What the failures cover: 175 fail Mikasi's and the plugin's own calls (`groundItem` 35, `location` 34, `containsItem`
30, `add` 14, `newItem` 14, `now` 13, `dmessage` 10, `setTutorClaim` 9, `freeSlots` 6, `tutorClaim` 4, `droppedBy` 2,
`dropper` 2, `npcHandlerPut` 2); the others fail the dialogue core's calls on his path.

## Services

The tutors' shared `tutors::Host` (docs/combat-tutors.md): the containers, `free_slots`, the claim time, the clock,
`transform`, `ground_item`, `dropped_by` and `dropper_is` (`getDropper()` compared by reference with the player); the
location is the dialogue DSLs' `location`. Mikasi's own `Host` trait is empty.

## In the live world

The class is marked live (its `PORT`, `live: true`): `Live::install_ported` registers it at boot (ClassScanner's DIALOGUE
branch, in scan order among the listed classes), so Talk-to (NPCTalkListener's `DialogueInterpreter.open(id, npc)`)
opens it. Its outside calls are answered by `world/live/ported/tutors.rs` (docs/combat-tutors.md): the canonical
inventory, bank and equipment through their listeners, the saved `GlobalData.tutorClaim`, the wall clock and the
ground item manager.

The live_world `mikasi` scenario: Talk-to shows the options and Goodbye ends; Claim gives 30 mind and 30 air runes with
both messages and no dialogue; a second Claim is refused by the cooldown; a second player holding five mind runes hears
"You have some mind runes already!" and the Continue gives the 30 air runes alone and ends the dialogue.

## Not covered

The corpus's ground items, containers, clock and claim time answer from the case. The live scenario does not drop runes
near Mikasi.
