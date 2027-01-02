# Data-driven live_world quest scenarios

Each `<name>.toml` here walks one ported quest's stages in the live world
(the quest-content kit, docs/quest-kit.md): `RS09_LIVE_SCENARIOS=<name>
cargo test -p rs09-server --test live_world` runs it alone, and the full run
runs every file after the coded `quests` scenario, in name order. A quest
port adds its file here and edits nothing else. The runner is
`quest_scenario` in `../live_world.rs`; `quest_scenario_files_are_well_formed`
checks every file without the cache.

```toml
quest = "COOKS_ASSISTANT"    # the Quests constant (a class of table::ORIGINAL)
npc = 278                    # the NPC the dialogue steps talk to (in view of `at`)
at = [3208, 3213, 0]         # where the character logs in
character = "cookquest"      # optional, at most 12 characters; default: the file name
inventory = [[0, 1927, 1]]   # optional: [slot, id, amount] stacks in the save
equipment = [[3, 772, 1]]    # optional: [slot, id, amount] worn stacks in the save
skills = [[0, 99, 13034431]] # optional: [skill, level, experience] in the save (the static
                             # and dynamic level; Hitpoints' lifepoints and Prayer's
                             # points too)
stages = [["COOKS_ASSISTANT", 10]]  # optional: saved [Quests constant, stage]s
items = 0                    # optional: the inventory's stack count after the steps
holds = [[33, 1]]            # optional: exactly these [id, amount] stacks after the steps
absent = ["quest:attr"]      # optional: attribute keys the logout's save must not hold
attributes = { "q:attr" = 1 }  # optional: saved attributes (a bool, an int or a string),
                             # as an explorer target's: a state no real action can reach,
                             # or a value a real action draws at random
second = { character = "hqblack", at = [2811, 3166, 0], npc = 789 }
                             # optional: a second character (a quest two players walk
                             # together), made as the first is from its own `inventory`,
                             # `equipment`, `skills`, `stages` and `attributes` (and `npc`,
                             # default the scenario's); its steps carry `who = 2`, and the
                             # character not acting waits, its pings kept up; the save
                             # checks after the steps are the first character's
configs = [[10, 1178, 5]]    # optional, for a class overriding getConfig: [stage, varp,
                             # value] the `stage` steps and the save check expect; for a
                             # varbit config whose updateVarps sets the varbit by stage:
                             # [stage, varbit, value]

[[step]]                     # each step is exactly one of (and optional `who = 2`:
                             # the second character's step):
journal = ["..."]            # the quest's quest-tab button: each a substring of
                             # a text sent to the journal (275)
press = "talk"               # a dialogue step as in tests/live_dialogues
                             # (talk, next, pick with `option`; `expect`,
                             # `chatbox` and optional `lines`), or "end": the
                             # Continue that closes the chatbox, nothing said;
                             # or "wait": sends nothing, waits for `expect` (a
                             # dialogue a pulse opens, as a cutscene's);
                             # or "prompt": the Continue that opens an input
                             # prompt (a client script, nothing said);
                             # optional `holds`: the exact stacks after the step;
                             # a pick whose option closes the chatbox takes
                             # `message` (a game message it sends) in place of
                             # `expect` and `chatbox`; for talk, next and pick
                             # `expect` may be a list of alternatives with a
                             # `chatbox` list beside it (each alternative's
                             # interface): the step passes on any one, for
                             # lines the original draws at random
press = "next"               # with `reward`: the Continue that finishes the
reward = ["1 Quest Point"]   # quest; the reward screen (277) opens with these texts;
                             # `reward` alone: the step before finished the quest
                             # (a scenery or item action), the screen is checked
stage = 10                   # the quest's tab config at this stage (its varp)
points = 1                   # the quest points varp (101)
xp = [7, 175]                # a skill's experience as the skill packet last sent it
set = 20                     # ::setqueststage <index> 20 (the original's command)
close = true                 # closes the open interface (the reward screen)
                             # optional `expect` and `chatbox`: a dialogue the
                             # close opens (a quest's close event), waited for
goto = [3105, 9571, 0]       # ::tele x y z (the original's command); optional
npc = 300                    # `npc`: the NPC type the next dialogue steps talk to
                             # (waited for in view), for a quest whose NPCs are far apart
use = [2132, 0, 2142, 2893, 9831]  # an item [id, slot] used on a scenery [id, x, y]
message = "You dip the"      # (the player walks to it): waits for a game message
                             # containing `message`, a dialogue it opens (`expect`
                             # with `chatbox`, as for useon) or the stacks it
                             # `holds` (up to 20 s), the stacks it `has` among any
                             # others (`has = [[2958, 3]]`: an inventory the world
                             # changes meanwhile, a ghast rotting food), or a scenery
                             # id it `adds` in a chunk update (`adds = 3509`, a spell
                             # that blooms the swamp): at least one
click = [199, 4]             # an item [id, slot]'s first option ([id, slot, 2]: its
                             # second, Wear or Wield; 3: its third; 4 its fourth; 5 its
                             # fifth, Drop); waits as use does;
                             # for both, optional `npc`: the NPC type the next steps
                             # use items on or talk to, waited for in view (one the
                             # use brings out)
combine = [1535, 9, 1536, 6] # an item [id, slot] used on another [id, slot]: waits for
                             # a game message containing `message`, the dialogue it opens
                             # (`expect`, `chatbox`), the stacks it `holds` or the stacks
                             # it `has` among others: at least one
useon = [954, 4]             # an item [id, slot] used on the current NPC (`npc`, walked
expect = "You overpower"     # to): waits for the dialogue it opens (`expect`, `chatbox`),
chatbox = 210                # or, with `message` in their place, a game message containing
                             # it, or with `holds`, for exactly those stacks (a use that
                             # opens no dialogue), or with `sees = <type>`, for an NPC of
                             # that type in view (the NPC the use transforms)
wait = "Alright, thanks"     # a dialogue sent without a press (a cutscene's),
chatbox = 64                 # waited for up to a minute, in its `chatbox`
fresh = true                 # (optional) only a text sent since the step began: a
                             # line a repeated cutscene sends again
walk = [2884, 9814]          # a click on the ground: waits on that tile; with
resend = true                # `resend`, clicked again every 3 s (a minute at most)
                             # while the player is not there (a cutscene's lock)
attack = 655                 # Attack on the nearest NPC of the type (waited for in view up
                             # to 30 s), until it is hit; waits (three minutes at most) for
                             # it to leave view: its death; with `becomes = <type>`, for it
                             # to turn into that type instead (an NPC that transforms; it is
                             # then the current NPC, for an `npcop` on its new form); with
                             # `expect` and `chatbox`, for the dialogue a hit opens (an NPC
                             # that never dies); with `varbit = [id, value]`, attacked again
                             # until the player's varbit has the value (each attack waits for
                             # a hit; Desert Treasure's ice blocks); `within = <seconds>`
                             # bounds the wait for its death instead of three minutes (an
                             # NPC hurt in one form only, the Dagannoth mother; a fight that
                             # can outlast three minutes, Damis's second form); with
                             # `forms = [<type>, ...]` (the attack's type among them), an NPC
                             # of any of those types is waited for and attacked (one that
                             # changes form on its own: the mother may have left her spawn
                             # form before the step begins)
                             # `wake = [item, slot, type]`: an NPC that takes no hit (none of
                             # the nearest four) or leaves the attack's type before its death
                             # is no kill: the item is used on the nearest NPC of that type
                             # until one of the attack's type is in view, which is attacked
                             # in turn, four rounds at most (a ghast the druid pouch woke
                             # twice, turned into 1054, whose death is not counted)
from = [2780, 3198]          # (attack, optional) the tile the attack is made from, walked
                             # to before each try, ten tries at most, until a hit lands (a
                             # wandering NPC hit only across scenery that lets projectiles
                             # through: Heroes' Quest's Grip through the back room's window)
zone = [2775, 3197, 2779, 3199] # (with `from`) each try waits for an NPC of the type inside
                             # [x0, y0, x1, y1] (the tiles seen through the gap)
seek = [3696, 1, 1]          # an item [id, slot, option] tried at each of `spots`
spots = [[2625, 3608, 0]]    # ([x, y, z], `::tele` to each in turn) until the dialogue
                             # `expect` (with `chatbox`) comes; elsewhere a game message
                             # answers (a spot drawn at random, as the hunter's talisman's)
scenery = [2143, 2889, 9830, 1]  # a scenery [id, x, y]'s option (1 to 5), walked to:
                             # waits for each of `message` (a game message containing
                             # it), `reach` ([x, y] or [x, y, z], the player's tile),
                             # `sees` (an NPC type in view) and `adds` (a scenery id added
                             # in a chunk update) and a dialogue it opens (`expect`
                             # with `chatbox`); at least one (or `holds` alone);
                             # optional `holds`; with `tries = <n>` (and `expect`) the
                             # option is made again after each game message it answers
                             # until the dialogue comes, at most n times (a random draw,
                             # as a crate's search; `settle = <ms>`, default 1200, the
                             # wait after each answer, the last one too, before the next
                             # try or the failure, for a draw
                             # made after a delay); `has = [[id, n]]`: stacks held among
                             # others; with `again = <seconds>` (and `has` or `holds`) the
                             # option made again after each such wait without them (a
                             # skill's pulse an attacker's retaliation stops; two
                             # minutes at most); with `npc = <type>` the NPC the next
                             # dialogue steps talk to, waited for in view (a ladder's
                             # other plane)
take = [3109, 2893, 3565]    # Take on a ground item [id, x, y] (walked to): waits for
                             # the id in the inventory; `[id]` alone takes it where the
                             # client sees it (an NPC's drop where it died); with
                             # `message`, waits for a game message containing it instead
                             # (a take a content plugin answers, the item left)
input = 250                  # an input prompt's number: waits for the dialogue
expect = "Right...er..."     # (`expect`, `chatbox`) its callback opens
chatbox = 241
button = [99, 10]            # an interface button: waits for a text containing
expect = ["You win!", "You lose!"]  # `expect` (or one of a list), on the interface
chatbox = 99                 # `chatbox` if given
button = [459, 19, 124]      # with a third value, the button's opcode (a "Make X" or
holds = [[1759, 20]]         # other non-default option); `holds` instead of `expect`
                             # waits for the exact inventory stacks
pause = 7                    # lets the world run that many ticks (a task due later)
npcop = 3                    # the current NPC's option (1 to 5; walked to): waits for
                             # each of `message`, a dialogue (`expect` with `chatbox`)
                             # and the stacks it `holds`: at least one
cast = [24, 667]             # a modern spell (192, the button) cast on the nearest NPC of
message = "weakens"          # the type, again after each cast's runes and delay: until a
                             # game message containing `message`, or without it until the
                             # NPC leaves view (its death); `within` bounds it (seconds,
                             # default 180)
```

Stages advance only as a player advances them (dialogue, items); `set` is
for starting a scenario mid-quest. At least one `stage` step is required:
after the steps the character logs out, the save must hold the last `stage`
and the last `points` (0 without a `points` step), and a returning login
must show the same points and tab config. The character is traceone's save
moved to `at`. A varbit tab config (five-value `configs`) is read from its varp's bits by the cache's
varbit definition.
