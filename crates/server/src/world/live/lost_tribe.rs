//! The Lost Tribe's handlers in the live world
//! (world::content::dorgeshuun::lost_tribe_listeners, docs/lost-tribe.md):
//! LostTribeOptionHandler, SigmundChestHandler and CaveRockHandler on their
//! item, scenery and NPC definitions' keys (CaveRockHandler's
//! `getDestination` in the walk host), PickaxeOnRubble as a UseWithHandler,
//! PickpocketSigmund's `on` in the InteractionListeners registry,
//! HistoryOfTheGoblinRace as the ComponentPlugin of interface 183, CaveZone
//! as a MapZone, GoblinFollower's and the handlers' pulses, the
//! GOBLIN_BOW emote's override and LostTribeCutscene on the Kotlin Cutscene
//! utility (world::activities::cutscene).
//!
//! [`Lt`] answers the library's [`ltl::World`] for one player. Named
//! deviations, all of them timings inside one tick or the next:
//!
//! - The pulses (`GameWorld.Pulser`) run at the start of a tick, the first
//!   `delay` ticks after the one they were submitted in, then every `delay`
//!   ticks ([`Live::lost_tribe_pulses`]). A pulse whose player has left the
//!   world is dropped: the JVM goes on running it over the closed session's
//!   Player object, which sends nothing and is never saved.
//! - HistoryOfTheGoblinRace's `open` runs right after the interface opens in
//!   its only opener (the book's "read"), and its close event (which speaks
//!   and sets the stage) runs once the close returns: right after the tick's
//!   packets, or at the start of the next tick ([`Live::lost_tribe_closes`]).
//! - The GOBLIN_BOW override's own part (Mistag's greeting) runs right after
//!   the emote button's handling returns, after its `super.play` (the bow's
//!   animation and lock, in super::tabs); nothing reads between the two.
use super::{P, host::Live, items::doors::Opener};
use crate::player::attributes::AttributeValue;
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    world::{
        action_locks,
        activities::{self as act, cutscene},
        animation::{Animation, Graphics, Priority},
        component_objects::{NativeObject, Plugin as ComponentPlugin},
        content::{
            Actor, Anim, Services,
            dorgeshuun::lost_tribe_listeners as ltl,
            lumbridge::rune_mysteries::{QuestCall, quest_value},
        },
        dialogue::{self as d, Arg, Entity, FacialExpression},
        doors::{self, Location},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        interfaces,
        packet_handlers::use_with::{HandlerData, OBJECT_TYPE},
        zones,
    },
};
use rs09_protocol::game::updates;

/// The UseWithHandler id of PickaxeOnRubble (items::milking dispatches it).
pub const RUBBLE_HANDLER: usize = 92;

/// LostTribeCutscene's class.
pub const CUTSCENE_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribeCutscene";
/// PickpocketSigmund's `on` lambda's class.
pub const PICKPOCKET_LAMBDA: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.PickpocketSigmund$defineListeners$1";

/// The OptionHandler classes of the quest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// LostTribeOptionHandler.
    Options,
    /// SigmundChestHandler.
    Chest,
    /// CaveRockHandler (with its `getDestination`).
    Rocks,
}
impl Class {
    pub fn class(self) -> &'static str {
        match self {
            Self::Options => ltl::OPTION_HANDLER_CLASS,
            Self::Chest => ltl::CHEST_CLASS,
            Self::Rocks => ltl::ROCK_CLASS,
        }
    }
}

/// The OptionHandlers' objects on the definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TltPlugin(pub Class);
impl option_handler::NativeOptionHandler for TltPlugin {}

/// PickpocketSigmund's `on` lambda.
pub struct PickpocketLambda;
impl NativeObject for PickpocketLambda {}

/// HistoryOfTheGoblinRace on interface 183's definition.
pub struct BookPlugin;
impl NativeObject for BookPlugin {}

/// HistoryOfTheGoblinRace's close event: the quest stage `open` read.
pub struct BookClose(pub i32);
impl NativeObject for BookClose {}

/// This binding's state in the live world.
#[derive(Default)]
pub struct LostTribeWorld {
    /// The submitted pulses: their player, the pulse, the tick it runs at.
    pulses: Vec<(P, ltl::Pulse, i32)>,
}

/// This binding's state on the interface context (`Inner`): what the
/// interface and tab services leave for the world to run.
#[derive(Default)]
pub struct LostTribeInner {
    /// The book's component, opened by the call running (its plugin's
    /// `open` is the opener's, see the module's notes).
    pub book_opened: Option<interfaces::Handle>,
    /// The book's close events: the player and the stage `open` read.
    pub book_closed: Vec<(P, i32)>,
    /// The players whose GOBLIN_BOW play ran its `super.play`.
    pub goblin_bows: Vec<P>,
}

