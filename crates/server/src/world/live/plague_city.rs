//! Plague City's listeners in the live world
//! (world::content::ardougne::plague_city_listeners, docs/plague-city.md):
//! PlagueCityListeners, SarahsBox and MournerHQDoors in the
//! InteractionListeners registry (their `onDig` in SpadeDigListener's),
//! their dialogue files, MournerKidnapDialogue as a native DialoguePlugin of
//! NPC 3216, the queued scripts (the kidnap mourners' on the mourner's own
//! queue), and UndergroundCutscene on the Kotlin Cutscene utility
//! (world::activities::cutscene, bound live in super::activities).
//!
//! [`Pc`] answers the library's [`pcl::World`] over this world for one
//! player; `MournerKidnapDialogueFile`'s companion fields are one
//! world-wide [`PlagueCityWorld::kidnap`], shared by every player as the
//! original's statics are.
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::world::{
    activities::{self as act, cutscene},
    content::lumbridge::rune_mysteries::{QuestCall, quest_value},
    content::{
        self, Actor, Anim, ApiContainer, ItemArg, Services, ardougne::plague_city_listeners as pcl,
    },
    dialogue::{
        self as d, Arg, FacialExpression, File, FileBody, Plugin, PluginBody, Target, TopicData,
    },
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};
use std::collections::HashMap;

/// The binding's state.
#[derive(Default)]
pub struct PlagueCityWorld {
    /// `MournerKidnapDialogueFile`'s `closeMourner`, `farMourner` and
    /// `east`.
    pub kidnap: pcl::KidnapShared<P>,
    /// MournerKidnapDialogue's prototype (registered once).
    prototype: Option<Plugin<Live>>,
}

/// A registered lambda (the registry's value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcLambda(pub pcl::Lambda);
impl crate::world::component_objects::NativeObject for PcLambda {}

fn lerr(e: impl std::fmt::Debug) -> pcl::Error {
    pcl::Error::Binding(format!("{e:?}"))
}
fn derr(e: d::Error) -> pcl::Error {
    match e {
        d::Error::Null => pcl::Error::Null,
        other => lerr(other),
    }
}
fn location(at: pcl::Loc) -> Location {
    Location::new(at[0], at[1], at[2])
}
/// A FacialExpression constant by name.
fn expression(name: &str) -> pcl::Result<FacialExpression> {
    FacialExpression::ALL
        .iter()
        .copied()
        .find(|e| e.name() == name)
        .ok_or_else(|| lerr(format!("FacialExpression.{name}")))
}
/// `splitLines(message, 54)` as interpreter lines.
fn split(message: &str) -> pcl::Result<d::Lines> {
    let lines = crate::world::content_api::ui::split_lines(message, 54).map_err(lerr)?;
    Ok(lines_of(
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
    ))
}
fn lines_of(lines: &[&str]) -> d::Lines {
    d::Lines::new(lines.iter().map(|l| Some(d::text(l))).collect())
}

/// [`pcl::World`] over the live world for one player: the open dialogue
/// file (its helpers), the cutscene being run (its members) and the scene
/// objects the body was handed or looked up (by `[id, x, y, z]`).
pub struct Pc<'a> {
    live: &'a mut Live,
    p: P,
    file: Option<File<Live>>,
    cutscene: Option<cutscene::Cutscene<Live>>,
    objects: HashMap<pcl::Scen, doors::Handle>,
}

