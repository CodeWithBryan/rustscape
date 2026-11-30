# Millie Miller (`MillieMillerDialogue`)

The original `MillieMillerDialogue`
(`content/region/misthalin/lumbridge/quest/cooksassistant/MillieMillerDialogue.kt`), ported to
`world::content::lumbridge::millie_miller_dialogue` and checked against its own JVM corpus
(`oracle/millie-miller-dialogue`, `fixtures/millie-miller-dialogue`). Laid out by `tools/content_scaffold.py
dialogue`; the recipe is docs/content-porting.md. A plain port of the Lumbridge wave (docs/lumbridge-census.md): it
added its own files and one line in `world/content/lumbridge/mod.rs`. It sits in the Cook's Assistant folder but reads
no quest.

The scaffold does not recognise this source (its lines are indented one space and its superclass is written
`core.game.dialogue.DialoguePlugin`), so it was laid out with the scaffold's class finder given the source without
the indent and the qualified name; the source itself is compiled unchanged. The scaffold also listed the qualified
`core.game.dialogue.*` names as outside calls: they are not, and the port has no `Host`.

## What is ported

`MillieMillerDialogue`, a Kotlin DialoguePlugin for Millie Miller (3806, Mill Lane Mill): `getIds`, `newInstance`,
`open` (the HAPPY greeting, stage 0; it never stores its NPC argument, so every NPC line goes through
DialoguePlugin's `npc == null` branch and speaks as `getIds()[0]`) and `handle`: the four options ("Who are you?",
"What is this place?", "How do I mill flour?", "I'm fine, thanks."), who she is and what the mill is (each leading
into the flour lesson at stage 30), the flour lesson (30 to 38) and the end (1000). The original's typos ("pul",
"delicous", "ind out") are kept.

Its one call outside the dialogue library, `ServerConstants.SERVER_NAME` (stages 20, 30 and 33, read once each while
the line is built), is the shared `content::Services::server_name`: the recording host answers the case's
`serverName` (default "2009scape"), the live world its configured server name. A static field read, it is not
recorded and cannot fail.

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-to (NPCTalkListener's
`DialogueInterpreter.open(3806, npc)`) opens it. Work-for (the jobs system) is not ported. The live_world
`milliemiller` scenario (`crates/server/tests/live_dialogues/milliemiller.toml`) talks to her over the protocol through
"What is this place?" (the configured name) and the whole flour lesson to the Continue that closes it. Several of her
lines are wider than the chatbox, so the line wrap (docs/dialogue-line-wrap.md) sends them reflowed; the corpus holds
the original's lines.

## The corpus

`cargo xtask millie-miller-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/millie-miller-dialogue`; `cargo test -p
rs09-server --test all suite::content_dialogues::lumbridge::millie_miller_dialogue` replays it natively. 805 cases: 28
designed and 777 injected failures; 4,765 actions, 129,506 recorded calls. The designed cases: the greeting and the
options; each branch line by line to its end and past it; SERVER_NAME at each of its three reads with the default and
a configured name ("Gielinor"); a button outside the options' range and one that is no option; an unregistered key;
an open without an NPC; a close mid-way; registration alone. SERVER_NAME is unrecorded, so all 777 failures fail calls
of the dialogue core on her path.

## Rules for changes

- Preserve the 805 cases. Keep every NPC line speaking as `getIds()[0]` (the plugin's `npc` stays null), buttons 1
  to 4 only at stage 1 (another button sends nothing and keeps the stage), stages 12 and 22 both going to 30, and
  SERVER_NAME read at the point its line is built.

## Not covered

Packet bytes, real interfaces or definitions (the corpus); a null SERVER_NAME (the original's field is a non-null
String set from the configuration); Work-for; live, the branches other than "What is this place?" into the lesson.
