# Tree Gnome Village (`TreeGnomeVillage`, its dialogue files, `TreeGnomeVillageListeners`, `KhazardWarlordNPC`)

The original Tree Gnome Village (`content/region/kandarin/quest/tree`): the quest class, the eleven dialogue files,
the listener that opens them and carries the quest's scenery, and the warlord's NPC class. Playable end to end in
the live world: `tests/live_quests/tree_gnome_village.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `TreeGnomeVillage.kt` | `world::content::kandarin::tree_gnome_village` | the quests corpus |
| the eleven `*Dialogue.kt` files | `world::content::kandarin::tree_gnome_village_dialogues` (docs/tree-gnome-village-dialogues.md) | `tree-gnome-village-dialogues` |
| `TreeGnomeVillageListeners.kt` | `world/live/tree_gnome_village.rs` | the live scenario |
| `KhazardWarlordNPC.kt` | `world/live/tree_gnome_village.rs` (`tgv_warlord_death`) | the live scenario |

## The live binding

`world/live/tree_gnome_village.rs` installs every TreeGnomeVillageListeners registration in the source's order:
Tracker gnome 2's destination override (2524, 3256), each NPC's talk-to opening its file (Bolren, both Elkoys,
Montai, the trackers, the warlord, Remsai, the local gnomes, Schepbur), Elkoy 5182's "follow" (the escort to the
other side of the maze), the ballista's "fire", the loose railing's squeeze-through (`forceMove`, anim 3844), the
crumbled wall's private `ClimbWall` file (after the ballista's hit: `AgilityHandler.forceWalk` over it, anim 839,
and, going north, the lower guard's pulse: the lock, the chats, the attack), the closed chest's "open" (replaced by
the opened chest; the upper commander within 6 shouts and attacks), the opened chest's "search" (the orb once, from
stage 31) and "close", and the stronghold door (an autowalk door from the north side). The files' services run the
teleport, the warlord's attack, Elkoy's escort pulse (the overlay closed and opened, the teleport) and Bolren's
ceremony pulse (the walk, the four local gnomes facing the tree with their animation and chants, the closing
dialogue). `KhazardWarlordNPC.finalizeDeath`: at stage 40 the dialogue and the orbs of protection with
`addItemOrDrop`, then the NPC's own death. Each binding drops a departed player's pulses at logout. Named
deviations:

- The ceremony sends neither the orbs' graphic (`packetDispatch.sendGraphic(79)`) nor the spirit tree's player-only
  animation (`sendSceneryAnimation(tree, 333, false)`): there is no player-only graphic or scenery animation service
  here.
- The pulses (the escort, the ceremony, the wall guard's) are this module's world pulses each tick, not the world
  Pulser; a player who leaves drops them.
- KhazardWarlordNPC is matched by its id (477): every warlord is the class, as `getIds` registers it.

## Rules for changes

- Run `suite::quests` and `suite::content_listeners::dialogue_files`; `cargo xtask
  tree-gnome-village-dialogues-oracle --check` and the quests corpus (JDK 11).
- The listener's live steps are walked by `tests/live_quests/tree_gnome_village.toml`
  (`RS09_LIVE_SCENARIOS=tree_gnome_village`, docs/live-world.md); keep it passing.
