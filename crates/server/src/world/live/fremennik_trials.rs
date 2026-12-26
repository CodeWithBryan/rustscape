//! The Fremennik Trials' listeners, NPCs and pulses in the live world
//! (world::content::rellekka::trials_listeners and ::seers_house,
//! docs/fremennik-trials.md): TFTInteractionListeners, SeersHouseListeners
//! and HunterTalismanListener in the InteractionListeners registry,
//! SeerLockInterfaceListener on interface 298, LonghallStageZone as a
//! MapZone, their dialogue files (CouncilWorkerFTDialogue, BullHeadDialogue,
//! UnicornHeadDialogue, DoorRiddleDialogue), the lyre concert's queued
//! script, KoscheiNPC and its KoscheiSession, Draugen, and the world pulses
//! (SpiritPulse, BranchFletchingPulse, TelePulse, KoscheiPulse,
//! KoscheiSpawnPulse, FightEndPulse, DraugenPulse and Manni's
//! DrinkingPulse).
//!
//! [`Ft`] answers the library's [`tl::World`] for one player. Its state is
//! [`FremennikTrialsWorld`]:
//!
//! - The pulses (all `GameWorld.Pulser` pulses of delay 1) run at the start
//!   of each tick after the one they were submitted in
//!   ([`Live::fremennik_trials_pulses`]). A pulse whose player has left the
//!   world is dropped: the JVM goes on running it over the closed session's
//!   Player object, which sends nothing and is never saved. KoscheiSpawnPulse
//!   and FightEndPulse never return true in the original; once past their
//!   last counter they do nothing, so they are dropped there.
//! - KoscheiNPC's fields and the KoscheiSession extension are kept by node.
//!   Its `handleTickActions` own part runs right before the kernel's NPC tick,
//!   which is its `super.handleTickActions()` (super::npcs), its `startDeath`
//!   in combat::death, its `sendImpact` in combat::host, and its
//!   `isAttackable` and `canSelectTarget` through [`KoscheiClass`]
//!   (combat::behaviour). Draugen's tick is the same, its `finalizeDeath` in
//!   super::subclasses after NPC's.
//! - `walkingQueue.queue.clear()` (KoscheiType.transform) is the walking
//!   queue's `reset()` here: the queue is emptied either way.
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::world::{
    action_locks,
    animation::{Animation, Graphics, Priority},
    content::{
        self, Actor, Anim, ApiContainer, ItemArg, Services,
        rellekka::{seers_house as sh, trials_listeners as tl},
    },
    dialogue::{self as d, Arg, FacialExpression, File, FileBody},
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    interface_listeners::Callback,
    zones,
};
use rs09_protocol::game::updates;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The binding's state.
#[derive(Default)]
pub struct FremennikTrialsWorld {
    /// The submitted pulses: their player, the pulse and the tick it runs at.
    pub pulses: Vec<(P, tl::Pulse<P>, i32)>,
    /// The KoscheiNPCs this world made, by node: their fields.
    pub koschei: HashMap<crate::world::player_walk::Node, tl::Koschei>,
    /// The session's player of each KoscheiNPC.
    pub koschei_player: HashMap<crate::world::player_walk::Node, P>,
    /// KoscheiSession, the player's extension: the player's KoscheiNPC.
    pub sessions: HashMap<crate::world::player_walk::Node, P>,
    /// The Draugens and their players.
    pub draugens: HashMap<crate::world::player_walk::Node, P>,
    /// Whether SeerLockInterfaceListener's listeners are registered.
    pub lock_installed: bool,
}

/// SeerLockInterfaceListener's onOpen(298) runs right after the binding's
/// openInterface returns (kept on the interface context, `Inner`).
#[derive(Default)]
pub struct SeerLockState {
    pub opening: bool,
    pub opened: bool,
}

/// A registered lambda (the registry's value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FtLambda(pub tl::Lambda);
impl crate::world::component_objects::NativeObject for FtLambda {}

/// SeerLockInterfaceListener's lambdas (the interface registry's values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeerLock(pub sh::IfaceLambda);
impl crate::world::component_objects::NativeObject for SeerLock {}

fn lerr(e: impl std::fmt::Debug) -> tl::Error {
    tl::Error::Binding(format!("{e:?}"))
}
fn derr(e: d::Error) -> tl::Error {
    match e {
        d::Error::Null => tl::Error::Null,
        other => lerr(other),
    }
}
fn location(at: tl::Loc) -> Location {
    Location::new(at[0], at[1], at[2])
}
/// A FacialExpression constant by name.
fn expression(name: &str) -> tl::Result<FacialExpression> {
    FacialExpression::ALL
        .iter()
        .copied()
        .find(|e| e.name() == name)
        .ok_or_else(|| lerr(format!("FacialExpression.{name}")))
}
fn lines_of(lines: &[&str]) -> d::Lines {
    d::Lines::new(lines.iter().map(|l| Some(d::text(l))).collect())
}
fn priority(name: &str) -> tl::Result<Priority> {
    Ok(match name {
        "LOW" => Priority::Low,
        "MID" => Priority::Mid,
        "HIGH" => Priority::High,
        "VERY_HIGH" => Priority::VeryHigh,
        other => return Err(lerr(format!("Animator.Priority.{other}"))),
    })
}

/// [`tl::World`] over the live world for one player, with the scene
/// objects the body was handed or looked up (by `[id, x, y, z]`).
pub struct Ft<'a> {
    live: &'a mut Live,
    p: P,
    objects: HashMap<tl::Scen, doors::Handle>,
}