fn lerr(e: impl std::fmt::Debug) -> ltl::Error {
    ltl::Error::Binding(format!("{e:?}"))
}
fn derr(e: d::Error) -> ltl::Error {
    match e {
        d::Error::Null => ltl::Error::Null,
        other => lerr(other),
    }
}
fn location(at: ltl::Loc) -> Location {
    Location::new(at[0], at[1], at[2])
}
/// A FacialExpression constant by name.
fn expression(name: &str) -> ltl::Result<FacialExpression> {
    FacialExpression::ALL
        .iter()
        .copied()
        .find(|e| e.name() == name)
        .ok_or_else(|| lerr(format!("FacialExpression.{name}")))
}
fn lines_of(lines: &[&str]) -> d::Lines {
    d::Lines::new(lines.iter().map(|l| Some(d::text(l))).collect())
}
/// `Direction.get(rotation)`: a scenery's direction.
fn direction_of(rotation: i32) -> ltl::Direction {
    match rotation.rem_euclid(4) {
        0 => ltl::Direction::North,
        1 => ltl::Direction::East,
        2 => ltl::Direction::South,
        _ => ltl::Direction::West,
    }
}
fn cs_direction(d: ltl::Direction) -> crate::world::force_movement::Direction {
    use crate::world::force_movement::Direction as D;
    match d {
        ltl::Direction::NorthWest => D::NorthWest,
        ltl::Direction::North => D::North,
        ltl::Direction::NorthEast => D::NorthEast,
        ltl::Direction::West => D::West,
        ltl::Direction::East => D::East,
        ltl::Direction::SouthWest => D::SouthWest,
        ltl::Direction::South => D::South,
        ltl::Direction::SouthEast => D::SouthEast,
    }
}

/// [`ltl::World`] over the live world for one player, with the cutscene
/// being run (its members).
pub struct Lt<'a> {
    live: &'a mut Live,
    p: P,
    cutscene: Option<cutscene::Cutscene<Live>>,
}

impl<'a> Lt<'a> {
    fn new(live: &'a mut Live, p: P) -> Self {
        Self {
            live,
            p,
            cutscene: None,
        }
    }
    fn node(&self) -> d::NodeHandle {
        self.p.0.clone()
    }
    fn quest(&mut self, call: QuestCall) -> ltl::Result<i32> {
        let node = self.node();
        quest_value(self.live, &node, ltl::QUEST, call).map_err(derr)
    }
    fn sent<T>(&mut self, r: d::Result<T>) -> ltl::Result<()> {
        self.live.inner.drain(&self.p);
        r.map(|_| ()).map_err(derr)
    }
    fn cs(&self) -> ltl::Result<cutscene::Cutscene<Live>> {
        self.cutscene
            .clone()
            .ok_or_else(|| lerr("a Cutscene member outside LostTribeCutscene"))
    }
    fn cerr(e: act::Error) -> ltl::Error {
        match e {
            act::Error::Null => ltl::Error::Null,
            other => lerr(other),
        }
    }
    fn native_item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    /// An inventory operation with the player's inventory services.
    fn with_inventory<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> ltl::Result<T> {
        let p = self.p.clone();
        let canonical = self.live.inner.canonical(&p).player.clone();
        let mut target = canonical.inventory();
        let inner = &mut self.live.inner;
        let result = canonical.apply(
            &mut inner.state,
            &mut inner.frames,
            super::now_millis,
            |_, defs, ctx| f(&mut target, defs, ctx),
        );
        inner.drain(&p);
        result.map_err(lerr)
    }
    fn visualize(&mut self, anim: Animation, gfx: Option<Graphics>) -> ltl::Result<()> {
        let p = self.p.clone();
        let shown = self
            .live
            .entity_visualize(&p, Some(anim), gfx)
            .map_err(lerr);
        self.live.inner.drain(&p);
        shown
    }
    fn player_face_location(&mut self, at: ltl::Loc) -> ltl::Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .face_location(Some(location(at)))
            .map(drop)
            .map_err(lerr)
    }
}

