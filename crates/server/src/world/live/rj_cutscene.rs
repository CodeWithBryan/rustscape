//! Romeo & Juliet's cutscenes, dialogues, cadava bushes and NPC classes
//! (`world::romeo_juliet`, corpus `fixtures/romeo-juliet-cutscenes`) in the
//! live world: RJCutscenePlugin and JulietCutscenePlugin registered with the
//! activity framework (`world::activities`, installed by [`super::activities`])
//! at start-up as the class scan reaches them (RJCutscenePlugin's
//! `register()` defines RomeoDialogue, 639; JulietCutscenePlugin's
//! constructor defines JulietDialogue, 637); their pulses run on the world
//! pulser and dispatch by identity ([`Live::rj_cutscene_pulse_body`]);
//! RomeoQuestPlugin's handler sits on the bushes' scenery definitions
//! (`super::scenery::SceneryPlugin::RomeoJuliet`); JulietNPC's `isHidden`
//! answers the renderer for every NPC 637 ([`Live::juliet_hidden`]).
//!
//! [`Live`] answers the library's Host: the framework calls are
//! `world::activities::plugin`'s, the quest calls the quest framework's
//! (`rune_quest`), the containers and messages the Dragon Slayer binding's
//! (`items::dragon_slayer::Ds`), the entity calls and camera DragonSlayerCutscene's
//! binding's (`super::ds_cutscene`), walks the live walk.
//!
//! A pulse whose dialogue's player has left the world ends without running
//! (the original's would run on a Player whose session is closed; the
//! cutscene's logout already ended the cutscene). Every NPC the cutscenes
//! make is transient (`Live::npc_construct_transient`): RJCutscenePlugin's
//! first Romeo, never initialised, goes once nothing holds it.
use super::activities::CutRef;
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::pulses;
use crate::world::{
    activities::{
        self as act, Error as ActError, Result as ActResult,
        plugin::{self, Content, Core},
    },
    dialogue::{self as d, Arg as DArg, Entity, Plugin, PluginBody, text},
    doors::{self, Location},
    dragon_slayer::{self as dsl, Container, cutscene as ds},
    player_walk::NodeHandle,
    romeo_juliet::{self as rj, Arg, Error, Pulse, Result, Shared, Which},
    zones::Zone,
};
use std::{any::Any, sync::Arc};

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
fn location(l: rj_loc::Loc) -> Location {
    Location::new(l[0], l[1], l[2])
}
mod rj_loc {
    pub type Loc = [i32; 3];
}

/// This binding's world state: the running pulses, RomeoQuestPlugin's
/// counter and the scanned NPC classes.
#[derive(Default)]
pub struct RjWorld {
    pub pulses: Vec<(pulses::Handle, Pulse<Live>)>,
    /// The one RomeoQuestPlugin object's `counter`.
    pub bush_counter: i32,
    /// JulietNPC is registered (the scan named it).
    pub juliet_class: bool,
}

/// RomeoQuestPlugin's handler object on the bushes' scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BushPlugin;
impl crate::definitions::option_handler::NativeOptionHandler for BushPlugin {}

