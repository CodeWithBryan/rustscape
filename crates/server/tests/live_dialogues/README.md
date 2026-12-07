# Data-driven live_world dialogue scenarios

Each `<name>.toml` here is a live_world scenario: `RS09_LIVE_SCENARIOS=<name>
cargo test -p rs09-server --test live_world` runs it alone, and the full run
runs every file after the coded scenarios, in name order. A content port adds
its file here and edits nothing else (docs/content-porting.md, step 7).
The runner is `dialogue_scenario` in `../live_world.rs`.

```toml
npc = 4904                 # the NPC type to talk to (must be in view of `at`),
                           # or a list of types (`npc = [1, 2, 3]`), any of
                           # which will do. Each Talk-to attempt picks the next
                           # NPC of those types in view, nearest first, so one
                           # that has wandered out of reach is not retried.
at = [3228, 3252, 0]       # where the character logs in
character = "smelttutor"   # optional, at most 12 characters; default: the file name
inventory = [[0, 995, 100]]  # optional: [slot, id, amount] stacks in the save
items = 0                  # optional: the inventory's stack count after the steps
holds = [[33, 1]]          # optional: exactly these [id, amount] stacks after the steps
end = "close"              # optional: "close" (default: the last Continue closes
                           # the chatbox, nothing more is said) or "stay"

[saved]                    # optional: after the logout, the save holds these
"/houseData/location" = "1"  # JSON pointers with these values (any JSON type)

[[step]]
press = "talk"             # "talk" (Talk-to), "next" (Continue on the last
                           # chatbox) or "pick" (the option `option`)
option = "..."             # for "pick": the option's exact text
expect = "..."             # a text the step must send (substring)
chatbox = 64               # the interface it is sent to: 241-244 NPC lines,
                           # 64-67 player lines, 228/230/232/234/236 options
lines = ["...", "..."]     # optional: exact texts sent in this order by the step
```

The character is traceone's save moved to `at`. Scenarios that need more (a
save edit, a second player, a check of frames) stay coded in live_world.rs.