impl ltl::World for Lt<'_> {
    type Npc = P;
    fn stage(&mut self) -> ltl::Result<i32> {
        self.quest(QuestCall::Stage)
    }
    fn set_stage(&mut self, stage: i32) -> ltl::Result<()> {
        self.quest(QuestCall::SetStage(stage)).map(drop)
    }
    fn finish(&mut self) -> ltl::Result<()> {
        self.quest(QuestCall::Finish).map(drop)
    }
    fn open_interface(&mut self, id: i32) -> ltl::Result<()> {
        // interfaceManager.open(Component(id)); the book's plugin `open` is
        // run here, right after (see the module's notes).
        let node = self.node();
        self.live.inner.lost_tribe.book_opened = None;
        let opened = self.live.api_open_interface(&node, id);
        self.sent(opened)?;
        if let Some(component) = self.live.inner.lost_tribe.book_opened.take() {
            let stage = ltl::book_open(self)?;
            component.write().close_event = Some(interfaces::CloseEvent::new(BookClose(stage)));
        }
        Ok(())
    }
    fn close_interface(&mut self, id: i32) -> ltl::Result<()> {
        // interfaceManager.close(Component(id)).
        let p = self.p.clone();
        let component = self.live.inner.registry.component(id);
        self.live
            .inner
            .close_component_of(&p, &component)
            .map(drop)
            .map_err(lerr)
    }
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> ltl::Result<()> {
        // packetDispatch.sendInterfaceConfig(iface, child, hide).
        let p = self.p.clone();
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = updates::interface_hidden(hidden, counter, iface.wrapping_shl(16) | child);
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn model_on_interface(
        &mut self,
        model: i32,
        iface: i32,
        child: i32,
        _zoom: i32,
    ) -> ltl::Result<()> {
        // packetDispatch.sendModelOnInterface: DisplayModel's MODEL packet
        // (the zoom is not written).
        let p = self.p.clone();
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = updates::interface_model(iface.wrapping_shl(16) | child, model, counter);
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn store_book(&mut self, item: i32) -> ltl::Result<bool> {
        let p = self.p.clone();
        self.live.store_book(&p, item).map_err(lerr)
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> ltl::Result<bool> {
        let item = self.native_item(id, amount);
        let player = &self.live.inner.canonical(&self.p).player;
        player.inventory().contains_item(Some(&item)).map_err(lerr)
    }
    fn bank_contains_item(&mut self, id: i32, amount: i32) -> ltl::Result<bool> {
        let item = self.native_item(id, amount);
        let player = &self.live.inner.canonical(&self.p).player;
        player
            .bank()
            .container()
            .contains_item(Some(&item))
            .map_err(lerr)
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> ltl::Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> ltl::Result<bool> {
        // inventory.add(item): add(item, true, -1).
        let item = self.native_item(id, amount);
        self.with_inventory(|c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> ltl::Result<bool> {
        // inventory.remove(item): remove(item, true).
        let item = self.native_item(id, amount);
        self.with_inventory(|c, defs, ctx| c.remove(Some(&item), None, true, defs, ctx))
    }
    fn ground_create(&mut self, id: i32, amount: i32) -> ltl::Result<()> {
        // GroundItemManager.create(item, player): at the player's location.
        let p = self.p.clone();
        let at = self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(lerr)?;
        let item = self.native_item(id, amount);
        self.live
            .ground_create(item, at, Some(p.0.clone()))
            .map(drop)
            .map_err(lerr)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> ltl::Result<()> {
        let node = self.node();
        let added = self.live.api_add_item_or_drop(&node, id, amount);
        self.sent(added)
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> ltl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines_of(lines)));
        self.sent(sent)
    }
    fn send_item_message(&mut self, item: i32, lines: &[&str]) -> ltl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_item_message_id(self.live, item, &lines_of(lines));
        self.sent(sent)
    }
    fn player_says(&mut self, expr: &str, lines: &[&str]) -> ltl::Result<()> {
        // sendDialogues(player, expression, lines...).
        let p = self.p.clone();
        let anim = FacialExpression::or_unset(Some(expression(expr)?));
        let interpreter = self.live.interpreter_of(&p);
        let entity = Entity::Player(p.0.clone());
        let sent = interpreter.send_dialogues_for(self.live, Some(&entity), anim, &lines_of(lines));
        self.sent(sent)
    }
    fn npc_says(&mut self, npc: i32, expr: &str, lines: &[&str]) -> ltl::Result<()> {
        // sendDialogues(npcId, expression, lines...).
        let p = self.p.clone();
        let anim = FacialExpression::or_unset(Some(expression(expr)?));
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogues(self.live, npc, anim, false, &lines_of(lines));
        self.sent(sent)
    }
    fn open_dialogue(&mut self, id: i32, npc: &P, arg: &str) -> ltl::Result<()> {
        // dialogueInterpreter.open(id, npc, arg).
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let args = [Arg::Npc(npc.clone()), Arg::Text(d::text(arg))];
        let opened = interpreter.open(self.live, id, &args);
        self.sent(opened)
    }
    fn message(&mut self, text: &str) -> ltl::Result<()> {
        let p = self.p.clone();
        self.live.inner.message(&p, text).map_err(lerr)
    }
    fn lock(&mut self) -> ltl::Result<()> {
        let p = self.p.clone();
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(lerr)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(lerr)
    }
    fn unlock(&mut self) -> ltl::Result<()> {
        let p = self.p.clone();
        let state = &mut self.live.inner.state;
        state.locks(&p.0).map_err(lerr)?.unlock();
        Ok(())
    }
    fn walk_reset(&mut self) -> ltl::Result<()> {
        let node = self.p.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(lerr)
    }
    fn add_path(&mut self, x: i32, y: i32, run: bool) -> ltl::Result<()> {
        // walkingQueue.addPath(x, y, runDisabled).
        let node = self.p.node();
        self.live
            .with_walk(|world| world.queue_add_run(node, x, y, run))
            .map_err(lerr)
    }
    fn animate(&mut self, animation: i32, graphics: Option<(i32, i32, i32)>) -> ltl::Result<()> {
        // animator.animate(Animation(id)[, Graphics(id, height, delay)]);
        // -1 is Animation.RESET (VERY_HIGH).
        let anim = if animation == -1 {
            Animation::with(-1, 0, Some(Priority::VeryHigh))
        } else {
            Animation::new(animation)
        };
        let gfx = graphics.map(|(id, height, delay)| Graphics::new(id, height, delay));
        self.visualize(anim, gfx)
    }
    fn animation_duration(&mut self, animation: i32) -> ltl::Result<i32> {
        Ok(Animation::new(animation).duration(&mut self.live.walk.animations))
    }
    fn animator_reset(&mut self) -> ltl::Result<()> {
        // animator.reset(): animate(RESET).
        self.visualize(Animation::with(-1, 0, Some(Priority::VeryHigh)), None)
    }
    fn set_attribute(&mut self, key: &str, value: ltl::Attr) -> ltl::Result<()> {
        let value = match value {
            ltl::Attr::Bool(b) => AttributeValue::Bool(b),
            ltl::Attr::Int(v) => AttributeValue::Int(v),
        };
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn get_attribute(&mut self, key: &str, fail: ltl::Attr) -> ltl::Result<Option<ltl::Attr>> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        Ok(Some(match attributes.get(key) {
            None => fail,
            Some(AttributeValue::Bool(b)) => ltl::Attr::Bool(b),
            Some(AttributeValue::Int(v)) => ltl::Attr::Int(v),
            Some(_) => return Ok(None),
        }))
    }
    fn remove_attribute(&mut self, key: &str) -> ltl::Result<()> {
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .remove(&key.replace("/save:", ""));
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> ltl::Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varbit(ctx, owner, id, value, save)
            })
            .map_err(lerr)
    }
    fn skill_level(&mut self, skill: i32) -> ltl::Result<i32> {
        let node = self.node();
        self.live.api_get_dyn_level(&node, skill).map_err(derr)
    }
    fn pickaxe(&mut self) -> ltl::Result<Option<ltl::Tool>> {
        let p = self.p.clone();
        let tool = self.live.usable_pickaxe(&p).map_err(lerr)?;
        Ok(tool.map(|t| ltl::Tool {
            id: t.id,
            animation: t.animation,
        }))
    }
    fn submit(&mut self, pulse: ltl::Pulse) -> ltl::Result<()> {
        // GameWorld.Pulser.submit(pulse): first run `delay` ticks on.
        let at = self.live.inner.ticks + pulse.delay();
        let p = self.p.clone();
        self.live.round.lost_tribe.pulses.push((p, pulse, at));
        Ok(())
    }
    fn teleport(&mut self, to: ltl::Loc) -> ltl::Result<()> {
        // `properties.teleportLocation = to`.
        let node = self.p.node();
        self.live.set_teleport_location_of(node, to).map_err(lerr)
    }
    fn random(&mut self, a: i32, b: i32) -> ltl::Result<i32> {
        // RandomFunction.random(a, b): min(a, b) + random(|b - a|).
        let n = b.wrapping_sub(a).wrapping_abs();
        let draw = if n == 0 {
            0
        } else {
            crate::world::combat_swing::Host::next_int(self.live, n).map_err(lerr)?
        };
        Ok(a.min(b).wrapping_add(draw))
    }
    fn manual_hit(&mut self, amount: i32) -> ltl::Result<()> {
        // impactHandler.manualHit(player, amount, NORMAL).
        let p = self.p.clone();
        crate::world::combat_pulse::impact::manual_hit(
            self.live,
            &p,
            Some(&p),
            amount,
            Some(crate::world::combat_pulse::HitsplatType::Normal),
        )
        .map_err(lerr)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn location(&mut self) -> ltl::Result<ltl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(lerr)?;
        Ok(at.ok_or(ltl::Error::Null)?.coordinates())
    }
    fn local_npcs(&mut self) -> ltl::Result<Vec<P>> {
        // RegionManager.getLocalNPCs(location): MapDistance.RENDERING (15).
        let at = ltl::World::location(self)?;
        let nodes = self
            .live
            .local(location(at), 15, crate::world::entity_regions::Select::Npcs)
            .map_err(lerr)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn npc_id(&mut self, npc: &P) -> ltl::Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|row| row.id)
            .ok_or(ltl::Error::Null)
    }
    fn npc_location(&mut self, npc: &P) -> ltl::Result<ltl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(npc.node())
            .map_err(lerr)?;
        Ok(at.ok_or(ltl::Error::Null)?.coordinates())
    }
    fn equipment(&mut self, slot: i32) -> ltl::Result<Option<i32>> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.equipment().get(slot).map(|i| i.read().id()))
    }
    fn lock_key(&mut self, key: &str, ticks: i32) -> ltl::Result<()> {
        // player.locks.lock(key, ticks).
        let p = self.p.clone();
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(lerr)?;
        locks
            .lock_custom(
                Some(key.encode_utf16().collect()),
                ticks,
                None,
                state,
                &mut action_locks::Clock,
            )
            .map(drop)
            .map_err(lerr)
    }
    fn run_toggled(&mut self) -> ltl::Result<bool> {
        let settings = self.live.inner.canonical(&self.p).player.settings();
        let toggled = settings.fields.read().run_toggled;
        Ok(toggled)
    }
    fn toggle_run(&mut self) -> ltl::Result<()> {
        let p = self.p.clone();
        let settings = self.live.inner.canonical(&p).player.settings();
        let mut ctx = super::inner::SettingsContext {
            inner: &mut self.live.inner,
            p: p.clone(),
        };
        settings.toggle_run(&mut ctx).map_err(lerr)?;
        self.live.inner.sync_walking(&p).map_err(lerr)
    }
    fn username(&mut self) -> ltl::Result<String> {
        self.live
            .inner
            .players
            .get(&self.p.node())
            .map(|slot| slot.name.clone())
            .ok_or(ltl::Error::Null)
    }
    fn face_location(&mut self, at: ltl::Loc) -> ltl::Result<()> {
        self.player_face_location(at)
    }

    fn cs_set_exit(&mut self, at: ltl::Loc) -> ltl::Result<()> {
        cutscene::set_exit(&self.cs()?, &location(at));
        Ok(())
    }
    fn cs_load_region(&mut self, region: i32) -> ltl::Result<()> {
        cutscene::load_region(self.live, &self.cs()?, region).map_err(Self::cerr)
    }
    fn cs_add_npc(
        &mut self,
        id: i32,
        x: i32,
        y: i32,
        direction: ltl::Direction,
    ) -> ltl::Result<()> {
        cutscene::add_npc(self.live, &self.cs()?, id, x, y, cs_direction(direction), 0)
            .map_err(Self::cerr)
    }
    fn cs_get_npc(&mut self, id: i32) -> ltl::Result<Option<P>> {
        Ok(cutscene::get_npc(&self.cs()?, id).map(P))
    }
    fn cs_fade_to_black(&mut self) -> ltl::Result<()> {
        cutscene::fade_to_black(self.live, &self.cs()?).map_err(Self::cerr)
    }
    fn cs_fade_from_black(&mut self) -> ltl::Result<()> {
        cutscene::fade_from_black(self.live, &self.cs()?).map_err(Self::cerr)
    }
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> ltl::Result<()> {
        cutscene::timed_update(self.live, &self.cs()?, ticks, new_stage).map_err(Self::cerr)
    }
    fn cs_teleport_player(&mut self, x: i32, y: i32) -> ltl::Result<()> {
        let node = self.node();
        cutscene::teleport(self.live, &self.cs()?, &node, x, y, 0).map_err(Self::cerr)
    }
    fn cs_move_player(&mut self, x: i32, y: i32) -> ltl::Result<()> {
        let node = self.node();
        cutscene::move_entity(self.live, &self.cs()?, &node, x, y).map_err(Self::cerr)
    }
    fn cs_move_npc(&mut self, npc: &P, x: i32, y: i32) -> ltl::Result<()> {
        cutscene::move_entity(self.live, &self.cs()?, &npc.0, x, y).map_err(Self::cerr)
    }
    fn cs_move_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> ltl::Result<()> {
        cutscene::move_camera(self.live, &self.cs()?, x, y, height, speed).map_err(Self::cerr)
    }
    fn cs_rotate_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> ltl::Result<()> {
        cutscene::rotate_camera(self.live, &self.cs()?, x, y, height, speed).map_err(Self::cerr)
    }
    fn cs_open_door(&mut self, x: i32, y: i32) -> ltl::Result<()> {
        // DoorActionHandler.handleDoor(player, getObject(x, y)).
        let object = cutscene::get_object(self.live, &self.cs()?, x, y, 0)
            .map_err(Self::cerr)?
            .ok_or(ltl::Error::Null)?;
        let node = self.p.node();
        let mut opener = Opener { live: self.live };
        doors::handle(&mut opener, node, &object).map_err(lerr)?;
        self.live.inner.drain(&self.p);
        Ok(())
    }
    fn cs_player_dialogue(&mut self, expr: &str, message: &str) -> ltl::Result<()> {
        let expr = expression(expr)?.name();
        cutscene::player_dialogue(self.live, &self.cs()?, expr, message, None).map_err(Self::cerr)
    }
    fn cs_dialogue(&mut self, npc: i32, expr: &str, message: &str) -> ltl::Result<()> {
        let expr = expression(expr)?.name();
        cutscene::npc_dialogue(self.live, &self.cs()?, npc, expr, message, None, false)
            .map_err(Self::cerr)
    }
    fn cs_animate_npc(&mut self, npc: &P, animation: i32) -> ltl::Result<()> {
        // ContentAPI animate(npc, animation).
        let done = self
            .live
            .api_animate(Actor::Npc(npc), Anim::new(animation), false);
        self.sent(done)
    }
    fn cs_face_npc(&mut self, npc: &P, at: ltl::Loc) -> ltl::Result<()> {
        // ContentAPI face(npc, location): faceLocation.
        self.live
            .npc_face_location(npc.node(), Some(location(at)))
            .map(drop)
            .map_err(lerr)
    }
    fn cs_face_player(&mut self, at: ltl::Loc) -> ltl::Result<()> {
        self.player_face_location(at)
    }
    fn cs_end(&mut self) -> ltl::Result<()> {
        cutscene::end(self.live, &self.cs()?, true, Some(END_ACTIONS)).map_err(Self::cerr)
    }
    fn cs_increment_stage(&mut self) -> ltl::Result<()> {
        cutscene::increment_stage(self.live, &self.cs()?).map_err(Self::cerr)
    }
    fn cs_update_stage(&mut self, stage: i32) -> ltl::Result<()> {
        cutscene::update_stage(self.live, &self.cs()?, stage).map_err(Self::cerr)
    }
}

