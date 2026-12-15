# Mage Training Arena dialogues

The guardians and charmed warriors of the Mage Training Arena (`content/minigame/mta/*Dialogue.java`), ported one class
per module to `world::content::minigame` and each checked against its own JVM corpus through the dialogue content kit
(docs/content-porting.md). None of the classes is in the class scan: MageTrainingArenaPlugin's `newInstance` defines
them (`ClassScanner.definePlugins`), so each module's `DEFINED_BY` names MageTrainingArenaPlugin and the live world
registers it when the scan reaches that class. The arena itself (the plugin, the zones, the shop) is world::mta
(docs/mta.md).

## Rules for changes

- Run, for each port below, `cargo xtask <topic>-oracle --check` (Python, JDK 11), `cargo test -p rs09-server --test
  all -- suite::content_dialogues::minigame:: suite::content_registry::`, its live_world scenario and its explorer
  target (`crates/headless/explore/<topic>.toml`). Preserve the case counts in the table.
- Keep: the four room guardians and the charmed warriors' `open` do not read `npc = (NPC) args[0]` the same way: the
  guardians read no argument (their plugin's `npc` stays null and every `npc(...)` line is spoken by `getIds()[0]`),
  the warriors store `args[0]` and switch on `npc.getId()` in `open` and in every `handle` (a null NPC fails there).
- Keep the original's text as written, typos included ("ane eye", "itmes", "Bannas", "trde", "Gaveyard").
- Keep: the Telekinetic Guardian's "What are the rewards?" second page is the Enchantment Guardian's text (the
  original repeats it), and his stage 32 ("I see.") returns to the menu without the warning page.
- A button a menu does not list keeps the stage; stage 34 is unreachable but kept.

## The ports

| Class | NPCs | Module | Corpus | Cases (designed + failure) | Live | Scenario |
| --- | --- | --- | --- | --- | --- | --- |
| `AlchemyGuardianDialogue` | 3099 | `alchemy_guardian_dialogue` | `alchemy-guardian-dialogue` | 698 (22 + 676) | yes | `alchemyguard` |
| `EnchantmentGuardianDialogue` | 3100 | `enchantment_guardian_dialogue` | `enchantment-guardian-dialogue` | 672 (21 + 651) | yes | `enchantguard` |
| `GraveyardGuardianDialogue` | 3101 | `graveyard_guardian_dialogue` | `graveyard-guardian-dialogue` | 660 (21 + 639) | yes | `graveguard` |
| `TelekineticGuardianDialogue` | 3098 | `telekinetic_guardian_dialogue` | `telekinetic-guardian-dialogue` | 665 (21 + 644) | yes | `mtatheatre` (coded) |
| `CharmedWarriorDialogue` | 3104-3107 | `charmed_warrior_dialogue` | `charmed-warrior-dialogue` | 625 (29 + 596) | yes | `charmedwarri` |
| `EntranceGuardianDialogue` | 3097 | `entrance_guardian_dialogue` | `entrance-guardian-dialogue` | 1,331 (42 + 1,289) | yes | `entranceguar` |
| `RewardsGuardianDialogue` | 3103 | `rewards_guardian_dialogue` | `rewards-guardian-dialogue` | 399 (18 + 381) | yes | `rewardsguard` |
| `ProgressHatDialogue` | 3096 (the hat) | `progress_hat_dialogue` | `progress-hat-dialogue` | 396 (17 + 379) | yes | `mtahat` (coded) |
| `MazeGuardianDialogue` | 3102 | `maze_guardian_dialogue` | `maze-guardian-dialogue` | 192 (11 + 181) | yes | none |

The room guardians' cases: the greeting, every page of the three answers back to the menu, "Thanks, bye!" to its end,
a button the menu does not list, Continue on the options, Continue after the end, an unregistered key, an open without
an NPC argument and a close mid-way. The warriors' cases: each of the four from the greeting to its end, a close
mid-way, an NPC of another id, a key and an NPC that differ, no NPC argument, a null NPC and an unregistered key. Those
five call nothing outside the dialogue library. The Entrance Guardian's cases: a new and a started player, the story to
the hat (given, or dropped with a full inventory), the started menu, the portals and each room, the settings' name
(none, another), the hat held in the inventory, the bank or worn, or none and a new one. The Rewards Guardian's: Talk-to
and the trade option's open (more than one argument) for a new and a started player, who he is, the trade (the shop
opened after `end()`). The hat's: its four totals (and none), the destroy prompt with yes (held, not held), no, a null
hat and an argument that is not an Item. The Maze Guardian's: both options to their end (yes: the NPC cleared, the
player's theatre set up), a null NPC. Each also has buttons a menu does not list, an unregistered key and a close
mid-way.

