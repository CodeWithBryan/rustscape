//! Booting the live world: a world directory assembled from the data
//! directory, the cache and the saves directory; the native start-up over it;
//! the canonical world built from what the start-up loaded.
use super::{
    P,
    host::{Live, SaveJob},
    inner::{Inner, WorldSettings},
    not_ported::NotPorted,
    walk::{Maps, Walk},
};
use crate::{
    auth::{Authenticator, Clock, factory::Registry as AuthRegistry, password::Passwords},
    config::Configuration,
    player::persisted::{host::World as PersistedWorld, music},
    startup::{
        self,
        generators::Seeds,
        sequence::{self, Inputs, Policy},
        store::WorldWrites,
    },
    world::{
        doors::Location,
        driver::Driver,
        interaction_options,
        login::Constants,
        repository::{self, Repository},
        scene::{CacheAssets, Scene},
        social,
    },
};
use rs09_cache::{Limits, archive::Archive, store::Store};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Instant,
};

/// What `--world` is given.
#[derive(Clone, Debug)]
pub struct Options {
    /// The original's world directory with `worldprops/default.conf` and
    /// `data/configs` (the world-trace template, for example).
    pub data: PathBuf,
    /// The cache directory (`CACHE_PATH`).
    pub cache: PathBuf,
    /// Where the live world writes: player saves (`<saves>/players`), the
    /// server store and the assembled world directory.
    pub saves: PathBuf,
    /// Print log lines and the first call of each not-ported answer.
    pub verbose: bool,
    /// Test only: players (by name) whose every entity event dispatch but
    /// the tick is told to them as a game message (world/live/events.rs).
    /// `rs09-server` leaves it empty.
    pub event_probe: Vec<String>,
    /// Test only: the NPC id whose Talk-to opens the everyday-services probe
    /// dialogue (world/content/probe.rs, not original content).
    /// `rs09-server` leaves it unset.
    pub content_probe: Option<i32>,
    /// Test only: `::questprobe start|finish <QUESTS_CONSTANT>` runs
    /// ContentAPI startQuest/finishQuest for the sender
    /// (world/live/quests.rs). `rs09-server` leaves it false.
    pub quest_probe: bool,
    /// Test only: leave `TutorialLoginCheck` out of the login listeners, as
    /// if the class scan had not reached it (world/live/tutorial.rs), for
    /// test worlds whose fresh characters must not start Tutorial Island's
    /// stage 0. `rs09-server` leaves it false.
    pub skip_tutorial_login: bool,
}

/// The start-up's report, for the caller.
pub struct Report {
    pub millis: u128,
    pub complete: bool,
    pub partial_steps: Vec<String>,
    pub npcs: usize,
}

/// A booted world and what the transport needs from it.
pub struct Booted {
    pub live: Live,
    pub configuration: Configuration,
    pub authenticator: Arc<Authenticator>,
    pub store: Store,
    pub report: Report,
}

