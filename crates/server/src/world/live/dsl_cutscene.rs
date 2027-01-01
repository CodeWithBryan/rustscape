//! Demon Slayer's cutscenes, Gypsy Aris and Delrith (`world::demon_slayer`,
//! corpus `fixtures/demon-slayer-cutscene`, docs/demon-slayer.md) in the
//! live world. When the class scan reaches the quest class DemonSlayer, its
//! `newInstance` defines DemonSlayerCutscene and WallyCutscenePlugin
//! (registered with the activity framework, `world::activities`; the
//! former's `register()` maps DarkWizardNPC and DelrithNPC to their ids and
//! adds DelrithDialoguePlugin and DenathDialogue) and GypsyArisDialogue
//! ([`Live::install_demon_slayer`]). DSCutsceneTrigger's MapArea zone is
//! registered at its place in the content-interfaces scan.
//!
//! The NPC classes are the cutscene's ids while registered: a 4658 runs
//! DarkWizardNPC's `init` and `tick` ([`Live::dsl_npc_tick`]), an 879 or 880
//! DelrithNPC's `finalizeDeath` ([`Live::dsl_npc_finalize_death`]).
//! DelrithNPC's walk radius (3) is not applied: the live NPC keeps its
//! definition's. The cutscenes' `delrith` and `stoneTable` fields live
//! here, by plugin object ([`DslWorld`]). The anonymous pulses run on the
//! world pulser and dispatch by identity ([`Live::dsl_pulse_body`]); a pulse
//! whose dialogue's player has left ends without running (Denath's
//! `Pulse(1, player)` checks the player; the others' bodies would only
//! reach a player who is gone).
use super::activities::CutRef;
use super::{P, host::Live};
use crate::player::attributes::{AttributeObject, AttributeValue};
use crate::pulses;
use crate::world::{
    activities::{
        self as act, Error as ActError, Result as ActResult,
        plugin::{self, Content, Core},
    },
    content::{self as content, Actor, Container, lumbridge::rune_mysteries::QuestCall},
    demon_slayer::{
        self as dsl, Arg, Dialogue, Error, NpcClass, Pulse, Result, Shared, Speaker, Value, gypsy,
    },
    dialogue::{self as d, Arg as DArg, Entity, Plugin, PluginBody, text},
    doors::{self, Location},
    dragon_slayer::cutscene::{self as ds, View},
    player_walk::NodeHandle,
    zones::{self, Zone},
};
use std::{
    any::Any,
    sync::{Arc, Weak},
};

type Loc = [i32; 3];

