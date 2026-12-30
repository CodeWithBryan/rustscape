//! Goblin Diplomacy's cutscene, the generals' dialogue, GoblinDiplomacyPlugin
//! and GoblinMailPlugin (`world::goblin_diplomacy`, corpus
//! `fixtures/goblin-diplomacy`) in the live world. When the class scan
//! reaches the quest class GoblinDiplomacy, its `newInstance` defines
//! GDiplomacyCutscene (registered with the activity framework,
//! `world::activities`, whose `register()` adds the generals' dialogue for
//! 4494 and 4493 in place of the content port's registration) and
//! GoblinDiplomacyPlugin (the wear option of the goblin mails, the crates'
//! search and GoblinMailPlugin's use-with handlers). Grubfoot's dialogue is
//! the content port's (`content::goblinvillage::grubfoot_dialogue`).
//!
//! The generals' dialogue ([`GdBody`]) runs `open`'s common start and the
//! Goblin Diplomacy branches from the library; The Lost Tribe's branch and
//! the one after Goblin Diplomacy are the content port's
//! (`content::goblinvillage::goblin_general_dialogue`, whose fields the body
//! holds). The changing room's pulse runs on the world pulser and
//! dispatches by identity ([`Live::gd_cutscene_pulse_body`]); a pulse whose
//! dialogue's player has left ends without running.
//!
//! [`Live`] answers the library's Host: the framework calls are
//! `world::activities::plugin`'s, the cutscene's entity calls and camera
//! DragonSlayerCutscene's binding's (`super::ds_cutscene`), the containers,
//! messages and scenery Dragon Slayer's (`items::dragon_slayer::Ds`), the
//! quest calls the quest framework's (`rune_quest`). Every NPC the cutscene
//! makes is transient (`Live::npc_construct_transient`).
use super::activities::CutRef;
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::pulses;
use crate::world::{
    activities::{
        self as act, Error as ActError, Result as ActResult,
        plugin::{self, Content, Core},
    },
    content::{
        self as content, goblinvillage::goblin_general_dialogue::GoblinGeneralDialogue,
        lumbridge::rune_mysteries::QuestCall,
    },
    dialogue::{self as d, Arg as DArg, Entity, Plugin, PluginBody, text},
    doors::Location,
    dragon_slayer::{self as dsl, Container, cutscene as ds},
    goblin_diplomacy::{self as gd, Arg, Error, Opened, Pulse, Result, Shared, Speaker, Target},
    player_walk::NodeHandle,
    zones::Zone,
};
use std::{any::Any, sync::Arc};

type Loc = [i32; 3];

/// The quest class whose `newInstance` defines the cutscene and the plugin.
pub const QUEST_CLASS: &str = crate::world::content::goblinvillage::goblin_diplomacy::CLASS;
/// The UseWithHandler id of GoblinMailPlugin (items::milking dispatches it).
pub const MAIL_HANDLER: usize = 97;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn from_act(e: ActError) -> Error {
    match e {
        ActError::Null => Error::Null,
        ActError::ClassCast => Error::ClassCast,
        ActError::Index => Error::Index,
        other => Error::Binding(format!("{other:?}")),
    }
}
fn from_ds(e: ds::Error) -> Error {
    match e {
        ds::Error::Null => Error::Null,
        ds::Error::ClassCast => Error::ClassCast,
        ds::Error::Index => Error::Index,
        ds::Error::Binding(t) => Error::Binding(t),
    }
}
fn to_act(e: Error) -> ActError {
    match e {
        Error::Null => ActError::Null,
        Error::ClassCast => ActError::ClassCast,
        Error::Index => ActError::Index,
        Error::Binding(t) => ActError::Binding(t),
    }
}
fn to_dialogue(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::ClassCast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(t) => d::Error::Binding(t),
    }
}
fn location(l: Loc) -> Location {
    Location::new(l[0], l[1], l[2])
}

/// This binding's world state: the running changing-room pulses.
#[derive(Default)]
pub struct GdWorld {
    pub pulses: Vec<(pulses::Handle, Pulse<Live>)>,
}

/// GoblinDiplomacyPlugin's handler object on the item and scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GdPlugin;
impl crate::definitions::option_handler::NativeOptionHandler for GdPlugin {}

