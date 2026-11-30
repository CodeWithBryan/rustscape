# Data-driven live_world listener scenarios

Each `<name>.toml` here is a live_world scenario for a listener port (the
listener kit, docs/content-porting.md): `RS09_LIVE_SCENARIOS=<name> cargo
test -p rs09-server --test live_world` runs it alone, and the full run runs
every file after the dialogue scenarios, in name order. A listener port adds
its file here and edits nothing else. The runner is `listener_scenario` in
`../live_world.rs`.

```toml
at = [2897, 3533, 0]          # where the character logs in
character = "busysoldier"     # optional, at most 12 characters; default: the file name
inventory = [[0, 995, 100]]   # optional: [slot, id, amount] stacks in the save

[[step]]
npc = 1061                    # the target: an NPC of this type in view, or
scenery = [37009, 3192, 3273] # a scenery [id, x, y] on the character's plane
option = 1                    # the option's index in the definition (1 to 5)
message = "..."               # a game message the step must bring (substring)
interface = 403               # an interface the step must open
text = "..."                  # an interface text the step must send (substring)
loc = [37010, 3192, 3273]     # a scenery [id, x, y] the step must add
```

Each step needs one target and at least one expectation; it waits until every
expectation it names has arrived (an NPC that wanders is clicked again where
it now stands). The character is traceone's save moved to `at`. A check the
format cannot express is a coded scenario in live_world.rs.