## Services

The four that reach outside the dialogue library share one trait, `world::content::minigame::mta_dialogues::Host`
(not a port), and its helpers:

| Original call | Member | Recording stand-in | Live |
| --- | --- | --- | --- |
| `ActivityData.isStartedMta()`, `setStartedMta(v)` | `mta_started`, `mta_set_started` | overlay ActivityData (`startedMta`) | the saved `activityData.startedMta` |
| `ActivityData.getPizazzPoints(i)` | `mta_pizazz_points` | overlay ActivityData (`pizazz`) | the saved `pizazzPoints[i]` (out of range: Index) |
| `MageTrainingArenaPlugin.SHOP.open(player)` | `mta_shop_open` | kit MTAShop | `Live::mta_shop_open` (docs/mta.md); refused by name when MageTrainingArenaPlugin is not installed |
| `TelekineticZone.getZone(player).setUp()` | `mta_telekinetic_zone`, `mta_telekinetic_set_up` | kit TelekineticZone | `Live::mta_theatre_zone`, `mta_theatre_set_up` (docs/mta.md); refused by name when MageTrainingArenaPlugin is not installed |
| `npc.clear()` | `npc_clear` | overlay NPC | `Live::npc_clear` |
| `player.hasItem(item)`, `getInventory().add(item, player)`, `containsItem`, `remove` | `has_item`, `add_or_drop` helpers over the shared `container_*` and `ground_create_player` services | overlay Player, Container, GroundItemManager (copies of the Elnock Inquisitor overlay's) | the shared services |
| `GameWorld.getSettings().getName()` | `content::Services::settings_name` (none: Null) | kit | the server name |

The overlay is `oracle/mta-dialogues/stand-ins` (passed by the four generators); the kit gained three stand-ins no
other port initialises (`content/minigame/mta/MageTrainingArenaPlugin.java`, `MTAShop.java`,
`impl/TelekineticZone.java`), so no other port's provenance changed.

## Not ported

- The Telekinetic, Maze Guardian and progress hat dialogues are live: live_world `mtatheatre` talks to the Telekinetic
  Guardian in the player's theatre copy (his tips and "Thanks, bye!") and `mtahat` hears the hat's point totals through
  its "talk-to" (MageTrainingArenaPlugin opening 3096). The hat's "destroy" is DropListener's (an InteractionListener,
  which runs before the plugin's option handler, as in the original): it reaches `sendDestroyItem`, refused by name in
  the live world, so ProgressHatDialogue's destroy branch (opened with the hat) is only replayed by its corpus. The Maze
  Guardian (3102) appears only after a solved maze; the live binding hands him to his dialogue (`OptionNode::Npc`) and
  binds `getZone(player).setUp()`, but no scenario solves a maze, so his dialogue is live without a scenario.
- Live, the Rewards Guardian's trade ("Can I trade my Pizazz Points please?" to its end) opens the bound shop
  (docs/mta.md); no scenario walks the dialogue to it (live_world `mtashop` opens it with "trade-with").
- The explorer cannot set a save's `startedMta`, so the started-player branches of the Entrance and Rewards Guardians
  are covered by the corpora, not by the explorer.
- Keep (Entrance Guardian): stage 0's `stage++` comes before the `isStartedMta()` read, so a failing read leaves stage
  1; stage 12 reads it again; the hat is the static `PROGRESS_HAT`, given with `add(item, player)` (dropped when the
  inventory is full).

## Evidence

The corpora (`fixtures/<topic>/`), the replays (`suite::content_dialogues::minigame::<module>`), the live_world
scenarios in the table (`crates/server/tests/live_dialogues/<scenario>.toml`) and the explorer targets.