/// The quest class whose `newInstance` defines the cutscenes.
pub const QUEST_CLASS: &str = crate::world::content::varrock::demon_slayer::CLASS;
/// DSCutsceneTrigger, a MapArea of the content-interfaces scan.
pub const TRIGGER_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DSCutsceneTrigger";
/// The trigger's zone (ClassScanner: the class's simple name + "MapArea").
pub const TRIGGER_ZONE: &str = "DSCutsceneTriggerMapArea";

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
fn from_d(e: d::Error) -> Error {
    match e {
        d::Error::Null => Error::Null,
        d::Error::Cast => Error::ClassCast,
        d::Error::Index => Error::Index,
        other => Error::Binding(format!("{other:?}")),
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

/// Which cutscene a plugin object is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ds,
    Wally,
}

/// DemonSlayerCutscene's own fields of one plugin object.
pub struct Fields {
    core: Weak<Core<Live>>,
    kind: Kind,
    delrith: Option<P>,
    stone_table: Option<doors::Handle>,
}

/// This binding's world state.
#[derive(Default)]
pub struct DslWorld {
    /// The NPC classes `register()` mapped (by their ids).
    pub classes: Vec<NpcClass>,
    /// Each cutscene object's fields (dropped once the object is).
    pub cutscenes: Vec<Fields>,
    /// The running anonymous pulses.
    pub pulses: Vec<(pulses::Handle, Pulse<Live>)>,
}

/// The "cutscene" attribute's value: the cutscene object.
pub struct CutAttr(pub CutRef);
impl AttributeObject for CutAttr {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn java_string(&self) -> String {
        dsl::CUTSCENE_CLASS.into()
    }
}

impl Live {
    /// DemonSlayer's `newInstance` when the class scan reaches it: the two
    /// cutscenes (ActivityManager.register; DemonSlayerCutscene's
    /// `register()` follows) and GypsyArisDialogue. DemonSlayerPlugin,
    /// DSlayerDrainPlugin and the other dialogues are the content ports'.
    pub fn install_demon_slayer(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable")
            .into_iter()
            .any(|name| name == QUEST_CLASS);
        if !scanned {
            return Ok(());
        }
        for kind in [Kind::Ds, Kind::Wally] {
            let zone = new_cutscene(self, kind).map_err(|e| format!("{kind:?}: {e:?}"))?;
            act::manager::register(self, &zone)
                .map_err(|e| format!("ActivityManager.register: {e:?}"))?;
        }
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(Body::new(Dialogue::Gypsy))
            .init(self, &registry)
            .map_err(|e| format!("GypsyArisDialogue.init: {e:?}"))
    }
    /// DSCutsceneTrigger's MapArea zone (ClassScanner), at its place in the
    /// class scan.
    pub fn install_ds_trigger(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&TRIGGER_CLASS) {
            return Ok(());
        }
        let zone = Zone::new(Some(TRIGGER_ZONE), true, &[], TriggerArea);
        let [a, b, c, d] = dsl::TRIGGER;
        zone.register(self, &zones::Borders::new(a, b, c, d))
            .map_err(|e| format!("{e:?}"))?;
        zone.set_uid(zones::string_hash(TRIGGER_ZONE));
        Ok(())
    }
    /// The logout listeners' turn, while the departing player's canonical
    /// actor is still reachable: a Demon Slayer cutscene object in the
    /// player's "cutscene" attribute (DenathDialogue stores it) holds the
    /// cutscene core and so the player's handle. The JVM collects it with
    /// the Player object; it is not saved and nothing reads it after the
    /// logout, so it goes here (else that handle would keep the departed
    /// actor alive). A Kotlin Cutscene's value is left to
    /// `cutscene_logout_listener`.
    pub fn dsl_logout_listener(&mut self, p: &P) {
        if !self.inner.players.contains_key(&p.node()) {
            return;
        }
        let ours = matches!(
            act::Host::get_attribute(self, &p.0, "cutscene"),
            Ok(Some(AttributeValue::Object(o))) if o.as_any().downcast_ref::<CutAttr>().is_some()
        );
        if ours {
            self.inner
                .canonical(p)
                .player
                .attributes()
                .remove("cutscene");
        }
    }
    /// A player left: nothing of theirs is kept here but the pulses, which
    /// end without running once their player is gone.
    pub fn dsl_logout(&mut self, node: crate::world::player_walk::Node) {
        self.round
            .dsl_cutscene
            .pulses
            .retain(|(_, p)| p.dialogue.player().is_none_or(|player| player.node != node));
        // A cutscene the logout ended (its plugin object gone) drops its
        // fields: Delrith's and the stone table's handles.
        self.round
            .dsl_cutscene
            .cutscenes
            .retain(|e| e.core.strong_count() > 0);
    }
    /// The anonymous pulses' bodies, by identity.
    pub fn dsl_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let at = self
            .round
            .dsl_cutscene
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let mut body = self.round.dsl_cutscene.pulses[at].1.clone();
        let present = body
            .dialogue
            .player()
            .is_some_and(|p| self.inner.players.contains_key(&p.node));
        let result = if present {
            dsl::pulse(self, &mut body)
        } else {
            Ok(true)
        };
        self.drain_all();
        if let Some(entry) = self
            .round
            .dsl_cutscene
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
                    .log_line(format!("{} failed: {e:?}", body.kind.class()));
                true
            }
        };
        if done {
            self.round
                .dsl_cutscene
                .pulses
                .retain(|(h, _)| !h.same(pulse));
        }
        Some(Ok(done))
    }
    /// The registered class of an NPC, by its id.
    fn dsl_class(&self, npc: &P) -> Option<NpcClass> {
        let id = self.inner.npcs.rows.get(&npc.node())?.id;
        self.round
            .dsl_cutscene
            .classes
            .iter()
            .copied()
            .find(|c| c.ids().contains(&id))
    }
    /// DarkWizardNPC's `tick()`: `None` when the NPC is not one.
    pub fn dsl_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        if self.dsl_class(npc)? != NpcClass::DarkWizard {
            return None;
        }
        let result = dsl::dark_wizard_tick(self, npc);
        Some(result.map_err(|e| crate::world::npc::Error::Binding(format!("{e:?}"))))
    }
    /// DelrithNPC's `finalizeDeath(killer)`: `None` when the NPC is not one.
    pub fn dsl_npc_finalize_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        if self.dsl_class(npc)? != NpcClass::Delrith {
            return None;
        }
        let result = dsl::delrith_finalize_death(self, npc, Some(killer));
        self.drain_all();
        Some(result)
    }
    fn dsl_fields<T>(&mut self, c: &CutRef, f: impl FnOnce(&mut Fields) -> T) -> Result<T> {
        let core = c.core().map_err(from_act)?;
        let entry = self
            .round
            .dsl_cutscene
            .cutscenes
            .iter_mut()
            .find(|e| e.core.upgrade().is_some_and(|k| Arc::ptr_eq(&k, &core)))
            .ok_or(Error::ClassCast)?;
        Ok(f(entry))
    }
    fn dsl_kind(&mut self, c: &CutRef) -> Result<Kind> {
        self.dsl_fields(c, |f| f.kind)
    }
    fn dsl_quest(&mut self, p: &P, call: QuestCall) -> Result<Option<i32>> {
        use crate::world::content::lumbridge::rune_mysteries::Host as _;
        self.rune_quest(
            &p.0,
            crate::world::content::varrock::demon_slayer::DEMON_SLAYER,
            call,
        )
        .map_err(fail)
    }
    fn dsl_ds<T>(&mut self, f: impl FnOnce(&mut Live) -> ds::Result<T>) -> Result<T> {
        f(self).map_err(from_ds)
    }
    fn dsl_classes<T>(
        &mut self,
        f: impl FnOnce(&mut super::subclasses::Classes<'_, '_>) -> crate::world::npc_classes::Result<T>,
    ) -> Result<T> {
        f(&mut super::subclasses::Classes::new(self)).map_err(fail)
    }
    fn dsl_item_in(&mut self, p: &P, c: Container, id: i32, amount: i32) -> Result<bool> {
        let item =
            crate::world::dialogue_dsl::Host::new_item_amount(self, id, amount).map_err(fail)?;
        content::Services::container_contains_item(self, &p.0, c, &item).map_err(from_d)
    }
}

