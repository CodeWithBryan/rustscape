//! The canonical state the live hosts answer from, and the contexts of the
//! libraries a player owns: the interface manager's context, social's
//! services, Skills, Settings, the equipment listener, interaction options
//! and the save file. The shape is the test binding of
//! `tests/world_login.rs`; where that binding replays an original packet
//! segment, this one answers by name ([`super::not_ported`]).
use super::{P, SessionId, not_ported::NotPorted, now_millis};
use crate::{
    auth::{Clock, account::UserAccountInfo, storage::AccountStorage},
    definitions::item::{Registry as Items, Shared},
    inventory::{
        self,
        container::{Container, Event, Factory},
        container_listener::Handle as ListenerHandle,
        equipment,
        item::Handle as ItemHandle,
    },
    player::{
        attributes::AttributeValue,
        details::{ClientInfo, PlayerDetails},
        owned::{
            Player,
            profile::{Environment, Profile},
        },
        persisted::host::{Remaining, World},
        save::{self, Level as SaveLevel},
        settings::{self, Settings},
        skills::{self, Effect, EntityKind, Skills},
        variables,
    },
    startup::loaders::xtea::RegionKeys,
    timers,
    world::{
        doors::Location,
        driver::dispatch::OP_COUNT_SLOTS,
        interaction_options, interfaces,
        login::Constants,
        player_render,
        player_walk::{Node, NodeHandle, State},
        repository::Repository,
        session::Joined,
        social,
    },
};
use rs09_cache::archive::Archive;
use rs09_protocol::{
    buffer::Writer,
    game::{Frame, updates},
    login::AuthResponse,
};
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::{mpsc, oneshot};

/// The canonical player of one slot and the objects login binds to it.
pub struct Canonical {
    pub player: Player,
    pub owner: NodeHandle,
    pub render: player_render::Handle,
    pub client: ClientInfo,
    pub weapon: Option<interfaces::Handle>,
    /// The player's `WeaponInterface` extension object.
    pub weapon_tab: Option<crate::world::player_tabs::weapon::WeaponInterface>,
    /// MusicPlayer's current track, playing and looping fields.
    pub music: crate::world::player_tabs::music::Playback,
    pub friends: Option<interfaces::Handle>,
    pub options: interaction_options::Handle,
    /// Entity.animator over the player's prepared masks and clocks.
    pub animator: crate::world::animation::Animator<crate::world::prepared_animation::Owner>,
}

/// The fields of `Player`/`Node` the hosts read and write, by node.
pub struct Slot {
    pub name: String,
    pub uid: i32,
    pub session: Option<SessionId>,
    pub index: i32,
    pub active: bool,
    pub playing: bool,
    pub renderable: bool,
    /// `Entity.location` as the save and login read it; the walking queue's
    /// entity holds the live value and is projected here every tick.
    pub location: Location,
    pub op_counts: [i8; OP_COUNT_SLOTS],
    pub invalid_packets: i32,
    pub afk_logout: Option<bool>,
    pub canonical: Canonical,
}

/// The transport side of a session: the two channels of
/// [`crate::world::session::Joined`] and the admission waiting for its reply.
#[derive(Default)]
pub struct Link {
    /// Frames to the client, one batch per tick.
    pub output: Option<mpsc::Sender<Vec<Frame>>>,
    /// Frames from the client.
    pub input: Option<mpsc::Receiver<Frame>>,
    /// The admission waiting for the login reply, with the transport ends
    /// handed over when it is a success.
    pub pending: Option<Pending>,
}
pub struct Pending {
    pub reply: oneshot::Sender<Result<Joined, AuthResponse>>,
    pub incoming: mpsc::Sender<Frame>,
    pub outgoing: mpsc::Receiver<Vec<Frame>>,
}

/// `IoSession` as the hosts see it.
pub struct Session {
    pub active: bool,
    pub object: Option<P>,
    pub username: Option<String>,
    pub address: Option<String>,
    pub client: ClientInfo,
    /// Written at once during this tick (sent before the flushed queue).
    pub direct: Vec<Frame>,
    pub reading_queue: Option<Vec<u8>>,
    pub last_ping: i64,
    pub game: bool,
    /// `socket.close()` was asked: the session's output ends after this
    /// tick's frames.
    pub closing: bool,
    pub link: Link,
}

/// World settings the social code and the worker read, from the configuration.
#[derive(Clone, Debug)]
pub struct WorldSettings {
    pub world_name: String,
    pub dev_mode: bool,
    pub enable_default_clan: bool,
    pub global_chat: bool,
    pub ms_secret_key: String,
    /// `GameWorld.settings.skillcape_perks`.
    pub skillcape_perks: bool,
    /// `GameWorld.settings.allow_token_purchase` (Reggie's tokens).
    pub allow_token_purchase: bool,
}

/// What the live hosts answer from.
pub struct Inner {
    /// The players' familiar managers and `FAMILIARS` (super::familiars).
    pub familiars: super::familiars::FamiliarWorld,
    /// The players' HouseManagers (super::construction).
    pub houses: super::construction::HouseWorld,
    pub state: State,
    pub frames: BTreeMap<Node, Vec<Frame>>,
    pub items: Arc<Items>,
    pub factory: Factory,
    pub registry: interfaces::Registry,
    pub options: interaction_options::Constants,
    pub keys: RegionKeys,
    pub constants: Constants,
    pub settings: WorldSettings,
    pub world: World,
    /// `PlayerSaveParser.contentHooks.size`: the persist-player listeners by
    /// class name; none is ported.
    pub hooks: usize,
    pub players: BTreeMap<Node, Slot>,
    pub sessions: BTreeMap<SessionId, Session>,
    /// `PacketWriteQueue`'s queued packets of this tick, in order.
    pub queue: Vec<(SessionId, Frame)>,
    pub current: Option<P>,
    /// `ServerConstants.PLAYER_SAVE_PATH`, ending in a separator.
    pub save_path: String,
    pub attribute_path: String,
    pub clock: Arc<Clock>,
    /// `ServerConstants.START_LOCATION`.
    pub start: Location,
    pub ticks: i32,
    pub not_ported: NotPorted,
    pub varbits: Arc<Archive>,
    pub repository: Repository<P>,
    pub storage: Arc<dyn AccountStorage>,
    /// Log lines (`core.tools.Log`), echoed when verbose.
    pub log: Vec<String>,
    pub verbose: bool,
    /// The start-up's NPCs: rows (definition, brain, active), AI and the
    /// behaviour registry, joined to the live repository.
    pub npcs: crate::startup::npcs::Npcs,
    /// The world's generators from the start-up (`RandomFunction.RANDOM` is
    /// `shared`), continued.
    pub generators: crate::startup::generators::WorldGenerators,
    /// The timer registry, the entities' event hooks and the calls of
    /// timers registered by a parse ([`super::timers`]).
    pub timers: super::timers::TimerWorld,
    /// `Entity.hooks` of every entity ([`super::events`]).
    pub entity_hooks: super::events::EntityHooks,
    /// The players a test probes ([`super::boot::Options::event_probe`]).
    pub event_probe: Vec<String>,
    /// The NPC id of the everyday-services probe a test asks for
    /// ([`super::boot::Options::content_probe`]).
    pub content_probe: Option<i32>,
    /// `ServerConstants.MAX_PATHFIND_DISTANCE` (the configuration's
    /// `server.max_pathfind_dist`), read by ContentAPI through the live
    /// binding (super::ported::content_api).
    pub max_pathfind_distance: i32,
    /// `QuestRepository.QUESTS` (super::quests).
    pub quests: std::sync::Arc<crate::world::quests::Registry>,
    /// The test probe of [`super::boot::Options::quest_probe`].
    pub quest_probe: bool,
    /// [`super::boot::Options::skip_tutorial_login`].
    pub skip_tutorial_login: bool,
    /// Combat, deaths, NPC masks and prayer ([`super::combat`]).
    pub combat: super::combat::CombatWorld,
    /// The live InterfaceListeners registry (the world's `listeners`, shared),
    /// for `InterfaceListeners.runOpen` of the installed bank listener.
    pub interface_listeners: crate::world::interface_listeners::Registry,
    /// DiceGameInterfaceListener's onOpen (true) and onClose noted for
    /// super::ported::harold_dialogue's `dice_drain`.
    pub dice_listeners: Vec<(P, bool)>,
    /// The players' slayer managers (super::slayer).
    pub slayer: super::slayer::SlayerWorld,
    /// The players' barcrawl managers and pulses (super::barcrawl).
    pub barcrawl: super::barcrawl::BarcrawlWorld,
    /// The players' job managers and the jobs' archive (super::items::jobs).
    pub jobs: super::items::jobs::JobsWorld,
    /// ServerStore's "daily-accounts" archive: the names each address
    /// logged in with today (login's account limit).
    pub daily_accounts: DailyAccounts,
    /// The Blast Furnace's statics and binding state (super::items::blast_furnace).
    pub blast: super::items::blast_furnace::BlastWorld,
    /// The Runecrafting Guild binding's state (super::items::rc_guild).
    pub rc_guild: super::items::rc_guild::RcWorld,
    /// CanoeListener's onOpen listeners (super::items::agility::canoe).
    pub canoe: super::items::agility::canoe::CanoeWorld,
    /// SeerLockInterfaceListener's open flag (super::fremennik_trials).
    pub seer_lock: super::fremennik_trials::SeerLockState,
    /// The Lost Tribe's book and emote hand-offs (super::lost_tribe).
    pub lost_tribe: super::lost_tribe::LostTribeInner,
    /// Scripts a quest class queued (`queueScript`) through the quest host,
    /// waiting for the tick to queue them on the player's ScriptProcessor:
    /// the player, the tick of the call, the delay, strength and persist,
    /// and the script (super::quests).
    pub quest_scripts: Vec<(
        P,
        i32,
        i32,
        crate::scripts::Strength,
        bool,
        crate::world::quests::Queued,
    )>,
    /// `familiarManager.summon(item, pet, deleteItem)` a quest class asked
    /// for through the quest host (GertrudesCat's kitten), waiting for the
    /// familiar binding: the player, the item, pet and deleteItem
    /// (super::quests, `Live::summon_quest_pets`).
    pub quest_summons: Vec<(P, i32, bool, bool)>,
    /// `SceneryBuilder.replace(scenery, scenery.transform(id), ticks)` a
    /// quest class asked for (ImpCatcher's table): the location, the id and
    /// the ticks (super::quests, `Live::replace_quest_scenery`).
    pub quest_scenery: Vec<([i32; 3], i32, i32)>,
    /// The shops' tables, configuration and open-shop attributes
    /// (super::shopping).
    pub shops: super::shopping::ShopState,
    /// `InterfaceContainer.index` (one Exchange's counter per world) and the
    /// deposit box's waiting onOpen (super::interface_container).
    pub interface_container: super::interface_container::InterfaceContainer,
    /// The Grand Exchange (super::ge).
    pub ge: super::ge::GeState,
    /// The players whose Mage Training Arena shop closed since the arena
    /// last read its viewers (super::items::mta's `ShopClose`).
    pub mta_shop_closed: Vec<usize>,
    /// `world.wrap_long_dialogue_lines` (native-only, default on): the line
    /// wrap every dialogue interpreter of this world gets, or `None` for the
    /// original's unwrapped lines (world/dialogue/wrap.rs).
    pub line_wrap: Option<std::sync::Arc<crate::world::dialogue::wrap::LineWrap>>,
    /// `world.login_debug_mode` (native-only, default off): whether a login
    /// in development mode turns the player's debug messages on, as the
    /// original's LoginValidationPlugin does.
    pub login_debug_mode: bool,
    /// `world.experience_rate` (native-only, default 1): what every
    /// experience gain of this world is multiplied by.
    pub experience_rate: f64,
}

pub fn native<E: std::fmt::Debug>(e: E) -> crate::world::login::Error {
    crate::world::login::Error::Exception(format!("{e:?}"))
}

