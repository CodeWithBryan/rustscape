# Brimhaven Agility Arena dialogues (`world::brimhaven_dialogues`)

Scope: the pinned `content/region/karamja/brimhaven/dialogue/CapnIzzyDialogue.kt`
and `PirateJackieDialogue.kt`, the two DialogueFiles BrimhavenListeners opens:
`CapnIzzyDialogue(0)` (Cap'n Izzy's "talk-to"), `(1)` (the entrance ladder
3617 without the "capn_izzy" attribute), `(2)` ("pay") and
`PirateJackieDialogue()` (her "talk-to").

| original | here |
|---|---|
| `CapnIzzyDialogue.handle` with `it` 0, 1, 2 | `handle(Dialogue::Izzy(it))` |
| `PirateJackieDialogue.handle` | `handle(Dialogue::Jackie)` |
| the files' outside calls (DialogueFile members, ContentAPI, Skillcape, AchievementDiary) | `Host` |

## Rules for changes

- Run `cargo xtask brimhaven-dialogues-oracle --check` (JDK 11) and `cargo
  test -p rs09-server --test all suite::brimhaven_dialogues::`; the live
  binding runs live_world's `brimdialogues` scenario and the dialogue
  explorer's `brimhaven-dialogues` target file
  (`RS09_EXPLORE=brimhaven-dialogues`). Preserve the 42 cases (419
  operations).
- Keep the original's quirks: the stage-35 fee shows the item dialogue, then
  at once the NPC's "May the wind be in ye sails!" over it (both sent, stage
  END), then the message and `/save:capn_izzy`; a refused fee in the talk
  ends the file before its message, while "pay" (`it` 2) leaves the file
  open with only the message; "pay" never reads the stage, so every further
  Continue runs it again; a button with no branch changes nothing; the
  master's fourth option asks "May I buy..." (stage 40), the others' asks
  about the cape (stage 50, a `sendNormalDialogue` of a fresh NPC 437);
  Jackie's trade sends her line, sets END, ends the file, then opens
  interface 6; her diary question asks `canClaimLevelRewards`, then
  `canReplaceReward`, then shows four options.

## Evidence, and what it does not show

- `fixtures/brimhaven-dialogues/oracle.jsonl` (42 cases, 419 operations)
  is recorded by `oracle/brimhaven-dialogues/generate.py` (`cargo xtask
  brimhaven-dialogues-oracle`): both files and DialogueConst compiled
  unchanged over recording adapters (DialogueFile's `npcl`, `playerl`,
  `options`, `sendNormalDialogue` and `end`; ContentAPI's attributes,
  inventory, item dialogue, message and interface calls; Skillcape;
  AchievementDiary). Each case opens a file and sends Continue or option
  buttons; the stage after each and every recorded call are compared.
  `tests/brimhaven_dialogues.rs` replays every case over this module. The
  cases: every option of the talk for a master of Agility and not, the fee
  (already paid, short, a refused removal, paid), the cape purchase (cannot
  afford, short, no room, two slots), the ladder and pay files paid and
  not, Jackie's every option and her diary answers.
- What it does not establish (`scope` in the provenance): the dialogue
  interpreter, the line splitting, interfaces, containers, the attribute
  store, the skillcape purchase and the diary rewards in a world.

## Live world

`world/live/items/brimhaven_dialogues.rs`: `BrimFile`, a native
DialogueFile of the player's interpreter, opened from BrimhavenListeners'
handlers (`brim_listener_on` in items/agility.rs) with the NPC for the
three NPC options and without one for the ladder. The host: the file's
stage, `npcl`/`playerl`/`options`/`end`, the interpreter's `sendDialogues`
for `sendNormalDialogue(NPC(id), ...)` (a fresh NPC of a definition without
child ids shows itself; a morphing one is refused), ContentAPI over this
world for the attribute, the inventory, the message and `openInterface`,
`sendItemDialogue` as the interpreter's `sendItemMessage`, and the static
level for `Skillcape.isMaster`. Refused by name: `Skillcape.purchase`
(skillcape content) and the AchievementDiary reward calls (diary rewards),
so an Agility master's purchase and Jackie's diary claims end in a named
refusal.

live_world `brimdialogues`: `izzyladder` (the ladder without the fee: the
parrot and Cap'n Izzy turn him away), `izzypay` (the talk's fee: the
coins gone, the message, then the ladder down to the arena) and
`jackietalk` (the trade option opens the ticket exchange).

## Not ported

The skillcape purchase and the Karamja diary rewards (refused, above).
