# 2009scape Rust replacement

The objective is full replacement of the pinned server and RT4 client, including
Java and Kotlin, while preserving observable gameplay and improving performance.

This file holds the global rules, the owner's intentional differences and an
index of every ported area. **Before changing an area, read its doc's "Rules
for changes" section** (the doc the index links for it; a row with several docs
means read each one's). That section lists the suites and oracles to run, the
case counts to preserve, the quirks to keep, the required services and what is
not ported or installed in `rs09-server --world`. A new or extended area puts its
rules in its own doc's Rules section and adds or updates its index row here; it
does not add a bullet to this file. `python tools/check_agents_index.py --check`
(run by CI's lint job) verifies that no rule moved out of this file was lost and
that every index row's doc, paths and suites exist.

## Global rules

- Tests and agents are headless by default: use the test-world kit, `live_world`
  and the headless agent. Run the visual client only when a check needs real
  rendering or click picking, with `RS09_ALLOW_VISUAL=1` (`cargo xtask
  client-smoke` and the `oracle/refcompare` launchers refuse without it), muted,
  closed afterwards, and say why in the PR or brief. The variable gates only
  those automation wrappers: the client binary itself never checks it, so an
  agent must not start it directly (`cargo run -p rs09-client`, `rs09-client.exe`)
  without the same opt-in and a stated reason. A person running it by hand and
  `tools/play.ps1` for local play are not gated. The xtask JVM oracles and the
  `terrain_oracle` example pass `-Djava.awt.headless=true`, with two
  exceptions that need a real display: display-oracle (`DisplayOracle`,
  `ScreenOracle`), because the original `DisplayMode` needs real
  `java.awt.Frame`s, which headless mode refuses (they are sized but never
  shown, and must never be); and the `screen_modes` example, because
  `FullScreenManager` asks `GraphicsDevice.getDisplayModes()` of the real
  screen (a query, no window). The Python
  harnesses create no window and are unchanged (their generators are hashed
  into the fixtures' provenance); a new one that touches AWT passes the flag.
- The existing parent project is separate. Keep changes in this workspace.
- `upstream.lock.json` defines the behavioral reference. Never silently update it.
- Keep reference source unmodified. JVM oracle adapters belong under `oracle/`.
- Describe the exact scope of every compatibility claim. Never call a partial
  subsystem a complete server, visual client, or gameplay replacement.
- Add JVM differential fixtures and regression tests for ported behavior. Generated
  fixtures record source hashes; reference changes require explicit review.
- Preserve valid-input quirks, integer wrapping, update order, and default settings.
  Bounds checks may reject malformed inputs, with the difference documented.
- Do not change XP rates, timing, drops, economy, or game rules for performance.
- Profile actual workloads. Benchmark reports must identify reference/native build,
  corpus, repetitions, checksums, and what costs they include.
- Runtime game logic must use Rust. Java is permitted only as the test oracle during
  migration. Do not hide an embedded JVM behind a native-server completion claim.
- Keep simulation independent of graphics/network/model inference and deterministic
  under controlled inputs. Verify parallel behavior against the serial reference.
- Integration tests of rs09-server, rs09-client and xtask are one test binary
  per crate, `all` (tools/merge_tests.py): every `tests/<suite>.rs` is the
  module `suite::<suite>`. Run one suite with `cargo test -p rs09-server
  --test all suite::<suite>::` (or `cargo nextest run -p rs09-server
  suite::<suite>::`), several with `--test all -- suite::a:: suite::b::`.
  After adding or removing a suite file run `python tools/merge_tests.py`;
  CI fails until it is current. Suites now share one process under
  `cargo test`: no process-wide state (env vars, current directory, fixed
  ports, folders named by process id alone) without a lock. Suites that
  run in real time (live_world's world, the ones over real sockets with
  timeouts: `SEPARATE` in the script) stay binaries of their own
  (`--test live_world`, `--test transport`, ...): sharing the CPU with the
  other suites makes their timeouts expire, so `cargo test` runs each alone
  after the others, and .config/nextest.toml gives live_world the whole
  machine. Never loosen their waits. `cargo test --workspace` stays the
  gate and is checked to pass with the merged binaries; `cargo nextest run
  --workspace` (CI) runs the same tests in parallel processes and is faster.
- Verify in tiers (docs/dev-speed.md). While developing: the touched
  crate's relevant suites and, for live-world work, only the scenarios being
  worked on (`RS09_LIVE_SCENARIOS=a,b`). Before handing a PR over: `cargo fmt
  --check`, clippy (below), the suites and oracles the Rules sections of
  the docs the index links name for every touched area, the oracles whose
  inputs changed (`python tools/run_oracles.py --markers <shared folder>` skips unchanged
  ones) and the full `cargo test -p rs09-server --test live_world` once if
  live-world code or a library it installs changed. Client-only, docs-only
  and test-only changes skip the server oracles and the full live_world
  unless they touch them. Those Rules sections still apply in full.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, and `cargo xtask oracle --check` before reporting a
  verified milestone. Record unavailable checks and remaining parity work.
  The RT4 primitive `cargo xtask oracle --check` uses the existing JDK25 toolchain;
  server Kotlin/JVM corpora select JDK11 explicitly. JDK11's generated GZIP test
  inputs differ in ten OS-header bytes. Preserve the committed fixtures; never
  regenerate them to work around choosing the wrong oracle toolchain.
- For local Windows builds set CARGO_PROFILE_DEV_DEBUG=0,
  CARGO_PROFILE_TEST_DEBUG=0 and CARGO_PROFILE_DEV_OPT_LEVEL=1 (as CI does),
  and leave CARGO_TARGET_DIR unset (one target per worktree). Leave
  CARGO_INCREMENTAL and CARGO_BUILD_JOBS unset (incremental on, one job per
  CPU) only when the volume holding the worktrees has room for about 8 GB
  per worktree; otherwise keep CARGO_INCREMENTAL=0 and CARGO_BUILD_JOBS=2,
  which guard against filling a system volume. Measured in
  docs/dev-speed.md: clean server test build 336 s -> 201-222 s, one-file
  rebuild 104 s -> 44 s, workspace tests 222 s -> 70 s, and live_world ticks
  stay on time. Overflow checks and debug assertions stay on. sccache is
  optional (same doc). Explicit symbol
  debugging may override these defaults when there is sufficient space.
  Preserve interrupted verification logs and existing recovery artifacts; do
  not delete them for space.

## The owner's intentional differences

- Shift-click (`Cheat.shiftClick`, a 2009scape addition) is ported and starts
  on, as in the pinned client (the owner's decision of 2026-11-26). Over an
  inventory item it runs Drop or Destroy instead, an intentional difference
  (the owner's request of 2027-01-01): context_menu.rs, docs/visual-client.md.
- Full-window modal backdrop is an opt-in difference, default off (the
  owner's decision of 2026-11-29): `--full-window-backdrop`,
  ui/modal_backdrop.rs, docs/visual-client.md.
- Compass click faces the camera north: an intentional difference, on by
  default (the owner's decision of 2026-11-30): `--no-compass-north`,
  ui/compass_north.rs, docs/visual-client.md.
- A login in development mode leaves the player's debug messages off: an
  intentional difference (the owner's request of 2027-01-01):
  `world.login_debug_mode`, world/live/boot.rs, docs/configuration.md.
- The world can multiply every experience gain, 1 by default (the owner's
  request of 2027-01-01): `world.experience_rate`, player/skills.rs,
  world/live/boot.rs, docs/configuration.md.
- Mouse wheel zooms the camera over the world: an intentional difference, on by
  default (the owner's decision of 2027-01-01): `--no-wheel-zoom`,
  ui/wheel_zoom.rs, docs/visual-client.md.
- Dragging with the middle mouse button turns the camera: an intentional
  difference, on by default (the owner's request of 2027-01-01):
  `--no-middle-drag`, ui/middle_drag.rs, docs/visual-client.md.
- Light meshes are drawn level by level, so a light does not shine through a
  flat roof above it: an intentional difference (the owner's request of
  2027-01-01): game/redraw.rs, scene_lights.rs, docs/visual-client.md.
- Wrapping of dialogue lines too wide for the chatbox is an intentional
  difference, on by default (the owner's decision of 2026-11-30):
  `world.wrap_long_dialogue_lines`, world/dialogue/wrap.rs,
  docs/dialogue-line-wrap.md. Interpreter::new installs no wrap, so every
  oracle replay runs the original senders; only the live world passes it.

## Content ports

Ported content (world/content, live/ported) and the content kit follow
[docs/content-porting.md](docs/content-porting.md): read its Rules section
before porting or changing the kit. Each port's own rules are in its doc;
[docs/content-index.md](docs/content-index.md) lists every port with its doc,
corpus, case count and suite. A new port adds its row there, not a bullet here.
[docs/lumbridge-census.md](docs/lumbridge-census.md) says which Lumbridge NPCs
are ready to port and which wait on quests or other systems.
[docs/dialogue-census.md](docs/dialogue-census.md), generated by
`tools/dialogue_census.py` (`--check` in CI), does it for every dialogue class
and NPC in the world: the ranked service gaps, groundwork batches, kit
coverage and the ready-now waves.

## Index

Server paths are under `crates/server/src/`. Gates name the primary suites
(`cargo test -p rs09-server --test all suite::<suite>::`, or `-p xtask`) and
oracles (`cargo xtask <oracle> --check`); the doc's Rules section has the full
list of what else to run.

| Area | Code | Doc | Gates |
| --- | --- | --- | --- |
| Cache | `crates/cache/src` | [docs/cache.md](docs/cache.md) | `suite::cache::` (xtask), `cache-oracle`, `cache-audit` |
| Transport | `crates/net/src` | [docs/server.md](docs/server.md) | `suite::transport::`, `network-oracle`, `network-interop`, `network-smoke` |
| Login codecs | `world/login.rs` | [docs/login.md](docs/login.md) | `suite::login::`, `login-oracle`, `login-interop` |
| Accounts, passwords and registration | `auth`, `crates/protocol/src/registry.rs`, `crates/net/src/registry.rs`, `oracle/registry` | [docs/accounts.md](docs/accounts.md) | `suite::auth::`, `suite::registry::`, `--test admission`, `auth-oracle`, `registry-oracle`, `auth-interop` |
| SQL storage | `auth/sql.rs` | [docs/sql-storage.md](docs/sql-storage.md) | `suite::sql::` (xtask), `sql-oracle` |
| Configuration | `config` | [docs/configuration.md](docs/configuration.md) | `suite::config::`, `config-oracle` |
| Gameplay packets | `crates/protocol/src` | [docs/game-packets.md](docs/game-packets.md) | `suite::game_packets::` (xtask), `game-packets-oracle` |
| World sessions, player render and rebuild | `world/session.rs`, `world/player_render.rs`, `world/rebuild.rs` | [docs/world-sessions.md](docs/world-sessions.md) | `suite::world_session::`, `suite::player_render::`, `player-render-oracle` |
| World-trace oracle | `oracle/world-trace` | [docs/world-trace.md](docs/world-trace.md) | `suite::world_trace::`, `world-trace-oracle` |
| Start-up | `startup` | [docs/startup.md](docs/startup.md) | `suite::startup::`, `startup-loaders-oracle`, `startup-draws-oracle` |
| Login into the world | `world/login` | [docs/world-login.md](docs/world-login.md) | `suite::world_login::`, `world-login-oracle` |
| Tick driver | `world/driver` | [docs/tick-driver.md](docs/tick-driver.md) | `suite::world_login::`, `suite::tick_driver::` |
| Live world (`rs09-server --world`) | `world/live` | [docs/live-world.md](docs/live-world.md) | `--test live_world` and the suites its Rules list |
| Content zones before options | `world/zone_claims.rs`, `world/live/content_zones.rs` | [docs/live-world-zones.md](docs/live-world-zones.md) | `suite::zone_claims::`, `zone-claims-oracle` |
| Player metadata | `player/details.rs` | [docs/player-metadata.md](docs/player-metadata.md) | `suite::player::`, `player-oracle` |
| Saved data, Java numerics | `player/saved_data` | [docs/saved-data.md](docs/saved-data.md) | `suite::saved_data::`, `saved-data-oracle` |
| Attributes | `player/attributes.rs` | [docs/attributes.md](docs/attributes.md) | `suite::attributes::`, `attributes-oracle` |
| Skills | `player/skills.rs` | [docs/skills.md](docs/skills.md) | `suite::skills::`, `skills-oracle` |
| Settings | `player/settings.rs` | [docs/settings.md](docs/settings.md) | `suite::settings::`, `settings-oracle` |
| Variables and varbits | `player/variables.rs` | [docs/variables.md](docs/variables.md) | `suite::variables::`, `variables-oracle` |
| Ironman and value attributes | `player/ironman.rs` | [docs/ironman.md](docs/ironman.md) | `suite::ironman::`, `ironman-oracle` |
| Core profiles and timers | `player/core_data.rs`, `timers` | [docs/core-profiles.md](docs/core-profiles.md) | `suite::timers::`, `suite::core_data::`, `core-profile-oracle` |
| Timer registry, ROOT casing | `timers/registry.rs` | [docs/timer-registry.md](docs/timer-registry.md) | `suite::timer_registry::`, `timer-registry-oracle`, `string-case-oracle` |
| Character save file | `player/save.rs`, `player/save`, `player/persisted` | [docs/player-save.md](docs/player-save.md) | `suite::player_save::`, `suite::player_state::`, `player-save-oracle` |
| Canonical player profile | `player/owned/profile.rs`, `player/properties.rs` | [docs/canonical-player.md](docs/canonical-player.md) | `suite::canonical_player::`, `canonical-player-oracle` |
| Canonical actor ownership | `player/owned.rs` | [docs/owned-player.md](docs/owned-player.md) | `suite::owned_player::` |
| Appearance and body | `player/appearance.rs`, `player/appearance_writer.rs` | [docs/player-appearance.md](docs/player-appearance.md) | `suite::player_appearance::`, `suite::appearance_writer::`, `appearance-oracle`, `player-appearance-oracle`, `appearance-writer-oracle` |
| Animate/SpotAnim payloads | `world/appearance.rs` | [docs/player-spot-probe.md](docs/player-spot-probe.md) | `suite::appearance::`, `appearance-oracle` |
| Block animation | `player/properties.rs` | [docs/defence-animation.md](docs/defence-animation.md) | `suite::defence_animation::`, `defence-animation-oracle` |
| Player tabs | `world/player_tabs` | [docs/player-tabs.md](docs/player-tabs.md) | `suite::player_tabs::`, `player-tabs-oracle` |
| Quest framework and the quest-content kit | `world/quests`, `world/content/lumbridge/cooks_assistant.rs`, `world/content/lumbridge/rune_mysteries.rs`, `world/content/lumbridge/sheep_shearer.rs`, `world/content/rimmington`, `world/content/falador/dorics_quest.rs`, `world/content/falador/doric_dialogue.rs`, `world/content/falador/black_knights_fortress.rs`, `world/content/falador/sir_amik_varze_dialogue.rs`, `world/content/falador/bk_fortress_plugin.rs`, `world/content/falador/bk_listen_dialogue.rs`, `world/content/falador/fortress_guard_dialogue.rs`, `world/live/black_knights_fortress.rs`, `world/content/falador/the_knights_sword.rs`, `world/content/falador/falador_squire_dialogue.rs`, `world/content/asgarnia/thuro_dialogue.rs`, `world/content/falador/falador_node_plugin.rs`, `world/content/varrock/romeo_juliet.rs`, `world/content/varrock/apothecary_dialogue.rs`, `world/content/varrock/father_lawrence_dialogue.rs`, `world/romeo_juliet`, `world/live/rj_cutscene.rs`, `world/content/goblinvillage/goblin_diplomacy.rs`, `world/content/goblinvillage/grubfoot_dialogue.rs`, `world/goblin_diplomacy`, `world/live/gd_cutscene.rs`, `world/content/global/fishfood_plugin.rs`, `world/live/draynor_manor.rs`, `world/live/ernest_the_chicken.rs`, `world/content/draynor`, `world/content/varrock/dr_harlow_dialogue.rs`, `world/live/vampire_slayer.rs`, `world/content/portsarim/pirates_treasure.rs`, `world/content/lumbridge/restless_ghost.rs`, `world/live/restless_ghost.rs`, `world/content/taverley/wolf_whistle.rs`, `world/content/taverley/druidic_ritual.rs`, `world/content/misthalin/priest_in_peril.rs`, `world/content/alkharid/prince_ali_rescue.rs`, `world/content/varrock/dragon_slayer.rs`, `world/dragon_slayer`, `world/live/items/dragon_slayer.rs`, `world/live/ds_cutscene.rs`, `world/content/lumbridge/lost_city.rs`, `world/content/burthorpe/death_plateau.rs`, `world/content/ardougne/plague_city.rs`, `world/content/ardougne/plague_city_listeners.rs`, `world/live/plague_city.rs`, `world/content/rellekka/fremennik_trials.rs`, `world/content/rellekka/trials_listeners.rs`, `world/content/rellekka/seers_house.rs`, `world/live/fremennik_trials.rs`, `world/content/dorgeshuun/lost_tribe.rs`, `world/content/dorgeshuun/lost_tribe_listeners.rs`, `world/live/lost_tribe.rs`, `world/content/desert`, `world/content/digsite`, `world/content/varrock/curator_haig_halen_dialogue.rs`, `world/content/digsite/archaeological_expert_dialogue.rs`, `world/content/entrana/high_priest_entrana_dialogue.rs`, `world/live/desert_treasure.rs`, `world/live/dig_site.rs`, `world/content/lighthouse`, `world/content/barbarianoutpost/gunnjorn_dialogue.rs`, `world/live/horror_from_the_deep.rs`, `world/live/quests.rs`, `oracle/quest-kit`, `world/content/varrock/shield_of_arrav.rs`, `world/content/varrock/shield_arrav_plugin.rs`, `world/live/shield_of_arrav.rs`, `crates/server/tests/live_quests`, `world/content/kandarin/waterfall_quest.rs`, `world/content/dialogue_files.rs`, `world/live/waterfall_quest.rs`, `world/content/ardougne/monks_friend.rs`, `world/live/monks_friend.rs`, `world/content/ardougne/clock_tower.rs`, `world/live/clock_tower.rs`, `world/content/kandarin/tree_gnome_village.rs`, `world/content/kandarin/tree_gnome_village_dialogues.rs`, `world/live/tree_gnome_village.rs`, `world/content/taverley/witchs_house.rs`, `world/content/taverley/boy_dialogue_plugin.rs`, `world/live/witchs_house.rs`, `world/content/kandarin/scorpion_catcher.rs`, `world/content/kandarin/thormac_dialogue.rs`, `world/content/seers/seer_dialogue.rs`, `world/content/barbvillage/peksa_dialogue.rs`, `world/live/scorpion_catcher.rs`, `oracle/scorpion-catcher-kit`, `world/content/karamja/jungle_potion.rs`, `world/content/karamja/trufitus_handler.rs`, `world/live/jungle_potion.rs`, `oracle/jungle-potion-kit`, `world/content/seers/merlin_crystal.rs`, `world/content/ardougne/hazeel_cult.rs`, `world/content/ardougne/fight_arena.rs`, `world/content/ardougne/sheep_herder.rs`, `oracle/kandarin-quests-kit`, `world/content/morytania/nature_spirit.rs`, `world/content/morytania/nature_spirit_dialogue.rs`, `world/content/morytania/nstarlock_dialogue.rs`, `world/content/morytania/nature_spirit_files.rs`, `world/live/nature_spirit.rs`, `oracle/nature-spirit-kit`, `world/content/morytania/creature_of_fenkenstrain.rs`, `world/content/morytania/fenkenstrain_dialogue.rs`, `world/content/morytania/rologarth_dialogue.rs`, `world/content/morytania/fenkenstrain_files.rs`, `world/content/canifis/roavar_dialogue.rs`, `world/live/creature_of_fenkenstrain.rs`, `oracle/fenkenstrain-files`, `world/content/morytania/haunted_mine.rs`, `world/content/lumbridge/tears_of_guthix.rs`, `world/content/lumbridge/juna_dialogue.rs`, `world/content/lumbridge/tears_of_guthix_listeners.rs`, `world/live/tears_of_guthix.rs`, `oracle/tears-of-guthix-files`, `oracle/tears-of-guthix-listeners`, `world/content/wiztower/imp_catcher.rs`, `world/content/wiztower/wizard_mizgog_dialogue.rs`, `world/live/imp_catcher.rs`, `world/content/varrock/demon_slayer.rs`, `world/content/varrock/demon_slayer_plugin.rs`, `world/content/varrock/traiborn_dialogue.rs`, `world/content/varrock/sir_prysin_dialogue.rs`, `world/content/varrock/captain_rovin_dialogue.rs`, `world/demon_slayer`, `world/live/demon_slayer.rs`, `world/live/dsl_cutscene.rs`, `world/content/burthorpe/heroes_quest.rs`, `world/live/heroes_quest.rs`, `world/content/burthorpe/troll_stronghold.rs`, `world/live/troll_stronghold.rs`, `world/content/varrock/family_crest.rs`, `world/content/varrock/fc.rs`, `world/live/family_crest.rs` | [docs/quests.md](docs/quests.md), [docs/quest-kit.md](docs/quest-kit.md), [docs/rune-mysteries.md](docs/rune-mysteries.md), [docs/wolf-whistle.md](docs/wolf-whistle.md), [docs/druidic-ritual.md](docs/druidic-ritual.md), [docs/priest-in-peril.md](docs/priest-in-peril.md), [docs/prince-ali-rescue.md](docs/prince-ali-rescue.md), [docs/dragon-slayer.md](docs/dragon-slayer.md), [docs/lost-city.md](docs/lost-city.md), [docs/death-plateau.md](docs/death-plateau.md), [docs/plague-city.md](docs/plague-city.md), [docs/fremennik-trials.md](docs/fremennik-trials.md), [docs/lost-tribe.md](docs/lost-tribe.md), [docs/desert-treasure.md](docs/desert-treasure.md), [docs/the-dig-site.md](docs/the-dig-site.md), [docs/sheep-shearer.md](docs/sheep-shearer.md), [docs/witchs-potion.md](docs/witchs-potion.md), [docs/dorics-quest.md](docs/dorics-quest.md), [docs/ernest-the-chicken.md](docs/ernest-the-chicken.md), [docs/black-knights-fortress.md](docs/black-knights-fortress.md), [docs/the-knights-sword.md](docs/the-knights-sword.md), [docs/romeo-juliet.md](docs/romeo-juliet.md), [docs/goblin-diplomacy.md](docs/goblin-diplomacy.md), [docs/vampire-slayer.md](docs/vampire-slayer.md), [docs/pirates-treasure.md](docs/pirates-treasure.md), [docs/horror-from-the-deep.md](docs/horror-from-the-deep.md), [docs/restless-ghost.md](docs/restless-ghost.md), [docs/waterfall-quest.md](docs/waterfall-quest.md), [docs/monks-friend.md](docs/monks-friend.md), [docs/clock-tower.md](docs/clock-tower.md), [docs/tree-gnome-village.md](docs/tree-gnome-village.md), [docs/tree-gnome-village-dialogues.md](docs/tree-gnome-village-dialogues.md), [docs/nature-spirit.md](docs/nature-spirit.md), [docs/creature-of-fenkenstrain.md](docs/creature-of-fenkenstrain.md), [docs/haunted-mine.md](docs/haunted-mine.md), [docs/tears-of-guthix.md](docs/tears-of-guthix.md), [docs/shield-of-arrav.md](docs/shield-of-arrav.md), [docs/witchs-house.md](docs/witchs-house.md), [docs/scorpion-catcher.md](docs/scorpion-catcher.md), [docs/jungle-potion.md](docs/jungle-potion.md), [docs/merlins-crystal.md](docs/merlins-crystal.md), [docs/hazeel-cult.md](docs/hazeel-cult.md), [docs/fight-arena.md](docs/fight-arena.md), [docs/sheep-herder.md](docs/sheep-herder.md), [docs/imp-catcher.md](docs/imp-catcher.md), [docs/demon-slayer.md](docs/demon-slayer.md), [docs/heroes-quest.md](docs/heroes-quest.md), [docs/troll-stronghold.md](docs/troll-stronghold.md), [docs/family-crest.md](docs/family-crest.md) | `suite::quests::`, `quests-oracle`, `suite::plague_city_listeners::`, `plague-city-oracle`, `suite::fremennik_trials_listeners::`, `fremennik-trials-oracle`, `suite::lost_tribe_listeners::`, `lost-tribe-oracle`, `tools/port_quests.py --check`, `suite::dragon_slayer`, `dragon-slayer-oracle`, `suite::dragon_slayer_cutscene`, `dragon-slayer-cutscene-oracle`, `suite::romeo_juliet_cutscenes`, `romeo-juliet-cutscenes-oracle`, `suite::goblin_diplomacy`, `goblin-diplomacy-oracle`, `suite::demon_slayer_cutscene`, `demon-slayer-cutscene-oracle`, live_world `quests` and `tests/live_quests` |
| Player managers (skull, hint icons, diaries) | `world/player_managers` | [docs/player-managers.md](docs/player-managers.md) | `suite::player_managers::`, `player-managers-oracle` |
| Social | `world/social` | [docs/social.md](docs/social.md) | `suite::social::`, `social-oracle` |
| Repository and disconnection | `world/repository`, `world/disconnection.rs` | [docs/repository.md](docs/repository.md) | `suite::repository::`, `repository-oracle` |
| Bots | `world/bots` | [docs/bots.md](docs/bots.md) | `suite::bots::`, `bots-oracle` |
| Item definitions | `definitions/item.rs` | [docs/item-definitions.md](docs/item-definitions.md) | `suite::item_definitions::`, `item-oracle`, `item-audit` |
| Item configuration | `definitions/item_config` | [docs/item-configuration.md](docs/item-configuration.md) | `suite::item_config::`, `item-config-oracle` |
| Items and containers | `inventory/item.rs`, `inventory/container.rs` | [docs/inventory.md](docs/inventory.md) | `suite::inventory::`, `inventory-oracle` |
| Shared containers | `inventory/container.rs` | [docs/container-ownership.md](docs/container-ownership.md) | `suite::container_ownership::`, `suite::container_listeners::`, `container-ownership-oracle`, `container-listeners-oracle` |
| Inventory listener | `inventory/listener.rs` | [docs/inventory-listener.md](docs/inventory-listener.md) | `suite::inventory_listener::`, `inventory-listener-oracle` |
| Player inventory binding | `inventory/player_binding.rs`, `player/owned/inventory.rs` | [docs/player-inventory.md](docs/player-inventory.md) | `suite::player_inventory::`, `player-inventory-oracle` |
| Equipment | `inventory/equipment.rs` | [docs/equipment.md](docs/equipment.md) | `suite::equipment::`, `equipment-oracle` |
| Wield requirements | `world/packet_handlers/requirement.rs` | [docs/wield-requirements.md](docs/wield-requirements.md) | `suite::wield_requirements::`, `wield-requirements-oracle` |
| Bank, bank runtime, bank interface, bank PIN | `inventory/bank.rs`, `world/bank_interface.rs`, `player/bank_pin.rs` | [docs/bank.md](docs/bank.md), [docs/bank-runtime.md](docs/bank-runtime.md), [docs/bank-interface.md](docs/bank-interface.md), [docs/bank-pin.md](docs/bank-pin.md) | `suite::bank::`, `suite::bank_interface::`, `suite::bank_pin::`, `bank-oracle`, `bank-interface-oracle`, `bank-pin-oracle` |
| Item option registry | `definitions/option_handler.rs` | [docs/item-option-registry.md](docs/item-option-registry.md) | `suite::item_option_registry::`, `item-option-registry-oracle` |
| Consumables | `world/consumables` | [docs/consumables.md](docs/consumables.md) | `suite::consumables::`, `suite::consumables_timers::`, `consumables-oracle` |
| Global item handlers | `world/global_items`, `world/live/ectophial.rs` | [docs/global-items.md](docs/global-items.md) | `suite::global_items::`, `global-items-oracle`, live_world `skillitems` (the ectophial) |
| Everyday item handlers | `world/global_items2` | [docs/global-items2.md](docs/global-items2.md) | `suite::global_items2::`, `global-items2-oracle` |
| Skillcapes (purchase, trim, perks, the equipment and operate plugins) | `world/skillcapes.rs`, `world/live/skillcapes.rs` | [docs/skillcapes.md](docs/skillcapes.md) | `suite::skillcapes::`, `skillcapes-oracle`, live_world `skillcapes` |
| Item on NPC | `world/item_on_npc.rs` | [docs/item-on-npc.md](docs/item-on-npc.md) | `suite::item_on_npc::` (no corpus) |
| Item on object | `world/item_on_object.rs` | [docs/item-on-object.md](docs/item-on-object.md) | `suite::item_on_object::` (no corpus) |
| Books | `world/books` | [docs/books.md](docs/books.md) | `suite::books::`, `books-oracle` |
| Trade | `world/trade` | [docs/trade.md](docs/trade.md) | `suite::trade::`, `trade-oracle` |
| Shops | `world/shops` | [docs/shops.md](docs/shops.md) | `suite::shops::`, `shops-oracle` |
| Grand Exchange | `world/grand_exchange` | [docs/grand-exchange.md](docs/grand-exchange.md) | `suite::grand_exchange::`, `grand-exchange-oracle` |
| Grand Exchange dashboard (read-only web UI over the GE database) | `crates/ge-dashboard/src`, `crates/ge-dashboard/web`, `deploy/rs09-ge-dashboard.service` | [docs/ge-dashboard.md](docs/ge-dashboard.md) | `cargo test -p rs09-ge-dashboard` |
| Gathering, and the skills listed in its Rules (firemaking, fletching, thieving, herblore, crafting, agility, ...) | `world/gathering`, `world/live/items` | [docs/gathering.md](docs/gathering.md) | `suite::gathering::`, `gathering-oracle` |
| Skill-side item handlers (pickaxe repair, granite splitting, the anvil shield and godsword dialogues, cannonballs, barbarian spears, the Ectofuntus and its ghost disciple, spirit shields, the calquat keg, scarecrow and oily rod, godsword hilts, firelighters, lava scales, weapon poison, imp repellent, fruit cutting, the bolt pouch and the hunter outfits interface; the live bird nests) | `world/skill_items`, `world/live/items/skill_items.rs`, `crates/server/tests/live_world/skill_items.rs` | [docs/skill-items.md](docs/skill-items.md) | `suite::skill_items::`, `skill-items-oracle`, live_world `skillitems` |
| Hunter (trap framework; bird snares, box and net traps, deadfalls, rabbit snares, ground "lay", bait on traps, butterfly netting, releases, impling jars, imp boxes, pitfalls, kebbit tracking, falconry, the impling spawners, Puro Puro and the imp-in-a-box's banking live) | `world/hunter`, `world/live/items/hunter.rs`, `world/live/items/pitfall.rs`, `world/live/items/tracking.rs`, `world/live/items/falconry.rs`, `world/live/items/implings.rs`, `world/live/items/puro.rs`, `world/live/items/imp_box.rs` | [docs/hunter.md](docs/hunter.md) | `suite::hunter::`, `hunter-oracle`, live_world `hunter`, `puro` and `impbox` |
| Farming (patches, CropGrowth, the patch handlers, compost bins, tool leprechauns, farmers, dig-up, sacks, seedlings and stumps) | `world/farming`, `world/live/farming.rs`, `world/live/items/farming.rs`, `world/live/items/leprechaun.rs`, `world/live/items/farmers.rs`, `world/live/items/dig.rs`, `world/live/items/sacks.rs`, `world/live/items/seedlings.rs`, `oracle/farming` | [docs/farming.md](docs/farming.md) | `suite::farming::`, `farming-oracle`, live_world `farming`, `toolleprechaun` |
| Agility courses and shortcuts (with the Werewolf course and skullball, the Brimhaven Dungeon's BrimhavenDungeonListeners and BrimhavenUtils, and the Yanille Agility Dungeon's YanilleAgilityDungeonListeners) | `world/agility.rs`, `world/brimhaven_dungeon.rs`, `world/yanille_dungeon.rs`, `world/agility_shortcuts.rs`, `world/agility_grapples.rs`, `world/agility_pyramid.rs`, `world/agility_brimhaven.rs`, `world/agility_werewolf.rs`, `world/java_sort.rs`, `world/live/items/agility.rs`, `world/live/items/agility`, `world/content/kandarin/barcrawl.rs`, `world/live/barcrawl.rs` | [docs/agility.md](docs/agility.md), [docs/barcrawl.md](docs/barcrawl.md) | `suite::agility::`, `suite::barcrawl::`, `agility-oracle`, `barcrawl-oracle`, live_world `werewolf`, `barcrawl`, `brimdungeon`, `yanilledungeon` |
| Slayer (manager, flags, tasks, masters, kill hook, equipment flags, slayer NPC classes, rewards, the enchanted gem) | `world/slayer`, `world/live/slayer.rs` | [docs/slayer.md](docs/slayer.md) | `suite::slayer::`, `slayer-oracle`, live_world `slayermonsters`, `abyssaldemon` |
| Runecrafting (essence teleport, RunecraftingPlugin, the altars, tiaras, combination runes, essence pouches, the Ourania ladders, Entrana's item check) | `world/runecrafting`, `world/entrana.rs`, `world/live/items/runecrafting.rs` | [docs/runecrafting.md](docs/runecrafting.md) | `suite::runecrafting::`, `suite::entrana::`, `runecrafting-oracle`, `entrana-oracle`, live_world `runecrafting` and `ourania` |
| Construction (HouseManager data, the saved house, the estate agent, the house region, HouseZone, portals (with a friend's house), building mode, building and removing furniture, adding and removing rooms, servants, the house tablet, the chapel, the doors, the study, the portal chamber, the workshop's flatpacks and StaySeated, the staircases, the seats and fireplaces, the bedroom and the combat rings, the kitchen, the costume room and bookcases, the quest and skill halls, the workshop's benches, the Construction guide) | `world/construction`, `world/regionspec.rs`, `world/live/construction.rs`, `world/live/house.rs`, `world/live/furnish.rs`, `world/live/rooms.rs`, `world/live/servants.rs`, `world/live/house_tablet.rs`, `world/live/chapel.rs`, `world/live/house_doors.rs`, `world/live/study.rs`, `world/live/portal_chamber.rs`, `world/live/workshop.rs`, `world/live/stairs.rs`, `world/live/seats.rs`, `world/live/bedroom.rs`, `world/live/kitchen.rs`, `world/live/storage.rs`, `world/live/halls.rs`, `world/live/benches.rs` | [docs/construction.md](docs/construction.md) | `suite::construction::`, `suite::construction_house::`, `construction-oracle`, `construction-house-oracle`, live_world `estateagent` and `house` (the estate agent: docs/content-index.md) |
| Cooking | `world/cooking.rs` | [docs/cooking.md](docs/cooking.md) | `suite::cooking::` (no corpus) |
| Cooking recipes, dough, wine, churns, brewing | `world/cooking_recipes.rs`, `world/live/items/cooking_recipes.rs`, `world/brewing.rs`, `world/live/items/brewing.rs` | [docs/cooking-recipes.md](docs/cooking-recipes.md) | `suite::cooking_recipes::`, `cooking-recipes-oracle`, `suite::brewing::`, `brewing-oracle`, live_world `cookrecipes` and `brewing` |
| Smelting | `world/smelting.rs` | [docs/smelting.md](docs/smelting.md) | `suite::smelting::` (no corpus) |
| Smithing | `world/smithing.rs` | [docs/smithing.md](docs/smithing.md) | `suite::smithing::` (no corpus) |
| Equipment registers, creatures, cow milking, decanting | `world/equipment_registers`, `world/creatures`, `world/live/items/milking.rs`, `world/live/items/decant.rs`, `world/live/items/sheep.rs` | [docs/equipment-registers.md](docs/equipment-registers.md), [docs/sheep-shearer.md](docs/sheep-shearer.md) | `suite::equipment_registers::`, `equipment-registers-oracle`, live_world `skillitems` (decanting), `sheep_shearer` (shearing) |
| Combat swing | `world/combat_swing.rs` | [docs/combat-swing.md](docs/combat-swing.md) | `suite::combat_swing::`, `combat-swing-oracle` |
| Combat pulse and impact | `world/combat_pulse` | [docs/combat-pulse.md](docs/combat-pulse.md) | `suite::combat_pulse::`, `combat-pulse-oracle` |
| Combat chase | `world/combat_chase.rs` | [docs/attack-chase.md](docs/attack-chase.md) | `suite::attack_chase::`, `attack-chase-oracle` |
| Special attacks | `world/special_attacks` | [docs/special-attacks.md](docs/special-attacks.md) | `suite::special_attacks::`, `special-attacks-oracle` |
| Dragonfire and switching attacks | `world/dragonfire` | [docs/dragonfire.md](docs/dragonfire.md) | `suite::dragonfire::`, `dragonfire-oracle`, live_world `slayerdragons`, `slayerswitching` |
| Prayer | `world/prayer` | [docs/prayer.md](docs/prayer.md) | `suite::prayer::`, `prayer-oracle` |
| Spells | `world/spells` | [docs/spells.md](docs/spells.md) | `suite::spells::`, `suite::spell_effects::`, `suite::modern_spells::`, `spells-oracle`, `modern-spells-oracle`, live_world `npcmagic` |
| Projectile paths and line of sight | `world/pathfinding/projectile.rs` | [docs/projectile.md](docs/projectile.md) | `suite::projectile::`, `projectile-oracle` |
| Projectiles and their chunk flag | `world/projectiles.rs` | [docs/projectiles.md](docs/projectiles.md) | `suite::projectiles::`, `projectiles-oracle` |
| Familiars | `world/familiars` | [docs/familiars.md](docs/familiars.md) | `suite::familiars::`, `familiars-oracle` |
| Summoning creation (obelisks, pouches, scrolls, renew points), the beast of burden interface, the training room and the Wolf Whistle cutscene (FluffyCutscene), the combat familiars' special moves, the skilling familiars (foragers, passives, boosts) and seventy-four familiar classes with their configureFamiliar option and use-with handlers and own swing handlers, pet feeding and the pets' item options, the incubator, Bogrog's pouch swap | `world/summoning`, `world/live/items/summoning.rs`, `world/live/items/bogrog.rs`, `world/live/items/incubator.rs`, `world/live/familiars.rs`, `world/live/familiars/specials.rs`, `world/live/familiars/handlers.rs`, `world/live/activities.rs` | [docs/summoning.md](docs/summoning.md), [docs/wolf-whistle.md](docs/wolf-whistle.md) | `suite::summoning::`, `suite::familiar_specials::`, `suite::fluffy_cutscene::`, `suite::bogrog::`, `summoning-oracle`, `bogrog-oracle`, `familiar-specials-oracle`, `fluffy-cutscene-oracle`, live_world `summoning`, `wolfwhistleplay`, `bogrog`, `familiar`, `familiarcombat`, `familiarskill`, `familiarclasses`, `familiarsupport`, `familiarvoid`, `familiardrops`, `familiaritems`, `familiarkotlin`, `familiaruse`, `familiaroptions`, `familiarhandlers`, `familiarboosts` and `incubator` |
| Familiar dialogues and option plugins (FamiliarDialoguePlugin, DismissDialoguePlugin, the lava titan's, kyatt's and graahk's dialogues and option plugins, BeaverDialogue, KittenInteractDialogue, MacawDialogue with RemoteViewDialogue and RemoteViewer) | `world/summoning/dialogues.rs`, `world/live/familiars/dialogues.rs` | [docs/summoning-dialogues.md](docs/summoning-dialogues.md) | `suite::summoning_dialogues::`, `summoning-dialogues-oracle`, live_world `familiardialogues`, `kittentalk` and `macawview` |
| Player death and graves | `world/player_death` | [docs/player-death.md](docs/player-death.md) | `suite::player_death::`, `player-death-oracle` |
| Wilderness and dark zones | `world/wilderness_zone.rs`, `world/dark_zone.rs` | [docs/wilderness.md](docs/wilderness.md) | `suite::wilderness::`, `wilderness-oracle` |
| Helpers (AttackListener, debug, hasGraveAt) | `world/helpers.rs` | [docs/helpers.md](docs/helpers.md) | `suite::helpers::`, `helpers-oracle` |
| NPC tick, spawns, render, init | `world/npc.rs`, `world/npc_spawns.rs`, `world/npc_render.rs`, `world/npc_init.rs` | [docs/npcs.md](docs/npcs.md) | `suite::npc_tick::`, `suite::npc_init::`, `npc-tick-oracle`, `npc-init-oracle` |
| NPC definitions | `definitions/npc` | [docs/npc-definitions.md](docs/npc-definitions.md) | `suite::npc_definitions::`, `npc-definition-oracle` |
| Runtime NPC members | `world/npc_runtime.rs` | [docs/npc-runtime.md](docs/npc-runtime.md) | `suite::npc_runtime::`, `npc-runtime-oracle` |
| NPC classes | `world/npc_classes` | [docs/npc-classes.md](docs/npc-classes.md) | `suite::npc_classes::`, `npc-classes-oracle` |
| NPC behaviour and aggression | `world/npc_behaviour` | [docs/npc-behaviour.md](docs/npc-behaviour.md) | `suite::npc_behaviour::`, `npc-behaviour-oracle` |
| NPC update masks | `world/npc_masks.rs` | [docs/npc-masks.md](docs/npc-masks.md) | `suite::npc_masks::`, `npc-masks-oracle` |
| Drop tables | `world/drop_tables` | [docs/drop-tables.md](docs/drop-tables.md) | `suite::drop_tables::`, `drop-tables-oracle` |
| NPC death and the drop | `world/npc_death.rs` | [docs/npc-death.md](docs/npc-death.md) | `suite::npc_death::`, `npc-death-oracle` |
| Scenery, clipping, chunks, landscape, mapscape | `world/scenery.rs`, `world/clipping.rs`, `world/chunk.rs`, `world/landscape.rs`, `world/mapscape.rs` | [docs/scenery.md](docs/scenery.md) | `suite::scenery::`, `suite::clipping::`, `suite::chunk::`, `suite::landscape::`, `suite::mapscape::` and their oracles |
| Scenery definitions | `definitions/scenery` | [docs/scenery-definitions.md](docs/scenery-definitions.md) | `suite::scenery_definitions::`, `scenery-definition-oracle` |
| Scene, scenery nodes, Region.load | `world/scene.rs`, `world/scenery_node.rs`, `world/region.rs` | [docs/scene.md](docs/scene.md) | `suite::scene::`, `suite::scenery_node::`, `suite::region_load::`, `scene-oracle` |
| Region queries | `world/region_queries.rs` | [docs/region-queries.md](docs/region-queries.md) | `suite::region_queries::`, `region-queries-oracle` |
| Doors | `world/doors.rs` | [docs/doors.md](docs/doors.md) | `suite::doors::`, `doors-oracle` |
| Guild doors (Mining, Fishing, Cooking, Ranging, Wizards', Warriors', Heroes' and Champions' guilds) | `world/guild_doors.rs`, `world/live/items/guild_doors.rs` | [docs/guild-doors.md](docs/guild-doors.md) | `suite::guild_doors::`, `guild-doors-oracle` |
| Ranging Guild (RangingGuildPlugin: dialogues, archery competition, WarningInterface, ticket exchange) | `world/ranging_guild.rs`, `world/live/items/ranging_guild.rs` | [docs/ranging-guild.md](docs/ranging-guild.md) | `suite::ranging_guild::`, `ranging-guild-oracle`, live_world `rangingguild` |
| Pyramid Plunder (PyramidPlunderMinigame, PlunderUtils, PlunderData, GuardianMummyDialogue, TarikDialogue, PyramidPlunderNPC with its mummy and swarm) | `world/pyramid_plunder.rs`, `world/plunder_npc.rs`, `world/live/items/pyramid_plunder.rs`, `world/live/items/plunder_npc.rs` | [docs/pyramid-plunder.md](docs/pyramid-plunder.md) | `suite::pyramid_plunder::`, `suite::plunder_npc::`, `pyramid-plunder-oracle`, `pyramid-plunder-npc-oracle`, live_world `pyramidplunder`, `plunderattackers` |
| Rogues' Den (ThievingGuidePlugin: the wall safes, the floor trap, the door) | `world/rogues_den.rs`, `world/live/items/rogues_den.rs` | [docs/rogues-den.md](docs/rogues-den.md) | `suite::rogues_den::`, `rogues-den-oracle`, live_world `roguesden` |
| Sorceress's Garden (GardenObjectsPlugin with SqirkJuicePlugin, SqirkMakingDialogue and OsmanDialogue, SorceressGardenObject, SorceressElementalNPC, SorceressApprenticePlugin and its dialogue, DelMontyDialogue, SorcceresDialouge) | `world/sorceress_garden.rs`, `world/sorceress_garden`, `world/live/items/sorceress_garden.rs`, `crates/server/tests/live_world/sorceress_garden.rs` | [docs/sorceress-garden.md](docs/sorceress-garden.md) | `suite::sorceress_garden::`, `sorceress-garden-oracle`, live_world `sorceressgarden` |
| Prince Ali Rescue's content outside the quest class (TollGateOptionPlugin, BorderGuardDialogue, PrinceAliRescuePlugin, WigDyePlugin, LadyKeliNPC, LadyKeliDialogue, PrinceAliDialogue, AggieDialogue, RopeOnLadyKeli; the quest class and its kit dialogues are in content-index) | `world/prince_ali_rescue`, `world/live/items/prince_ali_rescue.rs`, `crates/server/tests/live_quests/prince_ali_rescue.toml`, `crates/server/tests/live_quests/prince_ali_rescue_jail.toml` | [docs/prince-ali-rescue.md](docs/prince-ali-rescue.md) | `suite::prince_ali_rescue::`, `prince-ali-rescue-oracle`, live_world `prince_ali_rescue` and `prince_ali_rescue_jail` |
| Gertrude's Cat's content outside the quest class (GCItemOnCat with its kittens' pulse, LumberYardCratePlugin, FluffNPC, LumberKittenNPC, SeasonedSardinePlugin, DoogleLeafInteraction; the quest class and its kit dialogues are in content-index) | `world/gertrudes_cat`, `world/live/items/gertrudes_cat.rs`, `crates/server/tests/live_quests/gertrudes_cat.toml` | [docs/gertrudes-cat.md](docs/gertrudes-cat.md) | `suite::gertrudes_cat::`, `gertrudes-cat-oracle`, live_world `gertrudes_cat` |
| Gnome Restaurant (the gnomecooking package: the batta, bowl, cocktail and crunchy sub-recipes and their interfaces, GCCompletionDialogue with GnomeTipper, DeliveryBoxHandler, GCRewardTokenHandler with RewardTokenActivationDialogue and DeliveryPulse; AluftGianneSnrDialogue with getJob and GnomeRestaurantPulse, AluftGianneJrDialogue, BlurberryDialogue) | `world/gnome_restaurant.rs`, `world/live/items/gnome_restaurant.rs`, `crates/server/tests/live_world/gnome_restaurant.rs` | [docs/gnome-restaurant.md](docs/gnome-restaurant.md) | `suite::gnome_restaurant::`, `gnome-restaurant-oracle`, live_world `gnomerestaurant` |
| Shooting stars (ShootingStar, ShootingStarMiningPulse, ShootingStarPlugin, StarBonus, StarChartPlugin, StarSpriteDialogue) | `world/shooting_star`, `world/live/items/shooting_star.rs`, `crates/server/tests/live_world/shooting_star.rs` | [docs/shooting-stars.md](docs/shooting-stars.md) | `suite::shooting_star::`, `shooting-star-oracle`, live_world `shootingstar` |
| Warriors' Guild (WarriorsGuild's NPC options and ClaimTokenDialogue, WGuildListeners, DummyRoom, ShotPutRoom, DustHandListeners, AnimationRoom, AnimatedArmour, CyclopesRoom, BarrelRoom, CatapultRoom) | `world/warriors_guild`, `world/live/items/warriors_guild.rs`, `crates/server/tests/live_world/warriors_guild.rs` | [docs/warriors-guild.md](docs/warriors-guild.md) | `suite::warriors_guild::`, `warriors-guild-oracle`, live_world `warriorsguild` |
| Brimhaven Agility Arena dialogues (CapnIzzyDialogue, PirateJackieDialogue) | `world/brimhaven_dialogues.rs`, `world/live/items/brimhaven_dialogues.rs` | [docs/brimhaven-dialogues.md](docs/brimhaven-dialogues.md) | `suite::brimhaven_dialogues::`, `brimhaven-dialogues-oracle`, live_world `brimdialogues` |
| Nechryael death spawns (NechryaelBehavior, DeathspawnBehavior) | `world/nechryael.rs`, `world/live/nechryael.rs` | [docs/nechryael.md](docs/nechryael.md) | `suite::nechryael::`, `nechryael-oracle`, live_world `nechryael` |
| Lumbridge Swamp Caves wall beasts (WallBeastBehavior, WallBeastNTrigger) | `world/wall_beast.rs`, `world/live/wall_beast.rs`, `crates/server/tests/live_world/wall_beast.rs` | [docs/wall-beast.md](docs/wall-beast.md) | `suite::wall_beast::`, `wall-beast-oracle`, live_world `wallbeast` |
| Rock crabs (RockCrabNPC: AGGRO_BEHAVIOR, onAttack, handleTickActions, sendImpact) | `world/rock_crab.rs`, `world/live/rock_crab.rs`, `crates/server/tests/live_world/rock_crab.rs` | [docs/rock-crab.md](docs/rock-crab.md) | `suite::rock_crab::`, `rock-crab-oracle`, live_world `rockcrab` |
| Pest Control (the game: activities, sessions, portals, squire, pests, object handler, zones, void seal, SquireDialogue; the rewards: PCRewardInterface, PCIslandOptionPlugin; both bound live) | `world/pest_control`, `world/live/items/pest_control.rs`, `world/live/items/pest_control_game.rs`, `crates/server/tests/live_world/pest_control.rs` | [docs/pest-control.md](docs/pest-control.md) | `suite::pest_control::`, `suite::pest_control_reward::`, `pest-control-oracle`, `pest-control-reward-oracle`, live_world `pcrewards`, `pestcontrol` (opt-in) |
| Slayer Tower doors and slayer dungeon entrances (SlayerTowerPlugin, SlayerPlugin) | `world/slayer_entrances.rs`, `world/live/items/slayer_entrances.rs` | [docs/slayer-entrances.md](docs/slayer-entrances.md) | `suite::slayer_entrances::`, `slayer-entrances-oracle`, live_world `slayerentrances` |
| Dungeon entrances (EdgevilleNodePlugin, WildernessInterfacePlugin, VarrockInteractionListener, LumbridgeSwampHoleListener, TaverleyDungeonListeners, KalphiteEntranceHandler, SanibochPlugin, KaramjaListeners) | `world/dungeon_entrances.rs`, `world/live/items/dungeon_entrances.rs`, `crates/server/tests/live_world/dungeon_entrances.rs` | [docs/dungeon-entrances.md](docs/dungeon-entrances.md) | `suite::dungeon_entrances::`, `dungeon-entrances-oracle`, live_world `edgeville`, `varrockmanhole`, `swampcaves`, `taverleygate`, `kalphite` and `karamja` |
| Wilderness levers (WildernessLeverPlugin with LeverDialogue, KBDPlugin, WildernessGateHandler with GateDialogue) | `world/wilderness_levers.rs`, `world/live/items/wilderness_levers.rs`, `crates/server/tests/live_world/wilderness_levers.rs` | [docs/wilderness-levers.md](docs/wilderness-levers.md) | `suite::wilderness_levers::`, `wilderness-levers-oracle`, live_world `wildernesslevers` |
| Region access (TaverlyDungeonPlugin with ArmourSuitNPC, GnomeStrongholdPlugin, GnomeStrongholdLadderListener, WildernessDitchPlugin with WildernessInterfacePlugin, KeldagrimOptionHandlers, ShantayPassPlugin, ShantayOptionPlugin, ShantayDialogue, ShantayGuard, KeldagrimListeners, GETrapdoorDialogue, KeldagrimCartMethods, CartConductorDialogue, DwarvenBoatmanDialogue, RugMerchantDialogue) | `world/region_access.rs`, `world/live/items/region_access.rs`, `crates/server/tests/live_world/region_access.rs` | [docs/region-access.md](docs/region-access.md) | `suite::region_access::`, `region-access-oracle`, live_world `gnomestronghold`, `wildernessditch`, `keldagrim`, `shantaypass`, `shantaydialogue`, `keldagrimcart`, `rugmerchant`, `keldconductor`, `keldboatman` and `druidic_ritual` |
| Fishing Trawler (the waiting room, the game session and its pulses, leaks, net and bailing, the reward net and loot) | `world/fishing_trawler.rs`, `world/live/items/fishing_trawler.rs` | [docs/fishing-trawler.md](docs/fishing-trawler.md) | `suite::fishing_trawler::`, `fishing-trawler-oracle`, live_world `trawler` |
| Mage Arena (MageArenaPlugin's pools, statues and capes, MageArenaZone, KolodionSession, KolodionNPC, MageArenaNPC, the Kolodion, Lundail and Chamber Guardian dialogues, GodType) | `world/mage_arena.rs`, `world/live/items/mage_arena.rs` | [docs/mage-arena.md](docs/mage-arena.md) | `suite::mage_arena::`, `mage-arena-oracle`, live_world `magearena` |
| All Fired Up's beacon network (AFUBeacon, AFUBeaconListeners and their scripts, AFUTimer, AFURepairClimbHandler, BeaconTenderDialogue, KingRoaldDialogue with KingRoaldAFUMiniDialogue) | `world/all_fired_up.rs`, `world/live/items/all_fired_up.rs`, `crates/server/tests/live_world/all_fired_up.rs` | [docs/all-fired-up.md](docs/all-fired-up.md) | `suite::all_fired_up::`, `all-fired-up-oracle`, `suite::content_timers::`, live_world `allfiredup` |
| Fist of Guthix's ladders and rewards (FogInteractionHandler with ClimbPulse, FOGRewardsInterface, ReggieDialogue) | `world/fist_of_guthix.rs`, `world/live/items/fist_of_guthix.rs`, `crates/server/tests/live_world/fist_of_guthix.rs` | [docs/fist-of-guthix.md](docs/fist-of-guthix.md) | `suite::fist_of_guthix::`, `fist-of-guthix-oracle`, live_world `fistofguthix`, `foggloves` (the gloves' charges) |
| Barbarian pyre ships (PyreSiteListener with FerociousBarbarianNPC and PeacefulBarbarianNPC) | `world/pyre_site.rs`, `world/live/items/pyre_site.rs`, `crates/server/tests/live_world/pyre_site.rs` | [docs/pyre-site.md](docs/pyre-site.md) | `suite::pyre_site::`, `pyre-site-oracle`, live_world `pyreship` |
| Desert heat (DesertZone's zone, heat pulse, evaporation, waterskins, thirst) | `world/desert_zone.rs`, `world/live/items/desert_zone.rs` | [docs/desert-zone.md](docs/desert-zone.md) | `suite::desert_zone::`, `desert-zone-oracle`, live_world `desertheat` |
| Smoke Dungeon (SmokeDungeon's zone, smoke pulse, well and rope) | `world/smoke_dungeon.rs`, `world/live/items/smoke_dungeon.rs` | [docs/smoke-dungeon.md](docs/smoke-dungeon.md) | `suite::smoke_dungeon::`, `smoke-dungeon-oracle`, live_world `smokedungeon` |
| Mage Training Arena (MageTrainingArenaPlugin, MTAType, MTAZone, MTAShop, the four rooms and MTAListeners) | `world/mta`, `world/live/items/mta.rs` | [docs/mta.md](docs/mta.md) | `suite::mta::`, `mta-oracle`, `suite::modern_spells::`, `modern-spells-oracle`, `suite::zone_claims::`, live_world `mtaalchemy`, `mtaarena`, `mtashop`, `mtatheatre` and `mtahat` |
| Blast Furnace (BlastFurnace, BlastState, BFOreContainer, BFPlayerState, BFBeltOre, BFSceneryController, the timer, the listeners, the door dialogue and BlastFurnaceForemanNPC, bound live) | `world/blast_furnace.rs`, `world/live/items/blast_furnace.rs`, `crates/server/tests/live_world/blast_furnace.rs` | [docs/blast-furnace.md](docs/blast-furnace.md) | `suite::blast_furnace::`, `blast-furnace-oracle`, live_world `blastfurnace` |
| Runecrafting Guild (RunecraftingGuildListeners, TokenExchangeInterface, MapTableInterface, bound live; not the Great Orb Project) | `world/rc_guild.rs`, `world/live/items/rc_guild.rs`, `crates/server/tests/live_world/rc_guild.rs` | [docs/rc-guild.md](docs/rc-guild.md) | `suite::rc_guild::`, `rc-guild-oracle`, live_world `rcguild` |
| Ancient Cavern (AncientCavern: the whirlpool's dive, the log ride, the skeleton piles; WhirlpoolWarningDialogue; bound live) | `world/ancient_cavern.rs`, `world/live/items/agility/ancient_cavern.rs`, `crates/server/tests/live_world/ancient_cavern.rs` | [docs/ancient-cavern.md](docs/ancient-cavern.md) | `suite::ancient_cavern::`, `ancient-cavern-oracle`, live_world `ancientcavern` |
| Canoes (CanoeListener: the River Lum stations, shaping, floating and the ride, bound live) | `world/canoe.rs`, `world/live/items/agility/canoe.rs`, `crates/server/tests/live_world/canoe.rs` | [docs/canoe.md](docs/canoe.md) | `suite::canoe::`, `canoe-oracle`, live_world `canoe` |
| Ship travel (Ships, ShipTravelPulse, SeamanDialoguePlugin with SeamanListener, CustomsOfficerDialogue with CustomsOfficerPlugin, CaptainBarnabyListener, MonkOfEntranaDialogue with EntranaListeners, PortsObjectPlugin's gangplanks, bound live) | `world/ships.rs`, `world/live/items/ships.rs`, `crates/server/tests/live_world/ships.rs` | [docs/ships.md](docs/ships.md) | `suite::ships::`, `ships-oracle`, live_world `shipkaramja`, `shipentrana` and `shipbrimhaven` |
| Vinesweeper (the Vinesweeper listeners, VinesweeperNPC, the Blinkin and Winkin dialogues, bound live) | `world/vinesweeper.rs`, `world/live/items/vinesweeper.rs`, `crates/server/tests/live_world/vinesweeper.rs` | [docs/vinesweeper.md](docs/vinesweeper.md) | `suite::vinesweeper::`, `vinesweeper-oracle`, live_world `vinesweeper` |
| Tutorial Island's start and skip (TutorialLoginCheck, TutorialStage with TutorialDialogs, CharacterDesign, SkippyNPC with SkipTutorialDialogue, TutorialMagicTutorDialogue; not the rest of the tutorial) | `world/content/tutisland`, `world/live/tutorial.rs`, `crates/server/tests/live_world/tutorial.rs` | [docs/tutorial-island.md](docs/tutorial-island.md) | `suite::tutorial::`, `tutorial-oracle`, live_world `live_world_tutorial_island_start_and_skip` |
| The jobs system (JobManager with its hooks, save and daily limit, WorkForInteractionListener, TaskListReadListener, StartJobDialogueFile, CheckJobDialogueFile, the job tables and employers) | `world/jobs.rs`, `world/live/items/jobs.rs`, `crates/server/tests/live_world/jobs.rs` | [docs/jobs.md](docs/jobs.md) | `suite::jobs::`, `jobs-oracle`, live_world `jobs` |
| Raw ingredients (soft clay, field picking, windmills) | `world/ingredients.rs`, `world/live/items/ingredients.rs` | [docs/ingredients.md](docs/ingredients.md) | `suite::ingredients::`, `ingredients-oracle`, live_world `ingredients` |
| Scenery click dispatch and approach | `world/scenery_action.rs`, `world/scenery_options.rs` | [docs/scenery-actions.md](docs/scenery-actions.md) | `suite::scenery_action::`, `suite::scenery_options::`, `scenery-action-oracle` |
| Entity regions | `world/entity_regions.rs` | [docs/entity-regions.md](docs/entity-regions.md) | `suite::entity_regions::`, `entity-regions-oracle` |
| Zones and region activity | `world/zones.rs`, `world/region_activity.rs` | [docs/zones.md](docs/zones.md) | `suite::zones::`, `zones-oracle` |
| Dynamic regions | `world/dynamic_region.rs`, `world/dynamic_scene.rs` | [docs/dynamic-regions.md](docs/dynamic-regions.md) | `suite::dynamic_regions::`, `dynamic-regions-oracle` |
| Activities and cutscenes (installed live for FluffyCutscene, DragonSlayerCutscene, RJCutscenePlugin, JulietCutscenePlugin, GDiplomacyCutscene, DemonSlayerCutscene and WallyCutscenePlugin and, on the Kotlin Cutscene utility, UndergroundCutscene and LostTribeCutscene) | `world/activities`, `world/live/activities.rs`, `world/live/ds_cutscene.rs`, `world/live/rj_cutscene.rs`, `world/live/gd_cutscene.rs`, `world/live/dsl_cutscene.rs` | [docs/activities.md](docs/activities.md) | `suite::activities::`, `activities-oracle`, `suite::fluffy_cutscene::`, `suite::dragon_slayer_cutscene`, `suite::romeo_juliet_cutscenes`, `suite::goblin_diplomacy`, live_world `wolfwhistleplay`, `dragon_slayer`, `romeo_juliet`, `goblin_diplomacy` and `plague_city` |
| Teleports | `world/teleport.rs` | [docs/teleport.md](docs/teleport.md) | `suite::teleport::`, `teleport-oracle` |
| Map viewport traversal | `world/map_chunk_render.rs` | [docs/map-chunk-render.md](docs/map-chunk-render.md) | `suite::map_chunk_render::`, `map-chunk-render-oracle` |
| Chunk synchronization | `world/chunk_sync.rs` | [docs/chunk-synchronization.md](docs/chunk-synchronization.md) | `suite::chunk_sync::`, `chunk-sync-oracle` |
| Walking queue | `world/walking.rs` | [docs/walking.md](docs/walking.md) | `suite::walking::`, `walking-oracle` |
| Pathfinding and reach | `world/pathfinding` | [docs/pathfinding.md](docs/pathfinding.md) | `suite::pathfinding::`, `pathfinding-oracle` |
| Movement pulses | `world/movement` | [docs/movement.md](docs/movement.md) | `suite::movement::`, `movement-oracle` |
| Destination dispatch and navigation | `world/navigation.rs`, `world/pathfinding/dispatch.rs` | [docs/navigation.md](docs/navigation.md) | `suite::path_dispatch::`, `suite::navigation::`, `navigation-oracle` |
| Walk requests and player-walk assembly | `world/walk_request.rs`, `world/player_walk.rs`, `world/tick.rs` | [docs/player-walking.md](docs/player-walking.md) | `suite::walk_request::`, `suite::player_walk::`, `player-walk-oracle` |
| Packet queue and update sequence | `world/packet_queue.rs`, `world/update.rs` | [docs/world-update.md](docs/world-update.md) | `suite::world_update::`, `world-update-oracle` |
| Force movement | `world/force_movement.rs` | [docs/force-movement.md](docs/force-movement.md) | `suite::force_movement::`, `force-movement-oracle` |
| Pulses | `pulses.rs` | [docs/pulses.md](docs/pulses.md) | `suite::pulses::`, `pulses-oracle` |
| Shared world pulse runner | `world/scenery_runtime.rs` | [docs/world-pulses.md](docs/world-pulses.md) | `suite::world_pulses::`, `world-pulses-oracle` |
| Entity scripts | `scripts.rs`, `world/script_runtime.rs` | [docs/scripts.md](docs/scripts.md) | `suite::scripts::`, `suite::script_runtime::`, `scripts-oracle` |
| Action locks | `world/action_locks.rs` | [docs/action-locks.md](docs/action-locks.md) | `suite::action_locks::`, `action-locks-oracle` |
| Entity event hooks | `world/entity_events.rs` | [docs/entity-events.md](docs/entity-events.md) | `suite::entity_events::`, `entity-events-oracle` |
| core/api/utils | `world/api_utils.rs` | [docs/api-utils.md](docs/api-utils.md) | `suite::api_utils::`, `api-utils-oracle` |
| Update masks | `world/update_masks.rs` | [docs/update-masks.md](docs/update-masks.md) | `suite::update_masks::`, `update-masks-oracle` |
| Prepared-player masks | `world/prepared_masks.rs` | [docs/prepared-masks.md](docs/prepared-masks.md) | `suite::prepared_masks::`, `prepared-masks-oracle` |
| Animation, Graphics, Animator | `world/animation.rs`, `world/prepared_animation.rs` | [docs/animator.md](docs/animator.md) | `suite::animator::`, `animator-oracle`, `animator-audit` |
| Ground item manager, spawns, spawn loader, owning world | `world/ground_manager.rs`, `world/ground_spawn.rs`, `world/ground_spawn_loader.rs`, `world/ground_world.rs` | [docs/ground-manager.md](docs/ground-manager.md), [docs/ground-spawns.md](docs/ground-spawns.md), [docs/ground-spawn-loader.md](docs/ground-spawn-loader.md), [docs/ground-world.md](docs/ground-world.md) | `suite::ground_manager::`, `suite::ground_spawn::`, `suite::ground_spawn_loader::`, `suite::clear_chunk::` and their oracles |
| Pickup and live Take | `world/pickup.rs`, `world/pickup_runtime.rs` | [docs/pickup.md](docs/pickup.md), [docs/live-take.md](docs/live-take.md) | `suite::pickup::`, `pickup-oracle` |
| Ground clicks, targets, options and runtime | `world/ground_action.rs`, `world/ground_options.rs`, `world/ground_runtime.rs`, `world/player_walk/ground_targets.rs` | [docs/ground-runtime.md](docs/ground-runtime.md), [docs/ground-targets.md](docs/ground-targets.md), [docs/ground-options.md](docs/ground-options.md) | `suite::ground_runtime::`, `suite::ground_target::`, `suite::ground_options::`, `suite::ground_action::` |
| Client ground items | `crates/client-data/src` | [docs/ground-items.md](docs/ground-items.md) | `ground-items-oracle` |
| Interaction listeners | `world/interaction_listeners.rs` | [docs/interaction-listeners.md](docs/interaction-listeners.md) | `suite::interaction_listeners::`, `interaction-listeners-oracle` |
| Legacy interaction | `world/legacy_interaction.rs` | [docs/legacy-interactions.md](docs/legacy-interactions.md) | `suite::legacy_interaction::`, `legacy-interaction-oracle` |
| Interaction runtime | `world/legacy_runtime.rs` | [docs/interaction-runtime.md](docs/interaction-runtime.md) | `suite::interaction_runtime::`, `interaction-runtime-oracle` |
| Interaction options | `world/interaction_options.rs` | [docs/interaction-options.md](docs/interaction-options.md) | `suite::interaction_options::`, `interaction-options-oracle` |
| Packet handlers | `world/packet_handlers` | [docs/packet-handlers.md](docs/packet-handlers.md) | `suite::packet_handlers::`, `packet-handlers-oracle` |
| Global handlers | `world/global_handlers` | [docs/global-handlers.md](docs/global-handlers.md) | `suite::global_handlers::`, `global-handlers-oracle` |
| Interfaces | `world/interfaces.rs` | [docs/interfaces.md](docs/interfaces.md) | `suite::interfaces::`, `interfaces-oracle` |
| InterfaceManager lifecycle | `world/interfaces.rs` | [docs/interface-manager.md](docs/interface-manager.md) | `suite::interfaces::`, `interfaces-oracle` |
| Component objects | `world/component_objects.rs` | [docs/component-objects.md](docs/component-objects.md) | `suite::interfaces::`, `suite::bank_pin::` |
| Deferred input | `world/input_prompt.rs` | [docs/input-prompt.md](docs/input-prompt.md) | `suite::input_prompt::`, `input-prompt-oracle` |
| Dialogue interpreter | `world/dialogue` | [docs/dialogue.md](docs/dialogue.md) | `suite::dialogue::`, `dialogue-oracle` |
| Dialogue line wrap (owner's difference) | `world/dialogue/wrap.rs` | [docs/dialogue-line-wrap.md](docs/dialogue-line-wrap.md) | `suite::dialogue_line_wrap::` |
| Dialogue DSLs | `world/dialogue_dsl` | [docs/dialogue-dsl.md](docs/dialogue-dsl.md) | `suite::dialogue_dsl::`, `dialogue-dsl-oracle` |
| Plain dialogue and Continue | `world/plain_dialogue.rs` | [docs/plain-dialogue.md](docs/plain-dialogue.md) | `suite::plain_dialogue::`, `plain-dialogue-oracle` |
| ContentAPI and its live binding | `world/content_api`, `world/live/ported/content_api.rs` | [docs/content-api.md](docs/content-api.md) | `suite::content_api::`, `suite::content_services::`, `suite::live_content_api::`, `content-api-oracle` |
| Content timers | `timers/content` | [docs/content-timers.md](docs/content-timers.md) | `suite::content_timers::`, `content-timers-oracle` |
| Commands, quick chat, abuse reports | `world/commands`, `world/quick_chat.rs`, `world/abuse_report.rs` | [docs/commands.md](docs/commands.md) | `suite::commands::`, `commands-oracle` |
| Command sets and system manager | `world/commands`, `world/system_manager.rs`, `world/command_packets.rs` | [docs/command-sets.md](docs/command-sets.md) | `suite::command_sets::`, `command-sets-oracle` |
| Content kit and ported content | `world/content`, `world/live/ported` | [docs/content-porting.md](docs/content-porting.md) (ports: docs/content-index.md) | `suite::content_registry::`, `suite::content_dialogues::`, `suite::content_listeners::`, each port's corpus |
| Visual client (JVM-checked parts) | `crates/client/src` | [docs/client-protocol-and-cache.md](docs/client-protocol-and-cache.md) | the named rs09-client tests and JDK 25 oracles in its Rules |
| Music | `crates/audio/src` | [docs/client-protocol-and-cache.md](docs/client-protocol-and-cache.md) | `cargo test -p rs09-audio`, `music-oracle` |
| Client smoke | `crates/client/src/game/npc_menu_capture.rs` | [docs/client-smoke.md](docs/client-smoke.md) | `cargo xtask client-smoke` (needs `RS09_ALLOW_VISUAL=1`) |
| Headless sessions and scenery | `crates/headless/src`, `crates/client-data/src` | [docs/headless-scenery.md](docs/headless-scenery.md) | headless Session/scenery tests, `game-packets-oracle` |
| Headless agent | `crates/headless/src/agent.rs` | [docs/headless-agent.md](docs/headless-agent.md) | headless agent tests, `live_agent` |
| Dialogue explorer and the live log tap | `crates/headless/src/explore.rs`, `crates/headless/tests/dialogue_explorer.rs`, `crates/headless/explore`, `world/live/log_tap.rs` | [docs/dialogue-explorer.md](docs/dialogue-explorer.md) | headless explore tests, `RS09_EXPLORE=all` `dialogue_explorer` |