impl Live {
    /// GoblinDiplomacy's `newInstance` when the class scan reaches it:
    /// `definePlugins(new GDiplomacyCutscene(), new GoblinDiplomacyPlugin(),
    /// new GrubfootDialogue())` (the last is the content port's). Runs after
    /// the ported classes, so the cutscene's `register()` replaces the
    /// content port's dialogue for the generals, as the original's does.
    pub fn install_goblin_diplomacy(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable")
            .into_iter()
            .any(|name| name == QUEST_CLASS);
        if !scanned {
            return Ok(());
        }
        let zone =
            plugin::new_cutscene(self, Some(gd::CUTSCENE_NAME), gd::FADE, Box::new(GdContent))
                .map_err(|e| format!("GDiplomacyCutscene: {e:?}"))?;
        act::manager::register(self, &zone)
            .map_err(|e| format!("ActivityManager.register: {e:?}"))?;
        gd::plugin_new_instance(self)
            .map_err(|e| format!("GoblinDiplomacyPlugin.newInstance: {e:?}"))
    }
    /// The changing room's pulse body, by identity.
    pub fn gd_cutscene_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let at = self
            .round
            .gd_cutscene
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let mut body = self.round.gd_cutscene.pulses[at].1.clone();
        let present = body
            .dialogue
            .player()
            .is_some_and(|p| self.inner.players.contains_key(&p.node));
        let result = if present {
            gd::pulse(self, &mut body)
        } else {
            Ok(true)
        };
        self.drain_all();
        if let Some(entry) = self
            .round
            .gd_cutscene
            .pulses
            .iter_mut()
            .find(|(h, _)| h.same(pulse))
        {
            entry.1.counter = body.counter;
        }
        let done = match result {
            Ok(done) => done,
            Err(e) => {
                // Pulse.update: the exception printed, the pulse stopped.
                self.inner
                    .log_line(format!("{} failed: {e:?}", gd::PULSE_CLASS));
                true
            }
        };
        if done {
            self.round
                .gd_cutscene
                .pulses
                .retain(|(h, _)| !h.same(pulse));
        }
        Some(Ok(done))
    }
    /// GoblinDiplomacyPlugin's `handle(player, node, option)` of a crate.
    pub fn gd_scenery(
        &mut self,
        p: &P,
        id: i32,
        option: &str,
    ) -> std::result::Result<bool, String> {
        let result = gd::plugin_handle(self, p, Target::Scenery(id), option);
        self.inner.drain(p);
        result.map_err(|e| format!("GoblinDiplomacyPlugin: {e:?}"))
    }
    /// GoblinDiplomacyPlugin's `handle(player, node, option)` of an item.
    pub fn gd_item_option(
        &mut self,
        p: &P,
        id: i32,
        option: &str,
    ) -> std::result::Result<bool, String> {
        let result = gd::plugin_handle(self, p, Target::Item(id), option);
        self.inner.drain(p);
        result.map_err(|e| format!("GoblinDiplomacyPlugin: {e:?}"))
    }
    /// GoblinMailPlugin's `handle(event)`: the used and base items' ids.
    pub fn gd_mail_use(
        &mut self,
        p: &P,
        used: i32,
        with: i32,
    ) -> std::result::Result<bool, String> {
        let result = gd::mail_handle(self, p, used, with);
        self.inner.drain(p);
        result.map_err(|e| format!("GoblinMailPlugin: {e:?}"))
    }
}

/// Whether an option handler object is GoblinDiplomacyPlugin's.
pub fn is_gd_plugin(handler: &crate::definitions::option_handler::Handle) -> bool {
    handler.read().value::<GdPlugin>().is_some()
}