impl Inner {
    pub fn log_line(&mut self, line: String) {
        self.not_ported.tap.push(|| line.clone());
        if self.verbose {
            eprintln!("[live] {line}");
        }
        if self.log.len() >= 4096 {
            self.log.drain(..2048);
        }
        self.log.push(line);
    }
    pub fn slot(&self, p: &P) -> &Slot {
        self.players.get(&p.node()).expect("a live player slot")
    }
    pub fn slot_mut(&mut self, p: &P) -> &mut Slot {
        self.players.get_mut(&p.node()).expect("a live player slot")
    }
    pub fn canonical(&self, p: &P) -> &Canonical {
        &self.slot(p).canonical
    }
    pub fn session_of(&self, p: &P) -> Option<SessionId> {
        self.slot(p).session
    }
    /// Queued for the session (`PacketWriteQueue.push`).
    pub fn queue_native(&mut self, p: &P, frame: Frame) {
        if let Some(session) = self.session_of(p) {
            self.queue.push((session, frame));
        }
    }
    /// Written at once.
    pub fn direct_native(&mut self, session: SessionId, frame: Frame) {
        if let Some(s) = self.sessions.get_mut(&session) {
            s.direct.push(frame);
        }
    }
    /// `player.getInterfaceManager().openTab(component)` for a live player.
    pub fn open_tab_of(&mut self, p: &P, component: &interfaces::Handle) -> interfaces::Result<()> {
        self.current = Some(p.clone());
        let manager = self.canonical(p).player.manager();
        let opened = interfaces::open_tab_auto(self, &manager, component);
        self.drain(p);
        opened
    }
    /// `player.getInterfaceManager().openTab(weaponInterface)`: the
    /// player's WeaponInterface component (nothing for null, as the
    /// original's `openTab(null)` is never reached with one).
    pub fn open_weapon_tab_of(&mut self, p: &P) -> interfaces::Result<()> {
        let Some(weapon) = self.canonical(p).weapon.clone() else {
            return Err(interfaces::Error::Null);
        };
        self.open_tab_of(p, &weapon)
    }
    /// `player.getInterfaceManager().close(component)`.
    pub fn close_component_of(
        &mut self,
        p: &P,
        component: &interfaces::Handle,
    ) -> interfaces::Result<bool> {
        self.current = Some(p.clone());
        let manager = self.canonical(p).player.manager();
        let closed = interfaces::close_component(self, &manager, component);
        self.drain(p);
        closed
    }
    /// The `Component` held by the player's "autocast_component" attribute
    /// (`WeaponInterface.openAutocastSelect`); `Err` for another type.
    pub fn autocast_component(&self, p: &P) -> Result<Option<interfaces::Handle>, String> {
        match self
            .canonical(p)
            .player
            .attributes()
            .get("autocast_component")
        {
            None => Ok(None),
            Some(crate::player::attributes::AttributeValue::Object(object)) => object
                .as_any()
                .downcast_ref::<super::tabs::AutocastComponent>()
                .map(|c| Some(c.0.clone()))
                .ok_or_else(|| "autocast_component of another type".to_owned()),
            Some(_) => Err("autocast_component of another type".to_owned()),
        }
    }
    /// Moves what the canonical services queued for the player's node into
    /// the session queue.
    pub fn drain(&mut self, p: &P) {
        let node = p.node();
        if let Some(frames) = self.frames.remove(&node) {
            for frame in frames {
                self.queue_native(p, frame);
            }
        }
    }
    pub fn variables<T>(
        &mut self,
        p: &P,
        operation: impl FnOnce(
            &mut crate::player::owned::VariableServices<'_, Arc<Archive>>,
            &NodeHandle,
        ) -> variables::Result<T>,
    ) -> crate::world::login::Result<T> {
        let player = self.canonical(p).player.clone();
        let owner = self.canonical(p).owner.clone();
        let mut assets = self.varbits.clone();
        let result = player
            .apply_variables(&mut self.state, &mut self.frames, &mut assets, |ctx| {
                operation(ctx, &owner)
            })
            .map_err(native);
        self.drain(p);
        result
    }
    pub fn text(
        &mut self,
        p: &P,
        text: &str,
        interface: i32,
        child: i32,
    ) -> crate::world::login::Result<()> {
        let counter = self.canonical(p).player.manager().packet_count(1);
        let frame =
            updates::interface_text(interface.wrapping_shl(16) | child, text.as_bytes(), counter)
                .map_err(native)?;
        self.queue_native(p, frame);
        Ok(())
    }
    /// `PacketDispatch.sendMessage`: the chat filter, then GameMessage (70).
    pub fn message(&mut self, p: &P, text: &str) -> crate::world::login::Result<()> {
        let filtered = self
            .canonical(p)
            .player
            .attributes()
            .get("chat_filter")
            .is_some();
        if filtered && !text.contains("<col=CC6600>") && !text.contains("<col=FFFF00>") {
            return Ok(());
        }
        // The original truncates longer messages; nothing in this world sends one.
        if text.encode_utf16().count() > 255 {
            return Err(crate::world::login::Error::Native(
                "message truncation is not ported".into(),
            ));
        }
        let mut w = Writer::new();
        w.pjstr(text.as_bytes()).map_err(native)?;
        self.queue_native(
            p,
            Frame {
                opcode: 70,
                payload: w.into_vec(),
            },
        );
        Ok(())
    }
    /// WalkingQueue reads `settings.isRunToggled()`, `getRunEnergy()`,
    /// `getWeight()` and `skills.getLevel(AGILITY)` where it uses them;
    /// `walking::Entity` keeps copies of the four, refreshed here from the
    /// player's own Settings and skills. The assisted level `getLevel` may
    /// answer is not reached: AssistSession is refused in this world.
    pub fn sync_walking(&self, p: &P) -> crate::world::login::Result<()> {
        let agility = self.with_profile(p, |profile| {
            profile.skills.dynamic_levels[crate::world::agility::AGILITY as usize]
        })?;
        let settings = self.canonical(p).player.settings();
        let fields = settings.fields.read();
        let actor = self.state.actor(p.node()).map_err(native)?;
        let mut state = actor.queue.state.write();
        state.entity.run_toggled = fields.run_toggled;
        state.entity.energy = fields.run_energy;
        state.entity.weight = fields.weight;
        state.entity.agility = agility;
        Ok(())
    }
    pub fn with_profile<T>(
        &self,
        p: &P,
        f: impl FnOnce(&mut Profile) -> T,
    ) -> crate::world::login::Result<T> {
        self.canonical(p).player.with_profile(f).map_err(native)
    }
    /// A save-file operation with the services that stay outside the
    /// canonical player.
    pub fn environment_run<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&Player, &State, &mut Environment<'_, LiveTimers<'_, '_, '_>, Rest>) -> T,
    ) -> T {
        let player = self.canonical(p).player.clone();
        // GrandExchangeRecords.savePlayer's section, made with the world
        // before the save host borrows it (super::ge).
        let mut ge_saved = if self.ge.installed {
            super::host::Live::ge_saved(self, p)
        } else {
            None
        };
        // The timers of the file: content::Natives over the save host
        // (super::timers::Saving); the rights are read before the parse.
        let rights = self
            .with_profile(p, |profile| profile.details.rights().ok())
            .ok()
            .flatten();
        let players = self
            .players
            .values()
            .map(|slot| (P(slot.canonical.owner.clone()), slot.uid, slot.active))
            .collect();
        let registry = self.timers.registry.clone();
        let first = !self.timers.registered;
        self.timers.registered = true;
        let farming = self.saving_farming(p);
        let mut saving = super::timers::Saving {
            ticks: self.ticks,
            players,
            npcs: &self.npcs.rows,
            rights,
            generators: &mut self.generators,
            calls: &mut self.timers.calls,
            lines: Vec::new(),
            skills: placeholder_skills(),
            book: 0,
            rest: Rest {
                hooks: self.hooks,
                ticks: self.ticks,
                skipped: Vec::new(),
                familiars: None,
                house: None,
                slayer_hook: None,
                slayer: None,
                barcrawl_hook: None,
                barcrawl: None,
                jobs_hook: None,
                jobs: None,
                jobs_saved: Vec::new(),
                blast_hook: None,
                blast: None,
                ge_hook: None,
                ge_saved: None,
                ge_parsed: None,
            },
            failures: Vec::new(),
            farming,
        };
        let mut natives = timers::content::Natives {
            host: &mut saving,
            entity: p.clone(),
            registry,
        };
        let mut timers = super::farming::Farmed {
            inner: &mut natives,
        };
        if first && let Err(e) = super::timers::register_all(timers.inner) {
            timers
                .inner
                .host
                .lines
                .push(format!("ClassScanner.loadTimers: {e:?}"));
        }
        let slayer_hook = super::slayer::hook_index();
        let mut rest = Rest {
            hooks: self.hooks,
            ticks: self.ticks,
            skipped: Vec::new(),
            familiars: None,
            house: None,
            slayer_hook,
            slayer: self.slayer.managers.remove(&p.node()),
            barcrawl_hook: super::barcrawl::hook_index(),
            barcrawl: self.barcrawl.managers.remove(&p.node()),
            jobs_hook: super::items::jobs::hook_index(),
            jobs: self.jobs.managers.get(&p.node()).copied(),
            jobs_saved: Vec::new(),
            // BlastFurnace's hook: the companion's `playerStates`, out for
            // the call, with the player's uid.
            blast_hook: super::items::blast_furnace::hook_index()
                .filter(|_| self.blast.installed && !self.blast.busy),
            blast: None,
            ge_hook: super::ge::hook_index().filter(|_| self.ge.installed),
            ge_saved: ge_saved.take(),
            ge_parsed: None,
        };
        if rest.blast_hook.is_some()
            && let Some(slot) = self.players.get(&p.node())
        {
            let states = std::mem::take(&mut self.blast.furnace.states);
            rest.blast = Some((slot.uid, states));
        }
        let had_slayer = rest.slayer.is_some();
        let had_barcrawl = rest.barcrawl.is_some();
        let clock = self.clock.clone();
        let path = self.attribute_path.clone();
        let mut env = Environment {
            clock: &*clock,
            timers: &mut timers,
            services: &mut rest,
            world: &mut self.world,
            attribute_path: &path,
        };
        let result = f(&player, &self.state, &mut env);
        let lines = std::mem::take(&mut saving.lines);
        let failures = std::mem::take(&mut saving.failures);
        for what in rest.skipped {
            self.not_ported.skip(what);
        }
        // The save file's familiarManager, parsed by the world right after
        // the load (super::familiars).
        if let Some(data) = rest.familiars {
            self.familiars.pending.insert(p.node(), data);
        }
        // The save file's HouseManager, installed after the load
        // (super::construction).
        if let Some(parsed) = rest.house {
            self.houses.pending.insert(p.node(), parsed);
        }
        if let (true, Some(manager)) = (had_slayer, rest.slayer) {
            self.slayer.managers.insert(p.node(), manager);
        }
        if let (true, Some(manager)) = (had_barcrawl, rest.barcrawl) {
            self.barcrawl.managers.insert(p.node(), manager);
        }
        // JobManager.savePlayer's setAttribute calls, made after the
        // attributes were written (the next save writes them).
        for (key, value) in std::mem::take(&mut rest.jobs_saved) {
            self.canonical(p)
                .player
                .attributes()
                .set_integer(key, value);
        }
        if let Some((_, states)) = rest.blast {
            self.blast.furnace.states = states;
        }
        if let Some(data) = rest.ge_parsed.take() {
            self.ge.pending_parse.insert(p.node(), data);
        }
        for line in lines.into_iter().chain(failures) {
            self.log_line(line);
        }
        result
    }
    /// `Appearance.sync()`: `player.updateAppearance()`, the appearance mask
    /// registered. The body is prepared and the field written by the flag
    /// writer when the update phase writes the mask (super::appearance).
    pub fn appearance_sync(&mut self, p: &P) -> Result<bool, String> {
        self.canonical(p)
            .player
            .masks()
            .sync_appearance(now_millis)
            .map_err(|e| format!("{e:?}"))
    }
    /// The live player whose render handle this is.
    pub fn by_render(&self, handle: &player_render::Handle) -> Option<P> {
        self.players
            .values()
            .find(|s| s.canonical.render.same(handle))
            .map(|s| P(s.canonical.owner.clone()))
    }
}

/// Config (60) and its large form (226) as the original writes them.
pub fn interaction_option(index: i32, name: &str) -> Frame {
    let mut w = Writer::new();
    // putLEShortA(-1): the low byte plus 128, then the high byte.
    let value: i32 = -1;
    w.p1(value.wrapping_add(128));
    w.p1(value >> 8);
    let remove = name == "null";
    w.p1(if remove {
        0
    } else if index == 0 {
        1
    } else {
        0
    });
    w.p1(index + 1);
    w.pjstr(name.as_bytes()).expect("an option name");
    Frame {
        opcode: 44,
        payload: w.into_vec(),
    }
}

// ---------------------------------------------------- interfaces::Context

fn ui_error(e: impl std::fmt::Display) -> interfaces::Error {
    interfaces::Error::Binding(e.to_string())
}
/// A registered interface listener the plain interface context does not
/// run (a global handler's runs with the world's context, super::global_ui).
fn refused_listener(id: i32, which: &str) -> interfaces::Error {
    interfaces::Error::Binding(format!(
        "not ported in the live world: {which}({id}) through the plain interface context (a registered listener this context does not run)"
    ))
}
fn ui_error_debug(e: impl std::fmt::Debug) -> interfaces::Error {
    interfaces::Error::Binding(format!("{e:?}"))
}