impl<'a> Ft<'a> {
    fn new(live: &'a mut Live, p: P) -> Self {
        Self {
            live,
            p,
            objects: HashMap::new(),
        }
    }
    fn is_npc(&self, e: &P) -> bool {
        self.live.inner.npcs.rows.contains_key(&e.node())
    }
    /// Whether `e` is a player who has left the world (a Draugen's or a
    /// Koschei's player): the JVM acts on that closed session's Player
    /// object, which sends nothing and is never saved, so nothing is done
    /// for it here.
    fn gone(&self, e: &P) -> bool {
        !self.is_npc(e) && !self.live.inner.players.contains_key(&e.node())
    }
    fn actor<'b>(&self, e: &'b P) -> Actor<'b, P> {
        if self.is_npc(e) {
            Actor::Npc(e)
        } else {
            Actor::Player(&e.0)
        }
    }
    fn quest(
        &mut self,
        call: crate::world::content::lumbridge::rune_mysteries::QuestCall,
    ) -> tl::Result<i32> {
        if self.gone(&self.p) {
            return Err(lerr("the quest of a player who has left the world"));
        }
        crate::world::content::lumbridge::rune_mysteries::quest_value(
            self.live,
            &self.p.0,
            tl::QUEST,
            call,
        )
        .map_err(derr)
    }
    fn sent<T>(&mut self, r: d::Result<T>) -> tl::Result<()> {
        if !self.gone(&self.p) {
            self.live.inner.drain(&self.p);
        }
        r.map(|_| ()).map_err(derr)
    }
    /// The scene object of `[id, x, y, z]`: one the body holds, else the
    /// scene's at the tile (of that id).
    fn object(&mut self, s: tl::Scen) -> tl::Result<doors::Handle> {
        if let Some(o) = self.objects.get(&s) {
            return Ok(o.clone());
        }
        let walk = &mut self.live.walk;
        let found = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(s[1], s[2], s[3]), -1, -1)
            .map_err(lerr)?;
        found
            .filter(|o| o.read().id == s[0])
            .ok_or_else(|| lerr(format!("no scenery {s:?} in the scene")))
    }
    fn hold(&mut self, o: &doors::Handle) -> tl::Scen {
        let (id, [x, y, z]) = {
            let r = o.read();
            (r.id, r.location.coordinates())
        };
        self.objects.insert([id, x, y, z], o.clone());
        [id, x, y, z]
    }
    fn native_item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    fn container(&self, c: tl::Cont) -> crate::inventory::container::Container {
        let player = &self.live.inner.canonical(&self.p).player;
        match c {
            tl::Cont::Inventory => player.inventory(),
            tl::Cont::Equipment => player.equipment(),
        }
    }
    /// A container operation with the player's inventory services.
    fn with_container<T>(
        &mut self,
        c: tl::Cont,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> tl::Result<T> {
        let mut target = self.container(c);
        let p = self.p.clone();
        let canonical = self.live.inner.canonical(&p).player.clone();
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
    fn face_entity_of(&mut self, e: &P, target: Option<&P>) -> tl::Result<()> {
        if self.gone(e) || target.is_some_and(|t| self.gone(t)) {
            return Ok(());
        }
        if self.is_npc(e) {
            let target = target.map(|t| self.live.face_target(t));
            self.live
                .npc_face(e.node(), target)
                .map(|_| ())
                .map_err(lerr)
        } else {
            self.live.face_entity(e, target).map_err(lerr)
        }
    }
    fn visualize(&mut self, e: &P, anim: Animation, gfx: Option<Graphics>) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        let shown = self.live.entity_visualize(e, Some(anim), gfx).map_err(lerr);
        if !self.is_npc(e) {
            self.live.inner.drain(e);
        }
        shown
    }
    fn world(&mut self) -> &mut FremennikTrialsWorld {
        &mut self.live.round.fremennik_trials
    }
    /// Forgets an NPC of this binding (its `clear()`).
    fn forget(&mut self, n: &P) {
        let node = n.node();
        let w = self.world();
        w.koschei.remove(&node);
        w.koschei_player.remove(&node);
        w.draugens.remove(&node);
        // A session (its player's extension) holding this KoscheiNPC: its
        // player has left (koschei_tick clears it then), so it goes too.
        w.sessions.retain(|_, koschei| koschei.node() != node);
    }
}

/// The classes' registrations over the live registries.
struct Registrar<'a>(&'a mut Live);
impl tl::Listen for Registrar<'_> {
    fn listen(&mut self, _: &'static str, r: tl::Registration) -> tl::Result<()> {
        use tl::{Registration as R, Type};
        let kind = |t: Type| match t {
            Type::Npc => listeners::Kind::Npc,
            Type::Scenery => listeners::Kind::Scenery,
            Type::Item => listeners::Kind::Item,
        };
        let casing = super::global::RootCasing;
        let registry = self.0.item_actions.listeners.clone();
        let options = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        // The registry's duplicate checks throw IllegalStateException.
        let rerr = |e: listeners::Error| match e {
            listeners::Error::State(m) => tl::Error::IllegalState(String::from_utf16_lossy(&m)),
            other => lerr(other),
        };
        match r {
            R::On {
                ids,
                ty,
                options: o,
                lambda,
            } => registry
                .add_ids(
                    &casing,
                    &ids,
                    kind(ty).ordinal(),
                    &options(o),
                    Function::new(FunctionKind::On, lambda.label(), FtLambda(lambda)),
                )
                .map_err(rerr),
            R::UseWith {
                ty,
                used,
                with,
                lambda,
            } => {
                for id in used {
                    registry
                        .add_use_ids(
                            kind(ty).ordinal(),
                            id,
                            &with,
                            Function::new(FunctionKind::UseWith, lambda.label(), FtLambda(lambda)),
                        )
                        .map_err(rerr)?;
                }
                Ok(())
            }
        }
    }
}
impl sh::ListenIface for Registrar<'_> {
    fn listen_iface(
        &mut self,
        _: &'static str,
        iface: i32,
        lambda: sh::IfaceLambda,
    ) -> tl::Result<()> {
        let listeners = &self.0.listeners;
        match lambda {
            sh::IfaceLambda::Open => listeners.add_open(iface, Callback::open(SeerLock(lambda))),
            sh::IfaceLambda::Close => listeners.add_close(iface, Callback::open(SeerLock(lambda))),
            sh::IfaceLambda::Button => {
                listeners.add(iface, None, Callback::button(SeerLock(lambda)))
            }
        }
        .map_err(lerr)
    }
}

impl tl::Listen for Ft<'_> {
    fn listen(&mut self, class: &'static str, r: tl::Registration) -> tl::Result<()> {
        tl::Listen::listen(&mut Registrar(self.live), class, r)
    }
}

