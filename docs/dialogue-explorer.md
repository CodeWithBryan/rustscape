# Dialogue explorer

An automatic walk of every branch of a ported dialogue in the live world, with a report of how each branch ends.
A hand-written live scenario (`crates/server/tests/live_dialogues/<name>.toml`) checks one or two paths text by
text. The explorer checks that **every** path ends, and how. Porters run it before handing a port over
(docs/content-porting.md, recipe step 8). Reviewers run it to catch dead ends and crashes without writing a
scenario for each branch.

## Rules for changes

Read this section before changing the explorer, its target files or the live world's log tap.

- Run the explorer's own tests: `cargo test -p rs09-headless --lib explore` (the search over scripted trees, 4
  tests) and `cargo test -p rs09-headless --test dialogue_explorer` (the target files parse with known keys only, the
  level table; without `RS09_EXPLORE` the exploration itself is SKIPPED). The tap's tests are in
  `world/live/log_tap.rs` (`cargo test -p rs09-server --lib log_tap`).
- After changing the driver, the search or the tap, run a full exploration with the cache and the template:
  `RS09_EXPLORE=all RS09_EXPLORE_REPORT_ONLY=1 cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`.
  Then compare its summary with the last one (the PR that last changed it has it). A path that changed its end is
  either the change's intent or a regression.
- The explorer stays out of the normal runs. It is its own test binary in the headless crate, and it explores only
  when `RS09_EXPLORE` is set. It never joins `live_world`, whose run time it must not add to.
- The log tap only copies text. It sends nothing, changes no state, and costs one atomic load when off. Nothing in
  `rs09-server` enables it. Keep it that way: the tap is a test instrument, not a feature.
- A target file names state only through the save (location, inventory, skills, attributes, quest stages, ironman
  mode). It never
  uses a command or a server hook to set state: the run must start from what a real player's save can hold.
- Never loosen the hang wait to make a slow branch pass. A branch that needs longer than 12 ticks between screens is
  a finding, unless its pause is the original's own (and then the target's doc says so).

## Running it

```text
RS09_EXPLORE=all cargo test -p rs09-headless --test dialogue_explorer -- --nocapture
RS09_EXPLORE=gee-dialogue,harlan-dialogue cargo test -p rs09-headless --test dialogue_explorer -- --nocapture
RS09_EXPLORE=npc:2237 cargo test -p rs09-headless --test dialogue_explorer -- --nocapture
```