impl interfaces::Context for Inner {
    fn validate_manager(&mut self, manager: &interfaces::Manager) -> interfaces::Result<()> {
        let p = self.current.clone().ok_or(interfaces::Error::Binding(
            "no current player for the interface context".into(),
        ))?;
        let owner = self.canonical(&p).owner.clone();
        if manager.player().as_ref() != Some(&owner) {
            return Err(interfaces::Error::Binding(
                "another player's interface manager".into(),
            ));
        }
        Ok(())
    }
    fn component(&mut self, id: i32) -> interfaces::Result<interfaces::Handle> {
        Ok(self.registry.component(id))
    }
    fn resizable(&mut self) -> interfaces::Result<bool> {
        let p = self.current()?;
        Ok(self.canonical(&p).client.is_resizable())
    }
    fn send(&mut self, frame: Frame) -> interfaces::Result<()> {
        let p = self.current()?;
        self.queue_native(&p, frame);
        Ok(())
    }
    fn log(&mut self, message: String) -> interfaces::Result<()> {
        self.log_line(format!("InterfaceManager {message}"));
        Ok(())
    }
    fn listener_open(&mut self, component: &interfaces::Handle) -> interfaces::Result<()> {
        // InterfaceListeners.runOpen: BankInterface's onOpen(762)
        // (super::bank), the shop's onOpen(621) (super::shopping) and
        // SilverCraftingListener's onOpen(438) run, and
        // BankDepositBoxInterface's onOpen(11) is recorded for the deposit
        // box's own open (super::banks); no listener does nothing. Any other
        // registered listener (the global handlers', which
        // super::global_ui's world context runs) is refused here, never
        // skipped.
        let id = component.read().id;
        if let Some(callback) = self.interface_listeners.get_open(id)? {
            // DiceGameInterfaceListener's onOpen(99): noted, run by the live
            // world (super::ported::harold_dialogue).
            if callback
                .value::<super::ported::harold_dialogue::DiceListener>()
                .is_some()
            {
                let p = self.current()?;
                self.dice_listeners.push((p, true));
                return Ok(());
            }
            if let Some(result) = self.bank_open_listener(&callback, component) {
                return result.map(|_| ());
            }
            if let Some(result) = self.shop_open_listener(&callback) {
                return result.map(|_| ());
            }
            // SeerLockInterfaceListener's onOpen(298)
            // (super::fremennik_trials): run with the world right after the
            // riddle door's openInterface returns.
            if let Some(result) = self.seer_lock_open_listener(&callback) {
                return result;
            }
            // StockMarket's onOpen(105)/onOpen(389) (super::ge).
            if let Some(result) = self.ge_open_listener(&callback) {
                return result.map(|_| ());
            }
            // BlastFurnaceInterfaceListener's onOpen(28) and onOpen(30)
            // (super::items::blast_furnace): run with the world right
            // after the binding's openInterface returns.
            if let Some(l) = callback.value::<super::items::blast_furnace::BlastIface>() {
                use super::items::blast_furnace::BlastIface;
                if matches!(*l, BlastIface::OpenBarStock | BlastIface::OpenGauge)
                    && self.blast.opening
                {
                    return Ok(());
                }
                return Err(interfaces::Error::Binding(
                    "not ported in the live world: a Blast Furnace onOpen outside its openInterface"
                        .into(),
                ));
            }
            // CanoeListener's onOpen(52) and onOpen(53)
            // (super::items::agility::canoe): run with the world right after
            // the binding's openInterface returns.
            if callback
                .value::<super::items::agility::canoe::CanoeIface>()
                .is_some()
            {
                if !self.canoe.opening {
                    return Err(interfaces::Error::Binding(format!(
                        "not ported in the live world: CanoeListener's onOpen({id}) outside its openInterface"
                    )));
                }
                let p = self.current()?;
                self.canoe.opened.push((p.0.node, id));
                return Ok(());
            }
            // TokenExchangeInterface's onOpen(779) and MapTableInterface's
            // onOpen(780) and onOpen(778) (super::items::rc_guild): run
            // with the world right after the binding's open returns.
            if let Some(l) = callback.value::<super::items::rc_guild::RcIface>() {
                if self.rc_guild.opening {
                    let p = self.current()?;
                    self.rc_guild.opened.push((p.0.node, component.read().id));
                    return Ok(());
                }
                return Err(interfaces::Error::Binding(format!(
                    "not ported in the live world: the Runecrafting Guild's {l:?} outside its binding's open"
                )));
            }
            // ImpBoxListener's onOpen(478) (super::items::imp_box).
            if callback
                .value::<super::items::imp_box::ImpBoxInterface>()
                .is_some()
            {
                let p = self.current()?;
                self.imp_box_open(&p);
                return Ok(());
            }
            // BoltPouchInterface's onOpen(433) (super::items::skill_items):
            // run right after the pouch's "open" opens it.
            if callback
                .value::<super::items::skill_items::PouchInterface>()
                .is_some()
            {
                if !self.interface_container.pouch_open.0 {
                    return Err(interfaces::Error::Binding(
                        "not ported in the live world: BoltPouchInterface's onOpen(433) outside the pouch's open"
                            .into(),
                    ));
                }
                self.interface_container.pouch_open.1 = true;
                return Ok(());
            }
            // ToolLeprechaunInterface's onOpen(125)
            // (super::items::leprechaun): `openSingleTab(player, 126)`.
            if callback
                .value::<super::items::leprechaun::StoreListener>()
                .is_some_and(|l| *l == super::items::leprechaun::StoreListener::Open)
            {
                let p = self.current()?;
                let manager = self.canonical(&p).player.manager();
                let side = self
                    .registry
                    .component(crate::world::farming::leprechaun::TOOLS_SIDE);
                return interfaces::open_single_tab(self, &manager, &side).map(|_| ());
            }
            // TeleTabInterface's onOpen(400) (super::study).
            // NPCContactInterface's onOpen(429) (super::npc_contact).
            if callback
                .value::<super::npc_contact::ContactListener>()
                .is_some()
            {
                let p = self.current()?;
                if let Some(result) = self.npc_contact_listener(&callback, &p) {
                    return result.map(|_| ());
                }
            }
            if callback.value::<super::study::TabletOpen>().is_some() {
                let p = self.current()?;
                if let Some(result) = self.study_open_listener(&callback, &p) {
                    return result;
                }
            }
            // SilverCraftingListener's onOpen(438)
            // (super::items::crafting_stations).
            if let Some(result) = self.silver_open_listener(&callback) {
                return result.map(|_| ());
            }
            // BankDepositBoxInterface's onOpen(11) needs the global
            // handlers' host: it runs right after interfaceManager.open
            // returns (super::banks).
            if callback
                .value::<crate::world::global_handlers::registry::Listener>()
                .is_some_and(|l| {
                    *l == crate::world::global_handlers::registry::Listener::DepositBoxOpen
                })
            {
                let p = self.current()?;
                return self
                    .interface_container
                    .pending_open
                    .record(p, id)
                    .map_err(|e| {
                        interfaces::Error::Binding(format!("not ported in the live world: {e}"))
                    });
            }
            return Err(refused_listener(id, "onOpen"));
        }
        Ok(())
    }
    fn listener_close(&mut self, component: &interfaces::Handle) -> interfaces::Result<bool> {
        // InterfaceListeners.runClose: the shop's onClose(620)
        // (super::shopping) and LoginInterface's onClose(378); true when no
        // listener is registered. Any other registered close listener is
        // refused here (see listener_open).
        let id = component.read().id;
        if let Some(callback) = self.interface_listeners.get_close(id)? {
            // DiceGameInterfaceListener's onClose(99): noted as its onOpen
            // is; true.
            if callback
                .value::<super::ported::harold_dialogue::DiceListener>()
                .is_some()
            {
                let p = self.current()?;
                self.dice_listeners.push((p, false));
                return Ok(true);
            }
            if let Some(result) = self.shop_open_listener(&callback) {
                return result;
            }
            // SeerLockInterfaceListener's onClose(298)
            // (super::fremennik_trials).
            if let Some(result) = self.seer_lock_close_listener(&callback) {
                return result;
            }
            // StockMarket's onClose(105)/onClose(389) and ExchangeItemSets'
            // onClose(645) (super::ge).
            if let Some(result) = self.ge_open_listener(&callback) {
                return result;
            }
            // LoginInterface's onClose(WELCOME_SCREEN_378):
            // `player.locks.isLocked("login")`. The welcome screen refuses a
            // Close until its play button locked "login"; the visual client
            // sends Close before the button, and a close answered true here
            // left the button without its interface. (The world's context
            // runs the same body through super::global_ui.)
            let welcome = {
                use crate::world::global_handlers::registry::Listener;
                callback
                    .value::<Listener>()
                    .is_some_and(|listener| matches!(*listener, Listener::WelcomeClose))
            };
            if welcome {
                let p = self.current()?;
                return social::Host::is_locked(self, &p, "login").map_err(ui_error_debug);
            }
            // ToolLeprechaunInterface's onClose(125)
            // (super::items::leprechaun): `closeTabInterface(player)`, true.
            if callback
                .value::<super::items::leprechaun::StoreListener>()
                .is_some_and(|l| *l == super::items::leprechaun::StoreListener::Close)
            {
                let p = self.current()?;
                let manager = self.canonical(&p).player.manager();
                interfaces::close_single_tab(self, &manager)?;
                return Ok(true);
            }
            // MapTableInterface's onClose(780) (super::items::rc_guild):
            // `player.interfaceManager.closeSingleTab()`, true.
            if callback
                .value::<super::items::rc_guild::RcIface>()
                .is_some_and(|l| *l == super::items::rc_guild::RcIface::CloseMap)
            {
                let p = self.current()?;
                let manager = self.canonical(&p).player.manager();
                interfaces::close_single_tab(self, &manager)?;
                return Ok(true);
            }
            // BlastFurnaceInterfaceListener's onClose(30)
            // (super::items::blast_furnace): `pulseManager.clear()`, true.
            if callback
                .value::<super::items::blast_furnace::BlastIface>()
                .is_some()
            {
                let p = self.current()?;
                self.blast_close_gauge(p.node());
                return Ok(true);
            }
            // NPCContactInterface's onClose(429) (super::npc_contact).
            if callback
                .value::<super::npc_contact::ContactListener>()
                .is_some()
            {
                let p = self.current()?;
                if let Some(result) = self.npc_contact_listener(&callback, &p) {
                    return result;
                }
            }
            // WorkbenchListeners' onClose(397) and onClose(396)
            // (super::workshop).
            let p = self.current()?;
            if let Some(result) = self.workbench_close_listener(&callback, &p) {
                return Ok(result);
            }
            return Err(refused_listener(id, "onClose"));
        }
        Ok(true)
    }
    fn dispatch_close(&mut self, c: Option<interfaces::Handle>) -> interfaces::Result<()> {
        // player.dispatch(InterfaceCloseEvent(component)).
        let p = self.current()?;
        let component = c.map(|c| c.read().id);
        self.entity_event(
            p.node(),
            super::events::LiveEvent::InterfaceClose { component },
        )
        .map_err(interfaces::Error::Binding)
    }
    fn plugin_open(
        &mut self,
        plugin: interfaces::Plugin,
        component: &interfaces::Handle,
    ) -> interfaces::Result<()> {
        if plugin.value::<super::items::mta::ShopPlugin>().is_some() {
            // MTAShopPlugin does not override ComponentPlugin.open.
            return Ok(());
        }
        if plugin
            .value::<super::items::gnome_restaurant::GnomeIface>()
            .is_some()
        {
            // The gnome cooking interfaces' open runs after the open in
            // their openers (super::items::gnome_restaurant's
            // open_interface), the only openers of 434 to 437.
            return Ok(());
        }
        if plugin
            .value::<crate::world::grand_exchange::InterfacePlugin>()
            .is_some()
        {
            // GrandExchangeInterface does not override ComponentPlugin.open.
            return Ok(());
        }
        if plugin.value::<super::slayer::SlayerRewards>().is_some() {
            // SlayerRewardPlugin.open (updateInterface) runs after the open
            // in the plugin's own openTab (super::slayer), the only opener
            // of its components in this world.
            return Ok(());
        }
        if plugin
            .value::<super::items::skill_items::FurPlugin>()
            .is_some()
        {
            // FurClothingInterface.open runs after the open in its opener
            // (AsyffDialogue's stage 20, super::ported::asyff_dialogue),
            // the only opener of 477 in this world.
            return Ok(());
        }
        if plugin.value::<super::lost_tribe::BookPlugin>().is_some() {
            // HistoryOfTheGoblinRace.open runs right after the open in its
            // only opener (super::lost_tribe).
            self.lost_tribe.book_opened = Some(component.clone());
            return Ok(());
        }
        self.not_ported
            .skip("ComponentPlugin.open (content component plugins)");
        Ok(())
    }
    fn close_event(
        &mut self,
        event: interfaces::CloseEvent,
        c: &interfaces::Handle,
    ) -> interfaces::Result<bool> {
        // The bank's captured BankClose (super::bank) and
        // Component.setUnclosable's event (!close_c_).
        if let Some(result) = self.bank_close_event(&event) {
            return result;
        }
        // BankDepositBoxListener's close event (super::banks).
        if let Some(result) = self.deposit_box_close_event(&event) {
            return result;
        }
        // MTAShop's close event (super::items::mta): `viewers.remove(player)`,
        // queued for the arena; true.
        if event.value::<super::items::mta::ShopClose>().is_some() {
            let p = self.current()?;
            self.mta_shop_closed.push(p.node());
            return Ok(true);
        }
        // BurdenBeast.openInterface's close event (super::familiars).
        if event.value::<super::familiars::BurdenClose>().is_some() {
            let p = self.current()?;
            let manager = self.canonical(&p).player.manager();
            interfaces::close_single_tab(self, &manager)?;
            return Ok(true);
        }
        // HistoryOfTheGoblinRace's close event (super::lost_tribe): run by
        // the world once the close returns; true.
        if let Some(close) = event.value::<super::lost_tribe::BookClose>() {
            let p = self.current()?;
            self.lost_tribe.book_closed.push((p, close.0));
            return Ok(true);
        }
        // Quest.finish's reward component (super::quests).
        if let Some(result) = self.quest_reward_close_event(&event, c) {
            return result;
        }
        if event
            .value::<crate::world::component_objects::DesignAccepted>()
            .is_some()
        {
            let p = self.current()?;
            return self
                .canonical(&p)
                .player
                .attributes()
                .boolean("char-design:accepted", false)
                .map_err(|_| {
                    interfaces::Error::Binding("char-design:accepted of another type".into())
                });
        }
        if event
            .value::<crate::world::component_objects::Unclosable>()
            .is_some()
        {
            let p = self.current()?;
            let unclosable = self
                .canonical(&p)
                .player
                .attributes()
                .boolean("close_c_", false)
                .map_err(|_| interfaces::Error::Binding("close_c_ of another type".into()))?;
            return Ok(!unclosable);
        }
        Err(interfaces::Error::Binding(
            "not ported: CloseEvent.close of content in the live world".into(),
        ))
    }
    fn open_component(
        &mut self,
        m: &interfaces::Manager,
        c: &interfaces::Handle,
    ) -> interfaces::Result<()> {
        let p = self.current()?;
        let weapon = self
            .canonical(&p)
            .weapon
            .as_ref()
            .is_some_and(|w| w.same(c));
        let friends = self
            .canonical(&p)
            .friends
            .as_ref()
            .is_some_and(|f| f.same(c));
        if weapon {
            // WeaponInterface.open(player), native.
            return super::tabs::Tabs::new(self, p)
                .weapon(|tabs, weapon| weapon.open(tabs))
                .map_err(ui_error_debug);
        }
        if friends {
            self.not_ported
                .skip("FriendsListInterface.open (content: friends tab not sent)");
            return Ok(());
        }
        interfaces::component_open(self, m, c)
    }
    fn dispatch_open(&mut self, c: interfaces::Handle) -> interfaces::Result<()> {
        // player.dispatch(InterfaceOpenEvent(component)).
        let p = self.current()?;
        let component = c.read().id;
        self.entity_event(
            p.node(),
            super::events::LiveEvent::InterfaceOpen { component },
        )
        .map_err(interfaces::Error::Binding)
    }
    fn set_varp(&mut self, id: i32, value: i32) -> interfaces::Result<()> {
        let p = self.current()?;
        self.variables(&p, |ctx, owner| {
            variables::set_varp(ctx, Some(owner), id, value, false)
        })
        .map_err(ui_error)
    }
    fn weapon_extension(&mut self) -> interfaces::Result<Option<interfaces::Handle>> {
        let p = self.current()?;
        Ok(self.canonical(&p).weapon.clone())
    }
    fn create_weapon(&mut self) -> interfaces::Result<interfaces::Handle> {
        // new WeaponInterface(player): super(92), then the player's extension.
        use crate::world::player_tabs::weapon;
        let handle = self.registry.component(weapon::WEAPON_FISTS_SEL);
        handle.write().weapon = true;
        let p = self.current()?;
        let created = weapon::WeaponInterface::new(
            &mut super::tabs::Tabs::new(self, p.clone()),
            handle.clone(),
        )
        .map_err(ui_error_debug)?;
        self.slot_mut(&p).canonical.weapon_tab = Some(created);
        Ok(handle)
    }
    fn add_weapon(&mut self, component: interfaces::Handle) -> interfaces::Result<()> {
        let p = self.current()?;
        self.slot_mut(&p).canonical.weapon = Some(component);
        Ok(())
    }
    fn spellbook(&mut self) -> interfaces::Result<i32> {
        let p = self.current()?;
        self.with_profile(&p, |profile| profile.spell_book)
            .map_err(ui_error)
    }
    fn has_familiar(&mut self) -> interfaces::Result<bool> {
        // familiarManager.hasFamiliar() (super::familiars).
        let p = self.current()?;
        Ok(self
            .familiars
            .managers
            .get(&p.node())
            .is_some_and(|m| m.has_familiar()))
    }
    fn friends_component(&mut self) -> interfaces::Result<interfaces::Handle> {
        let p = self.current()?;
        let handle = self.registry.component(550);
        self.slot_mut(&p).canonical.friends = Some(handle.clone());
        Ok(handle)
    }
    fn autocast(&mut self) -> interfaces::Result<Option<usize>> {
        // properties.getAutocastSpell(), as its spell id (the only member
        // openDefaultTabs reads).
        let p = self.current()?;
        let autocast = self
            .with_profile(&p, |profile| profile.persisted.spells.autocast)
            .map_err(ui_error)?;
        Ok(autocast.map(|spell| spell.spell_id as usize))
    }
    fn auto_spell_id(&mut self, _: &interfaces::Handle, spell: usize) -> interfaces::Result<i32> {
        // inter.getAutospellId(spell.getSpellId()) on the player's extension.
        let p = self.current()?;
        let id = spell as i32;
        super::tabs::Tabs::new(self, p)
            .weapon(|tabs, weapon| weapon.autospell_id(tabs, id))
            .map_err(ui_error_debug)
    }
    fn select_auto_spell(&mut self, _: &interfaces::Handle, id: i32) -> interfaces::Result<()> {
        // inter.selectAutoSpell(id, true, false).
        let p = self.current()?;
        super::tabs::Tabs::new(self, p)
            .weapon(|tabs, weapon| weapon.select_auto_spell(tabs, id, true, false))
            .map_err(ui_error_debug)
    }
    fn window_mode(&mut self) -> interfaces::Result<i32> {
        let p = self.current()?;
        Ok(self.canonical(&p).client.window_mode)
    }
    fn set_window_mode(&mut self, mode: i32) -> interfaces::Result<()> {
        let p = self.current()?;
        self.slot_mut(&p).canonical.client.window_mode = mode;
        Ok(())
    }
    fn tutorial_complete(&mut self) -> interfaces::Result<bool> {
        // player.getAttribute("tutorial:complete", false).
        let p = self.current()?;
        self.canonical(&p)
            .player
            .attributes()
            .boolean("tutorial:complete", false)
            .map_err(ui_error_debug)
    }
    fn tutorial_tabs(&mut self) -> interfaces::Result<()> {
        // TutorialStage.hideTabs(player, false) opens the tabs the
        // character's tutorial stage has reached. The tutorial is not
        // ported and the live login opens the default tabs for a character
        // that has not completed it, so a window mode switch opens the same
        // tabs again instead of leaving the new pane without any
        // (docs/live-world.md).
        self.not_ported.default_answer(
            "TutorialStage.hideTabs on a window mode switch (the default tabs, as the live login)",
        );
        let p = self.current()?;
        let manager = self.canonical(&p).player.manager();
        interfaces::open_default_tabs(self, &manager)
    }
    fn has_runscript(&mut self) -> interfaces::Result<bool> {
        let p = self.current()?;
        Ok(self
            .canonical(&p)
            .player
            .attributes()
            .get("runscript")
            .is_some())
    }
    fn remove_runscript(&mut self) -> interfaces::Result<()> {
        // `player.removeAttribute("runscript")`: InterfaceManager.close()
        // inside an amount prompt's handler (the packet's `finally` removes
        // it again); a DSL callback the attribute marks stays with the
        // talk state, which the response has already taken.
        let p = self.current()?;
        self.canonical(&p).player.attributes().remove("runscript");
        Ok(())
    }
}