impl tl::World for Ft<'_> {
    type E = P;
    fn player(&self) -> P {
        self.p.clone()
    }
    fn is_player(&self, e: &P) -> bool {
        !self.is_npc(e)
    }
    fn location(&mut self, e: &P) -> tl::Result<tl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(e.node())
            .map_err(lerr)?;
        Ok(at.ok_or(tl::Error::Null)?.coordinates())
    }
    fn npc_id(&mut self, e: &P) -> tl::Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&e.node())
            .map(|row| row.id)
            .ok_or(tl::Error::Null)
    }
    fn is_active(&mut self, e: &P) -> tl::Result<bool> {
        Ok(self.live.inner.node_active(e.node()))
    }

    fn message(&mut self, text: &str) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        self.live.inner.message(&p, text).map_err(lerr)
    }
    fn send_dialogue(&mut self, text: &str) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let sent = self.live.content_send_dialogue(&p, text);
        self.sent(sent)
    }
    fn send_npc_dialogue(
        &mut self,
        npc: i32,
        text: &str,
        expr: &str,
        hide: bool,
    ) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let sent = self
            .live
            .content_send_npc_dialogue(&p, npc, expression(expr)?, hide, text);
        self.sent(sent)
    }
    fn dialogue_lines(&mut self, lines: &[&str]) -> tl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines_of(lines)));
        self.sent(sent)
    }
    fn npc_dialogue(
        &mut self,
        npc: i32,
        expr: Option<&str>,
        hide: bool,
        lines: &[&str],
    ) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let anim = FacialExpression::or_unset(expr.map(expression).transpose()?);
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogues(self.live, npc, anim, hide, &lines_of(lines));
        self.sent(sent)
    }
    fn entity_dialogue(
        &mut self,
        e: Option<&P>,
        expr: Option<&str>,
        lines: &[&str],
    ) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let entity = e.map(|e| {
            if self.is_npc(e) {
                d::Entity::Npc(e.clone())
            } else {
                d::Entity::Player(e.0.clone())
            }
        });
        let anim = FacialExpression::or_unset(expr.map(expression).transpose()?);
        let interpreter = self.live.interpreter_of(&p);
        let sent =
            interpreter.send_dialogues_for(self.live, entity.as_ref(), anim, &lines_of(lines));
        self.sent(sent)
    }
    fn options(&mut self, title: &str, options: &[&str]) -> tl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_options(self.live, Some(d::text(title)), &lines_of(options));
        self.sent(sent)
    }
    fn add_action(&mut self, action: tl::Action) -> tl::Result<()> {
        let action: d::Action<Live> = Arc::new(FtAction(action));
        self.live.interpreter_of(&self.p).add_action(Some(action));
        Ok(())
    }
    fn close_dialogue(&mut self) -> tl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live);
        self.sent(closed)
    }
    fn open_id(&mut self, key: i32, args: &[tl::Arg<P>]) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let args = dialogue_args(args);
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, key, &args);
        self.sent(opened)
    }
    fn open_file(&mut self, file: tl::FileKind, args: &[tl::Arg<P>]) -> tl::Result<()> {
        // player.dialogueInterpreter.open(file, args...).
        let p = self.p.clone();
        let args = dialogue_args(args);
        let file = File::new(FtFile(Mutex::new(file)));
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open_file(self.live, Some(&file), &args);
        self.sent(opened)
    }
    fn open_interface(&mut self, id: i32) -> tl::Result<()> {
        // openInterface(player, id): SeerLockInterfaceListener's onOpen(298)
        // runs right after the open returns.
        let node = self.p.0.clone();
        let outer = self.live.inner.seer_lock.opening;
        self.live.inner.seer_lock.opening = true;
        let opened = self.live.api_open_interface(&node, id);
        self.live.inner.seer_lock.opening = outer;
        self.sent(opened)?;
        if std::mem::take(&mut self.live.inner.seer_lock.opened) {
            sh::lock_open(self)?;
        }
        Ok(())
    }
    fn close_interface(&mut self) -> tl::Result<()> {
        // player.interfaceManager.close().
        let p = self.p.clone();
        let closed = crate::world::activities::Host::close_interfaces(self.live, &p.0).map(drop);
        self.live.inner.drain(&p);
        closed.map_err(lerr)
    }
    fn varc(&mut self, index: i32, value: i32) -> tl::Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varc(ctx, Some(owner), index, value)
            })
            .map_err(lerr)
    }
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        len: i32,
    ) -> tl::Result<()> {
        // packetDispatch.sendIfaceSettings: the interface events packet.
        let p = self.p.clone();
        let manager = self.live.inner.canonical(&p).player.manager();
        let frame = updates::interface_events(
            iface.wrapping_shl(16) | child,
            offset,
            len,
            hash,
            manager.packet_count(1),
        );
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }

    fn get_attribute(&mut self, e: &P, key: &str) -> tl::Result<Option<tl::Attr>> {
        if self.gone(e) {
            return Ok(None);
        }
        if self.is_npc(e) {
            return Ok(match self.live.inner.attribute(e.node(), key) {
                None => None,
                Some(super::combat::Attr::Bool(b)) => Some(tl::Attr::Bool(b)),
                Some(super::combat::Attr::Int(v)) => Some(tl::Attr::Int(v)),
                Some(_) => return Err(tl::Error::ClassCast),
            });
        }
        let attributes = self.live.inner.canonical(e).player.attributes();
        Ok(match attributes.get(key) {
            None => None,
            Some(AttributeValue::Bool(b)) => Some(tl::Attr::Bool(b)),
            Some(AttributeValue::Int(v)) => Some(tl::Attr::Int(v)),
            Some(AttributeValue::Text(t)) => Some(tl::Attr::Text(t.clone())),
            Some(_) => return Err(tl::Error::ClassCast),
        })
    }
    fn set_attribute(&mut self, e: &P, key: &str, value: tl::Attr) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        if self.is_npc(e) {
            let value = match value {
                tl::Attr::Bool(b) => super::combat::Attr::Bool(b),
                tl::Attr::Int(v) => super::combat::Attr::Int(v),
                tl::Attr::Text(_) => return Err(lerr("a text attribute of an NPC")),
            };
            self.live.inner.set_attribute(e.node(), key, value);
            return Ok(());
        }
        let value = match value {
            tl::Attr::Bool(b) => AttributeValue::Bool(b),
            tl::Attr::Int(v) => AttributeValue::Int(v),
            tl::Attr::Text(t) => AttributeValue::Text(t),
        };
        self.live
            .inner
            .canonical(e)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn remove_attribute(&mut self, e: &P, key: &str) -> tl::Result<()> {
        // removeAttribute: the key without "/save:".
        let key = key.replace("/save:", "");
        if self.gone(e) {
            return Ok(());
        }
        if self.is_npc(e) {
            self.live.inner.remove_attribute(e.node(), &key);
            return Ok(());
        }
        self.live
            .inner
            .canonical(e)
            .player
            .attributes()
            .remove(&key);
        Ok(())
    }
    fn increment_attribute(&mut self, e: &P, key: &str, amount: i32) -> tl::Result<()> {
        // Entity.incrementAttribute: `setAttribute(key, getAttribute(key,
        // 0) + amount)`.
        let now = tl::attr_int(self, e, key, 0)?;
        tl::World::set_attribute(self, e, key, tl::Attr::Int(now.wrapping_add(amount)))
    }

    fn amount(&mut self, c: tl::Cont, id: i32) -> tl::Result<i32> {
        let node = self.p.0.clone();
        match c {
            tl::Cont::Inventory => self.live.api_amount_in_inventory(&node, id),
            tl::Cont::Equipment => self.live.api_amount_in_equipment(&node, id),
        }
        .map_err(derr)
    }
    fn stacks(&mut self, c: tl::Cont) -> tl::Result<Vec<(i32, i32)>> {
        let items = self.container(c).items();
        let items = items.read();
        Ok(items
            .iter()
            .flatten()
            .map(|i| {
                let i = i.read();
                (i.id(), i.amount())
            })
            .collect())
    }
    fn remove(&mut self, c: tl::Cont, id: i32, amount: i32) -> tl::Result<bool> {
        if c == tl::Cont::Inventory {
            let node = self.p.0.clone();
            let item = self.native_item(id, amount);
            let removed =
                self.live
                    .api_remove_item(&node, ItemArg::Item(&item), ApiContainer::Inventory);
            self.live.inner.drain(&self.p);
            return removed.map_err(derr);
        }
        let item = self.native_item(id, amount);
        self.with_container(c, |cont, defs, ctx| {
            cont.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn add(&mut self, c: tl::Cont, id: i32, amount: i32) -> tl::Result<bool> {
        let item = self.native_item(id, amount);
        self.with_container(c, |cont, defs, ctx| {
            cont.add(Some(&item), true, -1, defs, ctx)
        })
    }
    fn clear_container(&mut self, c: tl::Cont) -> tl::Result<()> {
        self.with_container(c, |cont, defs, ctx| cont.clear(true, defs, ctx))
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> tl::Result<()> {
        let node = self.p.0.clone();
        let added = self.live.api_add_item_or_drop(&node, id, amount);
        self.sent(added)
    }
    fn item_def(&mut self, id: i32) -> tl::Result<(String, i32, i32)> {
        use crate::definitions::property::Property;
        let definition = self.live.inner.items.for_id(id);
        let d = definition.read();
        let int = |key: &str| match d.handlers.get(key) {
            Some(Property::Int(v)) => *v,
            _ => -1,
        };
        Ok((
            d.name.clone().unwrap_or_else(|| "null".into()),
            int("equipment_slot"),
            int("weapon_interface"),
        ))
    }

    fn lock(&mut self, e: &P) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        let state = &mut self.live.inner.state;
        let locks = state.locks(&e.0).map_err(lerr)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(lerr)
    }
    fn unlock(&mut self, e: &P) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        let state = &mut self.live.inner.state;
        state.locks(&e.0).map_err(lerr)?.unlock();
        Ok(())
    }
    fn face(&mut self, e: &P, target: Option<&P>) -> tl::Result<()> {
        self.face_entity_of(e, target)
    }
    fn animate(&mut self, e: &P, anim: i32, prio: &str) -> tl::Result<()> {
        let anim = Animation::with(anim, 0, Some(priority(prio)?));
        self.visualize(e, anim, None)
    }
    fn animate_graphics(&mut self, e: &P, anim: i32, prio: &str, gfx: i32) -> tl::Result<()> {
        let anim = Animation::with(anim, 0, Some(priority(prio)?));
        self.visualize(e, anim, Some(Graphics::new(gfx, 0, 0)))
    }
    fn api_animate(&mut self, e: &P, anim: i32, forced: bool) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        let actor = self.actor(e);
        let done = self.live.api_animate(actor, Anim::new(anim), forced);
        self.sent(done)
    }
    fn chat(&mut self, e: &P, text: &str) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        let actor = self.actor(e);
        let sent = self.live.api_send_chat(actor, text, -1);
        self.sent(sent)
    }
    fn teleport(&mut self, e: &P, to: tl::Loc) -> tl::Result<()> {
        tl::World::teleport_location(self, e, to)
    }
    fn teleport_location(&mut self, e: &P, to: tl::Loc) -> tl::Result<()> {
        // Entity.teleport(location) and `properties.teleportLocation = to`.
        if self.gone(e) {
            return Ok(());
        }
        self.live
            .set_teleport_location_of(e.node(), to)
            .map_err(lerr)
    }
    fn attack(&mut self, e: &P, target: &P) -> tl::Result<()> {
        tl::World::combat_attack(self, e, target)
    }
    fn move_step(&mut self, e: &P) -> tl::Result<()> {
        // Entity.moveStep: west, south, east, north.
        let node = e.node();
        let [x, y, z] = tl::World::location(self, e)?;
        self.live
            .with_walk(|world| {
                for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    let to = Location::new(x + dx, y + dy, z);
                    let path = world.find_path(node, to, crate::world::movement::DUMB, false)?;
                    if path.successful {
                        return world.walk_path(node, path);
                    }
                }
                Ok(())
            })
            .map_err(lerr)
    }
    fn npc_init(&mut self, e: &P) -> tl::Result<()> {
        self.live.npc_init_base(e.node()).map_err(lerr)
    }
    fn clear(&mut self, e: &P) -> tl::Result<()> {
        self.forget(e);
        self.live.npc_clear(&e.0).map_err(lerr)
    }
    fn set_walks(&mut self, e: &P, walks: bool) -> tl::Result<()> {
        let row = self.live.inner.npcs.rows.get(&e.node());
        row.ok_or(tl::Error::Null)?.brain.fields.write().walks = walks;
        Ok(())
    }
    fn set_respawn(&mut self, e: &P, respawn: bool) -> tl::Result<()> {
        // isRespawn = false: the start-up's no-respawn attribute.
        if !respawn {
            self.live.inner.set_attribute(
                e.node(),
                "npc:no-respawn",
                super::combat::Attr::Bool(true),
            );
        } else {
            self.live.inner.remove_attribute(e.node(), "npc:no-respawn");
        }
        Ok(())
    }
    fn set_never_walks(&mut self, e: &P, never: bool) -> tl::Result<()> {
        let row = self.live.inner.npcs.rows.get(&e.node());
        row.ok_or(tl::Error::Null)?.brain.fields.write().never_walks = never;
        Ok(())
    }
    fn npc_tick(&mut self, _: &P) -> tl::Result<()> {
        // NPC.handleTickActions: the kernel's NPC tick right after this
        // part (super::npcs).
        Ok(())
    }
    fn transform(&mut self, e: &P, id: i32) -> tl::Result<()> {
        self.live.npc_transform(e.node(), id).map_err(lerr)
    }
    fn open_shop(&mut self, e: &P) -> tl::Result<()> {
        let p = self.p.clone();
        let opened = self.live.npc_open_shop(e, &p).map(drop).map_err(lerr);
        self.live.inner.drain(&p);
        opened
    }
    fn combat_attack(&mut self, e: &P, victim: &P) -> tl::Result<()> {
        if self.gone(victim) || self.gone(e) {
            return Ok(());
        }
        self.live.combat_attack(e, victim).map_err(lerr)
    }
    fn combat_stop(&mut self, e: &P) -> tl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        self.live.combat_stop_of(e.node()).map_err(lerr)
    }
    fn is_attacking(&mut self, e: &P) -> tl::Result<bool> {
        Ok(self.live.inner.combat_is_attacking(e.node()))
    }
    fn walk_clear(&mut self, e: &P) -> tl::Result<()> {
        let node = e.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(lerr)
    }
    fn full_restore(&mut self) -> tl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        crate::world::combat_pulse::Host::full_restore(self.live, &p).map_err(lerr)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn lifepoints(&mut self) -> tl::Result<i32> {
        let p = self.p.clone();
        crate::world::combat_swing::Host::lifepoints(self.live, &p).map_err(lerr)
    }
    fn prayer_points(&mut self) -> tl::Result<f64> {
        let p = self.p.clone();
        crate::world::combat_pulse::Host::prayer_points(self.live, &p).map_err(lerr)
    }
    fn decrement_prayer(&mut self, amount: f64) -> tl::Result<()> {
        let p = self.p.clone();
        crate::world::combat_pulse::Host::decrement_prayer_points(self.live, &p, amount)
            .map_err(lerr)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn npc_new(&mut self, id: i32, at: Option<tl::Loc>) -> tl::Result<P> {
        match at {
            // `NPC(id)`: a dialogue's speaker, never spawned.
            None => crate::world::dialogue_dsl::Host::new_npc(self.live, id).map_err(lerr),
            // `NPC(id, location)` (or a subclass's): spawned by its init(),
            // reclaimed once cleared.
            Some(at) => {
                let npc = self
                    .live
                    .npc_new_transient(id, Some(location(at)), None)
                    .map(P)
                    .map_err(lerr)?;
                // `Draugen(player)` is the only `NPC(1279, location)` the
                // classes make: kept with its player for its tick and
                // finalizeDeath.
                if id == tl::DRAUGEN {
                    let p = self.p.clone();
                    self.world().draugens.insert(npc.node(), p);
                }
                Ok(npc)
            }
        }
    }
    fn koschei(&mut self, e: &P) -> tl::Result<&mut tl::Koschei> {
        self.live
            .round
            .fremennik_trials
            .koschei
            .get_mut(&e.node())
            .ok_or_else(|| lerr("a KoscheiNPC this world did not make"))
    }
    fn set_koschei(&mut self, e: &P, k: tl::Koschei) -> tl::Result<()> {
        let p = self.p.clone();
        let w = self.world();
        if k.session {
            w.koschei_player.insert(e.node(), p);
        }
        w.koschei.insert(e.node(), k);
        Ok(())
    }
    fn base_start_death(&mut self, e: &P, killer: &P) -> tl::Result<()> {
        super::combat::death::start_death_base(self.live, e, Some(killer)).map_err(lerr)
    }
    fn base_finalize_death(&mut self, e: &P, killer: &P) -> tl::Result<()> {
        crate::world::npc_death::npc_finalize_death(self.live, &e.0, &killer.0).map_err(lerr)
    }
    fn base_send_impact(&mut self, e: &P) -> tl::Result<()> {
        crate::world::npc_behaviour::combat::send_impact(self.live, e).map_err(lerr)
    }

    fn session(&mut self) -> tl::Result<Option<P>> {
        let node = self.p.node();
        Ok(self.world().sessions.get(&node).cloned())
    }
    fn add_session(&mut self, koschei: &P) -> tl::Result<()> {
        let node = self.p.node();
        self.world().sessions.insert(node, koschei.clone());
        Ok(())
    }
    fn remove_session(&mut self) -> tl::Result<()> {
        let node = self.p.node();
        self.world().sessions.remove(&node);
        Ok(())
    }

    fn submit_pulse(&mut self, pulse: tl::Pulse<P>) -> tl::Result<()> {
        // GameWorld.Pulser.submit(pulse): a pulse of delay 1, first run on
        // the next tick.
        let at = self.live.inner.ticks + 1;
        let p = self.p.clone();
        self.world().pulses.push((p, pulse, at));
        Ok(())
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &str,
        persist: bool,
        script: tl::Concert,
    ) -> tl::Result<()> {
        use crate::scripts::Strength;
        let strength = match strength {
            "SOFT" => Strength::Soft,
            "WEAK" => Strength::Weak,
            "STRONG" => Strength::Strong,
            _ => Strength::Normal,
        };
        let body = super::scripts::Queued::FremennikTrials(Box::new(QueuedConcert {
            concert: script,
            player: self.p.clone(),
        }));
        let function = Function::new(FunctionKind::Void, CONCERT_LABEL, body);
        let p = self.p.clone();
        self.live
            .script_call(
                &p,
                super::scripts::ScriptCall::Queue(function, delay, strength, persist),
            )
            .map(|_| ())
            .map_err(lerr)
    }
    fn delay_script(&mut self, ticks: i32) -> tl::Result<bool> {
        let p = self.p.clone();
        self.live
            .script_call(&p, super::scripts::ScriptCall::Delay(ticks))
            .map_err(lerr)
    }
    fn stop_executing(&mut self) -> tl::Result<bool> {
        let p = self.p.clone();
        self.live
            .script_call(&p, super::scripts::ScriptCall::Stop)
            .map_err(lerr)
    }

    fn climb(&mut self, anim: i32, to: tl::Loc) -> tl::Result<()> {
        // ClimbActionHandler.climb(player, Animation(anim), destination).
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::global::GHost { live: self.live },
            &super::global::GNode::Entity(p.clone()),
            Some(anim),
            to,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map_err(lerr)
    }
    fn autowalk_door(&mut self, door: tl::Scen) -> tl::Result<bool> {
        let object = self.object(door)?;
        let p = self.p.clone();
        let walked =
            content::listener::ListenerHost::handle_autowalk_door(self.live, &p.0, Some(&object));
        self.live.inner.drain(&p);
        walked.map_err(derr)
    }
    fn replace_scenery(&mut self, s: tl::Scen, with: i32) -> tl::Result<()> {
        // replaceScenery(scenery, with, -1).
        let object = self.object(s)?;
        content::listener::ListenerHost::replace_scenery(self.live, &object, with, -1, None)
            .map_err(derr)
    }
    fn get_scenery(&mut self, at: tl::Loc) -> tl::Result<Option<tl::Scen>> {
        let walk = &mut self.live.walk;
        let found = walk
            .scene
            .context(&mut walk.maps)
            .object(location(at), -1, -1)
            .map_err(lerr)?;
        Ok(found.map(|o| self.hold(&o)))
    }
    fn region_objects_shuffled(&mut self, z: i32) -> tl::Result<Vec<tl::Scen>> {
        // `player.location.region.assembleObjectList(z)`, then
        // `shuffle()` (java.util.Collections.shuffle over an unseeded
        // Random: this world's Math.random draws, swapped from the end).
        let p = self.p.clone();
        let at = tl::World::location(self, &p)?;
        let region = self.live.walk.scene.region(tl::region_id(at));
        let plane = usize::try_from(z).map_err(|_| tl::Error::Index)?;
        let mut list =
            crate::world::dynamic_region::assemble_object_list(&region, plane).map_err(lerr)?;
        for k in (1..list.len()).rev() {
            let j = (self.live.inner.generators.math_random() * (k + 1) as f64) as usize;
            list.swap(k, j.min(k));
        }
        Ok(list.iter().map(|o| self.hold(o)).collect())
    }
    fn local_npcs(&mut self, at: tl::Loc) -> tl::Result<Vec<P>> {
        // RegionManager.getLocalNPCs(location): MapDistance.RENDERING (15).
        let nodes = self
            .live
            .local(location(at), 15, crate::world::entity_regions::Select::Npcs)
            .map_err(lerr)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn find_npc(&mut self, id: i32) -> tl::Result<Option<P>> {
        // Repository.findNPC(id): the first NPC of the repository with it.
        let node = self
            .live
            .inner
            .npcs
            .rows
            .iter()
            .find(|(_, row)| row.id == id && row.active)
            .map(|(node, _)| *node);
        match node {
            None => Ok(None),
            Some(node) => self
                .live
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(lerr),
        }
    }

    fn quest_complete(&mut self) -> tl::Result<bool> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        Ok(self.quest(QuestCall::ApiIsComplete)? != 0)
    }
    fn quest_stage(&mut self) -> tl::Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        self.quest(QuestCall::ApiStage)
    }
    fn quest_points(&mut self) -> tl::Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::QuestCall;
        self.quest(QuestCall::RepositoryPoints)
    }
    fn mastered_skills(&mut self) -> tl::Result<i32> {
        let node = self.p.0.clone();
        crate::world::content::lumbridge::tutors::Host::mastered_skills(self.live, &node)
            .map_err(derr)
    }
    fn mastered_skill_names(&mut self) -> tl::Result<Vec<String>> {
        // getMasteredSkillNames: the skills at static 99, when any is.
        let mut out = Vec::new();
        if tl::World::mastered_skills(self)? > 0 {
            for (id, name) in crate::world::content_api::services::SKILL_NAME
                .iter()
                .enumerate()
            {
                if tl::World::static_level(self, id as i32)? >= 99 {
                    out.push((*name).to_string());
                }
            }
        }
        Ok(out)
    }
    fn diary_task(&mut self, diary: &str, level: i32, task: i32) -> tl::Result<bool> {
        let kind = match diary {
            "VARROCK" => 1,
            other => return Err(lerr(format!("DiaryType.{other}"))),
        };
        let p = self.p.clone();
        super::subclasses::with_diaries(self.live, &p, |h, owner| {
            crate::world::player_managers::diary::has_completed_task(
                h,
                owner,
                Some(kind),
                level,
                task,
            )
        })
        .map_err(lerr)
    }
    fn level(&mut self, skill: i32) -> tl::Result<i32> {
        let node = self.p.0.clone();
        self.live.api_get_dyn_level(&node, skill).map_err(derr)
    }
    fn static_level(&mut self, skill: i32) -> tl::Result<i32> {
        let node = self.p.0.clone();
        self.live.api_get_stat_level(&node, skill).map_err(derr)
    }
    fn tele_blocked(&mut self) -> tl::Result<bool> {
        let p = self.p.clone();
        crate::world::zones::is_tele_blocked(self.live, &p.0).map_err(lerr)
    }
    fn username(&mut self) -> tl::Result<Option<String>> {
        Ok(self
            .live
            .inner
            .players
            .get(&self.p.node())
            .map(|slot| slot.name.clone()))
    }
    fn is_male(&mut self) -> tl::Result<bool> {
        Ok(self
            .live
            .inner
            .canonical(&self.p)
            .player
            .appearance()
            .is_male())
    }
    fn music(&mut self, id: i32) -> tl::Result<()> {
        // player.musicPlayer.play(MusicEntry.forId(id)).
        let p = self.p.clone();
        super::tabs::Tabs::new(&mut self.live.inner, p.clone())
            .music(|tabs, m| m.play(tabs, id))
            .map_err(lerr)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> tl::Result<()> {
        // playAudio(player, id, delay, loops).
        let p = self.p.clone();
        self.live
            .inner
            .queue_native(&p, updates::synth_sound(id, loops, delay));
        Ok(())
    }
    fn kotlin_random(&mut self, from: i32, until: i32) -> tl::Result<i32> {
        crate::world::content::rellekka::chieftan_brundt::Host::ft_kotlin_random(
            self.live, from, until,
        )
        .map_err(derr)
    }
    fn zone_register(&mut self, _: &str, _: bool, _: [i32; 5]) -> tl::Result<()> {
        Err(lerr("LonghallStageZone is registered at start-up"))
    }
    fn zone_configure(&mut self, _: &str) -> tl::Result<()> {
        Ok(())
    }
}