- `RS09_EXPLORE`: `all` (every target file), topics (`crates/headless/explore/<topic>.toml`), or `npc:<id>` (any
  NPC, at its first spawn in `data/configs/npc_spawns.json`, with the seed character's state), comma-separated.
- `RS09_EXPLORE_OUT`: where the report goes (default `target/dialogue-explorer`): `report.json` and `summary.txt`.
- `RS09_EXPLORE_REPORT_ONLY=1`: write the report and pass. Without it the test fails when any path is a problem
  (below).
- `RS09_EXPLORE_JOBS` (default 8): targets explored at once, each by its own character in the same world.
- `RS09_EXPLORE_DEPTH` (default 80 screens per path), `RS09_EXPLORE_RUNS` (default 150 paths per target),
  `RS09_EXPLORE_HANG_TICKS` (default 12 ticks without a change before a step is a hang).
- `RS09_LIVE_VERBOSE=1` prints the world's log as `live_world` does.

It needs the pinned cache (`assets/cache`) and the world data (`runs/startup-loaders-oracle/template`, or
`RS09_CACHE` / `RS09_STARTUP_WORLD`). Tests are headless: it never connects to a running server.

## Target files

`crates/headless/explore/<topic>.toml`, one per port, named by the port's `PORT.topic`. Each `[[target]]` is one
NPC in one state. Unknown keys are refused, so a typo cannot quietly drop the state a branch needs.

```toml
[[target]]
npc = 1834                   # the NPC type
at = [3169, 3176, 0]         # optional: where the character logs in (default: the NPC's first spawn)
label = "1000 coins"         # optional: names the state in the report (required to tell two targets of one NPC apart)
option = 0                   # optional: the NPC option slot that opens the dialogue (default 0, Talk-to)
inventory = [[0, 995, 1000]] # optional: [slot, id, amount]
skills = [[8, 99]]           # optional: [skill, level] (experience set to the level's first point)
attributes = { "tutorial:stage" = 72 }  # optional: saved attributes (integer, string or boolean)
quests = [[5, 10]]           # optional: [quest index, stage]
ironman = 2                  # optional: the save's ironManMode (0 none, 1 standard, 2 hardcore, 3 ultimate)
```

Add one target per state a branch depends on: with and without the coins a purchase needs, with the item a tutor
hands out, at the skill level a cape needs, at each quest stage the dialogue reads. A live port with no target file
is listed at the end of the summary as not explored.

## Design

- **World.** The test boots the live world in-process, exactly as `live_agent.rs` and `live_world.rs` do, and turns
  on the world's log tap (`world::live::log_tap`, `Running::log_tap`). A seed character logs in once. Every run's
  character is the seed's save, edited with the target's state and given a new name (`ex<target>r<run>`).
- **Driver.** The headless agent (`rs09_headless::agent`, the shared packet writers) logs the character in and
  waits for the NPC to be in view. It sends Talk-to, sent again up to three times while the NPC wanders off. Then it
  sends Continue (the chatbox's Continue child) or an option (the options chatbox's child `2 + index`).
- **Search** (`rs09_headless::explore`). Depth first over option choices. A run replays its prefix of choices, takes
  the first option past the prefix, and queues every other option there as a new prefix. State is restored by a
  fresh character per run, since the world has no save-state reset. Each run is one new path, so runs = paths.
  An options screen shown twice in one run ends it as a loop back to that menu, whose other options are already
  queued.
- **Steps.** After each packet the driver waits until the chatbox changes: a dialogue interface opened, closed or
  redrawn, an interface opened, or a packet error logged. It then reads the rest of the tick. When the chatbox
  closed, it waits two more ticks for a dialogue that opens after the close. Interface 137 (the chat the
  interpreter reopens on close) counts as closed.
- **Refusals.** The tap copies, per player, every `not_ported` answer and every log line written while that player's
  packets are handled or its tick runs, with the error a packet or tick answered. A line holding `content::REFUSED`
  ("not ported in the live world: ") is a refusal. Whether the chatbox is closed afterwards decides the dead-end
  rule. Any other packet or tick error is an error. New not-ported answers and game messages are kept as notes on
  the step. The answers every tick gives before Talk-to and the development mode's debug blocks are left out.

## Ends

Each path ends one way, from worst to best:

| End | Severity | Meaning |
| --- | --- | --- |
| `hang` | problem | nothing changed for the hang wait; the report says whether the chatbox is open |
| `refused-open` | problem | a named refusal left the dialogue open (breaks the dead-end rule) |
| `error` | problem | a packet or tick error that is not a refusal, a closed session, or a run that could not start |
| `no-dialogue` | problem | Talk-to opened nothing (three tries) |
| `stuck` | problem | a screen with neither Continue nor options |
| `refused-closed` | refusal | a named refusal, closed cleanly by the dead-end rule: a known gap |
| `depth-limit` | incomplete | the path ran past the depth limit; branches the run limit left are counted as unexplored |
| `closed` | ok | the dialogue closed normally |
| `interface` | ok | an interface outside the chatbox opened (a shop, the bank) |
| `loop` | ok | the dialogue went back to a menu already shown in the run |

`report.json` holds every path: its route, its choices, every screen (kind, title, lines), the move made on it, the
notes of each step, the end, and the inventory's change over the run. `summary.txt` gives each target's counts and
then every path that is not `ok`, worst first, with its route and last line.

## Limits

- One character, one world: a branch that needs a second player, a moving NPC's position, the time of day or a
  random draw is walked only as the run happens to meet it. A replay that meets a different menu than the run that
  queued it is marked `diverged`.
- State comes only from the target file. A branch behind state no target sets (a quest stage, an item) is not
  reached. Add a target for it.
- Input prompts (amounts, names) are not answered: a dialogue that opens one ends as a `hang` with the chatbox open
  until the driver learns to answer them.
- The explorer establishes how paths end in the live world, not that their texts match the original. The corpus
  (`cargo xtask <topic>-oracle --check`) and the hand scenario do that.