impl Inner {
    pub(super) fn current(&self) -> interfaces::Result<P> {
        self.current.clone().ok_or(interfaces::Error::Binding(
            "no current player for the interface context".into(),
        ))
    }
}

// ---------------------------------------------------- social::Host

fn host_error(e: impl std::fmt::Debug) -> social::Error {
    social::Error::Host(format!("{e:?}"))
}

impl social::Host<P> for Inner {
    fn name(&mut self, p: &P) -> String {
        self.slot(p).name.clone()
    }
    fn with_details<R>(&mut self, p: &P, f: impl FnOnce(&mut PlayerDetails) -> R) -> R {
        self.canonical(p)
            .player
            .with_profile(|profile| f(&mut profile.details))
            .expect("a bound canonical profile")
    }
    fn private_chat_setting(&mut self, p: &P) -> i32 {
        self.canonical(p)
            .player
            .settings()
            .fields
            .read()
            .private_chat_setting
    }
    fn is_ai(&mut self, _: &P) -> bool {
        // Bots are not spawned by this world (enable_bots is content).
        false
    }
    fn is_artificial(&mut self, _: &P) -> bool {
        false
    }
    fn has_session(&mut self, p: &P) -> bool {
        self.slot(p).session.is_some()
    }
    fn is_resizable(&mut self, p: &P) -> bool {
        self.canonical(p).client.is_resizable()
    }
    fn world_id(&mut self) -> i32 {
        self.constants.world_id
    }
    fn world_name(&mut self) -> String {
        self.settings.world_name.clone()
    }
    fn dev_mode(&mut self) -> bool {
        self.settings.dev_mode
    }
    fn enable_default_clan(&mut self) -> bool {
        self.settings.enable_default_clan
    }
    fn server_name(&mut self) -> String {
        self.constants.server_name.clone()
    }
    fn ms_secret_key(&mut self) -> String {
        self.settings.ms_secret_key.clone()
    }
    fn global_chat_enabled(&mut self) -> bool {
        self.settings.global_chat
    }
    fn ms_enabled(&mut self) -> bool {
        // The pinned Server.kt never connects to a management server.
        false
    }
    fn ms_session(&mut self) -> bool {
        false
    }
    fn player_by_name(&mut self, name: &str) -> Option<P> {
        let wanted = rs09_game_core::java_lower::lowercase_root(name).replace(' ', "_");
        self.repository.player_by_key(&wanted)
    }
    fn player_names(&mut self) -> Vec<String> {
        self.repository.names()
    }
    fn players(&mut self) -> Vec<P> {
        self.repository
            .players()
            .occupied()
            .into_iter()
            .map(|(_, p)| p)
            .collect()
    }
    fn current_time_millis(&mut self) -> i64 {
        (self.clock)()
    }
    fn random_seed(&mut self) -> i64 {
        // `new java.util.Random()`'s seed: the host's entropy.
        now_millis() ^ 0x0005_DEEC_E66D
    }
    fn player_message(&mut self, p: &P, text: &str) -> social::Result<()> {
        self.message(p, text).map_err(host_error)
    }
    fn dispatch_message(&mut self, p: &P, text: &str) -> social::Result<()> {
        self.message(p, text).map_err(host_error)
    }
    fn api_message(&mut self, p: &P, text: &str) -> social::Result<()> {
        self.message(p, text).map_err(host_error)
    }
    fn send_string(&mut self, p: &P, text: &str, interface: i32, child: i32) -> social::Result<()> {
        self.text(p, text, interface, child).map_err(host_error)
    }
    fn open_component(&mut self, p: &P, id: i32) -> social::Result<()> {
        self.current = Some(p.clone());
        let manager = self.canonical(p).player.manager();
        interfaces::open_id(self, &manager, id)
            .map(|_| ())
            .map_err(host_error)
    }
    fn get_attribute(&mut self, p: &P, key: &str) -> social::Result<Option<social::Value>> {
        Ok(match self.canonical(p).player.attributes().get(key) {
            None => None,
            Some(AttributeValue::Int(v)) => Some(social::Value::Int(v)),
            Some(AttributeValue::Bool(v)) => Some(social::Value::Bool(v)),
            Some(AttributeValue::Text(v)) => Some(social::Value::Text(v)),
            Some(other) => {
                return Err(social::Error::Host(format!(
                    "attribute {key} holds {}",
                    other.java_string()
                )));
            }
        })
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: social::Value) -> social::Result<()> {
        let attributes = self.canonical(p).player.attributes();
        match value {
            social::Value::Int(v) => attributes.set_value(key, Some(AttributeValue::Int(v))),
            social::Value::Bool(v) => attributes.set_value(key, Some(AttributeValue::Bool(v))),
            social::Value::Text(v) => attributes.set_value(key, Some(AttributeValue::Text(v))),
            social::Value::Rights(_) => {
                return Err(social::Error::Host(
                    "not ported: a Rights-valued attribute".into(),
                ));
            }
        }
        Ok(())
    }
    fn is_locked(&mut self, p: &P, key: &str) -> social::Result<bool> {
        // Player.getLocks().isLocked(key): the canonical actor's keyed locks.
        let owner = self.canonical(p).owner.clone();
        let locks = self.state.locks(&owner).map_err(host_error)?;
        locks
            .is_locked(
                &Some(key.encode_utf16().collect()),
                &mut self.state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(host_error)
    }
    fn lock(&mut self, p: &P, key: &str, ticks: i32) -> social::Result<()> {
        let owner = self.canonical(p).owner.clone();
        let locks = self.state.locks(&owner).map_err(host_error)?;
        locks
            .lock_custom(
                Some(key.encode_utf16().collect()),
                ticks,
                None,
                &mut self.state,
                &mut crate::world::action_locks::Clock,
            )
            .map(|_| ())
            .map_err(host_error)
    }
    fn register_chat(
        &mut self,
        p: &P,
        message: &social::ChatMessage<P>,
        _: bool,
    ) -> social::Result<bool> {
        let masks = self.canonical(p).player.masks();
        masks
            .chat(
                message.effects as u16,
                message.chat_icon as u8,
                chat_payload(message).map_err(host_error)?,
            )
            .map_err(host_error)
    }
    fn cipher(&mut self, _: &P) -> social::Result<i32> {
        // 2009scape's 530 transport runs without ISAAC opcode ciphering.
        Ok(0)
    }
    fn write(&mut self, p: &P, packet: social::Written) -> social::Result<()> {
        let frame = Frame {
            opcode: packet.opcode as u8,
            payload: packet.payload,
        };
        self.queue_native(p, frame);
        Ok(())
    }
    fn ms_write(&mut self, _: social::Written) -> social::Result<()> {
        Err(social::Error::Host("no management server session".into()))
    }
    fn varp(&mut self, p: &P, index: i32, value: i32, save: bool) -> social::Result<()> {
        self.variables(p, |ctx, owner| {
            variables::set_varp(ctx, Some(owner), index, value, save)
        })
        .map_err(host_error)
    }
    fn submit_pulse(&mut self, _: social::PulseId, _: i32) -> social::Result<()> {
        Err(social::Error::Host(
            "not ported: the loot-share pulse in the live world".into(),
        ))
    }
    fn stop_pulse(&mut self, _: social::PulseId) -> social::Result<()> {
        Err(social::Error::Host(
            "not ported: the loot-share pulse in the live world".into(),
        ))
    }
    fn log(&mut self, origin: &str, level: social::Level, message: &str) -> social::Result<()> {
        self.log_line(format!("{origin} {} {message}", level.name()));
        Ok(())
    }
    fn log_ms(&mut self, text: &str) -> social::Result<()> {
        self.log_line(format!("MS {text}"));
        Ok(())
    }
    fn log_chat(&mut self, _: &P, _: &str, _: &str) -> social::Result<()> {
        self.not_ported
            .skip("PlayerMonitor.logChat (player monitor not ported)");
        Ok(())
    }
    fn log_private_chat(&mut self, _: &P, _: &str, _: &str) -> social::Result<()> {
        self.not_ported
            .skip("PlayerMonitor.logPrivateChat (player monitor not ported)");
        Ok(())
    }
    fn account_info(&mut self, username: &str) -> social::Result<UserAccountInfo> {
        let account = self
            .storage
            .get_account_info(username, (self.clock)())
            .map_err(host_error)?;
        Ok(copy_account(&crate::auth::storage::lock(&account)))
    }
    fn online_friends(&mut self, username: &str) -> social::Result<Vec<String>> {
        self.storage.online_friends(username).map_err(host_error)
    }
    fn account_update(&mut self, info: &UserAccountInfo) -> social::Result<()> {
        self.storage
            .update(copy_account(info).shared())
            .map_err(host_error)
    }
    fn create_account(&mut self, _: &UserAccountInfo) -> social::Result<bool> {
        Err(social::Error::Host(
            "not ported: account creation from the social code".into(),
        ))
    }
    fn define_command(&mut self, _: &str, _: &str, _: &str, _: &str) -> social::Result<()> {
        self.not_ported
            .skip("Commands.define (the command system is not ported)");
        Ok(())
    }
    fn update_chat_settings(
        &mut self,
        p: &P,
        public: i32,
        private: i32,
        trade: i32,
    ) -> social::Result<()> {
        let settings = self.canonical(p).player.settings();
        let p = p.clone();
        settings
            .update_chat_values(
                &mut SettingsContext { inner: self, p },
                public,
                private,
                trade,
            )
            .map_err(host_error)
    }
    fn ai_incoming_chat(&mut self, _: &P, _: i32, _: &str, _: &str) -> social::Result<()> {
        Err(social::Error::Host("no artificial players".into()))
    }
    fn management_take(&mut self, event: &social::Event) {
        let text = format!("{event:?}");
        let name = text.split([' ', '{', '(']).next().unwrap_or_default();
        self.log_line(format!("ManagementEvents take {name}"));
    }
}

/// The chat mask's body as the original's Chat encoder builds it: the
/// character count, the wordpack-compressed text and one final zero (the
/// mask writer reverses it).
fn chat_payload(message: &social::ChatMessage<P>) -> Result<Vec<u8>, String> {
    let count = u8::try_from(message.num_chars).map_err(|_| "chat count".to_owned())?;
    if count > 127 {
        return Err("chat messages beyond 127 characters are not ported".into());
    }
    let mut payload = vec![count];
    payload.extend(
        rs09_protocol::game::chat::WORDPACK
            .encode(message.text.as_bytes())
            .map_err(|e| e.to_string())?,
    );
    payload.push(0);
    Ok(payload)
}

/// A copy of an account's fields (the social code reads and updates copies).
fn copy_account(info: &UserAccountInfo) -> UserAccountInfo {
    UserAccountInfo {
        fields: info.fields.clone(),
        initial_values: info.initial_values.clone(),
    }
}

// ---------------------------------------------------- Skills

/// skills::Context for Skills.refresh/configure and the tick.
pub struct SkillsContext<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
}
impl skills::Context for SkillsContext<'_> {
    fn world_experience_rate(&self) -> f64 {
        self.inner.experience_rate
    }
    fn kind(&self) -> EntityKind {
        EntityKind::Player
    }
    fn version(&self) -> i32 {
        6
    }
    fn tick(&mut self) -> i32 {
        self.inner.ticks
    }
    fn world_tick(&mut self) -> i32 {
        self.inner.ticks
    }
    fn combat_level(&self) -> i32 {
        self.inner
            .with_profile(&self.p, |p| p.properties.combat_level)
            .unwrap_or(3)
    }
    fn summoning_combat_level(&self) -> i32 {
        self.inner
            .with_profile(&self.p, |p| p.summoning_combat_level)
            .unwrap_or(0)
    }
    fn npc_combat_level(&mut self) -> skills::Result<i32> {
        Err(skills::Error::Binding)
    }
    fn damage_spong_active(&mut self) -> skills::Result<bool> {
        // SkillcapePerks.isActive(DAMAGE_SPONG, player) (super::skillcapes).
        self.inner
            .perk_active(&self.p, crate::world::skillcapes::Perk::DamageSpong)
            .map_err(|_| skills::Error::Type)
    }
    fn assisted_level(&mut self, _: i32) -> skills::Result<Option<i32>> {
        // AssistSession: nobody assists in this world (not ported).
        self.inner
            .not_ported
            .default_answer("AssistSession (no assist sessions: none)");
        Ok(None)
    }
    fn translate_experience(
        &mut self,
        _: &mut Skills,
        _: i32,
        _: f64,
        _: f64,
    ) -> skills::Result<bool> {
        // getExtension(AssistSession.class): nobody assists in this world.
        self.inner
            .not_ported
            .default_answer("AssistSession (no assist sessions: none)");
        Ok(false)
    }
    fn brawling_present(&mut self) -> skills::Result<bool> {
        // BrawlingGlovesManager.GloveCharges: the manager is not ported and
        // holds no charges here.
        self.inner
            .not_ported
            .default_answer("BrawlingGlovesManager.GloveCharges (manager not ported: empty)");
        Ok(false)
    }
    fn brawling_for_skill(&mut self, _: i32) -> skills::Result<Option<i32>> {
        Err(skills::Error::Binding)
    }
    fn equipment_contains(&mut self, id: i32) -> skills::Result<bool> {
        // equipment.containsItem(new Item(id)).
        let items = self.inner.canonical(&self.p).player.equipment().items();
        let found = items
            .read()
            .iter()
            .flatten()
            .any(|item| item.read().id() == id);
        Ok(found)
    }
    fn brawling_bonus(&mut self) -> skills::Result<f64> {
        Err(skills::Error::Binding)
    }
    fn tutorial_complete(&mut self) -> skills::Result<bool> {
        // getAttribute("tutorial:complete", false).
        self.inner
            .canonical(&self.p)
            .player
            .attributes()
            .boolean("tutorial:complete", false)
            .map_err(|_| skills::Error::Binding)
    }
    fn artificial(&mut self) -> skills::Result<bool> {
        Ok(false)
    }
    fn username(&mut self) -> skills::Result<String> {
        Ok(self.inner.slot(&self.p).name.clone())
    }
    fn permadeath_present(&self) -> bool {
        false
    }
    fn effect(&mut self, state: &mut Skills, effect: Effect) -> skills::Result<()> {
        match effect {
            Effect::XpPlugins { .. } => {
                self.inner
                    .not_ported
                    .skip("XPGainPlugins.run (content experience plugins)");
                Ok(())
            }
            Effect::XpEvent { skill, amount } => {
                // entity.dispatch(XPGainEvent(slot, experienceAdd)).
                let node = self.p.node();
                self.inner
                    .entity_event(node, super::events::LiveEvent::XpGain { skill, amount })
                    .map_err(|e| {
                        self.inner.log_line(e);
                        skills::Error::Binding
                    })
            }
            Effect::XpLog(_) => {
                self.inner
                    .not_ported
                    .skip("PlayerMonitor.logXpGains (player monitor not ported)");
                Ok(())
            }
            Effect::News(_) => {
                self.inner
                    .not_ported
                    .skip("Repository.sendNews (200m experience news)");
                Ok(())
            }
            Effect::Appearance => {
                // player.updateAppearance(): Appearance.sync.
                let p = self.p.clone();
                self.inner
                    .appearance_sync(&p)
                    .map(|_| ())
                    .map_err(|_| skills::Error::Binding)
            }
            Effect::LevelUp { skill, amount } => {
                // LevelUp.levelup(player, slot, amount), native.
                crate::world::player_tabs::level_up::levelup(
                    &mut super::tabs::LevelUpTabs {
                        tabs: super::tabs::Tabs::new(self.inner, self.p.clone()),
                        skills: state,
                    },
                    skill,
                    amount,
                )
                .map_err(|e| {
                    self.inner
                        .log_line(format!("LevelUp.levelup failed: {e:?}"));
                    skills::Error::Binding
                })
            }
            Effect::Packet(skill) => {
                let level = match skill {
                    5 => state.prayer_points.ceil() as i32,
                    3 => state.lifepoints,
                    _ => state.level(skill as i32, true, self)?,
                };
                let frame = updates::skill_level(skill as i32, level, state.experience[skill]);
                self.inner.queue_native(&self.p, frame);
                Ok(())
            }
            Effect::FlashingIcons(slot) => {
                // LevelUp.sendFlashingIcons, native.
                crate::world::player_tabs::level_up::send_flashing_icons(
                    &mut super::tabs::Tabs::new(self.inner, self.p.clone()),
                    slot,
                )
                .map_err(|e| {
                    self.inner
                        .log_line(format!("LevelUp.sendFlashingIcons failed: {e:?}"));
                    skills::Error::Binding
                })
            }
            Effect::Combat(level) => {
                self.inner
                    .with_profile(&self.p, |p| p.properties.combat_level = level)
                    .map_err(|_| skills::Error::Binding)?;
                Ok(())
            }
            Effect::SummoningCombat(level) => {
                self.inner
                    .with_profile(&self.p, |p| p.summoning_combat_level = level)
                    .map_err(|_| skills::Error::Binding)?;
                Ok(())
            }
            Effect::DynamicLevel {
                skill,
                previous,
                level,
            } => {
                // entity.dispatch(DynamicSkillLevelChangeEvent(slot,
                // previousLevel, level)).
                let node = self.p.node();
                let event = super::events::LiveEvent::DynamicSkillLevelChange {
                    skill,
                    old: previous,
                    new: level,
                };
                self.inner.entity_event(node, event).map_err(|e| {
                    self.inner.log_line(e);
                    skills::Error::Binding
                })
            }
            other => {
                self.inner.log_line(format!(
                    "not ported: skills effect {other:?} in the live world"
                ));
                Err(skills::Error::Binding)
            }
        }
    }
}

