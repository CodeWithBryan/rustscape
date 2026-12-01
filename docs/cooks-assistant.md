# Cook's Assistant (`CooksAssistant`, `LumbridgeCookDialogue`)

The first port of the quest-content kit (docs/quest-kit.md). The quest class `CooksAssistant`
(`world::content::lumbridge::cooks_assistant`, ported with the quest framework in #96, docs/quests.md) and the
Lumbridge cook's dialogue `LumbridgeCookDialogue`
(`content/region/misthalin/lumbridge/quest/cooksassistant/LumbridgeCookDialogue.kt`, now
`world::content::lumbridge::lumbridge_cook_dialogue`) are checked together against one JVM corpus
(`oracle/cooks-assistant`, `fixtures/cooks-assistant`), and the live_world scenario
`crates/server/tests/live_quests/cooks_assistant.toml` walks the whole quest over the protocol.

## What is ported

`LumbridgeCookDialogue` (278), a Kotlin DialoguePlugin: `getIds`, `newInstance` (a fresh `gave` field), `open`
(The Lost Tribe's stage 10 first, with its safe calls; Cook's Assistant's stage read with `!!`, once per test: 0 or
below, 10 to 99 with the submitted attributes, else after the quest) and `handle` with every stage: the options
before the quest, "What's wrong?" and the others, the start (stage 50: the lines, then `getQuest(...).start`), the
ingredients' menus (the pot and bucket checks), the hand-ins at stage 100 (`setAttribute("/save:...")`, the line,
`inventory.remove(Item(id))`, in that order), the leftover list (stage 151: `leftoverItems = "".also { ... }`
assigns after the block, so the list always starts empty), the remind menu, the finish (stage 204: `end()`, then
`getQuest(...).finish`, the reward screen through the framework), the after-quest options and The Lost Tribe's branch
(its `getStage` without a null check on every `handle`; stage 4 sets its stage to 20; stage 5 is unreachable as in
the original: stage 4 goes to 1000, which that branch does not handle, so the next Continue reads the new stage and
ends).

Quest calls go through the module's `Host::cook_quest`, answered by `lumbridge_cook_dialogue::quest_call` over the
host's quest framework (`QuestRepository.getQuest`, then `getStage`, `setStage`, `start` or `finish` on the object):
the recording host runs the native framework over the case's registry, the live world through `inner.quest_call`
over its registry of the 66 original classes (The Lost Tribe is a `NotPorted` object answering the save's stage).
Saved attributes are `Host::cook_saved_attribute` (GameAttributes stores a "/save:" key without its prefix).
Attributes and items use the shared services: the dialogue DSL host's `attribute_bool`, the dialogue host's
`new_item`, the Lumbridge tutors' `inventory_contains` and `inventory_remove`, which answer through the shared
container services (`container_contains`, `container_remove`, recorded `contains` and `remove` with the container's
kind, the id and the amount). Moving the port's own calls to `content::Services` directly is left for a later change;
the quest calls stay.

Its `PORT` is live: Talk-to on the cook opens it.

## The corpus

`cargo xtask cooks-assistant-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles Quests,
Quest, QuestRepository, Requirement.kt, CooksAssistant and LumbridgeCookDialogue unchanged over the dialogue content
kit with the quest kit overlay (oracle/quest-kit/stand-ins) and reproduces `fixtures/cooks-assistant`; `cargo test
-p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_cook_dialogue` replays it natively. 1,083
cases: 28 designed and 1,055 injected failures; 6,983 actions, 196,278 recorded calls. The designed cases cover the
cook at every stage band: before the quest (each option, the decline, the start, the ingredients' menus with and
without a pot or bucket), during it (nothing, some and all ingredients handed in, the remind menu), the finish with
its reward screen and a Talk-to after it, the after-quest options and range branch, The Lost Tribe's branch from
open and from stage 300, a close mid-way, and the stage bands' edges (stages 1 and 9 greet as after the quest:
neither "not started" nor 10 to 99; stage 99 is still during it, and finishes from there). The jingle `Quest.finish` draws from an unseeded `new Random()` is
recorded without its id (the quests corpus pins the draw); the native host answers the draw from the case's
`questRandom` and refuses a case without one. A level a case does not give is an error on both sides.

## The live scenario

`RS09_LIVE_SCENARIOS=cooks_assistant cargo test -p rs09-server --test live_world`: a character with milk, flour and
an egg reads the journal at stage 0, talks to the cook, starts the quest (the tab config at stage 10), leaves through
the ingredients' menu, reads the journal with the milk, hands the three in (each removed as it is handed in), finishes (the
reward screen's texts, the cooking experience, the tab config at 100, one quest point), closes the reward screen, reads the completed
journal, talks again (the after-quest options), then logs out: the save keeps stage 100 and the point and holds none of the five hand-in attributes, and a
returning login shows them. Two of the cook's lines are wider than the chatbox and are reflowed by the line wrap
(docs/dialogue-line-wrap.md); the corpus holds the original's lines. The reward's 300 Cooking XP shows as 175:
traceone's save has no `tutorial:complete`, and Skills caps experience at 175 then, as the original does.

## Rules for changes

- Run `suite::content_dialogues::lumbridge::lumbridge_cook_dialogue`, `cargo xtask cooks-assistant-oracle --check`,
  the quest framework's checks (docs/quests.md) and the live_world `cooks_assistant` scenario. Preserve the 1,083
  cases.
- Keep the order of each stage's calls: the attribute before the line before the removal at stage 100; `end()`
  before `finish` at stage 204; the username read before the Lost Tribe's thanks; The Lost Tribe's stage read on
  every `handle` before the stage switch, failing on a missing quest; Cook's Assistant's stage read again for the
  second test in `open`.
- Every quest call goes through `Host::cook_quest` and the quest framework; never read a stage from the save.

## Not covered

Packet bytes, real interfaces or definitions, and the reward screen's close event (the corpus; the quests corpus and
the live_world `quests` scenario cover the close event). Gillie Groats and Millie Miller read no quest state and are
their own ports.