impl<'a> Pc<'a> {
    fn new(live: &'a mut Live, p: P) -> Self {
        Self {
            live,
            p,
            file: None,
            cutscene: None,
            objects: HashMap::new(),
        }
    }
    fn node(&self) -> &d::NodeHandle {
        &self.p.0
    }
    fn actor<'b>(&self, e: &'b P) -> Actor<'b, P> {
        if self.live.inner.players.contains_key(&e.node()) {
            Actor::Player(&e.0)
        } else {
            Actor::Npc(e)
        }
    }
    fn is_npc(&self, e: &P) -> bool {
        self.live.inner.npcs.rows.contains_key(&e.node())
    }
    /// Whether `e` is a player who has left the world: the kidnap
    /// mourners' script runs on the mourner's queue and keeps the warrant
    /// holder's handle after a logout. The JVM goes on acting on that
    /// closed session's Player object, which sends nothing and is never
    /// saved, so the player's side of the script does nothing here (the
    /// mourners' own chat and faces still run).
    fn gone(&self, e: &P) -> bool {
        !self.is_npc(e) && !self.live.inner.players.contains_key(&e.node())
    }
    fn quest(&mut self, call: QuestCall) -> pcl::Result<i32> {
        if self.gone(&self.p) {
            return Err(lerr("the quest of a player who has left the world"));
        }
        quest_value(self.live, &self.p.0, pcl::QUEST, call).map_err(derr)
    }
    fn sent<T>(&mut self, r: d::Result<T>) -> pcl::Result<()> {
        self.live.inner.drain(&self.p);
        r.map(|_| ()).map_err(derr)
    }
    fn file(&self) -> pcl::Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| lerr("a dialogue file helper outside a file"))
    }
    fn cs(&self) -> pcl::Result<cutscene::Cutscene<Live>> {
        self.cutscene
            .clone()
            .ok_or_else(|| lerr("a Cutscene member outside UndergroundCutscene"))
    }
    fn cerr(e: act::Error) -> pcl::Error {
        match e {
            act::Error::Null => pcl::Error::Null,
            act::Error::Uninitialized(_) => pcl::Error::Uninitialized,
            other => lerr(other),
        }
    }
    /// The scene object of `[id, x, y, z]`: one the body holds, else the
    /// scene's at the tile (of that id).
    fn object(&mut self, s: pcl::Scen) -> pcl::Result<doors::Handle> {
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
    fn native_item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    fn hold(&mut self, o: &doors::Handle) -> pcl::Scen {
        let (id, [x, y, z]) = {
            let r = o.read();
            (r.id, r.location.coordinates())
        };
        self.objects.insert([id, x, y, z], o.clone());
        [id, x, y, z]
    }
    fn face_location_of(&mut self, e: &P, at: Location) -> pcl::Result<()> {
        if self.gone(e) {
            return Ok(());
        }
        if self.is_npc(e) {
            self.live
                .npc_face_location(e.node(), Some(at))
                .map(|_| ())
                .map_err(lerr)
        } else {
            self.live
                .inner
                .canonical(e)
                .player
                .masks()
                .face_location(Some(at))
                .map(|_| ())
                .map_err(lerr)
        }
    }
    fn face_entity_of(&mut self, e: &P, target: Option<&P>) -> pcl::Result<()> {
        if self.gone(e) {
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
}

/// The classes' registrations over the live registries.
struct Registrar<'a>(&'a mut Live);
impl pcl::Listen for Registrar<'_> {
    fn listen(&mut self, _: &'static str, r: pcl::Registration) -> pcl::Result<()> {
        use pcl::{Registration as R, Type};
        let kind = |t: Type| match t {
            Type::Npc => listeners::Kind::Npc,
            Type::Scenery => listeners::Kind::Scenery,
            Type::Item => listeners::Kind::Item,
        };
        let casing = super::global::RootCasing;
        let registry = self.0.item_actions.listeners.clone();
        let options = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        match r {
            R::On {
                id,
                ty,
                options: o,
                lambda,
            } => registry
                .add_ids(
                    &casing,
                    &[id],
                    kind(ty).ordinal(),
                    &options(o),
                    Function::new(FunctionKind::On, lambda.label(), PcLambda(lambda)),
                )
                .map_err(lerr),
            R::UseWith {
                ty,
                used,
                with,
                lambda,
            } => registry
                .add_use_ids(
                    kind(ty).ordinal(),
                    used,
                    &[with],
                    Function::new(FunctionKind::UseWith, lambda.label(), PcLambda(lambda)),
                )
                .map_err(lerr),
            R::Dig { at, .. } => {
                // InteractionListener.onDig: SpadeDigListener.registerListener.
                let mut host = super::items::everyday::Everyday(super::items::Ctx(self.0));
                crate::world::global_items2::dig::register_listener(
                    &mut host,
                    at,
                    super::items::everyday::NoCallback::PlagueCityDig,
                );
                Ok(())
            }
            R::Dest {
                ty,
                id,
                options: o,
                lambda,
            } => registry
                .add_destinations(
                    &casing,
                    kind(ty).ordinal(),
                    Some(&[id]),
                    &options(o),
                    Function::new(FunctionKind::Destination, lambda.label(), PcLambda(lambda)),
                )
                .map_err(lerr),
        }
    }
}

impl pcl::Listen for Pc<'_> {
    fn listen(&mut self, class: &'static str, r: pcl::Registration) -> pcl::Result<()> {
        pcl::Listen::listen(&mut Registrar(self.live), class, r)
    }
}