/// GDiplomacyCutscene's overrides.
pub struct GdContent;
impl Content<Live> for GdContent {
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Zone<Live>,
        player: Option<&NodeHandle>,
    ) -> ActResult<Option<Zone<Live>>> {
        // new GDiplomacyCutscene(p): the name, then the player field.
        let zone =
            plugin::new_cutscene(host, Some(gd::CUTSCENE_NAME), gd::FADE, Box::new(GdContent))?;
        plugin::core(&zone)?
            .fields
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .player = player.cloned();
        Ok(Some(zone))
    }
    fn spawn_location(&self, _: &mut Live, _: &Arc<Core<Live>>) -> ActResult<Option<Location>> {
        Ok(gd::spawn_location().map(location))
    }
    fn register(&self, host: &mut Live, _: &Zone<Live>) -> ActResult<()> {
        gd::register(host).map_err(to_act)
    }
    fn configure(&self, host: &mut Live, zone: &Zone<Live>) -> ActResult<()> {
        gd::configure(host, &CutRef::Zone(zone.clone()))
            .map(drop)
            .map_err(to_act)
    }
    fn start(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        player: &NodeHandle,
        login: bool,
        _: &[AttributeValue],
    ) -> ActResult<bool> {
        gd::start(
            host,
            &CutRef::Zone(plugin.clone()),
            &P(player.clone()),
            login,
        )
        .map_err(to_act)
    }
    fn open(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        let opened = gd::open(host, &CutRef::Core(core.clone())).map_err(to_act);
        host.drain_all();
        opened
    }
    fn start_location(
        &self,
        host: &mut Live,
        core: &Arc<Core<Live>>,
    ) -> ActResult<Option<Location>> {
        gd::start_location(host, &CutRef::Core(core.clone()))
            .map(|l| Some(location(l)))
            .map_err(to_act)
    }
}