/// A placeholder Skills while the profile's own are taken out for a call.
pub fn placeholder_skills() -> Skills {
    struct Empty;
    impl skills::Context for Empty {
        fn kind(&self) -> EntityKind {
            EntityKind::Player
        }
        fn version(&self) -> i32 {
            6
        }
        fn tick(&mut self) -> i32 {
            0
        }
        fn world_tick(&mut self) -> i32 {
            0
        }
        fn combat_level(&self) -> i32 {
            3
        }
        fn summoning_combat_level(&self) -> i32 {
            0
        }
        fn npc_combat_level(&mut self) -> skills::Result<i32> {
            Err(skills::Error::Binding)
        }
        fn damage_spong_active(&mut self) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn assisted_level(&mut self, _: i32) -> skills::Result<Option<i32>> {
            Err(skills::Error::Binding)
        }
        fn translate_experience(
            &mut self,
            _: &mut Skills,
            _: i32,
            _: f64,
            _: f64,
        ) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn brawling_present(&mut self) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn brawling_for_skill(&mut self, _: i32) -> skills::Result<Option<i32>> {
            Err(skills::Error::Binding)
        }
        fn equipment_contains(&mut self, _: i32) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn brawling_bonus(&mut self) -> skills::Result<f64> {
            Err(skills::Error::Binding)
        }
        fn tutorial_complete(&mut self) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn artificial(&mut self) -> skills::Result<bool> {
            Err(skills::Error::Binding)
        }
        fn username(&mut self) -> skills::Result<String> {
            Err(skills::Error::Binding)
        }
        fn permadeath_present(&self) -> bool {
            false
        }
        fn effect(&mut self, _: &mut Skills, _: Effect) -> skills::Result<()> {
            Ok(())
        }
    }
    Skills::new(&mut Empty).expect("default skills")
}