/// LonghallStageZone's `newInstance`: [`tl::zone_new`]'s registration.
fn register_stage_zone(live: &mut Live) -> tl::Result<()> {
    let [a, b, c, d, _] = tl::STAGE_ZONE_BORDERS;
    let zone = zones::Zone::new(Some(tl::STAGE_ZONE_NAME), true, &[], StageZone);
    zone.register(live, &zones::Borders::new(a, b, c, d))
        .map_err(lerr)?;
    // ZoneBuilder.configure: `setUid(name.hashCode())`.
    zone.set_uid(zones::string_hash(tl::STAGE_ZONE_NAME));
    Ok(())
}

/// The arguments of the interpreter's `open` as the dialogue module's.
fn dialogue_args(args: &[tl::Arg<P>]) -> Vec<Arg<Live>> {
    args.iter()
        .map(|a| match a {
            tl::Arg::Entity(n) => Arg::Npc(n.clone()),
            tl::Arg::Scenery(_) => Arg::Other("Scenery"),
            tl::Arg::Object(class) => Arg::Other(class),
            tl::Arg::Null => Arg::Null,
        })
        .collect()
}

/// The concert's queued lambda's class.
const CONCERT_LABEL: &str = "TFTInteractionListeners$playLyreConcert$1";

/// The concert's queued script: the concert and the player its lambda
/// captured.
pub struct QueuedConcert {
    concert: tl::Concert,
    player: P,
}