/// GoblinGeneralDialogue: the library's fields between screens, and the
/// content port's for its branches.
pub struct GdBody {
    fields: Shared<Live>,
    port: GoblinGeneralDialogue<Live>,
}
impl GdBody {
    fn new() -> Self {
        Self {
            fields: Default::default(),
            port: GoblinGeneralDialogue::new(),
        }
    }
}
impl PluginBody<Live> for GdBody {
    fn class_name(&self) -> &str {
        "GoblinGeneralDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![gd::WARTFACE, gd::BENTNOZE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, GdBody::new()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[DArg<Live>]) -> d::Result<bool> {
        let args: Vec<Arg<P, CutRef>> = args
            .iter()
            .map(|a| match a {
                DArg::Npc(n) => Arg::Npc(n.clone()),
                DArg::Null => Arg::Null,
                DArg::Object(_, o) => o
                    .downcast_ref::<CutRef>()
                    .map_or(Arg::Other, |c| Arg::Cutscene(c.clone())),
                _ => Arg::Other,
            })
            .collect();
        let opened = (|| -> d::Result<bool> {
            let branch = gd::open_start(host, this, &args).map_err(to_dialogue)?;
            let other = self
                .fields
                .lock()
                .map_err(|_| d::Error::Null)?
                .other
                .clone();
            self.port.set_other(other)?;
            match branch {
                Opened::Default => gd::open_default(host, this, &args).map_err(to_dialogue),
                Opened::Tribe => self.port.open_tribe(host, this),
                Opened::Complete => self.port.open_complete(host, this),
            }
        })();
        host.drain_all();
        opened
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, i: i32, button: i32) -> d::Result<bool> {
        let handled = (|| -> d::Result<bool> {
            if this.stage() >= 5000 {
                return self.port.handle(host, this, i, button);
            }
            let p = this.player().map(P).ok_or(d::Error::Null)?;
            let quest = gd::Host::quest_stage(host, &p).map_err(to_dialogue)?;
            if quest == 100 {
                // The content port's branch reads the stage again (a read).
                return self.port.handle(host, this, i, button);
            }
            gd::handle_default(host, this, quest, button).map_err(to_dialogue)
        })();
        host.drain_all();
        handled
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn expression(name: Option<&str>) -> i32 {
    use d::FacialExpression as F;
    match name {
        None => -1,
        Some(n) => F::ALL
            .iter()
            .find(|f| f.name() == n)
            .map_or(-1, |f| f.animation_id()),
    }
}

impl Live {
    fn gd_ds<T>(&mut self, f: impl FnOnce(&mut Live) -> ds::Result<T>) -> Result<T> {
        f(self).map_err(from_ds)
    }
    fn gd_items<T>(
        &mut self,
        f: impl FnOnce(&mut super::items::dragon_slayer::Ds<'_>) -> dsl::Result<T>,
    ) -> Result<T> {
        f(&mut super::items::dragon_slayer::Ds::new(self)).map_err(fail)
    }
    fn gd_quest(&mut self, p: &P, call: QuestCall) -> Result<Option<i32>> {
        use crate::world::content::lumbridge::rune_mysteries::Host as _;
        self.rune_quest(
            &p.0,
            crate::world::content::goblinvillage::goblin_general_dialogue::GOBLIN_DIPLOMACY,
            call,
        )
        .map_err(fail)
    }
}

impl gd::Host for Live {
    type Node = P;
    type Cutscene = CutRef;
    type Dialogue = Plugin<Live>;
    type Scenery = dsl::Scenery;

    fn cutscene_player(&mut self, c: &CutRef) -> Result<Option<P>> {
        Ok(c.core().map_err(from_act)?.player().map(P))
    }
    fn base(&mut self, c: &CutRef) -> Result<Option<Loc>> {
        Ok(c.core().map_err(from_act)?.base().map(|b| b.coordinates()))
    }
    fn npcs(&mut self, c: &CutRef) -> Result<Vec<P>> {
        let core = c.core().map_err(from_act)?;
        Ok(core
            .npcs()
            .map_err(from_act)?
            .values()
            .into_iter()
            .map(P)
            .collect())
    }
    fn npcs_add(&mut self, c: &CutRef, npc: &P) -> Result<()> {
        let core = c.core().map_err(from_act)?;
        core.npcs().map_err(from_act)?.add(npc.0.clone());
        Ok(())
    }
    fn dialogue_player(&mut self, d: &Plugin<Live>) -> Result<Option<P>> {
        Ok(d.player().map(P))
    }
    fn fields(&mut self, d: &Plugin<Live>) -> Result<Shared<Live>> {
        d.body::<GdBody>()
            .map(|b| b.fields.clone())
            .ok_or(Error::ClassCast)
    }
    fn stage(&mut self, d: &Plugin<Live>) -> Result<i32> {
        Ok(d.stage())
    }
    fn set_stage(&mut self, d: &Plugin<Live>, stage: i32) -> Result<()> {
        d.set_stage(stage);
        Ok(())
    }
    fn dialogue_npc(&mut self, d: &Plugin<Live>) -> Result<Option<P>> {
        Ok(d.npc())
    }
    fn set_dialogue_npc(&mut self, d: &Plugin<Live>, npc: Option<&P>) -> Result<()> {
        d.set_npc(npc.cloned());
        Ok(())
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.gd_ds(|h| ds::Host::npc_id(h, npc))
    }
    fn npc_name(&mut self, npc: &P) -> Result<String> {
        // NPC.getName(): the definition's name.
        // NPC.getName(): the definition's name ("null" when it has none).
        let id = gd::Host::npc_id(self, npc)?;
        let name = self.npc_definition_name(id).map_err(Error::Binding)?;
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn location(&mut self, e: &P) -> Result<Loc> {
        self.gd_ds(|h| ds::Host::location(h, e))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.gd_items(|h| dsl::Host::item_name(h, id))
    }
    fn start_base(&mut self, c: &CutRef, player: &P, login: bool) -> Result<bool> {
        self.gd_ds(|h| ds::Host::start_base(h, c, player, login))
    }
    fn cutscene_stop(&mut self, c: &CutRef, fade: bool) -> Result<()> {
        self.cutscene_stop_of(c, fade).map_err(from_act)
    }
    fn create_region(&mut self, c: &CutRef, id: i32) -> Result<i32> {
        self.gd_ds(|h| ds::Host::create_region(h, c, id))
    }
    fn set_region_base(&mut self, c: &CutRef) -> Result<()> {
        self.gd_ds(|h| ds::Host::set_region_base(h, c))
    }
    fn register_region(&mut self, c: &CutRef, id: i32) -> Result<()> {
        self.gd_ds(|h| ds::Host::register_region(h, c, id))
    }
    fn dialogue_add(&mut self, id: i32) -> Result<()> {
        // DialogueInterpreter.add(id, plugin) for each of `init()`'s ids; the
        // one prototype answers both.
        if id != gd::WARTFACE {
            return Ok(());
        }
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(GdBody::new())
            .init(self, &registry)
            .map_err(fail)
    }
    fn interpreter_open(&mut self, player: &P, id: i32, npc: &P, c: &CutRef) -> Result<bool> {
        let interpreter = self.interpreter_of(player);
        let args = [
            DArg::Npc(npc.clone()),
            DArg::Object("GDiplomacyCutscene", Arc::new(c.clone())),
        ];
        let opened = interpreter.open(self, id, &args);
        self.drain_all();
        opened.map_err(fail)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        content::Services::random_next_int(self, max).map_err(fail)
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<P>> {
        use crate::world::content::goblinvillage::goblin_general_dialogue::Host as _;
        self.general_find_npc(id).map_err(fail)
    }
    fn tribe_stage(&mut self, player: &P) -> Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::Host as _;
        self.rune_quest(
            &player.0,
            crate::world::content::goblinvillage::goblin_general_dialogue::THE_LOST_TRIBE,
            QuestCall::Stage,
        )
        .map_err(fail)?
        .ok_or(Error::Null)
    }
    fn activity_start(&mut self, player: &P, name: &str, login: bool) -> Result<bool> {
        self.manager_start(player, name, login).map_err(from_act)
    }
    fn lock(&mut self, e: &P) -> Result<()> {
        self.gd_ds(|h| ds::Host::lock(h, e))
    }
    fn set_direction_west(&mut self, npc: &P) -> Result<()> {
        let actor = self.inner.state.actor(npc.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction =
            Some(rs09_game_core::direction::Direction::West);
        Ok(())
    }
    fn face(&mut self, e: &P, t: Option<&P>) -> Result<()> {
        self.entity_face(e, t).map_err(fail)
    }
    fn face_location(&mut self, e: &P, l: Loc) -> Result<()> {
        self.gd_ds(|h| ds::Host::face_location(h, e, l))
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<P> {
        // NPC.create(id, location): the registered class or a base NPC,
        // facing south; transient (see the module's header).
        self.npc_construct_transient(
            id,
            Some(location(l)),
            Some(rs09_game_core::direction::Direction::South),
        )
        .map(P)
        .map_err(fail)
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        self.gd_ds(|h| ds::Host::npc_init(h, npc))
    }
    fn set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        self.gd_ds(|h| ds::Host::set_walks(h, npc, walks))
    }
    fn transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.npc_transform(npc.node(), id).map_err(fail)
    }
    fn teleport(&mut self, e: &P, l: Loc) -> Result<()> {
        self.gd_ds(|h| ds::Host::teleport(h, e, Some(l)))
    }
    fn path_walk(&mut self, e: &P, l: Loc) -> Result<()> {
        // Pathfinder.find(entity, location) (SMART, near), then walk.
        let node = e.node();
        let dest = location(l);
        self.with_walk(|world| {
            let path = world.find_path(node, dest, crate::world::movement::SMART, true)?;
            world.walk_path(node, path)
        })
        .map_err(fail)
    }
    fn camera(&mut self, player: Option<&P>, v: ds::View) -> Result<()> {
        self.gd_ds(|h| ds::Host::camera(h, player, v))
    }
    fn scenery_at(&mut self, at: Loc) -> Result<Option<dsl::Scenery>> {
        self.gd_items(|h| dsl::Host::get_object(h, at))
    }
    fn scenery_animation(&mut self, player: &P, object: &dsl::Scenery, id: i32) -> Result<()> {
        self.gd_items(|h| dsl::Host::scenery_animation(h, player, Some(object), id))
    }
    fn message(&mut self, player: &P, text: &str) -> Result<()> {
        self.gd_items(|h| dsl::Host::message(h, player, text))
    }
    fn attribute_int(&mut self, player: &P, key: &str, default: i32) -> Result<i32> {
        self.inner
            .canonical(player)
            .player
            .attributes()
            .integer(key, default)
            .map_err(|_| Error::ClassCast)
    }
    fn set_attribute_int(&mut self, player: &P, key: &str, value: i32) -> Result<()> {
        self.inner
            .canonical(player)
            .player
            .attributes()
            .set_value(key, Some(AttributeValue::Int(value)));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.driver.ticks().get())
    }
    fn get_varp(&mut self, player: &P, id: i32) -> Result<i32> {
        content::Services::get_varp(self, &player.0, id).map_err(fail)
    }
    fn set_varp(&mut self, player: &P, id: i32, value: i32) -> Result<()> {
        self.gd_items(|h| dsl::Host::set_varp(h, player, id, value))
    }
    fn quest_stage(&mut self, player: &P) -> Result<i32> {
        self.gd_quest(player, QuestCall::Stage)?.ok_or(Error::Null)
    }
    fn set_quest_stage(&mut self, player: &P, stage: i32) -> Result<()> {
        self.gd_quest(player, QuestCall::SetStage(stage)).map(drop)
    }
    fn quest_start(&mut self, player: &P) -> Result<()> {
        let started = self.gd_quest(player, QuestCall::Start).map(drop);
        self.inner.drain(player);
        started
    }
    fn quest_finish(&mut self, player: &P) -> Result<()> {
        let finished = self.gd_quest(player, QuestCall::Finish).map(drop);
        self.inner.drain(player);
        finished
    }
    fn contains_item(&mut self, player: &P, id: i32) -> Result<bool> {
        self.gd_items(|h| dsl::Host::contains_item(h, player, Container::Inventory, id, 1))
    }
    fn inventory_add(&mut self, player: &P, id: i32) -> Result<bool> {
        self.gd_items(|h| dsl::Host::add(h, player, id, 1))
    }
    fn inventory_remove(&mut self, player: &P, ids: &[i32]) -> Result<bool> {
        // Container.remove(items...): each removed in turn, false when one
        // was missing.
        let mut all = true;
        for id in ids {
            all &= self.gd_items(|h| dsl::Host::remove(h, player, *id, 1))?;
        }
        Ok(all)
    }
    fn ground_create(&mut self, id: i32, player: &P) -> Result<()> {
        self.gd_items(|h| dsl::Host::ground_create(h, player, id, 1))
    }
    fn send_dialogues(
        &mut self,
        d: &Plugin<Live>,
        speaker: Speaker<'_, P>,
        x: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = match speaker {
            Speaker::Entity(entity) => {
                let entity = entity.ok_or(Error::Null)?;
                let who: Entity<Live> = if self.inner.players.contains_key(&entity.node()) {
                    Entity::Player(entity.0.clone())
                } else {
                    Entity::Npc(entity.clone())
                };
                interpreter
                    .send_dialogues_for(self, Some(&who), expression(x), &super::talk::lines(lines))
                    .map(drop)
            }
            Speaker::Id(id) => interpreter
                .send_dialogues(self, id, expression(x), false, &super::talk::lines(lines))
                .map(drop),
        };
        self.drain_all();
        sent.map_err(fail)
    }
    fn send_options(&mut self, d: &Plugin<Live>, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_options(self, Some(text(title)), &super::talk::lines(options));
        self.drain_all();
        sent.map(drop).map_err(fail)
    }
    fn send_item_message_player(&mut self, player: &P, id: i32, lines: &[&str]) -> Result<()> {
        self.gd_items(|h| dsl::Host::send_item_message(h, player, id, lines))
    }
    fn send_plain_message(&mut self, player: &P, hide: bool, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter_of(player);
        let sent = interpreter.send_plain_message(self, hide, &super::talk::lines(lines));
        self.drain_all();
        sent.map(drop).map_err(fail)
    }
    fn close(&mut self, d: &Plugin<Live>) -> Result<()> {
        // DialoguePlugin.end(): interpreter.close() when there is one.
        let Some(interpreter) = d.interpreter() else {
            return Ok(());
        };
        let closed = interpreter.close(self);
        self.drain_all();
        closed.map(drop).map_err(fail)
    }
    fn submit(&mut self, pulse: Pulse<Live>) -> Result<()> {
        let handle = crate::definitions::item::Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            gd::PULSE_CLASS.into(),
        ));
        self.round.gd_cutscene.pulses.push((handle.clone(), pulse));
        self.driver.pulser().submit(Some(handle)).map_err(fail)
    }
    fn put_item_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()> {
        let handler = crate::definitions::option_handler::Handler::new(class, GdPlugin);
        self.inner.items.for_id(id).write().handlers.insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn put_scenery_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()> {
        let handler = crate::definitions::option_handler::Handler::new(class, GdPlugin);
        let definition = self.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn add_use_with(&mut self, id: i32, kind: i32, _: &'static str) -> Result<()> {
        // new GoblinMailPlugin(): UseWithHandler(allowed = the dyes).
        let handler = crate::definitions::item::Shared::new(
            crate::world::packet_handlers::use_with::HandlerData {
                name: "GoblinMailPlugin".into(),
                allowed_nodes: Some(gd::DYES.to_vec()),
                dynamic: false,
                handler: MAIL_HANDLER,
            },
        );
        self.item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn define_plugin(&mut self, _: &'static str) -> Result<()> {
        // ClassScanner.definePlugin(new GoblinMailPlugin()): its newInstance
        // follows (gd::plugin_new_instance).
        Ok(())
    }
}