impl Live {
    /// The scanned classes' registrations: JulietCutscenePlugin (its
    /// constructor defines JulietDialogue, then ActivityManager.register),
    /// JulietNPC, RJCutscenePlugin (ActivityManager.register, whose
    /// `register()` defines RomeoDialogue), RomeoQuestPlugin's
    /// `newInstance`.
    pub fn install_romeo_juliet(&mut self) -> std::result::Result<(), String> {
        let initializable = crate::startup::scan::section("scan.initializable");
        for name in initializable {
            match name {
                rj::JULIET_CLASS => self.register_rj_cutscene(Which::Juliet)?,
                rj::ROMEO_CLASS => self.register_rj_cutscene(Which::Romeo)?,
                rj::JULIET_NPC_CLASS => self.round.rj_cutscene.juliet_class = true,
                rj::BUSH_CLASS => rj::bush_new_instance(self)
                    .map_err(|e| format!("RomeoQuestPlugin.newInstance: {e:?}"))?,
                _ => {}
            }
        }
        Ok(())
    }
    fn register_rj_cutscene(&mut self, which: Which) -> std::result::Result<(), String> {
        let name = match which {
            Which::Romeo => rj::ROMEO_CUTSCENE,
            Which::Juliet => {
                // new JulietCutscenePlugin(): ClassScanner.definePlugin(new JulietDialogue()).
                rj::register(self, Which::Juliet)
                    .map_err(|e| format!("JulietCutscenePlugin: {e:?}"))?;
                rj::JULIET_CUTSCENE
            }
        };
        let zone = plugin::new_cutscene(self, Some(name), rj::FADE, Box::new(RjContent(which)))
            .map_err(|e| format!("{name}: {e:?}"))?;
        act::manager::register(self, &zone).map_err(|e| format!("ActivityManager.register: {e:?}"))
    }
    /// A cutscene pulse's body, by identity.
    pub fn rj_cutscene_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let at = self
            .round
            .rj_cutscene
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let mut body = self.round.rj_cutscene.pulses[at].1.clone();
        let present = body
            .dialogue
            .player()
            .is_some_and(|p| self.inner.players.contains_key(&p.node));
        let result = if present {
            rj::pulse(self, &mut body)
        } else {
            Ok(true)
        };
        self.drain_all();
        if let Some(entry) = self
            .round
            .rj_cutscene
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
                    .log_line(format!("{} failed: {e:?}", body.kind.class_name()));
                true
            }
        };
        if done {
            self.round
                .rj_cutscene
                .pulses
                .retain(|(h, _)| !h.same(pulse));
        }
        Some(Ok(done))
    }
    /// RomeoQuestPlugin's scenery `handle(player, node, option)`.
    pub fn rj_bush(&mut self, p: &P, object: &doors::Handle) -> std::result::Result<bool, String> {
        let result = rj::bush_handle(self, p, object);
        self.inner.drain(p);
        result.map_err(|e| format!("RomeoQuestPlugin: {e:?}"))
    }
    /// JulietNPC's `isHidden(viewer)` for an NPC 637 of the registered
    /// class, or `None`.
    pub fn juliet_hidden(
        &mut self,
        viewer: &P,
        npc: crate::world::player_walk::Node,
    ) -> Option<std::result::Result<bool, Error>> {
        if !self.round.rj_cutscene.juliet_class {
            return None;
        }
        let row = self.inner.npcs.rows.get(&npc)?;
        if row.id != rj::JULIET {
            return None;
        }
        Some(rj::juliet_hidden(self, viewer))
    }
}

/// RJCutscenePlugin's and JulietCutscenePlugin's overrides.
pub struct RjContent(pub Which);
impl Content<Live> for RjContent {
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Zone<Live>,
        player: Option<&NodeHandle>,
    ) -> ActResult<Option<Zone<Live>>> {
        // new RJCutscenePlugin(p) / new JulietCutscenePlugin(p): the name,
        // then the player field (the one-argument constructor defines nothing).
        let name = match self.0 {
            Which::Romeo => rj::ROMEO_CUTSCENE,
            Which::Juliet => rj::JULIET_CUTSCENE,
        };
        let zone = plugin::new_cutscene(host, Some(name), rj::FADE, Box::new(RjContent(self.0)))?;
        plugin::core(&zone)?
            .fields
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .player = player.cloned();
        Ok(Some(zone))
    }
    fn spawn_location(&self, _: &mut Live, _: &Arc<Core<Live>>) -> ActResult<Option<Location>> {
        Ok(Some(location(rj::spawn_location(self.0))))
    }
    fn register(&self, host: &mut Live, _: &Zone<Live>) -> ActResult<()> {
        match self.0 {
            Which::Romeo => rj::register(host, Which::Romeo).map_err(to_act),
            // ActivityPlugin.register(): nothing.
            Which::Juliet => Ok(()),
        }
    }
    fn configure(&self, host: &mut Live, zone: &Zone<Live>) -> ActResult<()> {
        rj::configure(host, self.0, &CutRef::Zone(zone.clone())).map_err(to_act)
    }
    fn start(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        player: &NodeHandle,
        login: bool,
        _: &[AttributeValue],
    ) -> ActResult<bool> {
        rj::start(
            host,
            self.0,
            &CutRef::Zone(plugin.clone()),
            &P(player.clone()),
            login,
        )
        .map_err(to_act)
    }
    fn open(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        let opened = rj::open(host, self.0, &CutRef::Core(core.clone())).map_err(to_act);
        host.drain_all();
        opened
    }
    fn fade(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        rj::fade(host, self.0, &CutRef::Core(core.clone())).map_err(to_act)
    }
    fn start_location(
        &self,
        host: &mut Live,
        core: &Arc<Core<Live>>,
    ) -> ActResult<Option<Location>> {
        rj::start_location(host, self.0, &CutRef::Core(core.clone()))
            .map(|l| Some(location(l)))
            .map_err(to_act)
    }
}