/// LostTribeCutscene's end actions' lambda id.
const END_ACTIONS: u32 = 0;

/// `LostTribeCutscene` as the Kotlin Cutscene utility's content.
pub struct TltCutscene;
impl cutscene::Script<Live> for TltCutscene {
    fn setup(&self, host: &mut Live, c: &cutscene::Cutscene<Live>) -> act::Result<()> {
        run_cutscene(host, c, |w| ltl::cutscene_setup(w))
    }
    fn run_stage(
        &self,
        host: &mut Live,
        c: &cutscene::Cutscene<Live>,
        stage: i32,
    ) -> act::Result<()> {
        run_cutscene(host, c, |w| ltl::cutscene_stage(w, stage))
    }
    fn callback(&self, host: &mut Live, c: &cutscene::Cutscene<Live>, id: u32) -> act::Result<()> {
        if id != END_ACTIONS {
            return Err(act::Error::Binding(format!(
                "LostTribeCutscene lambda {id}"
            )));
        }
        run_cutscene(host, c, |w| ltl::cutscene_end_action(w))
    }
    fn class_name(&self) -> &str {
        CUTSCENE_CLASS
    }
}

fn run_cutscene(
    host: &mut Live,
    c: &cutscene::Cutscene<Live>,
    f: impl FnOnce(&mut Lt<'_>) -> ltl::Result<()>,
) -> act::Result<()> {
    let p = P(c.player().clone());
    let mut w = Lt::new(host, p.clone());
    w.cutscene = Some(c.clone());
    let result = f(&mut w);
    host.inner.drain(&p);
    result.map_err(|e| match e {
        ltl::Error::Null => act::Error::Null,
        other => act::Error::Binding(format!("LostTribeCutscene: {other:?}")),
    })
}

/// CaveZone as a MapZone of the live world: its `move` of a player.
pub struct CaveZone;
impl zones::Behavior<Live> for CaveZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn move_entity(
        &self,
        _: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        from: Option<&Location>,
        _: Option<&Location>,
    ) -> zones::Result<bool> {
        // `e is Player`: an NPC (or a player who has left) moves on.
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(true);
        }
        let Some(from) = from else {
            return Ok(true);
        };
        let p = P(entity.clone());
        let mut w = Lt::new(host, p.clone());
        let result = ltl::zone_move(&mut w, from.coordinates());
        host.inner.drain(&p);
        result.map_err(|e| zones::Error::Binding(format!("CaveZone: {e:?}")))
    }
}