/// `new DemonSlayerCutscene()` or `new WallyCutscenePlugin()`.
fn new_cutscene(host: &mut Live, kind: Kind) -> ActResult<Zone<Live>> {
    let name = match kind {
        Kind::Ds => dsl::CUTSCENE_NAME,
        Kind::Wally => dsl::WALLY_NAME,
    };
    let zone = plugin::new_cutscene(host, Some(name), dsl::FADE, Box::new(DslContent(kind)))?;
    let core = plugin::core(&zone)?;
    let list = &mut host.round.dsl_cutscene.cutscenes;
    list.retain(|f| f.core.strong_count() > 0);
    list.push(Fields {
        core: Arc::downgrade(&core),
        kind,
        delrith: None,
        stone_table: None,
    });
    Ok(zone)
}

/// The cutscenes' overrides.
pub struct DslContent(Kind);
impl Content<Live> for DslContent {
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Zone<Live>,
        player: Option<&NodeHandle>,
    ) -> ActResult<Option<Zone<Live>>> {
        // new <Cutscene>(p): the name, then the player field.
        let zone = new_cutscene(host, self.0)?;
        plugin::core(&zone)?
            .fields
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .player = player.cloned();
        Ok(Some(zone))
    }
    fn spawn_location(&self, _: &mut Live, _: &Arc<Core<Live>>) -> ActResult<Option<Location>> {
        Ok(match self.0 {
            Kind::Ds => dsl::spawn_location(),
            Kind::Wally => dsl::wally_spawn_location(),
        }
        .map(location))
    }
    fn register(&self, host: &mut Live, _: &Zone<Live>) -> ActResult<()> {
        if self.0 == Kind::Wally {
            return Ok(());
        }
        // register(): a failure is printed (try/catch Throwable).
        if let Err(e) = dsl::register(host) {
            host.inner
                .log_line(format!("DemonSlayerCutscene.register failed: {e:?}"));
        }
        Ok(())
    }
    fn configure(&self, host: &mut Live, zone: &Zone<Live>) -> ActResult<()> {
        dsl::configure(host, &CutRef::Zone(zone.clone()))
            .map(drop)
            .map_err(to_act)
    }
    fn start(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        player: &NodeHandle,
        login: bool,
        args: &[AttributeValue],
    ) -> ActResult<bool> {
        match self.0 {
            Kind::Ds => dsl::start(
                host,
                &CutRef::Zone(plugin.clone()),
                &P(player.clone()),
                login,
            )
            .map_err(to_act),
            Kind::Wally => plugin::start_base(host, plugin, player, login, args),
        }
    }
    fn enter(&self, host: &mut Live, plugin: &Zone<Live>, entity: &NodeHandle) -> ActResult<bool> {
        if self.0 == Kind::Wally {
            return plugin::enter_base(host, plugin, entity);
        }
        let entered = dsl::enter(host, &CutRef::Zone(plugin.clone()), &P(entity.clone()));
        host.drain_all();
        entered.map_err(to_act)
    }
    fn leave(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        entity: &NodeHandle,
        logout: bool,
    ) -> ActResult<bool> {
        if self.0 == Kind::Wally {
            return plugin::leave_base(host, plugin, entity, logout);
        }
        let left = dsl::leave(
            host,
            &CutRef::Zone(plugin.clone()),
            &P(entity.clone()),
            logout,
        );
        host.drain_all();
        left.map_err(to_act)
    }
    fn location_update(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        entity: &NodeHandle,
        _: Option<&Location>,
    ) -> ActResult<()> {
        if self.0 == Kind::Wally {
            return Ok(());
        }
        let updated = dsl::location_update(host, &CutRef::Zone(plugin.clone()), &P(entity.clone()));
        host.drain_all();
        updated.map_err(to_act)
    }
    fn open(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        let c = CutRef::Core(core.clone());
        let opened = match self.0 {
            Kind::Ds => dsl::open(host, &c),
            Kind::Wally => dsl::wally_open(host, &c),
        };
        host.drain_all();
        opened.map_err(to_act)
    }
    fn end(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        let c = CutRef::Core(core.clone());
        let ended = match self.0 {
            Kind::Ds => dsl::end(host, &c),
            Kind::Wally => dsl::wally_end(host, &c),
        };
        host.drain_all();
        ended.map_err(to_act)
    }
    fn fade(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        if self.0 == Kind::Ds {
            return Ok(());
        }
        let faded = dsl::wally_fade(host, &CutRef::Core(core.clone()));
        host.drain_all();
        faded.map_err(to_act)
    }
    fn start_location(
        &self,
        host: &mut Live,
        core: &Arc<Core<Live>>,
    ) -> ActResult<Option<Location>> {
        let c = CutRef::Core(core.clone());
        match self.0 {
            Kind::Ds => dsl::start_location(host, &c),
            Kind::Wally => dsl::wally_start_location(host, &c),
        }
        .map(|l| Some(location(l)))
        .map_err(to_act)
    }
}