// ---------------------------------------------------- Settings

/// settings::Context: varps through the canonical variable store, chat
/// settings written at once, run energy queued.
pub struct SettingsContext<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
}
impl settings::Context for SettingsContext<'_> {
    fn varp(&mut self, _: &Settings, id: i32, value: i32) -> settings::Result<()> {
        self.inner
            .variables(&self.p, |ctx, owner| {
                variables::set_varp(ctx, Some(owner), id, value, false)
            })
            .map_err(|_| settings::Error::Binding)
    }
    fn session(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Ok(self.inner.slot(&self.p).session.map(|s| s as usize))
    }
    fn send(&mut self, _: &Settings, session: Option<usize>, frame: Frame) -> settings::Result<()> {
        let session = session.ok_or(settings::Error::Null)?;
        self.inner.direct_native(session as SessionId, frame);
        Ok(())
    }
    fn dispatcher(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Ok(Some(0))
    }
    fn run_energy(&mut self, state: &Settings, _: Option<usize>) -> settings::Result<()> {
        let energy = state.fields.read().run_energy;
        // The walking queue's copy of getRunEnergy() follows at once, so a
        // walking update later in the tick drains from this value
        // (Inner::sync_walking refreshes the rest each tick).
        if let Ok(actor) = self.inner.state.actor(self.p.node()) {
            actor.queue.state.write().entity.energy = energy;
        }
        self.inner
            .queue_native(&self.p, updates::run_energy(energy));
        Ok(())
    }
    fn message(&mut self, _: &Settings, _: Option<usize>, text: &str) -> settings::Result<()> {
        self.inner
            .message(&self.p, text)
            .map_err(|_| settings::Error::Binding)
    }
    fn string(
        &mut self,
        _: &Settings,
        _: Option<usize>,
        text: String,
        interface: i32,
        child: i32,
    ) -> settings::Result<()> {
        self.inner
            .text(&self.p, &text, interface, child)
            .map_err(|_| settings::Error::Binding)
    }
    fn properties(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Ok(Some(0))
    }
    fn retaliating(&mut self, _: &Settings, _: Option<usize>) -> settings::Result<bool> {
        self.inner
            .with_profile(&self.p, |p| p.properties.retaliating)
            .map_err(|_| settings::Error::Binding)
    }
    fn set_retaliating(
        &mut self,
        _: &Settings,
        _: Option<usize>,
        value: bool,
    ) -> settings::Result<()> {
        self.inner
            .with_profile(&self.p, |p| p.properties.retaliating = value)
            .map_err(|_| settings::Error::Binding)
    }
    fn ironman(&mut self, _: &Settings) -> settings::Result<bool> {
        Err(settings::Error::Binding)
    }
    fn container(&mut self, _: &Settings, _: settings::ContainerKind) -> settings::Result<usize> {
        Err(settings::Error::Binding)
    }
    fn item(&mut self, _: &Settings, _: usize, _: i32) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn weight(&mut self, _: &Settings, _: usize) -> settings::Result<f64> {
        Err(settings::Error::Binding)
    }
}