impl Live {
    /// The quest's classes as the class scan names them:
    /// LostTribeOptionHandler, SigmundChestHandler, CaveRockHandler,
    /// PickaxeOnRubble, HistoryOfTheGoblinRace and CaveZone
    /// (scan.initializable), PickpocketSigmund (scan.contentInterfaces).
    pub fn install_lost_tribe(&mut self) -> std::result::Result<(), String> {
        let initializable = crate::startup::scan::section("scan.initializable");
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let scanned = |class: &str| initializable.contains(&class);
        for (kind, id, option) in ltl::registrations() {
            let key = format!("option:{option}");
            let class = match (kind, id) {
                ("scenery", ltl::CHEST) => Class::Chest,
                ("scenery", id) if ltl::ROCKS.iter().any(|(rock, _)| *rock == id) => Class::Rocks,
                _ => Class::Options,
            };
            match kind {
                "item" if scanned(ltl::OPTION_HANDLER_CLASS) => {
                    let handler = option_handler::Handler::new(class.class(), TltPlugin(class));
                    self.inner
                        .items
                        .for_id(id)
                        .write()
                        .handlers
                        .insert(key, Property::OptionHandler(handler));
                }
                "scenery" if scanned(class.class()) => {
                    let handler = option_handler::Handler::new(class.class(), TltPlugin(class));
                    let definition = self.walk.scene.definitions.for_id(id);
                    let handlers = definition.read().handlers.clone();
                    handlers
                        .write()
                        .insert(key, Property::OptionHandler(handler));
                }
                "npc" if scanned(ltl::OPTION_HANDLER_CLASS) => {
                    self.put_content_npc_handler(id, &key, ltl::OPTION_HANDLER_CLASS);
                }
                "use" if scanned(ltl::PICKAXE_CLASS) => {
                    // UseWithHandler(pickaxes...).addHandler(id, OBJECT_TYPE, this).
                    let handler = Shared::new(HandlerData {
                        name: "PickaxeOnRubble".into(),
                        allowed_nodes: Some(ltl::PICKAXES.to_vec()),
                        dynamic: false,
                        handler: RUBBLE_HANDLER,
                    });
                    self.item_actions
                        .use_handlers
                        .add_handler(id, OBJECT_TYPE, &handler);
                }
                "component" if scanned(ltl::BOOK_CLASS) => {
                    // ComponentDefinition.put(183, this).
                    self.inner.registry.for_id(id).write().plugin =
                        Some(ComponentPlugin::new(BookPlugin));
                }
                "listener" if interfaces.contains(&ltl::PICKPOCKET_CLASS) => {
                    let registry = self.item_actions.listeners.clone();
                    registry
                        .add_ids(
                            &super::global::RootCasing,
                            &[id],
                            listeners::Kind::Npc.ordinal(),
                            &[d::text(option)],
                            Function::new(FunctionKind::On, PICKPOCKET_LAMBDA, PickpocketLambda),
                        )
                        .map_err(|e| format!("{}: {e:?}", ltl::PICKPOCKET_CLASS))?;
                }
                "zone" if scanned(ltl::ZONE_CLASS) => {
                    // CaveZone.newInstance: ZoneBuilder.configure(this),
                    // whose configure() registers the borders.
                    let [a, b, c, d] = ltl::ZONE_BORDERS;
                    let zone = zones::Zone::new(Some(option), true, &[], CaveZone);
                    zone.register(self, &zones::Borders::new(a, b, c, d))
                        .map_err(|e| format!("{}: {e:?}", ltl::ZONE_CLASS))?;
                    zone.set_uid(zones::string_hash(option));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Runs a body over [`Lt`] for a player of this world.
    fn tlt<T>(
        &mut self,
        p: &P,
        what: &str,
        f: impl FnOnce(&mut Lt<'_>) -> ltl::Result<T>,
    ) -> std::result::Result<T, String> {
        let mut w = Lt::new(self, p.clone());
        let result = f(&mut w);
        self.inner.drain(p);
        result.map_err(|e| format!("{what}: {e:?}"))
    }

    /// LostTribeOptionHandler's `handle(player, item, option)`.
    pub fn tlt_item_option(
        &mut self,
        p: &P,
        id: i32,
        option: &str,
    ) -> std::result::Result<bool, String> {
        self.tlt(p, ltl::OPTION_HANDLER_CLASS, |w| {
            ltl::option(w, &ltl::Node::Item(id), option)
        })
    }

    /// The quest's scenery OptionHandlers' `handle(player, node, option)`.
    pub fn tlt_scenery(
        &mut self,
        class: Class,
        p: &P,
        object: &doors::Handle,
        option: &str,
    ) -> std::result::Result<bool, String> {
        let (id, at, rotation) = {
            let o = object.read();
            (o.id, o.location.coordinates(), o.rotation)
        };
        self.tlt(p, class.class(), |w| match class {
            Class::Options => ltl::option(
                w,
                &ltl::Node::Scenery(id, at, direction_of(rotation)),
                option,
            ),
            Class::Chest => ltl::chest(w),
            Class::Rocks => ltl::rock(w, id),
        })
    }

    /// CaveRockHandler's `getDestination(mover, node)`.
    pub fn tlt_rock_destination(object: &doors::Handle) -> Location {
        let o = object.read();
        location(ltl::rock_destination(
            o.location.coordinates(),
            direction_of(o.rotation),
        ))
    }

    /// LostTribeOptionHandler's `handle(player, npc, "follow")`.
    pub fn tlt_npc_option(
        &mut self,
        p: &P,
        npc: &P,
        option: &str,
    ) -> std::result::Result<bool, String> {
        self.tlt(p, ltl::OPTION_HANDLER_CLASS, |w| {
            ltl::option(w, &ltl::Node::Npc(npc.clone()), option)
        })
    }

    /// PickaxeOnRubble's `handle(event)`.
    pub fn tlt_rubble(&mut self, p: &P, used: i32) -> std::result::Result<bool, String> {
        self.tlt(p, ltl::PICKAXE_CLASS, |w| ltl::pickaxe_on_rubble(w, used))
    }

    /// PickpocketSigmund's `on` lambda.
    pub fn tlt_pickpocket(
        &mut self,
        player: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("PickpocketSigmund: a handler of a node that is not a player".into());
        };
        let p = P(player.clone());
        self.tlt(&p, ltl::PICKPOCKET_CLASS, |w| ltl::pickpocket(w))
    }

    /// HistoryOfTheGoblinRace's `handle(player, component, opcode, button,
    /// slot, itemId)`.
    pub fn tlt_book_button(&mut self, p: &P, button: i32) -> std::result::Result<bool, String> {
        self.tlt(p, ltl::BOOK_CLASS, |w| ltl::book_button(w, button))
    }

    /// `GoblinFollower.sendToMines(player)` (`to_mines`) or
    /// `sendToLumbridge(player)`: its pulse.
    pub fn goblin_follower(
        &mut self,
        p: &d::NodeHandle,
        to_mines: bool,
    ) -> std::result::Result<(), String> {
        let to = if to_mines { ltl::MINES } else { ltl::LUMBRIDGE };
        self.tlt(&P(p.clone()), "GoblinFollower", |w| {
            ltl::goblin_follower(w, to)
        })
    }

    /// `LostTribeCutscene(player).start()`.
    pub fn lost_tribe_cutscene_start(
        &mut self,
        p: &d::NodeHandle,
    ) -> std::result::Result<(), String> {
        let c = cutscene::new(self, p, Box::new(TltCutscene)).map_err(|e| format!("{e:?}"))?;
        cutscene::start(self, &c, true).map_err(|e| format!("LostTribeCutscene: {e:?}"))
    }

    /// The pulses due this tick, then what the interface and tab services
    /// left (the book's close events, Mistag's greetings).
    pub fn lost_tribe_pulses(&mut self) {
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.round.lost_tribe.pulses);
        let (due, later): (Vec<_>, Vec<_>) = pulses.into_iter().partition(|(_, _, at)| *at <= now);
        self.round.lost_tribe.pulses = later;
        for (p, mut pulse, _) in due {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let mut delay = pulse.delay();
            let result = self.tlt(&p, "a Lost Tribe pulse", |w| pulse.pulse(w, &mut delay));
            match result {
                Ok(true) => {}
                Ok(false) => self
                    .round
                    .lost_tribe
                    .pulses
                    .push((p, pulse, now + delay.max(1))),
                Err(e) => self.inner.log_line(e),
            }
        }
        self.lost_tribe_closes();
    }

    /// The book's close events and Mistag's greetings the interface and tab
    /// services left.
    pub fn lost_tribe_closes(&mut self) {
        for (p, stage) in std::mem::take(&mut self.inner.lost_tribe.book_closed) {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            if let Err(e) = self.tlt(&p, "HistoryOfTheGoblinRace's close event", |w| {
                ltl::book_close(w, stage).map(drop)
            }) {
                self.inner.log_line(e);
            }
        }
        for p in std::mem::take(&mut self.inner.lost_tribe.goblin_bows) {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            if let Err(e) = self.tlt(&p, "Emotes.GOBLIN_BOW.play", |w| ltl::mistag_greeting(w)) {
                self.inner.log_line(e);
            }
        }
    }
}