/// Start-up writes go only under the saves directory.
struct SavesOnly(PathBuf);
impl WorldWrites for SavesOnly {
    fn create_dirs(&self, path: &Path) -> std::io::Result<()> {
        if !path.starts_with(&self.0) {
            return Err(std::io::Error::other(format!(
                "start-up write outside the saves directory refused: {}",
                path.display()
            )));
        }
        std::fs::create_dir_all(path)
    }
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// A path the configuration's `parsePath` keeps meaning the same file. It drops
/// a leading separator, so on Unix an absolute path becomes one relative to the
/// world directory (which the start-up resolves relative paths against).
/// Windows drive paths survive `parsePath` and stay absolute.
fn portable(world: &Path, path: &Path) -> PathBuf {
    if cfg!(windows) {
        return path.to_path_buf();
    }
    // Both sides by their real ancestry, so `..` and symlinks cannot make the
    // count of ascents wrong.
    let (world, path) = (real(world), real(path));
    let from: Vec<_> = world.components().collect();
    let to: Vec<_> = path.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut relative = PathBuf::new();
    for _ in common..from.len() {
        relative.push("..");
    }
    for part in &to[common..] {
        relative.push(part);
    }
    relative
}

/// The canonical path of the nearest existing ancestor, with the rest appended.
fn real(path: &Path) -> PathBuf {
    if let Ok(found) = path.canonicalize() {
        return found;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => real(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// `worldprops/default.conf` of the data directory with the four paths this
/// world owns replaced by absolute ones: the data, the cache, the server
/// store and the player saves. Nothing else changes.
pub fn assemble_world(options: &Options) -> Result<PathBuf, String> {
    let data = std::path::absolute(&options.data).map_err(|e| e.to_string())?;
    let cache = std::path::absolute(&options.cache).map_err(|e| e.to_string())?;
    let saves = std::path::absolute(&options.saves).map_err(|e| e.to_string())?;
    let source = data.join("worldprops").join("default.conf");
    let text =
        std::fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    let world = saves.join("world");
    let place = |path: &Path| slashes(&portable(&world, path));
    let replacements = [
        ("data_path", place(&data.join("data"))),
        ("cache_path", place(&cache)),
        ("store_path", place(&saves.join("serverstore"))),
        ("save_path", format!("{}/", place(&saves.join("players")))),
    ];
    let mut seen = BTreeSet::new();
    let mut out = String::new();
    for line in text.lines() {
        let key = line.split('=').next().unwrap_or_default().trim();
        if let Some((name, value)) = replacements.iter().find(|(k, _)| *k == key) {
            seen.insert(*name);
            out.push_str(&format!("{name} = \"{value}\"\n"));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    for (name, _) in &replacements {
        if !seen.contains(name) {
            return Err(format!("{} has no {name} line", source.display()));
        }
    }
    std::fs::create_dir_all(world.join("worldprops")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(saves.join("players")).map_err(|e| e.to_string())?;
    std::fs::write(world.join("worldprops").join("default.conf"), out)
        .map_err(|e| e.to_string())?;
    Ok(world)
}

/// `world.wrap_long_dialogue_lines`: a native-only setting the original's
/// ServerConfigParser never reads (docs/dialogue-line-wrap.md), so it is not
/// among the parsed world settings: it is read from the loaded TOML as
/// ContentAPI.getServerConfig().getBoolean reads a content key. Absent means
/// on, the owner's default; a value that is not a boolean refuses the boot.
fn wrap_long_dialogue_lines(config: &Configuration) -> Result<bool, String> {
    config
        .boolean("world.wrap_long_dialogue_lines", true)
        .map_err(|e| format!("world.wrap_long_dialogue_lines: {e}"))
}
/// `world.login_debug_mode`: native-only like the setting above. Absent means
/// off, the owner's default: no debug messages in chat unless a player asks
/// for them with `::debug`.
fn login_debug_mode(config: &Configuration) -> Result<bool, String> {
    config
        .boolean("world.login_debug_mode", false)
        .map_err(|e| format!("world.login_debug_mode: {e}"))
}
/// `world.experience_rate`: native-only like the settings above. Every
/// experience gain is multiplied by it; absent means 1, the original's gains.
/// Anything but a number above 0 and up to 1000 refuses the boot.
fn experience_rate(config: &Configuration) -> Result<f64, String> {
    let value = config
        .data()
        .and_then(|root| root.get("world"))
        .and_then(|world| world.get("experience_rate"));
    parse_experience_rate(value)
}
fn parse_experience_rate(value: Option<&toml::Value>) -> Result<f64, String> {
    let Some(value) = value else {
        return Ok(1.0);
    };
    value
        .as_float()
        .or_else(|| value.as_integer().map(|rate| rate as f64))
        .filter(|rate| *rate > 0.0 && *rate <= 1000.0)
        .ok_or_else(|| {
            format!("world.experience_rate: {value:?} is not a number above 0 and up to 1000")
        })
}
fn constant_location(config: &Configuration, key: &str) -> Result<Location, String> {
    let v: Vec<i32> = serde_json::from_value(config.constants()[key].clone())
        .map_err(|e| format!("{key}: {e}"))?;
    if v.len() != 3 {
        return Err(format!("{key} is not a location"));
    }
    Ok(Location::new(v[0], v[1], v[2]))
}

fn text_constant(config: &Configuration, key: &str) -> Result<String, String> {
    config.constants()[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("configuration has no {key}"))
}

fn constant_bool(config: &Configuration, key: &str) -> Result<bool, String> {
    config.constants()[key]
        .as_bool()
        .ok_or_else(|| format!("configuration has no {key}"))
}

/// Boots the world. Every refused or partial start-up step is reported; the
/// start-up runs with `Policy::ContinuePastRefusals`.
pub fn boot(options: &Options, saves: std::sync::mpsc::Sender<SaveJob>) -> Result<Booted, String> {
    let started = Instant::now();
    let world_dir = assemble_world(options)?;
    let world_root = world_dir.clone();
    let saves_dir = std::path::absolute(&options.saves).map_err(|e| e.to_string())?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos() as i64;
    let inputs = Inputs {
        world: world_dir,
        seeds: Seeds {
            shared: nanos,
            math: nanos.rotate_left(17),
            shuffle: nanos.rotate_left(31),
            thread_local: nanos.rotate_left(47),
        },
        max_definitions: 1_000_000,
        writes: Arc::new(SavesOnly(saves_dir.clone())),
        lower_case: rs09_game_core::java_lower::lowercase_root,
    };
    let startup =
        sequence::start(&inputs, Policy::ContinuePastRefusals).map_err(|e| e.to_string())?;
    let partial_steps = startup
        .steps
        .iter()
        .filter(|s| !matches!(s.outcome, sequence::Outcome::Native))
        .map(|s| format!("{:?}", s.step))
        .collect();
    let complete = startup.complete;
    let mut world = startup.world;
    let configuration = world
        .settings
        .take()
        .ok_or("the start-up loaded no configuration")?;
    let store = world.cache.clone().ok_or("the start-up opened no cache")?;
    let config_path = world
        .config_path
        .clone()
        .ok_or("configuration has no CONFIG_PATH")?;

    // ServerConstants and GameWorld.settings the login and social code read.
    let settings = configuration
        .world()
        .ok_or("configuration has no [world]")?;
    let values = settings.values();
    let value_str = |key: &str| -> Result<String, String> {
        values
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .ok_or_else(|| format!("[world] has no {key}"))
    };
    let value_bool = |key: &str| -> Result<bool, String> {
        values
            .get(key)
            .and_then(|v| v.as_bool())
            .ok_or_else(|| format!("[world] has no {key}"))
    };
    let constants = Constants {
        server_name: text_constant(&configuration, "SERVER_NAME")?,
        world_id: settings.world_id(),
        home_location: Some(constant_location(&configuration, "HOME_LOCATION")?),
        daily_account_limit: configuration.constants()["DAILY_ACCOUNT_LIMIT"]
            .as_i64()
            .ok_or("configuration has no DAILY_ACCOUNT_LIMIT")? as i32,
        config_path: Some(config_path.clone()),
        rules_and_info_enabled: configuration.constants()["RULES_AND_INFO_ENABLED"]
            .as_bool()
            .ok_or("configuration has no RULES_AND_INFO_ENABLED")?,
        message_model: values
            .get("message_model")
            .and_then(|v| v.as_i64())
            .ok_or("[world] has no message_model")? as i32,
        message_string: value_str("message_string")?,
    };
    let world_settings = WorldSettings {
        world_name: value_str("name")?,
        dev_mode: value_bool("isDevMode")?,
        enable_default_clan: value_bool("enable_default_clan")?,
        global_chat: configuration.constants()["ENABLE_GLOBAL_CHAT"]
            .as_bool()
            .ok_or("configuration has no ENABLE_GLOBAL_CHAT")?,
        ms_secret_key: text_constant(&configuration, "MS_SECRET_KEY")?,
        skillcape_perks: value_bool("skillcape_perks")?,
        allow_token_purchase: value_bool("allow_token_purchase")?,
    };
    let start = constant_location(&configuration, "START_LOCATION")?;
    let save_path = {
        let path = text_constant(&configuration, "PLAYER_SAVE_PATH")?.replace('\\', "/");
        // A relative save path (Unix, see `portable`) is the world directory's.
        let path = if Path::new(&path).is_absolute() {
            path
        } else {
            format!("{}/{path}", slashes(&world_root))
        };
        if path.ends_with('/') {
            path
        } else {
            format!("{path}/")
        }
    };

    // The canonical actor state the start-up filled with its NPCs.
    let mut state = std::mem::take(&mut world.actors);
    let varbits = Arc::new(
        Archive::open(store.clone(), 22, None, Limits::default()).map_err(|e| format!("{e:?}"))?,
    );
    state
        .bind_varbit_assets(varbits.clone())
        .map_err(|e| e.to_string())?;
    let custom = std::fs::read_to_string(format!("{config_path}varbit_definitions.json"))
        .map_err(|e| format!("varbit_definitions.json: {e}"))?;
    crate::definitions::varbit::Loader::load_text(&state.identity().varbits(), &custom)
        .map_err(|e| format!("custom varbits: {e:?}"))?;

    // MusicEntry.SONGS from the start-up's music loader.
    let mut persisted = PersistedWorld::default();
    // QuestRepository.QUESTS as the class scan leaves it (super::quests).
    let quests = std::sync::Arc::new(super::quests::registry());
    persisted.quests = quests.persisted().clone();
    // SpellBook's registered combat spells, which parseAutocastSpell
    // looks the saved autocast spell up in.
    persisted.spells = crate::world::spells::table::persisted_registry();
    for (id, entry) in world.songs.iter() {
        persisted.songs.songs.insert(
            *id,
            music::Song {
                name: entry.name.clone().unwrap_or_else(|| "null".into()),
                index: entry.index,
            },
        );
    }

    let repository: Repository<P> = Repository::new(repository::MAX_PLAYERS, repository::MAX_NPCS)
        .map_err(|e| format!("{e:?}"))?;
    // Auth.configure with the live repository's name map as the online
    // lookup (the start-up's registry looks at the start-up's repository,
    // which holds only NPCs).
    let online_names = repository.clone();
    let mut auth = AuthRegistry::default();
    auth.configure(
        &configuration.auth_settings(),
        Arc::new(Passwords::default()),
        move |name: &str| {
            let key = Some(rs09_game_core::java_lower::lowercase_root(name).replace(' ', "_"));
            online_names.name_entries().iter().any(|(n, _)| *n == key)
        },
    )
    .map_err(|e| e.to_string())?;
    let authenticator = auth
        .authenticator()
        .cloned()
        .ok_or("Auth.configure made no authenticator")?;
    let storage = auth
        .provider()
        .ok_or("Auth.configure made no provider")?
        .storage();

    let items = Arc::new(std::mem::take(&mut world.items));
    let keys = std::mem::take(&mut world.region_keys);
    let scene = Scene::new(
        CacheAssets {
            archive: Archive::open(store.clone(), 5, None, Limits::default())
                .map_err(|e| format!("{e:?}"))?,
            keys: keys
                .iter()
                .map(|(id, k)| (id, k.map(|n| n as u32)))
                .collect(),
        },
        std::mem::take(&mut world.scenery),
        std::mem::take(&mut world.doors),
    );
    let clock: Arc<Clock> = Arc::new(crate::runtime::wall_clock);
    let npc_store = std::mem::replace(&mut world.entities, crate::startup::npcs::Npcs::new()?);
    let generators = std::mem::replace(
        &mut world.generators,
        crate::startup::generators::WorldGenerators::new(Seeds {
            shared: 0,
            math: 0,
            shuffle: 0,
            thread_local: 0,
        }),
    );
    let loaded_regions = std::mem::take(&mut world.regions);
    // GroundItemManager's list, the GroundSpawn registry and the option
    // handler table the start-up's GroundSpawnLoader filled.
    let ground_items = std::mem::take(&mut world.ground);
    let item_options = std::mem::take(&mut world.item_options);
    // RangedConfigLoader's maps, for combat (super::combat).
    let ranged = std::mem::take(&mut world.ranged);
    // Runtime NPCs (super::runtime_npcs): the start-up's NPC definition table
    // with its configurations, the NPC archive and the timer registry.
    let spawning = super::runtime_npcs::Spawning::new(
        std::mem::take(&mut world.npcs),
        Some(Arc::new(
            Archive::open(store.clone(), 18, None, Limits::default())
                .map_err(|e| format!("{e:?}"))?,
        )),
        std::mem::take(&mut world.timers),
        constant_bool(&configuration, "HOLIDAY_EVENT_RANDOMS")?,
    );
    let inner = Inner {
        state,
        frames: BTreeMap::new(),
        factory: crate::inventory::container::Factory::new(&items),
        familiars: Default::default(),
        houses: Default::default(),
        items,
        registry: std::mem::take(&mut world.interfaces),
        options: interaction_options::Constants::default(),
        keys,
        constants,
        settings: world_settings,
        world: persisted,
        hooks: startup::scan::section("listeners.persistPlayer").len(),
        players: BTreeMap::new(),
        sessions: BTreeMap::new(),
        queue: Vec::new(),
        current: None,
        attribute_path: format!("{save_path}attributes/"),
        save_path,
        clock,
        start,
        ticks: 0,
        not_ported: NotPorted::new(options.verbose),
        varbits,
        repository: repository.clone(),
        storage,
        log: Vec::new(),
        verbose: options.verbose,
        npcs: npc_store,
        generators,
        timers: Default::default(),
        entity_hooks: Default::default(),
        event_probe: options.event_probe.clone(),
        content_probe: options.content_probe,
        max_pathfind_distance: configuration.constants()["MAX_PATHFIND_DISTANCE"]
            .as_i64()
            .ok_or("configuration has no MAX_PATHFIND_DISTANCE")?
            as i32,
        quests,
        quest_probe: options.quest_probe,
        skip_tutorial_login: options.skip_tutorial_login,
        combat: Default::default(),
        interface_listeners: Default::default(),
        dice_listeners: Vec::new(),
        interface_container: Default::default(),
        ge: super::ge::GeState {
            cheater: constant_bool(&configuration, "I_AM_A_CHEATER")?,
            bots_influence: constant_bool(&configuration, "BOTS_INFLUENCE_PRICE_INDEX")?,
            botstock_limit: configuration.constants()["BOTSTOCK_LIMIT"]
                .as_i64()
                .ok_or("configuration has no BOTSTOCK_LIMIT")? as i32,
            // ServerConstants.GE_AUTOSTOCK_ENABLED: ServerConfigParser reads
            // `world.autostock_ge` into the world settings, never into the
            // constant, so it keeps its initial false.
            autostock: false,
            // A relative path (Unix, see `portable`) is the world
            // directory's, as the save path is.
            data_path: configuration.constants()["GRAND_EXCHANGE_DATA_PATH"]
                .as_str()
                .map(|path| {
                    let path = path.replace('\\', "/");
                    if Path::new(&path).is_absolute() {
                        path
                    } else {
                        format!("{}/{path}", slashes(&world_root))
                    }
                }),
            ..Default::default()
        },
        mta_shop_closed: Vec::new(),
        slayer: Default::default(),
        barcrawl: Default::default(),
        jobs: Default::default(),
        daily_accounts: Default::default(),
        blast: Default::default(),
        rc_guild: Default::default(),
        canoe: Default::default(),
        seer_lock: Default::default(),
        lost_tribe: Default::default(),
        quest_scripts: Vec::new(),
        quest_summons: Vec::new(),
        quest_scenery: Vec::new(),
        line_wrap: wrap_long_dialogue_lines(&configuration)?
            .then(|| std::sync::Arc::new(crate::world::dialogue::wrap::LineWrap::new())),
        login_debug_mode: login_debug_mode(&configuration)?,
        experience_rate: experience_rate(&configuration)?,
        shops: super::shopping::ShopState {
            personalized: values.get("personalized_shops").and_then(|v| v.as_bool()),
            config_path: Some(config_path.clone()),
            clear_interval: configuration.constants()["PLAYER_STOCK_CLEAR_INTERVAL"]
                .as_i64()
                .ok_or("configuration has no PLAYER_STOCK_CLEAR_INTERVAL")?
                as i32,
            recirculate: constant_bool(&configuration, "PLAYER_STOCK_RECIRCULATE")?,
            ..Default::default()
        },
    };
    let names = |section: &str| -> Vec<String> {
        startup::scan::section(section)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    let driver = Driver::new(repository.clone());
    // SceneryBuilder's pulses go to GameWorld.Pulser: the scene's runner is
    // the driver's (their bodies: `Live::pulse_body`).
    let mut scene = scene;
    scene.runner = driver.pulser().clone();
    let ground = super::ground_items::Grounds::new(
        ground_items.manager,
        ground_items.spawns,
        item_options,
        inner.items.clone(),
        driver.pulser().clone(),
    );
    let mut live = Live {
        inner,
        social: social::Social::new(),
        driver,
        repository,
        walk: Walk {
            scene,
            animations: crate::world::prepared_animation::World::new(
                crate::definitions::animation::CacheSource(
                    Archive::open(store.clone(), 20, None, Limits::default())
                        .map_err(|e| format!("{e:?}"))?,
                ),
            ),
            maps: Maps::default(),
            active: BTreeSet::new(),
            ground,
            scenery: Default::default(),
            scenery_dispatch: false,
            interactions: None,
            approaches: Default::default(),
            player_handlers: Vec::new(),
            player_dispatch: false,
            follows: Vec::new(),
            content_pulses: Vec::new(),
            stopping_pulses: Vec::new(),
            barbarian_spots: Vec::new(),
            plunder_attackers: Vec::new(),
            familiar_follows: Vec::new(),
            spell_motions: Vec::new(),
            fog_ladders: false,
            fog_climbs: Vec::new(),
            gnome_ladders: false,
            witchs_ball: None,
            npc_option_handlers: BTreeMap::new(),
            npc_definition_handlers: BTreeMap::new(),
            npc_dispatch: false,
            pulses_queued: None,
            pyramid: Default::default(),
            brim: Default::default(),
            hunter: Default::default(),
            vinesweeper: Default::default(),
            mta_installed: false,
            mta_theatres: Default::default(),
        },
        login_listeners: names("listeners.login"),
        logout_listeners: names("listeners.logout"),
        login_plugins: names("listeners.loginPlugins"),
        logins: Vec::new(),
        tasks: VecDeque::new(),
        saves,
        inserted: 0,
        deferred: Vec::new(),
        online: Arc::new(Mutex::new(HashSet::new())),
        saved: 0,
        regions: super::regions::Regions::new(loaded_regions),
        npc_views: Default::default(),
        global: Default::default(),
        listeners: Default::default(),
        item_actions: Default::default(),
        zones: super::region_zones::RegionZones {
            enhanced_deep_wilderness: configuration.constants()["ENHANCED_DEEP_WILDERNESS"]
                .as_bool()
                .ok_or("configuration has no ENHANCED_DEEP_WILDERNESS")?,
            wild_pvp: value_bool("wild_pvp_enabled")?,
            ..Default::default()
        },
        content: super::content::ContentWorld::new(spawning),
        round: Default::default(),
        npc_faults: Default::default(),
        npc_reset_faults: Default::default(),
        npc_timers_due: Vec::new(),
        spare_state: None,
        commands: super::commands::LiveCommands::boot(
            configuration.constants(),
            values,
            crate::runtime::wall_clock(),
        )?,
        system: Default::default(),
        saves_skipped: Vec::new(),
        #[cfg(feature = "test-hooks")]
        test_faults: Default::default(),
    };
    // The start-up's NPCs in the live repository and the scene's chunks;
    // the tab content's component plugins and interface listeners.
    let npcs = super::npcs::join(&mut live)?;
    let ground = super::ground_items::join(&mut live)?;
    live.inner.log_line(format!(
        "{ground} start-up ground items joined to the scene's chunks"
    ));
    // The global handlers (register_scanned) with the bank booth constants.
    let booth = [
        constant_bool(&configuration, "BANK_BOOTH_QUICK_OPEN")?,
        constant_bool(&configuration, "BANK_BOOTH_NOTE_ENABLED")?,
        constant_bool(&configuration, "BANK_BOOTH_NOTE_UIM")?,
    ];
    live.install_global_handlers(booth)?;
    // ZoneBuilder.startup: the region zones.
    live.zone_startup()
        .map_err(|e| format!("ZoneBuilder.startup: {e:?}"))?;
    // DropListener and EquipHandler (InteractionListeners, ITEM).
    live.define_item_listeners()
        .map_err(|e| format!("item listeners: {e:?}"))?;
    // Combat: the ranged tables and the shared drop tables.
    live.install_combat_tables(ranged, &config_path, value_bool("isPvp")?);
    // The special attack handlers' newInstance (CombatSwingHandler.register).
    live.inner.combat.osrs_dragon_axe = constant_bool(&configuration, "DRAGON_AXE_USE_OSRS_SPEC")?;
    live.install_specials()?;
    // DragonfireSwingHandler's ServerConstants.BETTER_DFS (super::dragons).
    live.content.dragons.better_dfs = constant_bool(&configuration, "BETTER_DFS")?;
    // The install round after the dragons (super::round): dialogue, the
    // NPC talk listeners, input prompts, the bank, shops, trade, follow.
    live.round.second_bank = constant_bool(&configuration, "SECOND_BANK")?;
    live.round.activities.log_cutscene = constant_bool(&configuration, "LOG_CUTSCENE")?;
    live.install_round()?;
    // The content use-with listeners (super::items::everyday).
    live.install_content_use()?;
    live.install_doors()?;
    live.install_cow_milking()?;
    live.install_smelting()?;
    live.install_bolt_interface();
    live.install_smithing()?;
    live.install_crafting_tools()?;
    live.install_skill_items()?;
    live.install_crafting_wares()?;
    live.install_crafting_stations()?;
    live.install_crafting_jewellery()?;
    // SummoningCreationPlugin, ObeliskOptionPlugin and CS2Mapping 1186
    // from the enum archive (super::items::summoning).
    let enums = Archive::open(store.clone(), 17, None, Limits::default()).ok();
    live.install_summoning(enums.as_ref())?;
    // GrandExchange.startup, GEAutoStock, StockMarket, ExchangeItemSets,
    // GrandExchangeInterface and GrandExchangePlugin (super::ge). A failed
    // start leaves the GE off and is logged, as the original's startup
    // listener exception is.
    if let Err(e) = live.install_grand_exchange(enums.as_ref()) {
        live.inner
            .log_line(format!("Error starting the Grand Exchange: {e}"));
    }
    live.install_training_room()?;
    live.install_familiar_dialogues()?;
    live.install_crafting_leather()?;
    live.install_crafting_pottery()?;
    live.install_cooking_recipes()?;
    live.install_crafting_weaving()?;
    live.install_agility()?;
    live.install_agility_listeners()?;
    // WallBeastNTrigger's MapArea (super::wall_beast).
    if let Err(e) = live.install_wall_beast() {
        live.inner
            .log_line(format!("Error loading content WallBeastNTrigger: {e}"));
    }
    // DSCutsceneTrigger's MapArea (super::dsl_cutscene).
    if let Err(e) = live.install_ds_trigger() {
        live.inner
            .log_line(format!("Error loading content DSCutsceneTrigger: {e}"));
    }
    live.install_crafting_armour()?;
    live.install_tanning()?;
    live.install_slayer_handlers()?;
    if crate::startup::scan::section("scan.initializable")
        .contains(&crate::world::slayer::rewards::CLASS)
    {
        live.install_slayer_rewards();
    }
    live.install_activate_enchanted_gem()?;
    live.install_crafting_lights()?;
    live.install_herblore_tools()?;
    live.install_stalls()?;
    live.install_farming()?;
    // FarmingPatchZone's MapZone (a MapArea of the contentInterfaces scan).
    live.install_patch_zone()?;
    live.install_patch_options()?;
    live.install_dig_up_dialogue()?;
    live.install_sacks()?;
    live.install_hunter()?;
    // PuroPuroPlugin and CropCircleController's listeners (items::puro).
    live.install_puro()?;
    // ImplingJarListener (an InteractionListener of the contentInterfaces scan).
    live.install_impling_jars()?;
    // ImpBoxListener (an InteractionListener and InterfaceListener of the
    // contentInterfaces scan; items::imp_box).
    live.install_imp_box()?;
    // BoltPouchListener and BoltPouchInterface (the contentInterfaces
    // scan; items::skill_items).
    live.install_bolt_pouch()?;
    live.install_fur_clothing();
    // PitfallListeners (an InteractionListener of the contentInterfaces scan).
    live.install_pitfalls()?;
    // CommonKebbitEast and PolarKebbitHunting (HunterTracking plugins).
    live.install_tracking()?;
    live.install_runecrafting()?;
    live.install_houses()?;
    live.install_furnishing()?;
    live.install_rooms()?;
    live.install_servants()?;
    live.install_chapel()?;
    live.install_house_doors()?;
    live.install_study()?;
    live.install_npc_contact()?;
    live.install_dice_game()?;
    live.install_spellbook_swap()?;
    live.install_portal_chamber()?;
    live.install_stairs()?;
    live.install_seats()?;
    live.install_bedroom()?;
    live.install_workshop()?;
    live.install_kitchen()?;
    live.install_storage()?;
    live.install_halls()?;
    live.install_benches()?;
    // ShootingStarPlugin, StarSpriteDialogue and StarChartPlugin
    // (items::shooting_star).
    live.install_shooting_stars(constant_bool(&configuration, "SHOOTING_STAR_RING")?)?;
    // BlastFurnace, BlastFurnaceListeners and
    // BlastFurnaceInterfaceListener (items::blast_furnace).
    live.install_blast_furnace()?;
    // RockCrabNPC (an AbstractNPC of the initializable scan: super::rock_crab).
    live.install_rock_crab();
    live.install_pest_control_rewards();
    // RunecraftingGuildListeners, TokenExchangeInterface and
    // MapTableInterface (items::rc_guild).
    live.install_rc_guild()?;
    // Vinesweeper and VinesweeperNPC (items::vinesweeper).
    live.install_vinesweeper()?;
    // The Warriors' Guild's rooms (items::warriors_guild).
    live.install_warriors_guild()?;
    live.round.runecrafting.formula_revision =
        configuration.constants()["RUNECRAFTING_FORMULA_REVISION"]
            .as_i64()
            .ok_or("configuration has no RUNECRAFTING_FORMULA_REVISION")? as i32;
    live.install_chests()?;
    live.install_rogues_den()?;
    live.install_ancient_cavern()?;
    live.install_pyramid_plunder()?;
    live.install_sorceress_garden()?;
    live.install_prince_ali_rescue()?;
    live.install_gertrudes_cat()?;
    live.install_dragon_slayer()?;
    // Romeo & Juliet's cutscenes, dialogues, bushes and JulietNPC (super::rj_cutscene).
    live.install_romeo_juliet()?;
    live.install_plague_city()?;
    live.install_fremennik_trials()?;
    live.install_lost_tribe()?;
    // BogrogPlugin and its BogrogDialogue (items::bogrog).
    live.install_bogrog()?;
    live.install_gnome_restaurant()?;
    live.install_pick_doors()?;
    // The guild classes' scenery handlers and ChampionsGuildDoor's listener
    // (items::guild_doors): their keys and ids are no other content's.
    live.install_guild_doors()?;
    live.install_ranging_guild()?;
    live.define_champions_guild_door()?;
    live.define_keldagrim_listeners()?;
    live.define_dungeon_listeners()?;
    live.install_ingredients()?;
    live.install_slayer_entrances()?;
    live.install_dungeon_entrances()?;
    // The Wilderness levers and gates (items::wilderness_levers).
    live.define_wilderness_gates()?;
    live.install_wilderness_levers()?;
    live.install_region_access()?;
    live.install_smoke_dungeon()?;
    live.install_desert_zone()?;
    live.install_fishing_trawler()?;
    // Ship travel's listeners, dialogue plugins and option handlers
    // (items::ships).
    live.install_ships()?;
    live.install_mage_arena()?;
    live.install_pest_control_game()?;
    live.install_all_fired_up()?;
    live.install_fist_of_guthix()?;
    live.install_pyre_site()?;
    live.install_lost_city_listeners()?;
    live.install_desert_treasure()?;
    live.install_horror_from_the_deep()?;
    live.install_waterfall_quest()?;
    live.install_clock_tower()?;
    live.install_heroes_quest()?;
    live.install_troll_stronghold()?;
    live.install_family_crest()?;
    live.install_witchs_house()?;
    live.install_shield_of_arrav()?;
    live.install_scorpion_catcher()?;
    live.install_jungle_potion()?;
    live.install_tree_gnome_village()?;
    live.install_nature_spirit()?;
    live.install_creature_of_fenkenstrain()?;
    live.install_dig_site()?;
    live.install_jobs()?;
    live.install_mta()?;
    live.define_milling_listener()?;
    live.install_familiars()?;
    live.install_pet_plugins()?;
    // Ported content (world/content, the live content::PORTS). The class scan
    // puts DonieDialogue between LeatherCraftDialogue and SkillDialoguePlugin,
    // but the order is not observable: every dialogue plugin registers a key
    // of its own (48923, 2238, 3 << 16) and the other installs fill other
    // registries (listeners, use-with handlers, components).
    live.install_ported()?;
    // Goblin Diplomacy's cutscene, the generals' dialogue (in place of the
    // content port's registration, as GDiplomacyCutscene.register() replaces
    // it) and GoblinDiplomacyPlugin (super::gd_cutscene).
    live.install_goblin_diplomacy()?;
    live.install_demon_slayer()?;
    // Ported listener content (world/content, the live content::LISTENERS):
    // ClassScanner registers InteractionListeners in the scan of
    // contentInterfaces, before the initializable plugins; their keys are
    // their own, so registering them after the other installs is not
    // observable (two classes registering one key would fail as the
    // original does, IllegalStateException).
    live.install_ported_listeners()?;
    // GameWorld.prompt(true)'s last flag: PRIVATE in dev mode, otherwise
    // ACTIVE (super::system); the worker thread starts right after.
    let state = if live.inner.settings.dev_mode {
        crate::world::system_manager::State::Private
    } else {
        crate::world::system_manager::State::Active
    };
    live.system_flag(state)
        .map_err(|e| format!("SystemManager.flag: {}", e.java_string()))?;
    Ok(Booted {
        live,
        configuration,
        authenticator,
        store,
        report: Report {
            millis: started.elapsed().as_millis(),
            complete,
            partial_steps,
            npcs,
        },
    })
}

#[cfg(test)]
mod experience_rate_tests {
    use super::parse_experience_rate;
    #[test]
    fn the_experience_rate_is_one_unless_a_sound_number_is_set() {
        use toml::Value;
        assert_eq!(parse_experience_rate(None), Ok(1.0));
        assert_eq!(parse_experience_rate(Some(&Value::Integer(10))), Ok(10.0));
        assert_eq!(parse_experience_rate(Some(&Value::Float(2.5))), Ok(2.5));
        for bad in [
            Value::Integer(0),
            Value::Integer(-5),
            Value::Integer(1001),
            Value::Float(f64::NAN),
            Value::Float(f64::INFINITY),
            Value::String("10".into()),
            Value::Boolean(true),
        ] {
            assert!(parse_experience_rate(Some(&bad)).is_err(), "{bad:?}");
        }
    }
}

#[cfg(all(test, unix))]
mod portable_tests {
    use super::portable;
    #[test]
    fn relative_paths_survive_parent_components() {
        let root = std::env::temp_dir().join(format!("rs09-portable-{}", std::process::id()));
        let saves = root.join("runs/tmp/../saves");
        let cache = root.join("assets/cache");
        std::fs::create_dir_all(root.join("runs/tmp")).unwrap();
        std::fs::create_dir_all(saves.join("world")).unwrap();
        std::fs::create_dir_all(&cache).unwrap();
        let world = saves.join("world");
        let relative = portable(&world, &cache);
        assert!(relative.is_relative());
        assert_eq!(
            world.join(&relative).canonicalize().unwrap(),
            cache.canonicalize().unwrap()
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
