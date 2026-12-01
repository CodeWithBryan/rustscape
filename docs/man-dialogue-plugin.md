# The men and women (`ManDialoguePlugin`)

The original `ManDialoguePlugin` (`content/global/dialogue/ManDialoguePlugin.java`), ported to
`world::content::global::man_dialogue_plugin` and checked against its own JVM corpus (`oracle/man-dialogue-plugin`,
`fixtures/man-dialogue-plugin`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md. It is the first port of `content/global`: it added the area `world/content/global` (its
`mod.rs` and one `pub mod global;` line in `world/content/mod.rs`).

## What is ported

`ManDialoguePlugin`, a Java DialoguePlugin registered for all 18 of its `NPC_IDS` (1-6, the Lumbridge men and
women, and 16, 24, 25, 170, 1086, 2675, 2776, 3224, 3225, 3227, 5923, 5924), as the original's `getIds` returns them:
`newInstance`, `open` and `handle`.

- `open`: `npc = (NPC) args[0]`; a null NPC returns false; the player's "Hello, how's it going?" (HALF_GUILTY); then
  one `RandomFunction.random(0, 5)` draw (`content::random_between`: `RANDOM.nextInt(5)`, 0 to 4) as the stage, a 1
  becoming 0.
- `handle` (the button is not read): stage 0 "I'm very well thank you."; 2 "Who are you?", the player's "I'm a bold
  adventurer.", "Ah, a very noble profession."; 3 "I'm fine, how are you?", the player's "Very well thank you."; 4
  "No, I don't want to buy anything!"; 5 the new king (two lines, reached only by a draw of 5, which `nextInt(5)`
  never answers); each then 999, whose Continue ends it.

**The cider branch** of `open` (an `Item` second argument equal to `CIDER`: `Container.remove`, the Seers' Village
diary's `isComplete(0, 6)`/`updateTask`, the `diary:seers:pub-cider` attribute, the NPC's thanks) runs only when
`open` gets an Item argument. No caller of the pinned source passes one (Talk-to, NPCTalkListener's
`open(id, npc)`, passes the NPC alone), and a native dialogue argument has no Item variant. The port does not
guess at it: an argument named as an Item (`Arg::Other("Item")` or `Arg::Object("Item", _)`) is the named refusal
"ManDialoguePlugin.open's cider branch (...)" (docs/live-world.md), before anything of the branch runs. The
refusal is deliberately broader than the branch: the original enters it only when the Item equals `CIDER` and
`remove(CIDER)` succeeds, and otherwise falls through to the greeting, but a native Item argument carries nothing to
compare (`Arg::Other` has no item at all), so every Item argument is refused rather than guessed at. Its
attribute read (`Player.getAttribute(String, int)`) is on no shared host; the diary calls would have been
`content::Services::diary_*`, themselves refused live. Using a cider on these NPCs is CiderOnForester, a separate
DialogueFile ported live (docs/live-world.md, `usecider`).

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-to on any of the 18 ids opens it. The
live_world `lumbridgeman` scenario (`crates/server/tests/live_dialogues/lumbridgeman.toml`) talks to a man or
woman (1-6) from the castle courtyard over the protocol and receives "Hello, how's it going?"; the answer after it is
a draw of the live world's generator, so the scenario stops there (`end = "stay"`). It runs after half an hour of
other scenarios, in which the men wander: each Talk-to attempt picks the next man or woman in view, nearest first,
since a single man (3, north of the castle, its first version) had wandered where the walk could not reach him.

## The corpus

`cargo xtask man-dialogue-plugin-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/man-dialogue-plugin`; `cargo test -p
rs09-server --test all suite::content_dialogues::global::man_dialogue_plugin` replays it natively. 627 cases: 47
designed and 580 injected failures; 2,099 actions, 41,945 recorded calls. The designed cases: the greeting and its
draw; every stage a draw selects (0, 1 as 0, 2, 3, 4, and 5 through a draw of 5) line by line to its end and a
Continue after it; no draws listed (the stand-in's 0); two conversations in a row (two draws); a button and
interface that are not read; each of the other 17 ids and one outside `NPC_IDS` (7); an unregistered key; an open
without an NPC; a close mid-way; registration alone. 4 failures fail the port's own call (`RANDOM.nextInt`); the
rest fail calls of the dialogue core on its path.

## Services

- `RandomFunction.random(0, 5)`: `content::random_between`, over the shared `content::Services::random_next_int`
  (the live world's `RandomFunction.RANDOM`).
- `args.length`, `args[1] instanceof Item`: not calls; the argument slice.
- The cider branch's `Container.remove(CIDER)`, `Player.getAttribute`/`setAttribute` and the diary: not ported (the
  branch is refused by name, above). `CIDER` is a static constant, built by the JVM before any case and not recorded.

## Rules for changes

- Preserve the 627 cases. Keep the null-NPC `return false` before the greeting, the greeting before the draw, the
  one draw per `open`, the 1-to-0 fold, stage 5's body, and a button that is never read.
- Keep the cider branch a named refusal until `open` can receive an Item and the branch's attribute read and the
  Seers' Village diary have live answers; never answer it with a fabricated success.

## Not covered

The cider branch (no corpus case: no caller passes an Item); packet bytes; live answers beyond the greeting (the
draw is the live generator's).