/// A dialogue file of the classes: its fields are the library's, its
/// stage the live file's.
pub struct FtFile(pub Mutex<tl::FileKind>);
impl FileBody<Live> for FtFile {
    fn class_name(&self) -> &str {
        self.0.lock().map_or("DialogueFile", |k| k.class())
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let kind = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let class = kind.class();
        let mut file = tl::File {
            kind,
            stage: this.stage(host)?,
        };
        let mut w = Ft::new(host, p.clone());
        let result = tl::file(&mut w, &mut file, button);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = file.kind;
        this.set_stage(host, file.stage)?;
        result.map_err(|e| match e {
            tl::Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("{class}: {other:?}")),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The dialogue action Thorvald's ladder adds.
pub struct FtAction(pub tl::Action);
impl d::DialogueAction<Live> for FtAction {
    fn handle(&self, host: &mut Live, player: &d::NodeHandle, _: i32) -> d::Result<()> {
        let p = P(player.clone());
        let result = tl::action(&mut Ft::new(host, p.clone()), self.0);
        host.inner.drain(&p);
        result.map_err(|e| match e {
            tl::Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("TFTInteractionListeners' action: {other:?}")),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// LonghallStageZone as a MapZone of the live world: `enter` and `leave`
/// of a player, then MapZone's.
pub struct StageZone;
impl StageZone {
    fn run(
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        f: impl FnOnce(&mut Ft<'_>, &P) -> tl::Result<bool>,
    ) -> zones::Result<bool> {
        let e = P(entity.clone());
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(true);
        }
        let mut w = Ft::new(host, e.clone());
        let result = f(&mut w, &e);
        host.inner.drain(&e);
        result.map_err(|e| zones::Error::Binding(format!("LonghallStageZone: {e:?}")))
    }
}
impl zones::Behavior<Live> for StageZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> zones::Result<bool> {
        Self::run(host, entity, |w, e| tl::zone_enter(w, Some(e)))?;
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        Self::run(host, entity, |w, e| tl::zone_leave(w, Some(e)))
    }
}

/// KoscheiNPC's `isAttackable` and `canSelectTarget`.
pub struct KoscheiClass;
impl crate::world::npc_behaviour::NpcClass<Live> for KoscheiClass {
    fn can_select_target(
        &self,
        h: &mut Live,
        npc: &P,
        target: &P,
    ) -> crate::world::npc_behaviour::Result<bool> {
        let p = h.koschei_player(npc)?;
        tl::koschei_select(&mut Ft::new(h, p), npc, target)
            .map_err(|e| crate::world::npc_behaviour::Error::Binding(format!("{e:?}")))
    }
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: Option<crate::world::combat_swing::CombatStyle>,
        _: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        let Some(p) = h
            .round
            .fremennik_trials
            .koschei_player
            .get(&npc.node())
            .cloned()
        else {
            // No session: false.
            return Ok(false);
        };
        tl::koschei_attackable(&mut Ft::new(h, p), npc, attacker)
            .map_err(|e| crate::world::npc_behaviour::Error::Binding(format!("{e:?}")))
    }
}

/// The node of a listener's target as the library's.
fn target(
    n: &super::items::Node,
) -> std::result::Result<(tl::Node<P>, Option<doors::Handle>), String> {
    use super::items::Node;
    Ok(match n {
        Node::Npc(npc) => (tl::Node::Npc(P(npc.clone())), None),
        Node::Scenery(o) => {
            let (id, [x, y, z]) = {
                let r = o.read();
                (r.id, r.location.coordinates())
            };
            (tl::Node::Scenery([id, x, y, z]), Some(o.clone()))
        }
        Node::Item(item) => {
            let item = item.read();
            (tl::Node::Item(item.id(), item.amount()), None)
        }
        Node::Player(_) => (tl::Node::Player, None),
        #[allow(unreachable_patterns)]
        _ => {
            return Err(
                "TFTInteractionListeners: a target that is not an NPC, scenery or item".into(),
            );
        }
    })
}

/// Whether a pulse is past its last counter (KoscheiSpawnPulse and
/// FightEndPulse never return true; past these counters they do nothing).
fn spent(pulse: &tl::Pulse<P>) -> bool {
    match pulse {
        tl::Pulse::KoscheiSpawn { counter, .. } => *counter > 4,
        tl::Pulse::FightEnd { counter, .. } => *counter > 7,
        _ => false,
    }
}

impl Live {
    /// The classes as the class scan names them: TFTInteractionListeners,
    /// SeersHouseListeners (its constructor reads the two trapdoors),
    /// HunterTalismanListener and SeerLockInterfaceListener
    /// (scan.contentInterfaces) and LonghallStageZone (scan.initializable).
    pub fn install_fremennik_trials(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        for class in [
            tl::HUNTER_CLASS,
            tl::SEER_LOCK_CLASS,
            tl::SEERS_CLASS,
            tl::TFT_CLASS,
        ] {
            if !interfaces.contains(&class) {
                continue;
            }
            // ClassScanner runs each class's defineListeners in a try/catch
            // that logs "Error loading content" and goes on: what the class
            // registered before the throw stays (SeersHouseListeners throws
            // at its second 3723-on-4170 use-with, docs/fremennik-trials.md).
            let defined: tl::Result<()> = match class {
                tl::HUNTER_CLASS => tl::define_hunter(&mut Registrar(self)),
                tl::SEER_LOCK_CLASS => sh::define_seer_lock(&mut Registrar(self)).map(|()| {
                    self.round.fremennik_trials.lock_installed = true;
                }),
                tl::SEERS_CLASS => (|| {
                    let mut scenery = |at: tl::Loc| -> tl::Result<Option<tl::Scen>> {
                        let walk = &mut self.walk;
                        let found = walk
                            .scene
                            .context(&mut walk.maps)
                            .object(location(at), -1, -1)
                            .map_err(lerr)?;
                        Ok(found.map(|o| {
                            let r = o.read();
                            let [x, y, z] = r.location.coordinates();
                            [r.id, x, y, z]
                        }))
                    };
                    let west = scenery(sh::WEST_TRAPDOOR_AT)?;
                    if west.is_none() {
                        return Err(tl::Error::Null);
                    }
                    let east = scenery(sh::EAST_TRAPDOOR_AT)?;
                    sh::define_seers_with(&mut Registrar(self), west, east)
                })(),
                _ => tl::define_tft(&mut Registrar(self)),
            };
            if let Err(e) = defined {
                let simple = class.rsplit('.').next().unwrap_or(class);
                self.inner
                    .log_line(format!("Error loading content: {simple}, {e:?}"));
            }
        }
        if initializable.contains(&tl::STAGE_ZONE_CLASS) {
            // LonghallStageZone.newInstance: ZoneBuilder.configure(this),
            // whose configure() registers the borders (tl::zone_new).
            register_stage_zone(self).map_err(|e| format!("{}: {e:?}", tl::STAGE_ZONE_CLASS))?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)` of the classes.
    pub fn fremennik_trials_on(
        &mut self,
        lambda: tl::Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("TFTInteractionListeners: a handler of a node that is not a player".into());
        };
        let p = P(player.clone());
        let (node, object) = target(node)?;
        let mut w = Ft::new(self, p.clone());
        if let (tl::Node::Scenery(s), Some(o)) = (&node, object) {
            w.objects.insert(*s, o);
        }
        let result = tl::on(&mut w, lambda, &node);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}: {e:?}", lambda.label()))
    }

    /// An `onUseWith` lambda `(player, used, with)` of the classes.
    pub fn fremennik_trials_use(
        &mut self,
        lambda: tl::Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("TFTInteractionListeners: a use of a node that is not a player".into());
        };
        let p = P(player.clone());
        let (used, _) = target(used)?;
        let (with, object) = target(with)?;
        let mut w = Ft::new(self, p.clone());
        if let (tl::Node::Scenery(s), Some(o)) = (&with, object) {
            w.objects.insert(*s, o);
        }
        let result = tl::use_with(&mut w, lambda, &used, &with);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}: {e:?}", lambda.label()))
    }

    /// The concert's queued script at `stage`.
    pub(super) fn fremennik_trials_queued(
        &mut self,
        q: &QueuedConcert,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut w = Ft::new(self, q.player.clone());
        let result = tl::concert(&mut w, &q.concert, stage);
        self.inner.drain(&q.player);
        result.map_err(|e| crate::scripts::Error::Binding(format!("{CONCERT_LABEL}: {e:?}")))
    }

    /// `GameWorld.submit(DrinkingPulse(player, npc, lowAlcohol))`
    /// (ManniDialogue).
    pub fn fremennik_trials_drinking(&mut self, p: &P, npc: Option<&P>, low: bool) {
        let at = self.inner.ticks + 1;
        self.round.fremennik_trials.pulses.push((
            p.clone(),
            tl::Pulse::Drinking {
                npc: npc.cloned(),
                low: Some(low),
                counter: 0,
            },
            at,
        ));
    }

    /// Runs the pulses due this tick (each again on the next tick until it
    /// returns true).
    pub fn fremennik_trials_pulses(&mut self) {
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.round.fremennik_trials.pulses);
        let (due, later): (Vec<_>, Vec<_>) = pulses.into_iter().partition(|(_, _, at)| *at <= now);
        self.round.fremennik_trials.pulses = later;
        for (p, mut pulse, _) in due {
            if !self.inner.players.contains_key(&p.node()) {
                // Its world side only (the NPCs it holds): tl::pulse_departed.
                match tl::pulse_departed(&mut Ft::new(self, p.clone()), &mut pulse) {
                    Ok(true) => {}
                    Ok(false) => self.round.fremennik_trials.pulses.push((p, pulse, now + 1)),
                    Err(e) => self.inner.log_line(format!(
                        "The Fremennik Trials' {} failed: {e:?}",
                        pulse.class()
                    )),
                }
                continue;
            }
            let result = tl::pulse(&mut Ft::new(self, p.clone()), &mut pulse);
            if self.inner.players.contains_key(&p.node()) {
                self.inner.drain(&p);
            }
            match result {
                Ok(true) => {}
                Ok(false) if spent(&pulse) => {}
                Ok(false) => self.round.fremennik_trials.pulses.push((p, pulse, now + 1)),
                Err(e) => self.inner.log_line(format!(
                    "The Fremennik Trials' {} failed: {e:?}",
                    pulse.class()
                )),
            }
        }
    }

    /// The session player of a KoscheiNPC this world made.
    fn koschei_player(&self, npc: &P) -> crate::world::npc_behaviour::Result<P> {
        self.round
            .fremennik_trials
            .koschei_player
            .get(&npc.node())
            .cloned()
            .ok_or(crate::world::npc_behaviour::Error::Null)
    }

    /// Whether the NPC is a KoscheiNPC this world made.
    pub fn is_koschei(&self, node: crate::world::player_walk::Node) -> bool {
        self.round.fremennik_trials.koschei.contains_key(&node)
    }

    /// KoscheiNPC's or Draugen's `handleTickActions` own part (the
    /// kernel's NPC tick is its super call, right after).
    pub fn fremennik_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let node = npc.node();
        let state = &self.round.fremennik_trials;
        let (p, koschei) = if let Some(p) = state.draugens.get(&node) {
            (p.clone(), false)
        } else if state.koschei.contains_key(&node) {
            (state.koschei_player.get(&node).cloned()?, true)
        } else {
            return None;
        };
        let mut w = Ft::new(self, p.clone());
        let result = if koschei {
            tl::koschei_tick(&mut w, npc)
        } else {
            tl::draugen_tick(&mut w, npc)
        };
        if self.inner.players.contains_key(&p.node()) {
            self.inner.drain(&p);
        }
        Some(result.map_err(|e| {
            crate::world::npc::Error::Binding(format!("The Fremennik Trials' NPC tick: {e:?}"))
        }))
    }

    /// KoscheiNPC.startDeath(killer).
    pub fn koschei_start_death(
        &mut self,
        npc: &P,
        killer: Option<&P>,
    ) -> Option<crate::world::combat_swing::Result<()>> {
        if !self.is_koschei(npc.node()) {
            return None;
        }
        let bind = |e: tl::Error| {
            crate::world::combat_swing::Error::Binding(format!("KoscheiNPC.startDeath: {e:?}"))
        };
        let Some(p) = self
            .round
            .fremennik_trials
            .koschei_player
            .get(&npc.node())
            .cloned()
        else {
            // `session!!`.
            return Some(Err(bind(tl::Error::Null)));
        };
        let Some(killer) = killer else {
            // `killer === session.player` is false: super.startDeath(null).
            return Some(super::combat::death::start_death_base(self, npc, None));
        };
        let result = tl::koschei_start_death(&mut Ft::new(self, p.clone()), npc, killer);
        if self.inner.players.contains_key(&p.node()) {
            self.inner.drain(&p);
        }
        Some(result.map_err(bind))
    }

    /// KoscheiNPC.sendImpact(state).
    pub fn koschei_send_impact(
        &mut self,
        npc: &P,
    ) -> Option<crate::world::combat_swing::Result<()>> {
        if !self.is_koschei(npc.node()) {
            return None;
        }
        let p = self
            .round
            .fremennik_trials
            .koschei_player
            .get(&npc.node())
            .cloned()
            .unwrap_or_else(|| npc.clone());
        let result = tl::koschei_send_impact(&mut Ft::new(self, p.clone()), npc);
        if self.inner.players.contains_key(&p.node()) {
            self.inner.drain(&p);
        }
        Some(result.map_err(|e| {
            crate::world::combat_swing::Error::Binding(format!("KoscheiNPC.sendImpact: {e:?}"))
        }))
    }

    /// Whether the NPC is a Draugen this world made.
    pub fn is_draugen(&self, npc: &P) -> bool {
        self.round
            .fremennik_trials
            .draugens
            .contains_key(&npc.node())
    }

    /// Draugen.finalizeDeath(killer): NPC's first, then the player's
    /// attributes and the charged talisman.
    pub fn draugen_death(&mut self, npc: &P, killer: &P) -> std::result::Result<(), String> {
        let Some(p) = self.round.fremennik_trials.draugens.remove(&npc.node()) else {
            return Err("Draugen.finalizeDeath of a Draugen this world did not make".into());
        };
        let result = tl::draugen_death(&mut Ft::new(self, p.clone()), npc, killer);
        if self.inner.players.contains_key(&p.node()) {
            self.inner.drain(&p);
        }
        result.map_err(|e| format!("Draugen.finalizeDeath: {e:?}"))
    }

    /// SeerLockInterfaceListener's button `on(298)`, if the callback is
    /// this binding's.
    pub fn seer_lock_button(
        &mut self,
        callback: &Callback,
        owner: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> Option<std::result::Result<bool, String>> {
        let lambda = callback.value::<SeerLock>()?.0;
        if lambda != sh::IfaceLambda::Button {
            return Some(Err(format!("{} as a button", lambda.label())));
        }
        let p = P(owner.clone());
        let result = sh::lock_button(&mut Ft::new(self, p.clone()), button);
        self.inner.drain(&p);
        Some(result.map_err(|e| format!("{}: {e:?}", lambda.label())))
    }
}

impl super::inner::Inner {
    /// SeerLockInterfaceListener's onOpen(298): run with the world right
    /// after the binding's openInterface returns (refused anywhere else).
    pub(super) fn seer_lock_open_listener(
        &mut self,
        callback: &Callback,
    ) -> Option<crate::world::interfaces::Result<()>> {
        callback.value::<SeerLock>()?;
        if !self.seer_lock.opening {
            return Some(Err(crate::world::interfaces::Error::Binding(
                "not ported in the live world: SeerLockInterfaceListener's onOpen(298) outside the riddle door's openInterface".into(),
            )));
        }
        self.seer_lock.opened = true;
        Some(Ok(()))
    }

    /// SeerLockInterfaceListener's onClose(298): the four letters removed.
    pub(super) fn seer_lock_close_listener(
        &mut self,
        callback: &Callback,
    ) -> Option<crate::world::interfaces::Result<bool>> {
        callback.value::<SeerLock>()?;
        let p = match self.current() {
            Ok(p) => p,
            Err(e) => return Some(Err(e)),
        };
        let attributes = self.canonical(&p).player.attributes();
        let result = sh::lock_close(&mut |key| {
            attributes.remove(key);
            Ok(())
        });
        Some(result.map_err(|e| {
            crate::world::interfaces::Error::Binding(format!(
                "SeerLockInterfaceListener's onClose: {e:?}"
            ))
        }))
    }
}
