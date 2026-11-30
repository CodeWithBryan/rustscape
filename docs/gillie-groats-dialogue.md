# Gillie Groats (`GillieGroatsDialogue`)

The original `GillieGroatsDialogue`
(`content/region/misthalin/lumbridge/quest/cooksassistant/GillieGroatsDialogue.kt`), ported to
`world::content::lumbridge::gillie_groats_dialogue` and checked against its own JVM corpus
(`oracle/gillie-groats-dialogue`, `fixtures/gillie-groats-dialogue`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md. A plain port of the Lumbridge wave (docs/lumbridge-census.md): it
added its own files and one line in `world/content/lumbridge/mod.rs`, and its one other change is the live milking
binding's open of dialogue 3807 (below). It sits in the Cook's Assistant folder but reads no quest.

The scaffold listed `args.size` as an outside call and wrote a `Host` for it (a block in oracle/content-kit/hosts.rs,
a live/ported file): it is the length of `open`'s vararg array, not a service, so those were dropped and the port has
no `Host`.

## What is ported

`GillieGroatsDialogue`, a Kotlin DialoguePlugin for Gillie Groats (3807, the milkmaid in the cow field north of
Lumbridge): `getIds`, `newInstance`, `open` and `handle`. `open` takes her milking lesson when it gets exactly two
arguments (`args.size == 2`: CowMilkingPlugin's `open(3807, true, true)` for a dairy cow milked without a bucket or a
pail; LAUGH, stage 100), otherwise her HAPPY greeting (stage 0). `handle`: the three options ("Who are you?", "Can
you tell me how to milk a cow?", "I'm fine, thanks."), each exchange (10 to 12, 20 to 25), the milking lesson (100
to 104) and the end (1000). She never stores her NPC argument, so every NPC line goes through DialoguePlugin's
`npc == null` branch and speaks as `getIds()[0]`. It calls nothing outside the dialogue library and gives nothing.

Its `PORT` is live: `Live::install_ported` registers it at boot. Talk-to (NPCTalkListener's
`DialogueInterpreter.open(3807, npc)`: one argument) opens her greeting; Work-for (the jobs system) is not ported. The
live milking binding (world/live/items/milking.rs, `creatures::Host::open_dialogue`) now opens dialogue keys through
the player's interpreter as CowMilkingPlugin does, with its arguments (`true, true`), which takes the lesson; this
replaces its named refusal "dialogue plugin 3807 opened by CowMilkingPlugin". A key with no ported plugin (70099,
"steal-cowbell", the Cold War dialogue) still refuses by name. Two live_world scenarios check her over the protocol:
`gilliegroats` (`crates/server/tests/live_dialogues/gilliegroats.toml`) talks to her through "Can you tell me how to
milk a cow?" to the Continue that closes it, and the coded `nomilk` (run after `usemilk`, and alone as
`RS09_LIVE_SCENARIOS=nomilk`) uses the dairy cow's Milk option with an empty inventory, walks the whole lesson to the
close and checks nothing is milked. Several of her lines are wider than the chatbox, so the line wrap
(docs/dialogue-line-wrap.md) sends them reflowed; the corpus holds the original's lines.

## The corpus

`cargo xtask gillie-groats-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/gillie-groats-dialogue`; `cargo test -p
rs09-server --test all suite::content_dialogues::lumbridge::gillie_groats_dialogue` replays it natively. 491 cases:
21 designed and 470 injected failures; 2,631 actions, 64,519 recorded calls. The designed cases: Talk-to's greeting
and the options; each branch line by line to its end and past it; a button outside the options' range and one that
is no option; an unregistered key; an open without arguments; a close mid-way; registration alone. She makes no call
of her own outside the dialogue library, so all 470 failures fail calls of the dialogue core on her path.

## Rules for changes

- Preserve the 491 cases and `gillie_groats_milk_branch`. Keep the lesson on exactly two arguments (any values; one or none greets), every NPC line
  speaking as `getIds()[0]`, buttons 1 to 3 only at stage 1 (another button sends nothing and keeps the stage), and
  stages 12, 25, 104 and "I'm fine, thanks." going to 1000.
- The milking binding opens 3807 through the interpreter with CowMilkingPlugin's arguments; never answer the lesson
  any other way, and keep 70099's named refusal until its dialogue is ported.

## Not covered

The milk branch is not in the JVM corpus: the kit has no open-with-args action yet (`openId` passes at most the
NPC), so the lesson (`open` with two arguments, stages 100 to 104) is checked by a native test,
`suite::content_dialogues::gillie_groats_milk_branch` (over the same recording host, offline and in CI: each step's
expression, interface, lines and stage, the close, and two arguments of any value against one, none or three), plus
the live `nomilk` scenario. A later kit PR adds the action and the lesson's JVM cases. Packet
bytes, real interfaces or definitions (the corpus); Work-for; live, the "Who are you?" branch.
