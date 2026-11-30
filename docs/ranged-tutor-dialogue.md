# `RangedTutorDialogue` (Nemarti) and `GameInstructorPlugin`

The original `RangedTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java`) and the
Claim option `GameInstructorPlugin` (`content/region/misthalin/lumbridge/handlers/GameInstructorPlugin.java`), ported
to `world::content::lumbridge::ranged_tutor_dialogue` and `world::content::lumbridge::game_instructor` and checked
against their JVM corpus (`oracle/ranged-tutor-dialogue`, `fixtures/ranged-tutor-dialogue`). The three combat tutors
together are docs/combat-tutors.md.

## What is ported

- `RangedTutorDialogue`, the DialoguePlugin of Nemarti (NPC 1861), the Lumbridge ranged tutor. Talk-to (`open` with one
  argument): the three options, the basics (seven pages), fletching (six pages and the player's line, back to the
  options), Goodbye. Claim (`open` with two arguments): the half-hour cooldown (`tutorClaim > currentTimeMillis()`: the
  four "cheeky people" lines, then "So, every half an hour..."), then stage 99 and the refusals in order (the bow in the
  inventory, the bank, worn; the arrows in the inventory, the bank, worn), fewer than two free inventory slots
  (`end()`, then "Not enough inventory space."), the training shortbow (9705) with its item message and the claim time
  `now + 1800000`; the next Continue gives `new Item(9706, 25)` with its item message and the claim time again.
- `GameInstructorPlugin`: `newInstance` puts itself under "option:claim" in the definitions of 4707 and 1861; `handle`
  opens `open(npc.getId(), npc, true)` for "claim" and answers true for every option.

`BOW` and `ARROW` are instance fields: every constructor builds them after the DialoguePlugin constructor, so each
Claim and Talk-to records two `new Item`. The prototype is made without a host, so its two run at its first `getIds()`,
which is `init()`: the next recorded call after the constructor in the original too.

Kept quirks: the claim time is read before the clock; a refused bow add answers true with stage 99 and nothing shown;
a refused arrow add stays at stage 230, so every Continue retries it; Talk-to ignores the claim time; the cooldown text
names "the Ranged Combat tutor" (Nemarti says it of himself); "wether" and "arround" are the original's text.

## The corpus

`cargo xtask ranged-tutor-dialogue-oracle --check` (Python, JDK 11) compiles both sources unchanged over the dialogue
content kit and reproduces the fixture; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::ranged_tutor_dialogue`
replays it natively. 715 cases: 29 designed and 686 injected failures; 2,447 actions, 38,019 recorded calls.

The designed cases: Talk-to, the basics, fletching back to the options, Goodbye; the option's registration; Claim, its
arrows and its end; the cooldown (and its text), at and after the claim time; the bow or the arrows in each of the three
containers; one and two free slots; no room for the bow, no room for the arrows; Talk-to on cooldown; the option or the
dialogue not registered; Claim closed mid-way; another option name; opened without arguments; an unhandled button.

What the failures cover: 99 fail Nemarti's and the plugin's own calls (`containsItem` 39, `newItem` 26, `now` 12,
`tutorClaim` 10, `add` 4, `freeSlots` 3, `setTutorClaim` 2, `npcHandlerPut` 2, `dmessage` 1); the others fail calls of
the dialogue core and the interpreter's open on their path.

## Services

The tutors' shared `tutors::Host` (docs/combat-tutors.md): `contains_item`, `add_item`, `free_slots`, `tutor_claim`,
`set_tutor_claim`, `current_time_millis` and `put_npc_option_handler`; the packet dispatch's message is the dialogue
DSLs' `dispatch_message`. Nemarti's own `Host` trait is empty.

## In the live world

The class is marked live (its `PORT`, `live: true`): `Live::install_ported` registers it at boot (ClassScanner's DIALOGUE
branch, in scan order among the listed classes), so Talk-to (NPCTalkListener's `DialogueInterpreter.open(id, npc)`)
opens it. Its outside calls are answered by `world/live/ported/tutors.rs` (docs/combat-tutors.md): the canonical
inventory, bank and equipment through their listeners, the saved `GlobalData.tutorClaim`, the wall clock and the
ground item manager.

`GameInstructorPlugin` is listed in `content::LIVE_NPC_OPTION_HANDLERS`: `install_ported` runs its `newInstance` in
scan order, which stores one handler object under "option:claim" in the definitions of 4707 and 1861
(`walk.npc_definition_handlers`); the NPC's InteractPlugin finds it there before OPTION_HANDLERS, the legacy
interaction walks to the NPC (OptionHandler's null `getDestination`) and the arrival runs its `handle` with the whole
world (`world/live/ported/npc_options.rs`).

The live_world `nemarti` scenario: Talk-to shows the options and Goodbye ends; Claim (option slot 2 of the cache
definition) gives the bow (241, 9705 in the inventory), Continue the 25 arrows (241, 9706 x25), Continue ends; a second
Claim is refused by the cooldown (244, then 243); a second player already holding the bow, walking to Nemarti from a
diagonal tile, is refused with "You have a training bow in your inventory." and gets no arrows.

## Not covered

The corpus runs over the kit's recording stand-ins (containers, clock and claim time answer from the case); the
InteractPlugin lookup that reaches the handler is the harness's. Not packet bytes or real definitions.