/// settings::Context for Settings.updateWeight over the canonical containers.
pub struct WeightContext<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
    pub item: Option<ItemHandle>,
}
impl settings::Context for WeightContext<'_> {
    fn varp(&mut self, _: &Settings, _: i32, _: i32) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn session(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn send(&mut self, _: &Settings, _: Option<usize>, _: Frame) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn dispatcher(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Ok(Some(0))
    }
    fn run_energy(&mut self, _: &Settings, _: Option<usize>) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn message(&mut self, _: &Settings, _: Option<usize>, _: &str) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn string(
        &mut self,
        _: &Settings,
        _: Option<usize>,
        text: String,
        interface: i32,
        child: i32,
    ) -> settings::Result<()> {
        self.inner
            .text(&self.p, &text, interface, child)
            .map_err(|_| settings::Error::Binding)
    }
    fn properties(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn retaliating(&mut self, _: &Settings, _: Option<usize>) -> settings::Result<bool> {
        Err(settings::Error::Binding)
    }
    fn set_retaliating(&mut self, _: &Settings, _: Option<usize>, _: bool) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn ironman(&mut self, _: &Settings) -> settings::Result<bool> {
        Err(settings::Error::Binding)
    }
    fn container(
        &mut self,
        _: &Settings,
        kind: settings::ContainerKind,
    ) -> settings::Result<usize> {
        Ok(match kind {
            settings::ContainerKind::Inventory => 0,
            settings::ContainerKind::Equipment => 1,
        })
    }
    fn item(
        &mut self,
        _: &Settings,
        container: usize,
        slot: i32,
    ) -> settings::Result<Option<usize>> {
        let player = &self.inner.canonical(&self.p).player;
        self.item = match container {
            0 => player.inventory().get(slot),
            1 => player.equipment().get(slot),
            _ => return Err(settings::Error::Binding),
        };
        Ok(self.item.as_ref().map(|_| 0))
    }
    fn weight(&mut self, _: &Settings, item: usize) -> settings::Result<f64> {
        // The weight configuration of the item the last `item` returned
        // (the canonical inventory binding's own body).
        if item != 0 {
            return Err(settings::Error::Binding);
        }
        let definition = self
            .item
            .as_ref()
            .ok_or(settings::Error::Null)?
            .read()
            .definition
            .clone()
            .ok_or(settings::Error::Null)?;
        let definition = definition.read();
        match definition
            .handlers
            .get(crate::definitions::item_config::constants::WEIGHT)
        {
            None | Some(crate::definitions::property::Property::Null) => Ok(0.0),
            Some(crate::definitions::property::Property::Double(value)) => Ok(*value),
            Some(_) => Err(settings::Error::Type),
        }
    }
}

// ---------------------------------------------------- Equipment

/// equipment::Context for EquipmentListener.refresh: the container packet and
/// the weight are native; WeaponInterface is not ported.
pub struct EquipmentContext<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
    /// InteractionListeners' registries (equip listeners), when the caller
    /// holds them.
    pub listeners: Option<crate::world::interaction_listeners::Registry>,
    /// Whether the player is in the falconry zone, when the caller looked
    /// (FalconryPlugin's equipment plugin answers `fireEvent("unequip")`
    /// from it; see [`Self::unequip_plugin`]).
    pub in_falconry: Option<bool>,
    /// Set when FalconryPlugin's equipment plugin refused an unequip: the
    /// caller sends its dialogue once the context is released.
    pub falconry_refused: bool,
}
fn binding<E: std::fmt::Debug>(e: E) -> inventory::Error {
    inventory::Error::Binding(format!("{e:?}"))
}
fn unbound(what: &str) -> inventory::Error {
    inventory::Error::Binding(format!("not ported in the live world: {what}"))
}
impl inventory::container::Context for EquipmentContext<'_> {
    fn update(
        &mut self,
        listener: ListenerHandle,
        container: &mut Container,
        event: Event,
        definitions: &Items,
    ) -> inventory::Result<()> {
        // The container's listeners: the EquipmentListener with this
        // context, an InventoryListener through the canonical player's
        // inventory binding.
        if let Some(receiver) = listener.value::<equipment::Listener>() {
            return receiver.update_event(self, container, Some(&event), definitions);
        }
        if let Some(receiver) = listener.value::<crate::inventory::listener::Listener>() {
            let player = self.inner.canonical(&self.p).player.clone();
            let inner = &mut *self.inner;
            let result = player.apply(
                &mut inner.state,
                &mut inner.frames,
                now_millis,
                |_, _, context| receiver.update_event(context, container, Some(&event)),
            );
            inner.drain(&self.p);
            return result;
        }
        Err(unbound(
            "a foreign container listener during an equipment change",
        ))
    }
    fn refresh(
        &mut self,
        listener: ListenerHandle,
        container: &mut Container,
        definitions: &Items,
    ) -> inventory::Result<()> {
        if let Some(receiver) = listener.value::<equipment::Listener>() {
            return receiver.refresh(self, container, definitions);
        }
        if let Some(receiver) = listener.value::<crate::inventory::listener::Listener>() {
            let player = self.inner.canonical(&self.p).player.clone();
            let inner = &mut *self.inner;
            let result = player.apply(
                &mut inner.state,
                &mut inner.frames,
                now_millis,
                |_, _, context| receiver.refresh(context, container),
            );
            inner.drain(&self.p);
            return result;
        }
        Err(unbound(
            "a foreign container listener during an equipment change",
        ))
    }
    fn ground(
        &mut self,
        _: &mut Container,
        _: Option<ItemHandle>,
        _: &Items,
    ) -> inventory::Result<()> {
        Err(unbound("ground drop from an equipment change"))
    }
}
impl equipment::Context for EquipmentContext<'_> {
    type Dispatch = ();
    type Properties = ();
    type Weapon = ();
    type CombatPulse = ();
    type Settings = Settings;
    type Appearance = ();
    type Interfaces = interfaces::Manager;
    fn inventory(&mut self, _: &NodeHandle) -> inventory::Result<Container> {
        Ok(self.inner.canonical(&self.p).player.inventory())
    }
    fn equipment(&mut self, _: &NodeHandle) -> inventory::Result<Container> {
        Ok(self.inner.canonical(&self.p).player.equipment())
    }
    fn requirements(
        &mut self,
        definition: crate::definitions::item::Handle,
        _: Option<&NodeHandle>,
        message: bool,
        equip: bool,
    ) -> inventory::Result<bool> {
        // ItemDefinition.hasRequirement(player, wield, message).
        super::items::has_requirement(self.inner, &self.p, &definition, equip, message)
            .map_err(inventory::Error::Binding)
    }
    fn dispatch(&mut self, _: &NodeHandle) -> inventory::Result<()> {
        Ok(())
    }
    fn message(&mut self, _: (), text: &str) -> inventory::Result<()> {
        self.inner.message(&self.p, text).map_err(binding)
    }
    fn text(
        &mut self,
        _: (),
        text: Option<String>,
        interface: i32,
        child: i32,
    ) -> inventory::Result<()> {
        self.inner
            .text(
                &self.p,
                &text.unwrap_or_else(|| "null".into()),
                interface,
                child,
            )
            .map_err(binding)
    }
    fn unequip_plugin(
        &mut self,
        plugin: crate::definitions::plugin::Handle,
        _: &NodeHandle,
        _: ItemHandle,
    ) -> inventory::Result<crate::definitions::property::Property> {
        use crate::definitions::property::Property;
        // FalconryPlugin's equipment plugin (world::hunter::falconry
        // equipment_event): "unequip" in the falconry zone sends its
        // dialogue and answers false, elsewhere true. The dialogue needs
        // the live world, so the caller sends it after the operation.
        if plugin
            .value::<super::items::falconry::FalconryEquipment>()
            .is_some()
        {
            return match self.in_falconry {
                Some(true) => {
                    self.falconry_refused = true;
                    Ok(Property::Bool(false))
                }
                Some(false) => Ok(Property::Bool(true)),
                None => Err(unbound(
                    "the falconry equipment plugin outside player.equipment.add",
                )),
            };
        }
        Err(unbound("unequip plugins (content)"))
    }
    fn interaction(
        &mut self,
        id: i32,
        _: &NodeHandle,
        _: ItemHandle,
        equip: bool,
    ) -> inventory::Result<bool> {
        // InteractionListeners.run(id, player, item, isEquip): with no equip
        // listener for the id, removeWeakScripts, the event, then true.
        if crate::world::skillcapes::cape_ids().contains(&id) {
            // SkillcapeEquipmentPlugin's onEquip/onUnequip (super::skillcapes),
            // after the weak scripts and the event.
            self.inner.not_ported.skip(
                "removeWeakScripts in InteractionListeners.run for an equip (only content queues weak scripts)",
            );
            let option = if equip { "equip" } else { "unequip" }.to_string();
            let node = self.p.node();
            self.inner
                .entity_event(
                    node,
                    super::events::LiveEvent::Interaction {
                        target: Some(id),
                        option,
                    },
                )
                .map_err(binding)?;
            return self.skillcape_listener(id, equip).expect("a skillcape id");
        }
        let Some(registry) = &self.listeners else {
            return Err(unbound("equipment interaction listeners outside an equip"));
        };
        if registry.get_equip(id, equip).is_some() {
            return Err(unbound("a content equip listener"));
        }
        self.inner.not_ported.skip(
            "removeWeakScripts in InteractionListeners.run for an equip (only content queues weak scripts)",
        );
        // player.dispatch(InteractionEvent(node, if (isEquip) "equip" else "unequip")).
        let option = if equip { "equip" } else { "unequip" }.to_string();
        let node = self.p.node();
        self.inner
            .entity_event(
                node,
                super::events::LiveEvent::Interaction {
                    target: Some(id),
                    option,
                },
            )
            .map_err(binding)?;
        Ok(true)
    }
    fn send(&mut self, packet: equipment::Packet, _: &mut Container) -> inventory::Result<()> {
        let null = self.inner.factory.null_item.clone();
        let frame = packet.frame(&null)?;
        self.inner.queue_native(&self.p, frame);
        Ok(())
    }
    fn properties(&mut self, _: &NodeHandle) -> inventory::Result<()> {
        Ok(())
    }
    fn attack_speed(&mut self, _: (), speed: i32) -> inventory::Result<()> {
        self.inner
            .with_profile(&self.p, |p| p.properties.attack_speed = speed)
            .map_err(binding)
    }
    fn extension(&mut self, _: &NodeHandle) -> inventory::Result<Option<()>> {
        Ok(self.inner.canonical(&self.p).weapon.as_ref().map(|_| ()))
    }
    fn update_weapon(&mut self, _: ()) -> inventory::Result<()> {
        // WeaponInterface.updateInterface, native.
        super::tabs::Tabs::new(self.inner, self.p.clone())
            .weapon(|tabs, weapon| weapon.update_interface(tabs))
            .map_err(binding)
    }
    fn defence_animation(&mut self, _: ()) -> inventory::Result<()> {
        // Properties.updateDefenceAnimation over the player's own equipment.
        use crate::player::properties::{DefenceError, DefenceSource};
        let equipment = self.inner.canonical(&self.p).player.equipment();
        self.inner
            .with_profile(&self.p, |p| {
                p.properties
                    .update_defence_animation(DefenceSource::Player(&equipment))
            })
            .map_err(binding)?
            .map_err(|e| match e {
                DefenceError::Null => inventory::Error::Null,
                DefenceError::Cast => inventory::Error::Type,
            })
    }
    fn cape_perks(
        &mut self,
        _: &NodeHandle,
        c: &mut Container,
        slot: usize,
    ) -> inventory::Result<()> {
        // SkillcapeEquipmentPlugin.updateCapePerks (super::skillcapes).
        self.update_cape_perks(c, slot)
    }
    fn attribute_bool(
        &mut self,
        _: &NodeHandle,
        key: &str,
        default: bool,
    ) -> inventory::Result<bool> {
        self.inner
            .canonical(&self.p)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(binding)
    }
    fn remove_attribute(&mut self, _: &NodeHandle, key: &str) -> inventory::Result<()> {
        self.inner
            .canonical(&self.p)
            .player
            .attributes()
            .remove(key);
        Ok(())
    }
    fn combat_pulse(&mut self, _: ()) -> inventory::Result<()> {
        Err(unbound("the combat pulse"))
    }
    fn clear_combat_handler(&mut self, _: ()) -> inventory::Result<()> {
        Err(unbound("the combat handler"))
    }
    fn settings(&mut self, _: &NodeHandle) -> inventory::Result<Settings> {
        Ok(self.inner.canonical(&self.p).player.settings())
    }
    fn special_toggled(&mut self, settings: Settings) -> inventory::Result<bool> {
        Ok(settings.fields.read().special_toggled)
    }
    fn set_varp(&mut self, _: &NodeHandle, id: i32, value: i32) -> inventory::Result<()> {
        self.inner
            .variables(&self.p, |ctx, owner| {
                variables::set_varp(ctx, Some(owner), id, value, false)
            })
            .map_err(binding)
    }
    fn appearance(&mut self, _: &NodeHandle) -> inventory::Result<()> {
        Ok(())
    }
    fn set_animations(&mut self, _: ()) -> inventory::Result<()> {
        // Appearance.setAnimations(): the weapon's stance and movement
        // animations on the canonical appearance.
        super::appearance::set_animations(self.inner, &self.p)
            .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
    }
    fn update_appearance(&mut self, _: &NodeHandle) -> inventory::Result<()> {
        // Appearance.sync(): the body with the worn equipment.
        let p = self.p.clone();
        self.inner
            .appearance_sync(&p)
            .map(|_| ())
            .map_err(inventory::Error::Binding)
    }
    fn update_weight(&mut self, settings: Settings) -> inventory::Result<()> {
        let mut ctx = WeightContext {
            inner: &mut *self.inner,
            p: self.p.clone(),
            item: None,
        };
        settings.update_weight(&mut ctx).map_err(binding)
    }
    fn perk(&mut self, _: &NodeHandle, perk: equipment::Perk) -> inventory::Result<bool> {
        // SkillcapePerks.isActive (super::skillcapes).
        let perk = match perk {
            equipment::Perk::FineAttunement => crate::world::skillcapes::Perk::FineAttunement,
            equipment::Perk::GrandBullwark => crate::world::skillcapes::Perk::GrandBullwark,
        };
        self.inner.perk_active(&self.p, perk).map_err(binding)
    }
    fn set_bonuses(&mut self, _: (), bonuses: Shared<Vec<i32>>) -> inventory::Result<()> {
        let bonuses = bonuses.read().clone();
        self.inner
            .with_profile(&self.p, |p| p.properties.bonuses = bonuses)
            .map_err(binding)
    }
    fn bonuses(&mut self, _: ()) -> inventory::Result<Shared<Vec<i32>>> {
        let bonuses = self
            .inner
            .with_profile(&self.p, |p| p.properties.bonuses.clone())
            .map_err(binding)?;
        Ok(Shared::new(bonuses))
    }
    fn interfaces(&mut self, _: &NodeHandle) -> inventory::Result<interfaces::Manager> {
        Ok(self.inner.canonical(&self.p).player.manager())
    }
    fn has_main(&mut self, manager: interfaces::Manager, id: i32) -> inventory::Result<bool> {
        Ok(interfaces::has_main_component(&manager, id))
    }
}

// ---------------------------------------------------- interaction options

/// interaction_options::Context for InteractPlugin.setDefault on a player.
pub struct OptionsContext<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
}
fn option_error(what: &str) -> interaction_options::Error {
    interaction_options::Error::Binding(format!("not ported in the live world: {what}"))
}
impl interaction_options::Context for OptionsContext<'_> {
    type Definition = ();
    fn kind(&self, node: Option<Node>) -> interaction_options::Kind {
        if node == Some(self.p.node()) {
            interaction_options::Kind::Player
        } else {
            interaction_options::Kind::Other
        }
    }
    fn node_id(&mut self, _: Node) -> interaction_options::Result<i32> {
        Err(option_error("node ids for options"))
    }
    fn item_has_location(&mut self, _: Node) -> interaction_options::Result<bool> {
        Err(option_error("item locations for options"))
    }
    fn definition(&mut self, _: Node) -> interaction_options::Result<Option<()>> {
        Err(option_error("definitions for options"))
    }
    fn names(
        &mut self,
        _: &(),
        _: interaction_options::NamesKind,
    ) -> interaction_options::Result<Option<interaction_options::Names>> {
        Err(option_error("option names"))
    }
    fn lowercase(&mut self, name: &str) -> interaction_options::Result<String> {
        Ok(rs09_game_core::java_lower::lowercase_root(name))
    }
    fn option_handler(
        &mut self,
        _: interaction_options::Kind,
        _: i32,
        _: &str,
    ) -> interaction_options::Result<Option<usize>> {
        Err(option_error("option handlers (content)"))
    }
    fn send_option(
        &mut self,
        _: Node,
        index: i32,
        name: Option<String>,
    ) -> interaction_options::Result<()> {
        let name = name.unwrap_or_else(|| "null".into());
        self.inner
            .queue_native(&self.p, interaction_option(index, &name));
        Ok(())
    }
    fn node_string(&mut self, _: Option<Node>) -> interaction_options::Result<String> {
        Err(option_error("node descriptions"))
    }
    fn constants(&self) -> &interaction_options::Constants {
        &self.inner.options
    }
}

// ---------------------------------------------------- the save file's services

