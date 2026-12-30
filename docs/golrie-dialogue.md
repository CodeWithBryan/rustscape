# GolrieDialogue

The original GolrieDialogue (`content/region/kandarin/quest/waterfall/GolrieDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/golrie-dialogue`, `fixtures/golrie-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(GOLRIE_306, NPC, "talk-to")` opening `GolrieDialogueFile(null)` (a `DialogueLabeller`) at "init", ported over `dialogue_dsl::labeller` and registered live (`PORT.live`), with every label (init, got_pebble, thanks, door_no_business_here, door_on_quest with its key check, door_no_key, door_yes_key) and both `afterClose` bodies: the first queues the junk search, the second gives the pebble, takes the key ("You give Golrie the key.") and queues the thanks. WaterfallListeners' locked gate opens the file at its door labels (world/live/waterfall_quest.rs).

## The corpus

`cargo xtask golrie-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/golrie-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::kandarin::golrie_dialogue` replays it
natively. 40 designed cases and 1015 failure cases (each service failing in turn): 1055.

## Services

`queueScript(player, delay, NORMAL)` is the module's `golrie_dialogue::Host::golrie_queue_script` with a `GolrieScript` (Search, delay 0; Thanks, delay 2): the corpus records `queueScript` [0, delay, "NORMAL", false] (the quest kit's overlay; the body never runs there). Their bodies (`lock`, the search messages, `hasAnItem` of the pebble, the file reopened at "got_pebble" or "thanks" with `findLocalNPC ?: findNPC`) are the live binding's (world/live/waterfall_quest.rs, `Script::Golrie`), walked by the scenario. `addItemOrDrop`, `removeItem` (the key and pebble declared unstackable in the cases), `sendMessage` and `inInventory` are content services.

## Not covered

The queued scripts' bodies (above).

## Rules for changes

- Run `suite::content_listeners::kandarin::golrie_dialogue` and `cargo xtask golrie-dialogue-oracle --check` (JDK 11); preserve the 1055 cases.
- The quest's own rules are in docs/waterfall-quest.md.
