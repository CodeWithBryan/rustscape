# Dialogue line wrap (an intentional difference)

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- Wrapping of dialogue lines too wide for the chatbox is an intentional
  difference, on by default (the owner's decision of 2026-11-30):
  `world.wrap_long_dialogue_lines`, world/dialogue/wrap.rs. Interpreter::new
  installs no wrap, so every oracle replay runs the original senders; only
  the live world passes it.

## Overview

Wrapping of dialogue lines too wide for the chatbox is an intentional
difference from the original, on by default (the owner's decision of
2026-11-30). `world.wrap_long_dialogue_lines = false` in the server
configuration switches it off and restores the original exactly.

## The original's behaviour

DialogueInterpreter picks the chatbox interface from the number of strings
it is given and puts each string, unsplit, into one line component:

| Sender | Interface |
| --- | --- |
| `sendDialogue(String...)` (and `sendPlainMessage`) | 209 + n (210-213) |
| `sendItemMessage(item, String...)` | 240 + n (241-244) |
| `sendDoubleItemMessage(first, second, String...)` | 240 + n |
| `sendDialogues(npc, ...)` | 240 + n (+4 with `hide`) |
| `sendDialogues(player, ...)` | 63 + n (+4 with `hide`) |

Every line component of those interfaces is one line tall (17 pixels) and
350 pixels wide (441 in 210-213), in font 497, measured from the pinned
cache. RT4's `Font.renderParagraphAlpha` wraps only in a component at least
two lines tall, so a string wider than 350 pixels is drawn past its line,
and a long one past the chatbox. The Woodsman tutor's
`sendItemMessage(1351, "Bronze axes are easy to get, simply go visit Bob in
his shop in Lumbridge, or talk to me if you have mislaid yours.")` is 778
pixels on a 350-pixel line. The original's own helpers avoid this by
splitting a single string with `DialUtils.splitLines` (54 visible units a
line): ContentAPI `sendDialogue`, `npcl`/`playerl`, DialogueFile's and the
DSLs' one-message forms. Content that passes its own strings does not.

The rust client draws the same as RT4 (crates/client/src/ui/font.rs
`paragraph`), so the fix is on the server and works for any client.

## What the wrap does

`world/dialogue/wrap.rs`, called at the top of the interpreter's senders
(`send_dialogue`, `send_plain_message`, `send_item_message`,
`send_double_item_message`, `send_dialogues`; every overload reaches one of
them):

- If no line is wider than 54 visible units (tags do not count, as in
  DialUtils), nothing changes: the caller's own line object is sent.
- Otherwise the lines are joined with a space and split again with the
  ported `DialUtils.splitLines` at 54 (`plain_dialogue::split_lines_untruncated`,
  the same splitter before its four-line truncation). The interface is then
  chosen for the new count, exactly as if the author had passed those lines:
  the calls are the original body's for that array.
- If the result would need more than four lines, or a line is null, or the
  splitter refuses the text, the dialogue is sent exactly as the original
  sends it. The first case is logged once per text through the dialogue
  host's log (`DialogueLineWrap`, Warn); nothing is truncated.

The whole dialogue is reflowed rather than each wide line split on its own:
content that split its text by hand at lines of 55-60 units (wider than the
line in pixels too) would otherwise keep one-word orphan lines ("…Only a
person who / has / achieved…"), and more dialogues would exceed four lines
(36 instead of 11 in today's content).

The limit counts characters, as DialUtils does, not pixels: 54 units fill
the 350-pixel line (a 55-unit line measured 351 pixels), but a narrow-glyph
line of 55 units can fit and is still reflowed. `@name`-style substitutions
in `sendDialogues` happen after the wrap, on the wrapped lines.

`sendOptions`, `sendPlaneMessageWithBlueTitle`, the scroll message, the
destroy-item interface and input prompts are not changed.

## The setting

`world.wrap_long_dialogue_lines` (boolean, default `true`) is a native-only
key: the pinned ServerConfigParser never reads it, so it is not among the
parsed world settings the config oracle compares, and a configuration
without it (every shipped one) means on. The live world reads it from the
loaded TOML at boot, as ContentAPI's `getServerConfig().getBoolean` reads a
content key (`world/live/boot.rs`); a value that is not a boolean refuses
the boot. No configuration file in the repository sets it.

```toml
[world]
wrap_long_dialogue_lines = false
```

## What stays the original

`Interpreter::new` installs no wrap; `Interpreter::with_line_wrap(.., None)`
is the same. Every JVM oracle replay (dialogue, plain-dialogue,
dialogue-dsl, input-prompt, the content oracles) builds its interpreters
with `new`, so the corpora run the original bodies on the original line
objects; the wrap sits outside them. Only the live world (`world/live/talk.rs`
`interpreter_of`) passes the world's `LineWrap`, and only when the setting
is on. `plain_dialogue::split_lines` is unchanged in behaviour: its body
moved into `split_lines_untruncated`, with the four-line truncation kept in
`split_lines`.

## Checks

```powershell
cargo test -p rs09-server --test all suite::dialogue_line_wrap::
cargo test -p rs09-server --test live_world
```

`suite::dialogue_line_wrap` records every host call: wrapped dialogues make
the original calls for the wrapped array; short ones, and every sender with
the wrap off, make the original calls; the more-than-four case logs once
and sends the original. live_world's `woodsman` scenario reaches the Bronze
axe line with the wrap on (243, three lines), and
`live_world_dialogue_line_wrap_off_sends_the_original_lines` boots a world
with it off (241, the whole string).

## What it changes today

Over the ported dialogue content (world/content and world/dialogue_dsl),
79 dialogues are reflowed and 11 are left as the original because they would
need more than four lines; 67 wide strings are split before the interpreter
(the DSLs' one-message forms) or are options, and do not change. The list is
in the pull request that introduced the wrap (CodeWithBryan/rustscape#89).