impl pcl::World for Pc<'_> {
    type E = P;
    fn player(&self) -> P {
        self.p.clone()
    }
    fn location(&mut self, e: &P) -> pcl::Result<pcl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(e.node())
            .map_err(lerr)?;
        Ok(at.ok_or(pcl::Error::Null)?.coordinates())
    }
    fn npc_id(&mut self, e: &P) -> pcl::Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&e.node())
            .map(|row| row.id)
            .ok_or(pcl::Error::Null)
    }
    fn message(&mut self, text: &str) -> pcl::Result<()> {
        let p = self.p.clone();
        self.live.inner.message(&p, text).map_err(lerr)
    }
    fn send_dialogue(&mut self, text: &str) -> pcl::Result<()> {
        let p = self.p.clone();
        if self.gone(&p) {
            return Ok(());
        }
        let sent = self.live.content_send_dialogue(&p, text);
        self.sent(sent)
    }
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> pcl::Result<()> {
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines_of(lines)));
        self.sent(sent)
    }
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> pcl::Result<()> {
        let p = self.p.clone();
        let item = d::Host::new_item(self.live, item).map_err(derr)?;
        let sent = self.live.content_send_item_dialogue(&p, &item, text);
        self.sent(sent)
    }
    fn send_player_dialogue(&mut self, text: &str, expr: &str, hide: bool) -> pcl::Result<()> {
        // sendPlayerDialogue: `sendDialogues(player, expr, hide, *lines)`.
        let p = self.p.clone();
        let lines = split(text)?;
        let anim = FacialExpression::or_unset(Some(expression(expr)?));
        let interpreter = self.live.interpreter_of(&p);
        let entity = d::Entity::Player(p.0.clone());
        let sent =
            interpreter.send_dialogues_for_hidden(self.live, Some(&entity), anim, hide, &lines);
        self.sent(sent)
    }
    fn send_npc_dialogue(
        &mut self,
        npc: i32,
        text: &str,
        expr: &str,
        hide: bool,
    ) -> pcl::Result<()> {
        let p = self.p.clone();
        let sent = self
            .live
            .content_send_npc_dialogue(&p, npc, expression(expr)?, hide, text);
        self.sent(sent)
    }
    fn open_dialogue_id(&mut self, id: i32) -> pcl::Result<()> {
        // openDialogue(player, id): close, then `open(id)`.
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live).map(|_| ());
        self.sent(closed)?;
        let opened = interpreter.open(self.live, id, &[]);
        self.sent(opened)
    }
    fn open_dialogue_file(&mut self, kind: pcl::FileKind, args: &[Option<P>]) -> pcl::Result<()> {
        // openDialogue(player, file, args...): close, then `open(file)`.
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live).map(|_| ());
        self.sent(closed)?;
        let args: Vec<Arg<Live>> = args
            .iter()
            .map(|a| match a {
                Some(n) => Arg::Npc(n.clone()),
                None => Arg::Null,
            })
            .collect();
        let file = File::new(PcFile(kind));
        let opened = interpreter.open_file(self.live, Some(&file), &args);
        self.sent(opened)
    }
    fn open_interface(&mut self, id: i32) -> pcl::Result<()> {
        let node = self.node().clone();
        let opened = self.live.api_open_interface(&node, id);
        self.sent(opened)
    }
    fn set_interface_text(&mut self, text: &str, iface: i32, child: i32) -> pcl::Result<()> {
        let p = self.p.clone();
        let sent = d::Host::send_string(self.live, p, Some(d::text(text)), iface, child);
        self.sent(sent)
    }
    fn quest_stage(&mut self) -> pcl::Result<i32> {
        self.quest(QuestCall::ApiStage)
    }
    fn set_quest_stage(&mut self, stage: i32) -> pcl::Result<()> {
        self.quest(QuestCall::ApiSetStage(stage)).map(|_| ())
    }
    fn quest_complete(&mut self) -> pcl::Result<bool> {
        Ok(self.quest(QuestCall::ApiIsComplete)? != 0)
    }
    fn handle_autowalk_door(&mut self, e: &P, door: Option<pcl::Scen>) -> pcl::Result<bool> {
        // handleAutowalkDoor(entity, door as Scenery): a null door fails.
        let door = door.ok_or(pcl::Error::Null)?;
        // A player who has left the world is not walked through (see
        // Pc::gone): the door is left closed.
        if self.gone(e) {
            return Ok(false);
        }
        let object = self.object(door)?;
        content::listener::ListenerHost::handle_autowalk_door(self.live, &e.0, Some(&object))
            .map_err(derr)
    }
    fn replace_scenery(
        &mut self,
        s: pcl::Scen,
        with: i32,
        ticks: i32,
        loc: Option<pcl::Loc>,
    ) -> pcl::Result<()> {
        let object = self.object(s)?;
        content::listener::ListenerHost::replace_scenery(self.live, &object, with, ticks, loc)
            .map_err(derr)
    }
    fn add_scenery(
        &mut self,
        id: i32,
        at: pcl::Loc,
        rotation: i32,
        ty: i32,
    ) -> pcl::Result<pcl::Scen> {
        // addScenery(id, location, rotation, type): SceneryBuilder.add of a
        // new Scenery.
        let walk = &mut self.live.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location(at),
            ty,
            rotation,
            false,
        )
        .map_err(lerr)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::add(&mut world, Some(&object), -1, None).map_err(lerr)?;
        Ok(self.hold(&object))
    }
    fn remove_scenery(&mut self, s: pcl::Scen) -> pcl::Result<()> {
        let object = self.object(s)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::remove(&mut world, Some(&object))
            .map(|_| ())
            .map_err(lerr)
    }
    fn get_scenery(&mut self, at: pcl::Loc) -> pcl::Result<Option<pcl::Scen>> {
        // getScenery(location): RegionManager.getObject.
        let walk = &mut self.live.walk;
        let found = walk
            .scene
            .context(&mut walk.maps)
            .object(location(at), -1, -1)
            .map_err(lerr)?;
        Ok(found.map(|o| self.hold(&o)))
    }
    fn teleport(&mut self, e: &P, to: pcl::Loc, ty: &str) -> pcl::Result<bool> {
        if ty != "INSTANT" {
            return Err(lerr(format!("teleport of type {ty}")));
        }
        // ContentAPI teleport(entity, loc, INSTANT):
        // `properties.teleportLocation = loc`, true.
        self.live
            .set_teleport_location_of(e.node(), to)
            .map_err(lerr)?;
        Ok(true)
    }
    fn face(&mut self, e: &P, to: pcl::Face<P>) -> pcl::Result<()> {
        match to {
            pcl::Face::Loc(at) => self.face_location_of(e, location(at)),
            pcl::Face::Entity(t) => self.face_entity_of(e, Some(&t)),
        }
    }
    fn reset_face(&mut self, e: &P) -> pcl::Result<()> {
        // resetFace: `face(null)`, then `faceLocation(entity.location)`.
        self.face_entity_of(e, None)?;
        let at = pcl::World::location(self, e)?;
        self.face_location_of(e, location(at))
    }
    fn animate(&mut self, e: &P, anim: i32, forced: bool) -> pcl::Result<()> {
        let actor = self.actor(e);
        let done = self.live.api_animate(actor, Anim::new(anim), forced);
        self.sent(done)
    }
    fn animate_scenery(&mut self, s: pcl::Scen, anim: i32, _global: bool) -> pcl::Result<()> {
        // animateScenery(obj, anim): the object's chunk's
        // AnimateObjectUpdateFlag.
        let object = self.object(s)?;
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, anim)
            .map_err(lerr)
    }
    fn send_chat(&mut self, e: &P, text: &str, delay: i32) -> pcl::Result<()> {
        let actor = self.actor(e);
        let sent = self.live.api_send_chat(actor, text, delay);
        self.sent(sent)
    }
    fn send_graphics(&mut self, id: i32, height: i32, at: pcl::Loc) -> pcl::Result<()> {
        // sendGraphics(Graphics(id, height), location): Graphics.send.
        self.live
            .send_graphics_at([id, height, 0], at)
            .map_err(lerr)
    }
    fn impact(&mut self, e: &P, amount: i32, ty: &str) -> pcl::Result<()> {
        // impact(entity, amount, type): manualHit, then playHurtAudio.
        let kind = match ty {
            "NORMAL" => crate::world::combat_pulse::HitsplatType::Normal,
            other => return Err(lerr(format!("a {other} impact"))),
        };
        crate::world::combat_pulse::impact::manual_hit(self.live, e, Some(e), amount, Some(kind))
            .map_err(lerr)?;
        if !self.is_npc(e) {
            self.live.content_hurt_audio(e, 0);
        }
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> pcl::Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varbit(ctx, owner, id, value, save)
            })
            .map_err(lerr)
    }
    fn force_walk(&mut self, e: &P, to: pcl::Loc, ty: &str) -> pcl::Result<()> {
        // forceWalk(entity, dest, type): Pathfinder.find(entity, dest, true,
        // SMART or DUMB).walk(entity).
        if self.gone(e) {
            return Ok(());
        }
        let node = e.node();
        let finder = if ty.eq_ignore_ascii_case("smart") {
            crate::world::movement::SMART
        } else {
            crate::world::movement::DUMB
        };
        self.live
            .with_walk(|world| {
                let path = world.find_path(node, location(to), finder, true)?;
                world.walk_path(node, path)
            })
            .map_err(lerr)
    }
    fn force_move(
        &mut self,
        start: pcl::Loc,
        dest: pcl::Loc,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<&str>,
        anim: i32,
        callback: bool,
    ) -> pcl::Result<()> {
        if callback {
            return Err(lerr("forceMove with a callback"));
        }
        use crate::world::force_movement::Direction as D;
        let dir = match dir {
            None => None,
            Some("SOUTH") => Some(D::South),
            Some(other) => return Err(lerr(format!("forceMove direction {other}"))),
        };
        let p = self.p.clone();
        self.live
            .plain_force_move(&p, start, dest, start_arrive, dest_arrive, dir, anim)
            .map_err(lerr)
    }
    fn queue_script(
        &mut self,
        e: &P,
        delay: i32,
        strength: &str,
        persist: bool,
        script: pcl::Script<P>,
    ) -> pcl::Result<()> {
        use crate::scripts::Strength;
        let strength = match strength {
            "SOFT" => Strength::Soft,
            "WEAK" => Strength::Weak,
            "STRONG" => Strength::Strong,
            _ => Strength::Normal,
        };
        let label = script_label(&script);
        let body = super::scripts::Queued::PlagueCity(Box::new(QueuedScript {
            script,
            player: self.p.clone(),
            file: self.file.clone(),
        }));
        let function = Function::new(FunctionKind::Void, label, body);
        self.live
            .script_call(
                e,
                super::scripts::ScriptCall::Queue(function, delay, strength, persist),
            )
            .map(|_| ())
            .map_err(lerr)
    }
    fn delay_script(&mut self, e: &P, ticks: i32) -> pcl::Result<bool> {
        self.live
            .script_call(e, super::scripts::ScriptCall::Delay(ticks))
            .map_err(lerr)
    }
    fn stop_executing(&mut self, e: &P) -> pcl::Result<bool> {
        self.live
            .script_call(e, super::scripts::ScriptCall::Stop)
            .map_err(lerr)
    }
    fn get_attribute(&mut self, key: &str, default: pcl::Attr) -> pcl::Result<pcl::Attr> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        match attributes.get(key) {
            None => Ok(default),
            Some(AttributeValue::Bool(b)) => Ok(pcl::Attr::Bool(b)),
            Some(AttributeValue::Int(v)) => Ok(pcl::Attr::Int(v)),
            Some(_) => Err(pcl::Error::ClassCast),
        }
    }
    fn set_attribute(&mut self, key: &str, value: pcl::Attr) -> pcl::Result<()> {
        let value = match value {
            pcl::Attr::Bool(b) => AttributeValue::Bool(b),
            pcl::Attr::Int(v) => AttributeValue::Int(v),
        };
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> pcl::Result<()> {
        // removeAttribute(entity, key): the key without "/save:".
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .remove(&key.replace("/save:", ""));
        Ok(())
    }
    fn increment_attribute(&mut self, key: &str, amount: i32) -> pcl::Result<()> {
        // Entity.incrementAttribute: `setAttribute(key, getAttribute(key,
        // 0) + amount)`.
        let now = match self.get_attribute(key, pcl::Attr::Int(0))? {
            pcl::Attr::Int(v) => v,
            pcl::Attr::Bool(_) => return Err(pcl::Error::ClassCast),
        };
        self.set_attribute(key, pcl::Attr::Int(now.wrapping_add(amount)))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        let removed = if amount == 1 {
            self.live
                .api_remove_item(&node, ItemArg::Id(id), ApiContainer::Inventory)
        } else {
            let item = self.native_item(id, amount);
            self.live
                .api_remove_item(&node, ItemArg::Item(&item), ApiContainer::Inventory)
        };
        self.live.inner.drain(&self.p);
        removed.map_err(derr)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        let added = self
            .live
            .api_add_item(&node, id, amount, ApiContainer::Inventory);
        self.live.inner.drain(&self.p);
        added.map_err(derr)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        self.live.api_in_inventory(&node, id, amount).map_err(derr)
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        self.live.api_in_equipment(&node, id, amount).map_err(derr)
    }
    fn has_an_item(&mut self, id: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        Ok(self
            .live
            .api_has_an_item(&node, &[id], false, false)
            .map_err(derr)?
            .is_some())
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> pcl::Result<bool> {
        let node = self.node().clone();
        let item = self.native_item(id, amount);
        self.live.api_has_space_for(&node, &item).map_err(derr)
    }
    fn free_slots(&mut self) -> pcl::Result<i32> {
        let node = self.node().clone();
        self.live.api_free_slots(&node).map_err(derr)
    }
    fn npc_new(&mut self, id: i32) -> pcl::Result<P> {
        // `NPC(id)`: a dialogue's speaker, never spawned.
        crate::world::dialogue_dsl::Host::new_npc(self.live, id).map_err(lerr)
    }
    fn local_npcs(&mut self, at: pcl::Loc, distance: i32) -> pcl::Result<Vec<P>> {
        let nodes = self
            .live
            .local(
                location(at),
                distance,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(lerr)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn kidnap_shared(&mut self) -> &mut pcl::KidnapShared<P> {
        &mut self.live.round.plague_city.kidnap
    }
    fn npcl(&mut self, npc: Option<&P>, expr: &str, text: &str) -> pcl::Result<()> {
        let file = self.file()?;
        file.set_npc(npc.cloned());
        let sent = file.npcl(self.live, Some(expression(expr)?), Some(&d::text(text)));
        self.sent(sent)
    }
    fn npc_lines(&mut self, npc: Option<&P>, expr: &str, lines: &[&str]) -> pcl::Result<()> {
        let file = self.file()?;
        file.set_npc(npc.cloned());
        let sent = file.npc_expr(self.live, Some(expression(expr)?), &lines_of(lines));
        self.sent(sent)
    }
    fn playerl(&mut self, expr: &str, text: &str) -> pcl::Result<()> {
        let file = self.file()?;
        let sent = file.playerl(self.live, Some(expression(expr)?), Some(&d::text(text)));
        self.sent(sent)
    }
    fn file_end(&mut self) -> pcl::Result<()> {
        if self.gone(&self.p) {
            return Ok(());
        }
        let file = self.file()?;
        let ended = file.end(self.live);
        self.sent(ended)
    }
    fn options(&mut self, options: &[&str]) -> pcl::Result<()> {
        let file = self.file()?;
        let sent = file.options(self.live, &lines_of(options), None);
        self.sent(sent)
    }
    fn show_topics(&mut self, topics: &[pcl::Topic]) -> pcl::Result<()> {
        let file = self.file()?;
        let list: Vec<d::Topic<Live>> = topics
            .iter()
            .map(|t| {
                d::Topic::new(TopicData {
                    expr: FacialExpression::Asking,
                    text: d::text(t.text),
                    to_stage: Target::Stage(t.to_stage),
                    skip_player: false,
                    show_condition: None,
                })
            })
            .collect();
        let shown = file.show_topics(self.live, &list, None);
        self.sent(shown)
    }
    fn run_toggled(&mut self) -> pcl::Result<bool> {
        let settings = self.live.inner.canonical(&self.p).player.settings();
        let toggled = settings.fields.read().run_toggled;
        Ok(toggled)
    }
    fn toggle_run(&mut self) -> pcl::Result<()> {
        let p = self.p.clone();
        let settings = self.live.inner.canonical(&p).player.settings();
        let mut ctx = super::inner::SettingsContext {
            inner: &mut self.live.inner,
            p: p.clone(),
        };
        settings.toggle_run(&mut ctx).map_err(lerr)?;
        self.live.inner.sync_walking(&p).map_err(lerr)
    }
    fn cs_set_exit(&mut self, at: pcl::Loc) -> pcl::Result<()> {
        cutscene::set_exit(&self.cs()?, &location(at));
        Ok(())
    }
    fn cs_load_region(&mut self, region: i32) -> pcl::Result<()> {
        cutscene::load_region(self.live, &self.cs()?, region).map_err(Self::cerr)
    }
    fn cs_base(&mut self) -> pcl::Result<pcl::Loc> {
        match self.cs()?.base_field() {
            Some(base) => Ok(base.coordinates()),
            None => Err(pcl::Error::Uninitialized),
        }
    }
    fn cs_add_npc(&mut self, id: i32, rx: i32, ry: i32, dir: &str, plane: i32) -> pcl::Result<()> {
        use crate::world::force_movement::Direction as D;
        let direction = match dir {
            "SOUTH" => D::South,
            other => return Err(lerr(format!("addNPC direction {other}"))),
        };
        cutscene::add_npc(self.live, &self.cs()?, id, rx, ry, direction, plane).map_err(Self::cerr)
    }
    fn cs_get_npc(&mut self, id: i32) -> pcl::Result<Option<P>> {
        Ok(cutscene::get_npc(&self.cs()?, id).map(P))
    }
    fn cs_fade_to_black(&mut self) -> pcl::Result<()> {
        cutscene::fade_to_black(self.live, &self.cs()?).map_err(Self::cerr)
    }
    fn cs_fade_from_black(&mut self) -> pcl::Result<()> {
        cutscene::fade_from_black(self.live, &self.cs()?).map_err(Self::cerr)
    }
    fn cs_teleport(&mut self, e: &P, rx: i32, ry: i32, plane: i32) -> pcl::Result<()> {
        cutscene::teleport(self.live, &self.cs()?, &e.0, rx, ry, plane).map_err(Self::cerr)
    }
    fn cs_move(&mut self, e: &P, rx: i32, ry: i32) -> pcl::Result<()> {
        cutscene::move_entity(self.live, &self.cs()?, &e.0, rx, ry).map_err(Self::cerr)
    }
    fn cs_dialogue_update(
        &mut self,
        npc: i32,
        expr: &str,
        text: &str,
        hide: bool,
    ) -> pcl::Result<()> {
        let expr = expression(expr)?.name();
        cutscene::npc_dialogue(self.live, &self.cs()?, npc, expr, text, None, hide)
            .map_err(Self::cerr)
    }
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> pcl::Result<()> {
        cutscene::timed_update(self.live, &self.cs()?, ticks, new_stage).map_err(Self::cerr)
    }
    fn cs_end(&mut self) -> pcl::Result<()> {
        cutscene::end(self.live, &self.cs()?, true, Some(END_ACTIONS)).map_err(Self::cerr)
    }
    fn cs_move_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> pcl::Result<()> {
        cutscene::move_camera(self.live, &self.cs()?, rx, ry, height, speed).map_err(Self::cerr)
    }
    fn cs_rotate_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> pcl::Result<()> {
        cutscene::rotate_camera(self.live, &self.cs()?, rx, ry, height, speed).map_err(Self::cerr)
    }
}

/// The queued lambdas' classes (named after their enclosing lambdas; no
/// world reads them but the registry's label).
fn script_label(s: &pcl::Script<P>) -> &'static str {
    match s {
        pcl::Script::MudPile => "PlagueCityListeners$defineListeners$6$1",
        pcl::Script::Dig => "PlagueCityListeners$dig$1",
        pcl::Script::Pipe => "PlagueCityListeners$defineListeners$16$1",
        pcl::Script::Rope => "PlagueCityListeners$defineListeners$18$1",
        pcl::Script::Mourners { .. } => "MournerKidnapDialogueFile$handle$1",
    }
}

/// A queued script's body: the script, the player its lambda captured and
/// the dialogue file it was queued from (the mourners' script ends it).
pub struct QueuedScript {
    script: pcl::Script<P>,
    player: P,
    file: Option<File<Live>>,
}

/// UndergroundCutscene's end actions' lambda id.
const END_ACTIONS: u32 = 0;

/// `UndergroundCutscene` as the Kotlin Cutscene utility's content.
pub struct Underground;
impl cutscene::Script<Live> for Underground {
    fn setup(&self, host: &mut Live, c: &cutscene::Cutscene<Live>) -> act::Result<()> {
        run_cutscene(host, c, |w| pcl::cutscene_setup(w))
    }
    fn run_stage(
        &self,
        host: &mut Live,
        c: &cutscene::Cutscene<Live>,
        stage: i32,
    ) -> act::Result<()> {
        run_cutscene(host, c, |w| pcl::cutscene_stage(w, stage))
    }
    fn callback(&self, host: &mut Live, c: &cutscene::Cutscene<Live>, id: u32) -> act::Result<()> {
        if id != END_ACTIONS {
            return Err(act::Error::Binding(format!(
                "UndergroundCutscene lambda {id}"
            )));
        }
        run_cutscene(host, c, |w| pcl::cutscene_end_actions(w))
    }
    fn class_name(&self) -> &str {
        pcl::CUTSCENE_CLASS
    }
}

fn run_cutscene(
    host: &mut Live,
    c: &cutscene::Cutscene<Live>,
    f: impl FnOnce(&mut Pc<'_>) -> pcl::Result<()>,
) -> act::Result<()> {
    let p = P(c.player().clone());
    let mut w = Pc::new(host, p.clone());
    w.cutscene = Some(c.clone());
    let result = f(&mut w);
    host.inner.drain(&p);
    result.map_err(|e| match e {
        pcl::Error::Null => act::Error::Null,
        pcl::Error::Uninitialized => act::Error::Uninitialized("base"),
        other => act::Error::Binding(format!("UndergroundCutscene: {other:?}")),
    })
}

/// A dialogue file of the classes: the file's stage and speaker are the
/// library's.
pub struct PcFile(pub pcl::FileKind);
impl FileBody<Live> for PcFile {
    fn class_name(&self) -> &str {
        self.0.class()
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut npc = this.npc();
        let mut stage = this.stage(host)?;
        let mut w = Pc::new(host, p.clone());
        w.file = Some(this.clone());
        let result = pcl::file_handle(&mut w, self.0, &mut npc, &mut stage, button);
        host.inner.drain(&p);
        this.set_npc(npc);
        this.set_stage(host, stage)?;
        result.map_err(|e| match e {
            pcl::Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("{}: {other:?}", self.0.class())),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// MournerKidnapDialogue (a DialoguePlugin of NPC 3216): DialoguePlugin's
/// `open` (the NPC argument, then `handle(0, 0)`), and its `handle`.
pub struct KidnapPlugin;
impl PluginBody<Live> for KidnapPlugin {
    fn class_name(&self) -> &str {
        pcl::KIDNAP_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(pcl::KIDNAP_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, KidnapPlugin).map(Some)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, _: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let npc = this.npc();
        let mut w = Pc::new(host, p.clone());
        let result = pcl::kidnap_dialogue_handle(&mut w, npc);
        host.inner.drain(&p);
        result.map_err(|e| match e {
            pcl::Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("MournerKidnapDialogue: {other:?}")),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The node of a listener's target as the library's.
fn target(
    n: &super::items::Node,
) -> std::result::Result<(pcl::Node<P>, Option<doors::Handle>), String> {
    use super::items::Node;
    Ok(match n {
        Node::Npc(npc) => (pcl::Node::Npc(P(npc.clone())), None),
        Node::Scenery(o) => {
            let (id, [x, y, z]) = {
                let r = o.read();
                (r.id, r.location.coordinates())
            };
            (pcl::Node::Scenery([id, x, y, z]), Some(o.clone()))
        }
        Node::Item(item) => {
            let item = item.read();
            (pcl::Node::Item(item.id(), item.amount()), None)
        }
        _ => {
            return Err("PlagueCityListeners: a target that is not an NPC, scenery or item".into());
        }
    })
}

impl Live {
    /// PlagueCityListeners', SarahsBox's and MournerHQDoors'
    /// `defineListeners` as scan.contentInterfaces names them, and
    /// MournerKidnapDialogue as scan.initializable does.
    pub fn install_plague_city(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        for class in [
            pcl::LISTENERS_CLASS,
            pcl::SARAHS_BOX_CLASS,
            pcl::MOURNER_HQ_CLASS,
        ] {
            if !interfaces.contains(&class) {
                continue;
            }
            let mut w = Registrar(self);
            let defined = match class {
                pcl::LISTENERS_CLASS => pcl::define_listeners(&mut w),
                pcl::SARAHS_BOX_CLASS => pcl::define_sarahs_box(&mut w),
                _ => pcl::define_mourner_hq(&mut w),
            };
            defined.map_err(|e| format!("{class}: {e:?}"))?;
        }
        if initializable.contains(&pcl::KIDNAP_DIALOGUE_CLASS) {
            let plugin = Plugin::prototype(KidnapPlugin);
            self.round.plague_city.prototype = Some(plugin.clone());
            let registry = self.round.talk.registry.clone();
            for id in pcl::KIDNAP_IDS {
                registry
                    .add(id, Some(&plugin))
                    .map_err(|e| format!("{}: {e:?}", pcl::KIDNAP_DIALOGUE_CLASS))?;
            }
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)` of the classes.
    pub fn plague_city_on(
        &mut self,
        lambda: pcl::Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("PlagueCityListeners: a handler of a node that is not a player".into());
        };
        let p = P(player.clone());
        let (node, object) = target(node)?;
        let mut w = Pc::new(self, p.clone());
        if let (pcl::Node::Scenery(s), Some(o)) = (&node, object) {
            w.objects.insert(*s, o);
        }
        let result = pcl::on(&mut w, lambda, &node);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}: {e:?}", lambda.label()))
    }

    /// An `onUseWith` lambda `(player, used, with)` of the classes.
    pub fn plague_city_use(
        &mut self,
        lambda: pcl::Lambda,
        player: &super::items::Node,
        with: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("PlagueCityListeners: a use of a node that is not a player".into());
        };
        let p = P(player.clone());
        let (with, object) = target(with)?;
        let mut w = Pc::new(self, p.clone());
        if let (pcl::Node::Scenery(s), Some(o)) = (&with, object) {
            w.objects.insert(*s, o);
        }
        let result = pcl::use_with(&mut w, lambda, &with);
        self.inner.drain(&p);
        result.map_err(|e| format!("{}: {e:?}", lambda.label()))
    }

    /// A destination override `(entity, node)` of the classes.
    pub fn plague_city_destination(
        lambda: pcl::Lambda,
        object: &doors::Handle,
    ) -> std::result::Result<Location, String> {
        let (id, [x, y, z]) = {
            let r = object.read();
            (r.id, r.location.coordinates())
        };
        let at = pcl::dest::<P>(lambda, &pcl::Node::Scenery([id, x, y, z]))
            .map_err(|e| format!("{}: {e:?}", lambda.label()))?;
        Ok(location(at))
    }

    /// The `onDig` lambda (SpadeDigListener's listener at the dig spot).
    pub fn plague_city_dig(&mut self, p: &P) -> std::result::Result<(), String> {
        let mut w = Pc::new(self, p.clone());
        let result = pcl::dig(&mut w);
        self.inner.drain(p);
        result.map_err(|e| format!("PlagueCityListeners' onDig: {e:?}"))
    }

    /// A queued script of the classes at `stage`.
    pub(super) fn plague_city_queued(
        &mut self,
        q: &QueuedScript,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut w = Pc::new(self, q.player.clone());
        w.file = q.file.clone();
        let result = pcl::script(&mut w, &q.script, stage);
        self.inner.drain(&q.player);
        result.map_err(|e| {
            crate::scripts::Error::Binding(format!("{}: {e:?}", script_label(&q.script)))
        })
    }

    /// `UndergroundCutscene(player).start()` (EdmondDialogue).
    pub fn underground_cutscene_start(&mut self, player: &d::NodeHandle) -> act::Result<()> {
        let c = cutscene::new(self, player, Box::new(Underground))?;
        cutscene::start(self, &c, true)
    }

    /// Whether `npc` is a kidnap mourner whose own script queue holds a
    /// script (the mourners' script runs on it).
    pub fn plague_city_npc_queued(&mut self, npc: &P) -> bool {
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .is_some_and(|row| row.id == pcl::MOURNER_KIDNAP)
            && self
                .inner
                .state
                .scripts(&npc.0)
                .map(|s| !s.queue().is_empty())
                .unwrap_or(false)
    }
}