/// The services that stay outside the canonical player during a save or a
/// load: content hooks are not ported; the familiars' part of the file is
/// kept for `FamiliarManager.parse`, which needs the world
/// (super::familiars); the parsed HouseManager is kept for the world
/// (super::construction).
pub struct Rest {
    pub hooks: usize,
    pub ticks: i32,
    pub skipped: Vec<&'static str>,
    pub familiars: Option<rs09_game_core::java_json::Json>,
    /// `HouseManager.parse(data)`'s manager and the template regions its
    /// rooms load (super::construction).
    pub house: Option<(crate::world::construction::house::Manager, Vec<i32>)>,
    /// The persist-player hook index of SlayerManager, and the player's
    /// manager while a save or a load runs (super::slayer).
    pub slayer_hook: Option<usize>,
    pub slayer: Option<crate::world::slayer::Manager>,
    /// The same for BarcrawlManager (super::barcrawl).
    pub barcrawl_hook: Option<usize>,
    pub barcrawl: Option<crate::world::content::kandarin::barcrawl::Manager>,
    /// JobManager's hook index, the player's stored manager (None: the
    /// login listener never stored one) and the attributes its save sets.
    pub jobs_hook: Option<usize>,
    pub jobs: Option<crate::world::jobs::Manager>,
    pub jobs_saved: Vec<(&'static str, i32)>,
    /// The same for BlastFurnace: the player's uid and the companion's
    /// `playerStates` (super::items::blast_furnace).
    /// GrandExchangeRecords' hook index, the "ge-history" section its save
    /// writes (made by the world before the save, super::ge) and the
    /// section a parse found (parsed by the world after the load).
    pub ge_hook: Option<usize>,
    pub ge_saved: Option<rs09_game_core::java_json::Json>,
    pub ge_parsed: Option<rs09_game_core::java_json::Json>,
    pub blast_hook: Option<usize>,
    #[allow(clippy::type_complexity)]
    pub blast: Option<(
        i32,
        std::collections::BTreeMap<
            i32,
            crate::world::blast_furnace::PlayerState<super::items::blast_furnace::Npc>,
        >,
    )>,
}
/// A BarcrawlManager save hook's exception.
fn barcrawl_error(e: crate::world::content::kandarin::barcrawl::SaveError) -> save::Error {
    use crate::world::content::kandarin::barcrawl::SaveError as E;
    match e {
        E::Null => save::Error::Null,
        E::Index => save::Error::Index,
        E::Cast => save::Error::Type,
    }
}

impl Remaining for Rest {
    fn log(&mut self, level: SaveLevel, message: &str) {
        eprintln!("[live] PlayerSaveParser {level:?} {message}");
    }
    fn retaliating(&mut self) -> save::Result<bool> {
        unreachable!("answered by the canonical player")
    }
    fn attribute_set(&mut self, _: &str, _: &AttributeValue) -> save::Result<()> {
        // AttributeSetEvent: the parse runs without the world, so it cannot
        // reach the player's hook map (super::events).
        self.skipped
            .push("AttributeSetEvent dispatch while a save is parsed (the parse holds no world)");
        Ok(())
    }
    fn content_hooks(&mut self) -> usize {
        self.hooks
    }
    fn save_content(
        &mut self,
        hook: usize,
        root: &mut rs09_game_core::java_json::Json,
    ) -> save::Result<()> {
        if Some(hook) == self.slayer_hook {
            // SlayerManager.savePlayer: getInstance's default for a player
            // the login listener never reached.
            let manager = self.slayer.clone().unwrap_or_default();
            return manager
                .save(&mut super::slayer::Recorded, root)
                .map_err(super::slayer::save_error);
        }
        if Some(hook) == self.barcrawl_hook {
            // BarcrawlManager.savePlayer: getInstance's default for a player
            // the login listener never reached.
            let manager = self.barcrawl.clone().unwrap_or_default();
            return manager.save(root).map_err(barcrawl_error);
        }
        if Some(hook) == self.jobs_hook {
            // JobManager.savePlayer: getInstance's manager (a new one for a
            // player the login listener never reached) into four saved
            // attributes, set once this save has written the attributes.
            let manager = self.jobs.unwrap_or_default();
            self.jobs_saved
                .extend(crate::world::jobs::save_values(&manager));
            return Ok(());
        }
        if Some(hook) == self.blast_hook {
            // BlastFurnace.savePlayer: `save["bf-state"] = state.toJson()`
            // when the player has a state.
            let Some((uid, states)) = &self.blast else {
                return Ok(());
            };
            if let Some(state) = states.get(uid) {
                let json = super::items::blast_furnace::to_java(
                    &crate::world::blast_furnace::state_json(state),
                );
                root.put(crate::world::blast_furnace::SAVE_KEY, json)
                    .map_err(|_| save::Error::Type)?;
            }
            return Ok(());
        }
        if Some(hook) == self.ge_hook {
            // GrandExchangeRecords.savePlayer: "ge-history".
            let history = self
                .ge_saved
                .clone()
                .unwrap_or(rs09_game_core::java_json::Json::Array(Vec::new()));
            return root
                .put("ge-history", history)
                .map(|_| ())
                .map_err(|_| save::Error::Type);
        }
        self.skipped
            .push("PersistPlayer content hook save (content, writes nothing)");
        Ok(())
    }
    fn parse_content(
        &mut self,
        hook: usize,
        root: &rs09_game_core::java_json::Json,
    ) -> save::Result<()> {
        if Some(hook) == self.slayer_hook {
            // A file written before the slayer port has no `slayer` section:
            // the original fails the login there (`as JSONObject`); the live
            // world keeps the fresh manager (docs/slayer.md).
            if root.get("slayer").is_none() {
                self.skipped
                    .push("SlayerManager.parsePlayer of a save without a slayer section");
                return Ok(());
            }
            let mut scratch = crate::world::slayer::Manager::default();
            let manager = self.slayer.as_mut().unwrap_or(&mut scratch);
            return manager
                .parse(&mut super::slayer::Recorded, root)
                .map_err(super::slayer::save_error);
        }
        if Some(hook) == self.barcrawl_hook {
            // BarcrawlManager.parsePlayer: getInstance's manager (a fresh one,
            // dropped, without the login listener's).
            let mut scratch = crate::world::content::kandarin::barcrawl::Manager::default();
            let manager = self.barcrawl.as_mut().unwrap_or(&mut scratch);
            return manager.parse(root).map_err(barcrawl_error);
        }
        if Some(hook) == self.jobs_hook {
            // JobManager.parsePlayer: the save is parsed before the login
            // listener stores a manager, so getInstance's is a new one that
            // nothing keeps; its reads of the parsed attributes change
            // nothing (docs/jobs.md).
            return Ok(());
        }
        if Some(hook) == self.blast_hook {
            // BlastFurnace.parsePlayer.
            let Some((uid, states)) = &mut self.blast else {
                return Ok(());
            };
            let data = super::items::blast_furnace::from_java(root);
            return crate::world::blast_furnace::parse_states(states, *uid, &data).map_err(|e| {
                match e {
                    crate::world::blast_furnace::Error::Index => save::Error::Index,
                    crate::world::blast_furnace::Error::Null => save::Error::Null,
                    crate::world::blast_furnace::Error::NumberFormat => save::Error::Number,
                    _ => save::Error::Type,
                }
            });
        }
        if Some(hook) == self.ge_hook {
            // GrandExchangeRecords.parsePlayer reads the database: the world
            // parses the data after the load (super::ge).
            self.ge_parsed = Some(root.clone());
            return Ok(());
        }
        self.skipped
            .push("PersistPlayer content hook parse (content, reads nothing)");
        Ok(())
    }
    fn parse_familiars(&mut self, data: &rs09_game_core::java_json::Json) -> save::Result<()> {
        // FamiliarManager.parse: run by the world right after this load.
        self.familiars = Some(data.clone());
        Ok(())
    }
    fn parse_house(&mut self, data: &rs09_game_core::java_json::Json) -> save::Result<()> {
        // HouseManager.parse: the manager the world installs after the load.
        self.house = Some(super::construction::parse(data)?);
        Ok(())
    }
}
impl inventory::container::Context for Rest {
    fn update(
        &mut self,
        _: ListenerHandle,
        _: &mut Container,
        _: Event,
        _: &Items,
    ) -> inventory::Result<()> {
        // A container listener during a load: nothing is sent before login.
        Ok(())
    }
    fn refresh(
        &mut self,
        _: ListenerHandle,
        _: &mut Container,
        _: &Items,
    ) -> inventory::Result<()> {
        Ok(())
    }
    fn ground(
        &mut self,
        _: &mut Container,
        _: Option<ItemHandle>,
        _: &Items,
    ) -> inventory::Result<()> {
        Err(unbound("ground drop during a load"))
    }
}
impl skills::Context for Rest {
    fn kind(&self) -> EntityKind {
        EntityKind::Player
    }
    fn version(&self) -> i32 {
        6
    }
    fn tick(&mut self) -> i32 {
        self.ticks
    }
    fn world_tick(&mut self) -> i32 {
        self.ticks
    }
    fn combat_level(&self) -> i32 {
        unreachable!("answered by the canonical player")
    }
    fn summoning_combat_level(&self) -> i32 {
        unreachable!("answered by the canonical player")
    }
    fn npc_combat_level(&mut self) -> skills::Result<i32> {
        Err(skills::Error::Binding)
    }
    fn damage_spong_active(&mut self) -> skills::Result<bool> {
        Err(skills::Error::Binding)
    }
    fn assisted_level(&mut self, _: i32) -> skills::Result<Option<i32>> {
        Err(skills::Error::Binding)
    }
    fn translate_experience(
        &mut self,
        _: &mut Skills,
        _: i32,
        _: f64,
        _: f64,
    ) -> skills::Result<bool> {
        Err(skills::Error::Binding)
    }
    fn brawling_present(&mut self) -> skills::Result<bool> {
        Err(skills::Error::Binding)
    }
    fn brawling_for_skill(&mut self, _: i32) -> skills::Result<Option<i32>> {
        Err(skills::Error::Binding)
    }
    fn equipment_contains(&mut self, _: i32) -> skills::Result<bool> {
        Err(skills::Error::Binding)
    }
    fn brawling_bonus(&mut self) -> skills::Result<f64> {
        Err(skills::Error::Binding)
    }
    fn tutorial_complete(&mut self) -> skills::Result<bool> {
        Err(skills::Error::Binding)
    }
    fn artificial(&mut self) -> skills::Result<bool> {
        Ok(false)
    }
    fn username(&mut self) -> skills::Result<String> {
        Err(skills::Error::Binding)
    }
    fn permadeath_present(&self) -> bool {
        unreachable!("the parser supplies the permadeath attribute")
    }
    fn effect(&mut self, _: &mut Skills, _: Effect) -> skills::Result<()> {
        // Skill packets during a load: nothing is sent before login.
        Ok(())
    }
}
impl settings::Context for Rest {
    fn varp(&mut self, _: &Settings, _: i32, _: i32) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn session(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn send(&mut self, _: &Settings, _: Option<usize>, _: Frame) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn dispatcher(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn run_energy(&mut self, _: &Settings, _: Option<usize>) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn message(&mut self, _: &Settings, _: Option<usize>, _: &str) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn string(
        &mut self,
        _: &Settings,
        _: Option<usize>,
        _: String,
        _: i32,
        _: i32,
    ) -> settings::Result<()> {
        Err(settings::Error::Binding)
    }
    fn properties(&mut self, _: &Settings) -> settings::Result<Option<usize>> {
        unreachable!("answered by the canonical player")
    }
    fn retaliating(&mut self, _: &Settings, _: Option<usize>) -> settings::Result<bool> {
        unreachable!("answered by the canonical player")
    }
    fn set_retaliating(&mut self, _: &Settings, _: Option<usize>, _: bool) -> settings::Result<()> {
        unreachable!("answered by the canonical player")
    }
    fn ironman(&mut self, _: &Settings) -> settings::Result<bool> {
        unreachable!("answered by the canonical player")
    }
    fn container(&mut self, _: &Settings, _: settings::ContainerKind) -> settings::Result<usize> {
        Err(settings::Error::Binding)
    }
    fn item(&mut self, _: &Settings, _: usize, _: i32) -> settings::Result<Option<usize>> {
        Err(settings::Error::Binding)
    }
    fn weight(&mut self, _: &Settings, _: usize) -> settings::Result<f64> {
        Err(settings::Error::Binding)
    }
}

/// The timers of a save file: the engine timers (`timers::content`) over
/// the save host ([`super::timers::Saving`]).
pub type LiveTimers<'w, 'n, 's> =
    super::farming::Farmed<'w, timers::content::Natives<'n, super::timers::Saving<'s>>>;

/// ServerStore's "daily-accounts" archive, kept in memory: the account
/// names each address logged in with since the day began. The original
/// keeps it in its ServerStore file and empties every "daily" archive in
/// the tick at local midnight (`ServerStore.clearDailyEntries`); here it
/// empties at the first use after UTC midnight and does not outlive a
/// restart.
#[derive(Default)]
pub struct DailyAccounts {
    day: i64,
    by_address: std::collections::HashMap<String, Vec<String>>,
}

impl DailyAccounts {
    const DAY_MILLIS: i64 = 86_400_000;
    fn today(&mut self, now_millis: i64) -> &mut std::collections::HashMap<String, Vec<String>> {
        let day = now_millis.div_euclid(Self::DAY_MILLIS);
        if day != self.day {
            self.day = day;
            self.by_address.clear();
        }
        &mut self.by_address
    }
    /// `getList<String>(ip)`.
    pub fn list(&mut self, now_millis: i64, address: &str) -> Vec<String> {
        self.today(now_millis)
            .get(address)
            .cloned()
            .unwrap_or_default()
    }
    /// `addToList(ip, username)`.
    pub fn add(&mut self, now_millis: i64, address: &str, username: &str) {
        self.today(now_millis)
            .entry(address.to_owned())
            .or_default()
            .push(username.to_owned());
    }
}

#[cfg(test)]
mod daily_accounts_tests {
    use super::DailyAccounts;

    #[test]
    fn names_are_kept_per_address_until_the_day_changes() {
        let mut daily = DailyAccounts::default();
        let noon = 20_000 * DailyAccounts::DAY_MILLIS + 43_200_000;
        daily.add(noon, "1.2.3.4", "alice");
        daily.add(noon, "1.2.3.4", "bob");
        daily.add(noon, "5.6.7.8", "carol");
        assert_eq!(daily.list(noon + 1, "1.2.3.4"), ["alice", "bob"]);
        assert_eq!(daily.list(noon + 1, "5.6.7.8"), ["carol"]);
        assert!(
            daily
                .list(noon + DailyAccounts::DAY_MILLIS, "1.2.3.4")
                .is_empty()
        );
    }
}
