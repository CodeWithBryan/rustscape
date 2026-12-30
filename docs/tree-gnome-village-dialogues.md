# Tree Gnome Village's dialogue files

The original dialogue files of Tree Gnome Village (`content/region/kandarin/quest/tree`): `BallistaDialogue`,
`CommanderMontaiDialogue`, `ElkoyDialogue` (with its `travelCutscene`), `KhazardWarlordDialogue`,
`KingBolrenDialogue`, `LieutenantSchepburDialogue`, `LocalGnomeDialogue`, `RemsaiDialogue`,
`TrackerGnomeOneDialogue`, `TrackerGnomeTwoDialogue` and `TrackerGnomeThreeDialogue`. Each is a plain `DialogueFile`
that only TreeGnomeVillageListeners opens (a live-only binding, world/live/tree_gnome_village.rs, docs/
tree-gnome-village.md). Ported as `content::kandarin::tree_gnome_village_dialogues`, checked against its own JVM
corpus (`oracle/tree-gnome-village-dialogues`, `fixtures/tree-gnome-village-dialogues`) through the listener kit's
`openFile` action.

## What is ported

Every branch of the eleven files: Bolren at each stage (0 to 100, the help and the refusal, the orb, the raid, the
orbs' ceremony, the amulet and the lost-amulet line), Montai's wood (five, six and seven logs) and coordinates,
Elkoy on both sides of the maze (each orb state, the escort), the three trackers (the third's x coordinate drawn by
Kotlin's `(1..4).random()` when unset), the ballista (breached, too early, missing coordinates, each x answer
against each button), the warlord, Remsai, the local gnomes and Schepbur (their random lines).

## The corpus

`cargo xtask tree-gnome-village-dialogues-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles
the sources unchanged over the listener kit with the quest kit overlay and the Kandarin quest kit
(oracle/kandarin-quests-kit: `teleport`, `NPC.attack`, compile-only `forceWalk`, overlay and graphic stand-ins) and
reproduces `fixtures/tree-gnome-village-dialogues`; each case opens a file as the talk-to does (`openFile` with the
NPC, the ballista's without one), and `cargo test -p rs09-server --test all suite::content_listeners::dialogue_files`
replays it natively (the file built by `content::dialogue_files::file`). 834 designed cases and 7,065 failure cases:
7,899. The pulses the files submit (Elkoy's escort, Bolren's ceremony) are recorded as their submission
(`submitPulse`); the draw is recorded as `kotlinRandomRange` and answered from the case.

## Services

The [`Host`] trait: `tgv_teleport` (ContentAPI `teleport`), `tgv_attack` (`NPC.attack`), `tgv_location`,
`tgv_submit_travel` (Elkoy's escort pulse) and `tgv_submit_ceremony` (Bolren's pulse, which reads the spirit tree's
scenery first). The quest stage through the quest service (the `TreeGnomeVillage` port).

## Not covered

The pulses' bodies (the live binding's, docs/tree-gnome-village.md) and the listener's talk-to itself.

## Rules for changes

- Run `suite::content_listeners::dialogue_files` and `cargo xtask tree-gnome-village-dialogues-oracle --check`
  (JDK 11); preserve the 7,899 cases.
- The explorer targets are `crates/headless/explore/tree-gnome-village-dialogues.toml`
  (`RS09_EXPLORE=tree-gnome-village-dialogues`, docs/dialogue-explorer.md).