/// RomeoDialogue and JulietDialogue: their fields between screens.
pub struct RjBody {
    which: Which,
    fields: Shared<Live>,
}
impl RjBody {
    fn new(which: Which) -> Self {
        Self {
            which,
            fields: Default::default(),
        }
    }
}
impl PluginBody<Live> for RjBody {
    fn class_name(&self) -> &str {
        match self.which {
            Which::Romeo => "RomeoDialogue",
            Which::Juliet => "JulietDialogue",
        }
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![self.which.npc()])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RjBody::new(self.which)).map(Some)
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
        let opened = rj::dialogue_open(host, self.which, this, &args);
        host.drain_all();
        opened.map_err(to_dialogue)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let handled = rj::handle(host, self.which, this, button);
        host.drain_all();
        handled.map_err(to_dialogue)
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
    fn rj_ds<T>(&mut self, f: impl FnOnce(&mut Live) -> ds::Result<T>) -> Result<T> {
        f(self).map_err(from_ds)
    }
    fn rj_items<T>(
        &mut self,
        f: impl FnOnce(&mut super::items::dragon_slayer::Ds<'_>) -> dsl::Result<T>,
    ) -> Result<T> {
        f(&mut super::items::dragon_slayer::Ds::new(self)).map_err(fail)
    }
    fn rj_quest(
        &mut self,
        p: &P,
        call: crate::world::content::lumbridge::rune_mysteries::QuestCall,
    ) -> Result<Option<i32>> {
        use crate::world::content::lumbridge::rune_mysteries::Host as _;
        self.rune_quest(
            &p.0,
            crate::world::content::varrock::romeo_juliet::ROMEO_JULIET,
            call,
        )
        .map_err(fail)
    }
}

impl rj::Host for Live {
    type Node = P;
    type Cutscene = CutRef;
    type Dialogue = Plugin<Live>;
    type Scenery = doors::Handle;