/// DSCutsceneTrigger's MapArea zone.
pub struct TriggerArea;
impl zones::Behavior<Live> for TriggerArea {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        // `clazz.areaEnter(e)`, then `super.enter(e)`.
        let entered = dsl::trigger_enter(host, &P(entity.clone()));
        host.drain_all();
        entered
            .map_err(|e| zones::Error::Binding(format!("DSCutsceneTrigger.areaEnter: {e:?}")))?;
        zones::base_enter(zone, host, entity)
    }
}

/// One of the three dialogue classes: the library's fields between screens.
pub struct Body {
    kind: Dialogue,
    fields: Shared<Live>,
}
impl Body {
    fn new(kind: Dialogue) -> Self {
        Self {
            kind,
            fields: Default::default(),
        }
    }
}
impl PluginBody<Live> for Body {
    fn class_name(&self) -> &str {
        match self.kind {
            Dialogue::Gypsy => "GypsyArisDialogue",
            Dialogue::Delrith => "DelrithDialoguePlugin",
            Dialogue::Denath => "DenathDialogue",
        }
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(self.kind.ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, Body::new(self.kind)).map(Some)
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
        let opened = match self.kind {
            Dialogue::Gypsy => gypsy::open(host, this, &args),
            Dialogue::Delrith => dsl::delrith_open(host, this),
            Dialogue::Denath => dsl::denath_open(host, this, &args),
        };
        host.drain_all();
        opened.map_err(to_dialogue)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let handled = match self.kind {
            Dialogue::Gypsy => gypsy::handle(host, this, button),
            Dialogue::Delrith => dsl::delrith_handle(host, this, button),
            Dialogue::Denath => dsl::denath_handle(host, this),
        };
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

impl dsl::Host for Live {
    type Node = P;
    type Cutscene = CutRef;
    type Dialogue = Plugin<Live>;
    type Scenery = doors::Handle;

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
    fn npcs_remove(&mut self, c: &CutRef, npc: &P) -> Result<()> {
        // List.remove(object): the first equal entry.
        let list = c.core().map_err(from_act)?.npcs().map_err(from_act)?;
        if let Some(i) = list.values().iter().position(|n| n.node == npc.node()) {
            list.remove_at(i).map_err(fail)?;
        }
        Ok(())
    }
    fn npcs_clear(&mut self, c: &CutRef) -> Result<()> {
        c.core()
            .map_err(from_act)?
            .npcs()
            .map_err(from_act)?
            .clear();
        Ok(())
    }
    fn delrith(&mut self, c: &CutRef) -> Result<Option<P>> {
        self.dsl_fields(c, |f| f.delrith.clone())
    }
    fn set_delrith(&mut self, c: &CutRef, npc: &P) -> Result<()> {
        self.dsl_fields(c, |f| f.delrith = Some(npc.clone()))
    }
    fn stone_table(&mut self, c: &CutRef) -> Result<Option<doors::Handle>> {
        self.dsl_fields(c, |f| f.stone_table.clone())
    }
    fn set_stone_table(&mut self, c: &CutRef, object: &doors::Handle) -> Result<()> {
        self.dsl_fields(c, |f| f.stone_table = Some(object.clone()))
    }
    fn dialogue_player(&mut self, d: &Plugin<Live>) -> Result<Option<P>> {
        Ok(d.player().map(P))
    }
    fn fields(&mut self, d: &Plugin<Live>) -> Result<Shared<Live>> {
        d.body::<Body>()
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
        self.dsl_ds(|h| ds::Host::npc_id(h, npc))
    }
    fn location(&mut self, e: &P) -> Result<Loc> {
        self.dsl_ds(|h| ds::Host::location(h, e))
    }
    fn is_player(&mut self, e: &P) -> Result<bool> {
        Ok(self.inner.players.contains_key(&e.node()))
    }

    fn start_base(&mut self, c: &CutRef, player: &P, login: bool) -> Result<bool> {
        self.dsl_ds(|h| ds::Host::start_base(h, c, player, login))
    }
    fn end_base(&mut self, c: &CutRef) -> Result<()> {
        self.dsl_ds(|h| ds::Host::end_base(h, c))
    }
    fn enter_base(&mut self, c: &CutRef, e: &P) -> Result<bool> {
        let CutRef::Zone(zone) = c else {
            return Err(Error::Binding("MapZone.enter without the zone".into()));
        };
        plugin::enter_base(self, zone, &e.0).map_err(from_act)
    }
    fn leave_base(&mut self, c: &CutRef, e: &P, logout: bool) -> Result<bool> {
        let CutRef::Zone(zone) = c else {
            return Err(Error::Binding("MapZone.leave without the zone".into()));
        };
        plugin::leave_base(self, zone, &e.0, logout).map_err(from_act)
    }
    fn location_update_base(&mut self, _: &CutRef, _: &P) -> Result<()> {
        // MapZone.locationUpdate: nothing.
        Ok(())
    }
    fn cutscene_stop(&mut self, c: &CutRef, fade: bool) -> Result<()> {
        self.cutscene_stop_of(c, fade).map_err(from_act)
    }
    fn cutscene_end(&mut self, c: &CutRef) -> Result<()> {
        // cutscene.end(): the object's own override.
        match self.dsl_kind(c)? {
            Kind::Ds => dsl::end(self, c),
            Kind::Wally => dsl::wally_end(self, c),
        }
    }
    fn create_region(&mut self, c: &CutRef, id: i32) -> Result<i32> {
        self.dsl_ds(|h| ds::Host::create_region(h, c, id))
    }
    fn set_region_base(&mut self, c: &CutRef) -> Result<()> {
        self.dsl_ds(|h| ds::Host::set_region_base(h, c))
    }
    fn register_region(&mut self, c: &CutRef, id: i32) -> Result<()> {
        self.dsl_ds(|h| ds::Host::register_region(h, c, id))
    }
    fn dialogue_add(&mut self, dialogue: Dialogue) -> Result<()> {
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(Body::new(dialogue))
            .init(self, &registry)
            .map_err(fail)
    }
    fn npc_class_add(&mut self, class: NpcClass) -> Result<()> {
        // AbstractNPC.newInstance: the class mapped to its ids.
        let classes = &mut self.round.dsl_cutscene.classes;
        if !classes.contains(&class) {
            classes.push(class);
        }
        Ok(())
    }
    fn interpreter_open(&mut self, player: &P, id: i32, args: &[Arg<P, CutRef>]) -> Result<bool> {
        let interpreter = self.interpreter_of(player);
        let args: Vec<DArg<Live>> = args
            .iter()
            .map(|a| match a {
                Arg::Npc(n) => DArg::Npc(n.clone()),
                Arg::Cutscene(c) => DArg::Object("CutscenePlugin", Arc::new(c.clone())),
                Arg::Null => DArg::Null,
                Arg::Other => DArg::Other("Object"),
            })
            .collect();
        let opened = interpreter.open(self, id, &args);
        self.drain_all();
        opened.map_err(fail)
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<P>> {
        use crate::world::content::goblinvillage::goblin_general_dialogue::Host as _;
        self.general_find_npc(id).map_err(fail)
    }
    fn activity_start(&mut self, player: &P, name: &str, login: bool) -> Result<bool> {
        self.manager_start(player, name, login).map_err(from_act)
    }
    fn shuffle_int(&mut self, bound: i32) -> Result<i32> {
        // Collections.shuffle's generator (its own Random).
        self.inner
            .generators
            .shuffle_next_int(bound)
            .ok_or_else(|| Error::Binding("Random.nextInt of a bad bound".into()))
    }

    fn lock(&mut self, e: &P) -> Result<()> {
        self.dsl_ds(|h| ds::Host::lock(h, e))
    }
    fn unlock(&mut self, e: &P) -> Result<()> {
        self.dsl_ds(|h| ds::Host::unlock(h, e))
    }
    fn lock_movement(&mut self, e: &P, ticks: i32) -> Result<()> {
        self.dsl_ds(|h| ds::Host::lock_movement(h, e, ticks))
    }
    fn face(&mut self, e: &P, target: Option<&P>) -> Result<()> {
        self.entity_face(e, target).map_err(fail)
    }
    fn face_location(&mut self, e: &P, l: Option<Loc>) -> Result<()> {
        match l {
            Some(l) => self.dsl_ds(|h| ds::Host::face_location(h, e, l)),
            None => {
                // faceLocation(null): the synced face-location flag
                // unregistered.
                if self.inner.is_npc_node(e.node()) {
                    return self
                        .npc_face_location(e.node(), None)
                        .map(drop)
                        .map_err(fail);
                }
                self.inner
                    .canonical(e)
                    .player
                    .masks()
                    .face_location(None)
                    .map(drop)
                    .map_err(fail)
            }
        }
    }
    fn set_direction(&mut self, e: &P, direction: &'static str) -> Result<()> {
        use rs09_game_core::direction::Direction as D;
        let d = match direction {
            "WEST" => D::West,
            "SOUTH_WEST" => D::SouthWest,
            other => return Err(Error::Binding(format!("Direction.{other}"))),
        };
        let actor = self.inner.state.actor(e.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction = Some(d);
        Ok(())
    }
    fn animate(&mut self, e: &P, id: i32) -> Result<()> {
        self.dsl_ds(|h| ds::Host::animate(h, e, id))
    }
    fn send_chat(&mut self, e: &P, text: &str) -> Result<()> {
        let actor = if self.inner.players.contains_key(&e.node()) {
            Actor::Player(&e.0)
        } else {
            Actor::Npc(e)
        };
        content::Services::api_send_chat(self, actor, text, -1).map_err(from_d)
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<P> {
        // NPC.create(id, location): facing south; transient (only the
        // cutscene keeps hold of it).
        self.npc_construct_transient(
            id,
            Some(location(l)),
            Some(rs09_game_core::direction::Direction::South),
        )
        .map(P)
        .map_err(fail)
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        if self.dsl_class(npc) == Some(NpcClass::DarkWizard) {
            return dsl::dark_wizard_init(self, npc);
        }
        self.dsl_ds(|h| ds::Host::npc_init(h, npc))
    }
    fn set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        self.dsl_ds(|h| ds::Host::set_walks(h, npc, walks))
    }
    fn transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.npc_transform(npc.node(), id).map_err(fail)
    }
    fn re_transform(&mut self, npc: &P) -> Result<()> {
        // NPC.reTransform(): transform(originalId) unless already it.
        let node = npc.node();
        let id = dsl::Host::npc_id(self, npc)?;
        let original = self
            .content
            .spawning
            .original
            .get(&node)
            .copied()
            .unwrap_or(id);
        if id != original {
            self.npc_transform(node, original).map_err(fail)?;
        }
        Ok(())
    }
    fn npc_clear(&mut self, npc: &P) -> Result<()> {
        Live::npc_clear(self, &npc.0).map_err(fail)
    }
    fn move_step(&mut self, npc: &P) -> Result<()> {
        // Entity.moveStep: the first of west, south, east, north a dumb
        // path reaches.
        let node = npc.node();
        let [x, y, z] = dsl::Host::location(self, npc)?;
        self.with_walk(|world| {
            for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                let to = Location::new(x + dx, y + dy, z);
                let path = world.find_path(node, to, crate::world::movement::DUMB, false)?;
                if path.successful {
                    return world.walk_path(node, path);
                }
            }
            Ok(())
        })
        .map_err(fail)
    }
    fn walk_reset(&mut self, e: &P) -> Result<()> {
        self.dsl_ds(|h| ds::Host::walking_reset(h, e))
    }
    fn teleport(&mut self, e: &P, l: Option<Loc>) -> Result<()> {
        self.dsl_ds(|h| ds::Host::teleport(h, e, l))
    }
    fn set_location(&mut self, e: &P, l: Loc) -> Result<()> {
        act::Host::set_location(self, &e.0, &location(l)).map_err(from_act)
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
    fn camera(&mut self, player: &P, v: View) -> Result<()> {
        self.dsl_ds(|h| ds::Host::camera(h, Some(player), v))
    }
    fn minimap_state(&mut self, player: &P, state: i32) -> Result<()> {
        self.dsl_ds(|h| ds::Host::minimap_state(h, Some(player), state))
    }
    fn scenery_add(&mut self, id: i32, l: Loc) -> Result<doors::Handle> {
        // new Scenery(id, location): type 10, rotation 0; SceneryBuilder.add.
        let walk = &mut self.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location(l),
            10,
            0,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::add(&mut world, Some(&object), -1, None).map_err(fail)?;
        Ok(object)
    }
    fn scenery_replace(&mut self, object: &doors::Handle, id: i32) -> Result<()> {
        // SceneryBuilder.replace(object, object.transform(id)).
        let walk = &mut self.walk;
        let construct = crate::world::scenery_node::transform(
            &mut walk.scene.definitions,
            object,
            id,
            None,
            None,
            None,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::replace(
            &mut world,
            Some(object),
            Some(&construct),
            crate::world::scenery::ReplaceMode::default(),
        )
        .map(drop)
        .map_err(fail)
    }
    fn open_overlay(&mut self, player: &P, id: i32) -> Result<()> {
        act::Host::open_overlay(self, &player.0, id).map_err(from_act)
    }
    fn close_overlay(&mut self, player: &P) -> Result<()> {
        self.dsl_ds(|h| ds::Host::close_overlay(h, player))
    }
    fn interface_close(&mut self, player: &P) -> Result<()> {
        self.dsl_ds(|h| ds::Host::interface_close(h, player))
    }
    fn restore_tabs(&mut self, player: &P) -> Result<()> {
        act::Host::restore_tabs(self, &player.0).map_err(from_act)
    }
    fn attack(&mut self, attacker: &P, victim: &P) -> Result<()> {
        self.combat_attack(attacker, victim).map_err(fail)
    }
    fn set_magic_level(&mut self, npc: &P, level: i32) -> Result<()> {
        use crate::world::npc_classes::Host as _;
        self.dsl_classes(|h| h.set_level(npc, 6, level))
    }
    fn set_respawn(&mut self, npc: &P, respawn: bool) -> Result<()> {
        use crate::world::npc_classes::Host as _;
        self.dsl_classes(|h| h.set_respawn(npc, respawn))
    }
    fn set_respawn_tick(&mut self, npc: &P, tick: i32) -> Result<()> {
        let row = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?;
        row.brain.fields.write().respawn_tick = tick;
        Ok(())
    }
    fn autocast_wind_strike(&mut self, npc: &P) -> Result<()> {
        use crate::world::npc_classes::{CombatStyle, Host as _};
        self.dsl_classes(|h| {
            h.set_autocast_spell(npc, Some(4))?;
            h.set_combat_style(npc, CombatStyle::Magic)
        })
    }
    fn super_init(&mut self, npc: &P) -> Result<()> {
        self.npc_init_base(npc.node()).map_err(fail)
    }
    fn super_tick(&mut self, npc: &P) -> Result<()> {
        self.npc_tick_of(npc).map_err(fail)
    }
    fn super_finalize_death(&mut self, npc: &P, killer: Option<&P>) -> Result<()> {
        let killer = killer.ok_or(Error::Null)?;
        crate::world::npc_death::npc_finalize_death(self, &npc.0, &killer.0).map_err(fail)
    }

    fn attribute_bool(&mut self, e: &P, key: &str, default: bool) -> Result<bool> {
        if !self.inner.players.contains_key(&e.node()) {
            return Ok(default);
        }
        self.inner
            .canonical(e)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(|_| Error::ClassCast)
    }
    fn attribute_text(&mut self, player: &P, key: &str, default: &str) -> Result<String> {
        match act::Host::get_attribute(self, &player.0, key).map_err(from_act)? {
            None => Ok(default.to_owned()),
            Some(AttributeValue::Text(t)) => Ok(t),
            Some(_) => Err(Error::ClassCast),
        }
    }
    fn attribute_cutscene(&mut self, player: &P) -> Result<Option<CutRef>> {
        match act::Host::get_attribute(self, &player.0, "cutscene").map_err(from_act)? {
            None => Ok(None),
            Some(AttributeValue::Object(o)) => o
                .as_any()
                .downcast_ref::<CutAttr>()
                .map(|c| Some(c.0.clone()))
                .ok_or(Error::ClassCast),
            Some(_) => Err(Error::ClassCast),
        }
    }
    fn set_attribute(&mut self, e: &P, key: &str, value: Value<'_, CutRef>) -> Result<()> {
        let value = match value {
            Value::Bool(b) => AttributeValue::Bool(b),
            Value::Loc(l) => AttributeValue::Location(location(l)),
            Value::Text(t) => AttributeValue::Text(t.to_owned()),
            Value::Cutscene(c) => AttributeValue::Object(Arc::new(CutAttr(c.clone()))),
        };
        if self.inner.players.contains_key(&e.node()) {
            return act::Host::set_attribute(self, &e.0, key, value).map_err(from_act);
        }
        // An NPC's attribute ("disable:drop", which handleDrops reads).
        let AttributeValue::Bool(b) = value else {
            return Err(Error::Binding(format!("an NPC's attribute {key}")));
        };
        self.inner
            .set_attribute(e.node(), key, super::combat::Attr::Bool(b));
        Ok(())
    }
    fn remove_attribute(&mut self, e: &P, key: &str) -> Result<()> {
        act::Host::remove_attribute(self, &e.0, key).map_err(from_act)
    }

    fn has_quest(&mut self, player: &P) -> Result<bool> {
        Ok(self.dsl_quest(player, QuestCall::Get)?.is_some())
    }
    fn quest_stage(&mut self, player: &P) -> Result<i32> {
        self.dsl_quest(player, QuestCall::Stage)?.ok_or(Error::Null)
    }
    fn quest_start(&mut self, player: &P) -> Result<()> {
        let started = self.dsl_quest(player, QuestCall::Start).map(drop);
        self.inner.drain(player);
        started
    }
    fn quest_finish(&mut self, player: &P) -> Result<()> {
        let finished = self.dsl_quest(player, QuestCall::Finish).map(drop);
        self.inner.drain(player);
        finished
    }
    fn set_varp(&mut self, player: &P, id: i32, value: i32, save: bool) -> Result<()> {
        content::Services::set_varp(self, &player.0, id, value, save).map_err(from_d)
    }
    fn inventory_contains(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        self.dsl_item_in(player, Container::Inventory, id, amount)
    }
    fn equipment_contains(&mut self, player: &P, id: i32) -> Result<bool> {
        self.dsl_item_in(player, Container::Equipment, id, 1)
    }
    fn inventory_remove(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let item =
            crate::world::dialogue_dsl::Host::new_item_amount(self, id, amount).map_err(fail)?;
        let removed =
            content::Services::container_remove(self, &player.0, Container::Inventory, &item);
        self.inner.drain(player);
        removed.map_err(from_d)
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
    fn send_dialogue(&mut self, d: &Plugin<Live>, lines: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_dialogue(self, Some(&super::talk::lines(lines)));
        self.drain_all();
        sent.map(drop).map_err(fail)
    }
    fn send_plain_message(&mut self, d: &Plugin<Live>, hide: bool, lines: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_plain_message(self, hide, &super::talk::lines(lines));
        self.drain_all();
        sent.map(drop).map_err(fail)
    }
    fn close(&mut self, d: &Plugin<Live>) -> Result<()> {
        let closed = d.close(self);
        self.drain_all();
        closed.map(drop).map_err(fail)
    }
    fn interpreter_close(&mut self, d: &Plugin<Live>) -> Result<()> {
        // DialoguePlugin.end(): interpreter.close() when there is one.
        let Some(interpreter) = d.interpreter() else {
            return Ok(());
        };
        let closed = interpreter.close(self);
        self.drain_all();
        closed.map(drop).map_err(fail)
    }
    fn submit(&mut self, pulse: Pulse<Live>) -> Result<()> {
        let checks = if pulse.kind.checks_player() {
            let player = pulse.dialogue.player().ok_or(Error::Null)?;
            Some(crate::definitions::item::Shared::new(vec![Some(
                player.node,
            )]))
        } else {
            None
        };
        let handle = crate::definitions::item::Shared::new(pulses::Pulse::new(
            pulse.kind.delay(),
            checks,
            pulses::Class::Other,
            pulse.kind.class().into(),
        ));
        self.round.dsl_cutscene.pulses.push((handle.clone(), pulse));
        self.driver.pulser().submit(Some(handle)).map_err(fail)
    }
}