    fn cutscene_player(&mut self, c: &CutRef) -> Result<Option<P>> {
        Ok(c.core().map_err(from_act)?.player().map(P))
    }
    fn base(&mut self, c: &CutRef) -> Result<Option<rj_loc::Loc>> {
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
        d.body::<RjBody>()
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
        self.rj_ds(|h| ds::Host::npc_id(h, npc))
    }
    fn location(&mut self, e: &P) -> Result<rj_loc::Loc> {
        self.rj_ds(|h| ds::Host::location(h, e))
    }
    fn username(&mut self, player: &P) -> Result<String> {
        self.inner
            .players
            .get(&player.node())
            .map(|slot| slot.name.clone())
            .ok_or(Error::Null)
    }
    fn start_base(&mut self, c: &CutRef, player: &P, login: bool) -> Result<bool> {
        self.rj_ds(|h| ds::Host::start_base(h, c, player, login))
    }
    fn cutscene_stop(&mut self, c: &CutRef, fade: bool) -> Result<()> {
        self.cutscene_stop_of(c, fade).map_err(from_act)
    }
    fn create_region(&mut self, c: &CutRef, id: i32) -> Result<i32> {
        self.rj_ds(|h| ds::Host::create_region(h, c, id))
    }
    fn set_region_base(&mut self, c: &CutRef) -> Result<()> {
        self.rj_ds(|h| ds::Host::set_region_base(h, c))
    }
    fn register_region(&mut self, c: &CutRef, id: i32) -> Result<()> {
        self.rj_ds(|h| ds::Host::register_region(h, c, id))
    }
    fn dialogue_add(&mut self, which: Which) -> Result<()> {
        // DialogueInterpreter.add(id, plugin): the registry's entry replaced.
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(RjBody::new(which))
            .init(self, &registry)
            .map_err(fail)
    }
    fn activity_start(&mut self, player: &P, name: &str, login: bool) -> Result<bool> {
        self.manager_start(player, name, login).map_err(from_act)
    }
    fn lock(&mut self, e: &P) -> Result<()> {
        self.rj_ds(|h| ds::Host::lock(h, e))
    }
    fn lock_movement(&mut self, e: &P, ticks: i32) -> Result<()> {
        self.rj_ds(|h| ds::Host::lock_movement(h, e, ticks))
    }
    fn set_direction_east(&mut self, npc: &P) -> Result<()> {
        let actor = self.inner.state.actor(npc.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction =
            Some(rs09_game_core::direction::Direction::East);
        Ok(())
    }
    fn face(&mut self, e: &P, t: Option<&P>) -> Result<()> {
        self.entity_face(e, t).map_err(fail)
    }
    fn face_location(&mut self, e: &P, l: rj_loc::Loc) -> Result<()> {
        self.rj_ds(|h| ds::Host::face_location(h, e, l))
    }
    fn animate(&mut self, e: &P, id: i32) -> Result<()> {
        self.rj_ds(|h| ds::Host::animate(h, e, id))
    }
    fn animate_null(&mut self, e: &P) -> Result<()> {
        // Entity.animate(null): Animator.animate of no animation.
        crate::world::combat_pulse::Host::animate(self, e, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn death_animation(&mut self, npc: &P) -> Result<Option<i32>> {
        // getProperties().getDeathAnimation(): the third of the NPC's
        // animations (as the death task reads it).
        let row = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?;
        Ok(row.properties.animations[2]
            .clone()
            .map(crate::world::animation::Animation::from_shared)
            .map(|a| a.id()))
    }
    fn npc_create(&mut self, id: i32, l: rj_loc::Loc) -> Result<P> {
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
        self.rj_ds(|h| ds::Host::npc_init(h, npc))
    }
    fn set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        self.rj_ds(|h| ds::Host::set_walks(h, npc, walks))
    }
    fn walking_reset(&mut self, e: &P) -> Result<()> {
        self.rj_ds(|h| ds::Host::walking_reset(h, e))
    }
    fn add_path(&mut self, e: &P, x: i32, y: i32) -> Result<()> {
        let node = e.node();
        self.with_walk(|world| world.queue_add(node, x, y))
            .map_err(fail)
    }
    fn path_walk(&mut self, e: &P, l: rj_loc::Loc) -> Result<()> {
        // Pathfinder.find(entity, location) (SMART, near), then walk.
        let node = e.node();
        let dest = location(l);
        self.with_walk(|world| {
            let path = world.find_path(node, dest, crate::world::movement::SMART, true)?;
            world.walk_path(node, path)
        })
        .map_err(fail)
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<P>> {
        // Repository.findNPC(id): the first active NPC of the id.
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.id == id)
            .map(|(node, _)| *node)
            .find(|node| self.inner.node_active(*node));
        Ok(node.and_then(|n| self.inner.state.retain_node(n).ok().map(P)))
    }
    fn camera(&mut self, player: Option<&P>, v: ds::View) -> Result<()> {
        self.rj_ds(|h| ds::Host::camera(h, player, v))
    }
    fn scenery_at(&mut self, [x, y, z]: rj_loc::Loc) -> Result<Option<doors::Handle>> {
        let walk = &mut self.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
    fn scenery_remove(&mut self, object: Option<&doors::Handle>) -> Result<bool> {
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::remove(&mut world, object).map_err(fail)
    }
    fn scenery_id(&mut self, object: &doors::Handle) -> Result<i32> {
        Ok(object.read().id)
    }
    fn scenery_location(&mut self, object: &doors::Handle) -> Result<rj_loc::Loc> {
        Ok(object.read().location.coordinates())
    }
    fn scenery_replace(
        &mut self,
        object: &doors::Handle,
        id: i32,
        at: rj_loc::Loc,
        ticks: i32,
    ) -> Result<bool> {
        // new Scenery(id, location): type 10, rotation 0.
        let walk = &mut self.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location(at),
            10,
            0,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::replace(
            &mut world,
            Some(object),
            Some(&construct),
            crate::world::scenery::ReplaceMode::Temporary { clip: true, ticks },
        )
        .map_err(fail)
    }
    fn message(&mut self, player: &P, text: &str) -> Result<()> {
        self.rj_items(|h| dsl::Host::message(h, player, text))
    }
    fn quest_stage(&mut self, player: &P) -> Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        self.rj_quest(player, QuestCall::Stage)?.ok_or(Error::Null)
    }
    fn set_quest_stage(&mut self, player: &P, stage: i32) -> Result<()> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        self.rj_quest(player, QuestCall::SetStage(stage)).map(drop)
    }
    fn quest_finish(&mut self, player: &P) -> Result<()> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        let finished = self.rj_quest(player, QuestCall::Finish).map(drop);
        self.inner.drain(player);
        finished
    }
    fn sync_tab(&mut self, player: &P) -> Result<()> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        self.rj_quest(player, QuestCall::SyncTab).map(drop)
    }
    fn inventory_contains(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        self.rj_items(|h| dsl::Host::contains_item(h, player, Container::Inventory, id, amount))
    }
    fn inventory_contains_item(&mut self, player: &P, id: i32) -> Result<bool> {
        self.rj_items(|h| dsl::Host::contains_item(h, player, Container::Inventory, id, 1))
    }
    fn bank_contains(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        self.rj_items(|h| dsl::Host::contains_item(h, player, Container::Bank, id, amount))
    }
    fn inventory_add(&mut self, player: &P, id: i32) -> Result<bool> {
        self.rj_items(|h| dsl::Host::add(h, player, id, 1))
    }
    fn inventory_remove(&mut self, player: &P, id: i32) -> Result<bool> {
        self.rj_items(|h| dsl::Host::remove(h, player, id, 1))
    }
    fn ground_create(&mut self, id: i32, at: rj_loc::Loc, player: &P) -> Result<()> {
        self.rj_items(|h| dsl::Host::ground_create_at(h, Some(player), id, 1, at))
    }
    fn dialogue_open(&mut self, player: &P, id: i32, npc: &P, c: &CutRef) -> Result<bool> {
        let interpreter = self.interpreter_of(player);
        let args = [
            DArg::Npc(npc.clone()),
            DArg::Object("CutscenePlugin", Arc::new(c.clone())),
        ];
        let opened = interpreter.open(self, id, &args);
        self.drain_all();
        opened.map_err(fail)
    }
    fn send_dialogues(
        &mut self,
        d: &Plugin<Live>,
        entity: Option<&P>,
        x: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let entity = entity.ok_or(Error::Null)?;
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let who: Entity<Live> = if self.inner.players.contains_key(&entity.node()) {
            Entity::Player(entity.0.clone())
        } else {
            Entity::Npc(entity.clone())
        };
        let sent = interpreter.send_dialogues_for(
            self,
            Some(&who),
            expression(x),
            &super::talk::lines(lines),
        );
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_dialogues_id(
        &mut self,
        d: &Plugin<Live>,
        id: i32,
        x: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent =
            interpreter.send_dialogues(self, id, expression(x), false, &super::talk::lines(lines));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_options(&mut self, d: &Plugin<Live>, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_options(self, Some(text(title)), &super::talk::lines(options));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_item_message(&mut self, d: &Plugin<Live>, id: i32, lines: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_item_message_id(self, id, &super::talk::lines(lines));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn close(&mut self, d: &Plugin<Live>) -> Result<()> {
        let closed = d.close(self);
        self.drain_all();
        closed.map(|_| ()).map_err(fail)
    }
    fn end(&mut self, d: &Plugin<Live>) -> Result<()> {
        // DialoguePlugin.end(): interpreter.close() when there is one.
        let Some(interpreter) = d.interpreter() else {
            return Ok(());
        };
        let closed = interpreter.close(self);
        self.drain_all();
        closed.map(|_| ()).map_err(fail)
    }
    fn submit(&mut self, pulse: Pulse<Live>) -> Result<()> {
        let handle = crate::definitions::item::Shared::new(pulses::Pulse::new(
            pulse.kind.delay(),
            None,
            pulses::Class::Other,
            pulse.kind.class_name().into(),
        ));
        self.round.rj_cutscene.pulses.push((handle.clone(), pulse));
        self.driver.pulser().submit(Some(handle)).map_err(fail)
    }
    fn bush_counter(&mut self) -> Result<i32> {
        Ok(self.round.rj_cutscene.bush_counter)
    }
    fn set_bush_counter(&mut self, counter: i32) -> Result<()> {
        self.round.rj_cutscene.bush_counter = counter;
        Ok(())
    }
    fn put_scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        let handler = crate::definitions::option_handler::Handler::new(rj::BUSH_CLASS, BushPlugin);
        let definition = self.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
}
