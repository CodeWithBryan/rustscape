//! Sorceress's Garden in the live world (`world::sorceress_garden`, corpus
//! `fixtures/sorceress-garden`): GardenObjectsPlugin's `defineListeners`
//! handlers in the InteractionListeners registry, SqirkJuicePlugin as a
//! UseWithHandler, SorceressGardenObject on the four gates,
//! SorceressApprenticePlugin on the apprentice's "teleport" and the
//! ladder's "climb-up", the dialogues (SqirkMakingDialogue, OsmanDialogue,
//! DelMontyDialogue, SorcceresDialouge, SorceressApprenticeDialogue) as
//! native DialoguePlugins, the content's world pulses, its "garden" logout
//! listeners and the elementals' `configure` and `tick`.
//!
//! [`Garden`] answers the library's Host over this world.
//!
//! Named deviations: the elementals are the start-up world's spawned NPCs
//! of their ids (the start-up world constructs them as base NPCs, as it
//! does every NPC whose class `startup::npcs` does not register):
//! `install_sorceress_garden` applies SorceressElementalNPC's `configure`
//! to each, and their tick runs [`sg::tick`] (`super.tick()`, then the
//! scan). Refused by name: OsmanDialogue at any Prince Ali Rescue stage but
//! 0 and 100 (the quest is not ported; its sq'irk branches are live).
use super::{super::host::Live, Ctx, Node, P, doors::Opener};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        action_locks, combat_swing,
        dialogue::{self as d, Arg, Entity, FacialExpression, Plugin, PluginBody, text},
        doors,
        interaction_listeners::{Function, FunctionKind, Kind as LKind},
        packet_handlers::{Container as Held, use_with::HandlerData},
        sorceress_garden::{
            self as sg, Actor, Dialogue, Direction, Error, Expr, Handler, Kind, Loc, Logout, Pulse,
            Result, Speaker, Talk,
        },
    },
};
use std::{collections::HashMap, sync::Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler id of SqirkJuicePlugin (items::milking dispatches it).
pub const JUICE_HANDLER: usize = 69;

/// A `defineListeners` handler in the InteractionListeners registry.
#[derive(Clone, Copy, Debug)]
pub struct GardenFn(pub Handler);
impl crate::world::component_objects::NativeObject for GardenFn {}

/// The scenery OptionHandlers of this content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GardenPlugin {
    /// SorceressGardenObject (the gates' "open").
    Gate,
    /// SorceressApprenticePlugin (the ladder's "climb-up").
    Ladder,
}
impl GardenPlugin {
    pub fn class(self) -> &'static str {
        match self {
            Self::Gate => sg::GATE_CLASS,
            Self::Ladder => sg::APPRENTICE_PLUGIN_CLASS,
        }
    }
}
impl option_handler::NativeOptionHandler for GardenPlugin {}

/// `defineListeners`' lambda class, in source order.
fn lambda(handler: Handler) -> String {
    let n = match handler {
        Handler::PickFruit => 1,
        Handler::DrinkFrom => 2,
        Handler::Search => 3,
        Handler::PickHerb => 4,
    };
    format!("{}$defineListeners${n}", sg::LISTENER_CLASS)
}

/// This binding's state.
#[derive(Default)]
pub struct GardenWorld {
    pub installed: bool,
    /// The submitted world pulses.
    pulses: Vec<(pulses::Handle, Pulse<P, P>)>,
    /// The "garden" logout listeners, by player.
    logout: HashMap<usize, Logout>,
    /// The elementals: node to id.
    elementals: HashMap<usize, i32>,
    /// The dialogue prototypes, one object per class.
    prototypes: Vec<(Dialogue, Plugin<Live>)>,
}

/// `world::sorceress_garden`'s Host over the live world.
pub struct Garden<'a> {
    live: &'a mut Live,
    /// The gate being handled (for `handleAutowalkDoor`).
    gate: Option<doors::Handle>,
    /// The dialogue being handled (for `end`).
    plugin: Option<Plugin<Live>>,
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Friendly => FacialExpression::Friendly,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
        Expr::Furious => FacialExpression::Furious,
        Expr::Thinking => FacialExpression::Thinking,
        Expr::OldNormal => FacialExpression::OldNormal,
    }
}

fn direction(d: rs09_game_core::direction::Direction) -> Direction {
    use rs09_game_core::direction::Direction as D;
    match d {
        D::North => Direction::North,
        D::East => Direction::East,
        D::South => Direction::South,
        D::West => Direction::West,
        D::NorthEast => Direction::NorthEast,
        D::SouthEast => Direction::SouthEast,
        D::SouthWest => Direction::SouthWest,
        D::NorthWest => Direction::NorthWest,
    }
}

impl Garden<'_> {
    fn new(live: &mut Live) -> Garden<'_> {
        Garden {
            live,
            gate: None,
            plugin: None,
        }
    }
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn entity(who: &Actor<P, P>) -> &P {
        match who {
            Actor::Player(p) | Actor::Npc(p, _) => p,
        }
    }
    fn call(&mut self, p: &P, call: super::agility::PlayerCall) -> Result<()> {
        let done = self.live.content_player_call(p, call);
        self.live.inner.drain(p);
        done.map_err(Error::Binding)
    }
    fn with_inventory<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let node = Self::node(p);
        let done = Ctx(self.live).with_container(&node, Held::Inventory, f);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    fn locks<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &action_locks::ActionLocks,
            &mut crate::world::player_walk::State,
        ) -> action_locks::Result<T>,
    ) -> Result<T> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        f(&locks, state).map_err(fail)
    }
    fn interpreter(&mut self, p: &P) -> d::Interpreter<Live> {
        self.live.interpreter_of(p)
    }
    fn quest<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut dyn crate::world::quests::Host,
            crate::world::quests::Player,
            i32,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let ordinal = super::super::quests::ordinal(sg::PRINCE_ALI_RESCUE).map_err(fail)?;
        let done = self
            .live
            .inner
            .quest_call(p, |h, me| f(h, me, ordinal))
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    /// OsmanDialogue reads the quest's stage only: any stage but 0 and 100
    /// is Prince Ali Rescue's own conversation, which is not ported.
    fn refuse_stage(stage: i32) -> Result<i32> {
        if stage == 0 || stage == 100 {
            return Ok(stage);
        }
        Err(Error::Binding(format!(
            "not ported in the live world: Prince Ali Rescue (OsmanDialogue at quest stage {stage}; \
             only its sq'irk conversation at stages 0 and 100 is live)"
        )))
    }
}

impl sg::Host for Garden<'_> {
    type P = P;
    type N = P;

    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()> {
        let handler = Shared::new(HandlerData {
            name: "SqirkJuicePlugin".into(),
            allowed_nodes: Some(allowed.to_vec()),
            dynamic: false,
            handler: JUICE_HANDLER,
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        let garden = &mut self.live.round.garden;
        let plugin = match garden.prototypes.iter().find(|(d, _)| *d == dialogue) {
            Some((_, plugin)) => plugin.clone(),
            None => {
                let plugin = Plugin::prototype(GardenTalk::new(dialogue));
                garden.prototypes.push((dialogue, plugin.clone()));
                plugin
            }
        };
        let registry = self.live.round.talk.registry.clone();
        registry.add(id, Some(&plugin)).map_err(fail)
    }
    fn define_plugin(&mut self, _: &str) -> Result<()> {
        // ClassScanner.definePlugin: the plugin's newInstance, which the
        // registrations that follow are.
        Ok(())
    }
    fn scenery_handler(&mut self, id: i32, key: &str, simple_name: &str) -> Result<()> {
        let (class, plugin) = match simple_name {
            "SorceressGardenObject" => (sg::GATE_CLASS, GardenPlugin::Gate),
            _ => (sg::APPRENTICE_PLUGIN_CLASS, GardenPlugin::Ladder),
        };
        let handler = option_handler::Handler::new(class, plugin);
        let definition = self.live.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn npc_handler(&mut self, id: i32, key: &str, _: &str) -> Result<()> {
        self.live
            .put_content_npc_handler(id, key, sg::APPRENTICE_PLUGIN_CLASS);
        Ok(())
    }
    fn on(&mut self, id: i32, kind: Kind, option: &str, handler: Handler) -> Result<()> {
        let kind = match kind {
            Kind::Scenery => LKind::Scenery,
        };
        let registry = self.live.item_actions.listeners.clone();
        let function = Function::new(FunctionKind::On, lambda(handler), GardenFn(handler));
        registry
            .add_ids(
                &Ctx(self.live),
                &[id],
                kind.ordinal(),
                &[option.encode_utf16().collect()],
                function,
            )
            .map_err(fail)
    }
    fn abstract_npc(&mut self, _: &[i32]) -> Result<()> {
        Ok(())
    }

    fn location(&mut self, p: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn set_location(&mut self, p: &P, [x, y, z]: Loc) -> Result<()> {
        let node = p.node();
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(
            &self.live.inner.state,
            node,
            slot,
            &doors::Location::new(x, y, z),
        )
        .map_err(fail)
    }
    fn active(&mut self, p: &P) -> Result<bool> {
        Ok(
            self.live.inner.players.contains_key(&p.node())
                && self.live.inner.node_active(p.node()),
        )
    }
    fn lock(&mut self, p: &P) -> Result<()> {
        self.locks(p, |locks, state| {
            locks.lock_forever(state, &mut action_locks::Clock)
        })
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.locks(p, |locks, _| {
            locks.unlock();
            Ok(())
        })
    }
    fn logout_listener(&mut self, p: &P, _: &str, listener: Logout) -> Result<()> {
        self.live.round.garden.logout.insert(p.node(), listener);
        Ok(())
    }
    fn remove_logout_listener(&mut self, p: &P, _: &str) -> Result<()> {
        self.live.round.garden.logout.remove(&p.node());
        Ok(())
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        combat_swing::Host::static_level(self.live, p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &P, skill: i32, experience: f64) -> Result<()> {
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, p, skill, experience, true);
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        player.inventory().contains_item(Some(&item)).map_err(fail)
    }
    fn contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn contain_items(&mut self, p: &P, ids: &[i32]) -> Result<bool> {
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().contain_items(ids))
    }
    fn amount(&mut self, p: &P, id: i32) -> Result<i32> {
        let item = self.item(id, 1);
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().free_slots())
    }
    fn refresh(&mut self, p: &P) -> Result<()> {
        self.with_inventory(p, |c, defs, ctx| c.refresh(None, defs, ctx))
    }
    fn open_overlay(&mut self, p: &P, id: i32) -> Result<()> {
        self.call(p, super::agility::PlayerCall::OpenOverlay(id))
    }
    fn close_overlay(&mut self, p: &P) -> Result<()> {
        self.call(p, super::agility::PlayerCall::CloseOverlay)
    }
    fn close_interfaces(&mut self, p: &P) -> Result<()> {
        self.call(p, super::agility::PlayerCall::CloseInterface)
    }
    fn minimap_state(&mut self, p: &P, state: i32) -> Result<()> {
        self.call(p, super::agility::PlayerCall::MinimapState(state))
    }
    fn teleport(&mut self, p: &P, location: Loc) -> Result<()> {
        self.live
            .set_teleport_location_of(p.node(), location)
            .map_err(Error::Binding)
    }
    fn dispatch_message(&mut self, p: &P, text: &str) -> Result<()> {
        let sent = self.live.inner.message(p, text).map_err(fail);
        self.live.inner.drain(p);
        sent
    }
    fn send_message(&mut self, p: &P, text: &str) -> Result<()> {
        // Player.sendMessage: packetDispatch.sendMessage.
        self.dispatch_message(p, text)
    }
    fn interaction_locked(&mut self, p: &P) -> Result<bool> {
        self.locks(p, |locks, state| {
            locks.is_kind_locked(
                action_locks::Kind::Interaction,
                state,
                &mut action_locks::Clock,
            )
        })
    }
    fn is_dead(&mut self, p: &P) -> Result<bool> {
        crate::world::npc_death::is_dead(self.live, &p.0).map_err(fail)
    }
    fn spoken_to_apprentice(&mut self, p: &P) -> Result<bool> {
        self.live
            .inner
            .with_profile(p, |profile| profile.saved.global.apprentice)
            .map_err(fail)
    }
    fn set_apprentice(&mut self, p: &P, value: bool) -> Result<()> {
        self.live
            .inner
            .with_profile(p, |profile| profile.saved.global.apprentice = value)
            .map_err(fail)
    }
    fn quest_stage(&mut self, p: &P) -> Result<i32> {
        let stage = self.quest(p, |h, me, quest| {
            crate::world::quests::api::get_quest_stage(h, me, quest)
        })?;
        Self::refuse_stage(stage)
    }
    fn set_quest_stage(&mut self, _: &P, stage: i32) -> Result<()> {
        // Only the quest stages' branches set a stage, and reading those
        // stages is refused first.
        Err(Error::Binding(format!(
            "not ported in the live world: Prince Ali Rescue (OsmanDialogue's setStage({stage}))"
        )))
    }
    fn has_requirement(&mut self, p: &P) -> Result<bool> {
        self.quest(p, |h, me, quest| {
            crate::world::quests::api::has_requirement(h, me, quest, true)
        })
    }
    fn autowalk_door(&mut self, p: &P, _: i32, _: Loc) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let gate = self.gate.clone().ok_or(Error::Null)?;
        let player = p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &gate).map_err(fail)?;
        let done = doors::autowalk(&mut opener, player, &gate, end)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }

    fn animate(&mut self, who: &Actor<P, P>, id: i32) -> Result<()> {
        let e = Self::entity(who).clone();
        let animation = crate::world::animation::Animation::new(id);
        self.live
            .entity_visualize(&e, Some(animation), None)
            .map_err(fail)
    }
    fn graphics(&mut self, who: &Actor<P, P>, [id, height, delay]: [i32; 3]) -> Result<()> {
        let e = Self::entity(who).clone();
        crate::world::combat_swing::Host::graphics(
            self.live,
            &e,
            crate::world::combat_swing::Graphics { id, height, delay },
        )
        .map_err(fail)
    }
    fn face(&mut self, who: &Actor<P, P>, target: Option<&Actor<P, P>>) -> Result<()> {
        let e = Self::entity(who).clone();
        let target = target.map(|t| Self::entity(t).clone());
        crate::world::combat_pulse::Host::face(self.live, &e, target.as_ref()).map_err(fail)
    }
    fn face_temporary(
        &mut self,
        who: &Actor<P, P>,
        target: &Actor<P, P>,
        ticks: i32,
    ) -> Result<()> {
        let e = Self::entity(who).clone();
        let target = Self::entity(target).clone();
        crate::world::combat_pulse::Host::face_temporary(self.live, &e, Some(&target), ticks)
            .map_err(fail)
    }
    fn send_chat(&mut self, who: &Actor<P, P>, text: &str) -> Result<()> {
        match who {
            Actor::Npc(n, _) => self
                .live
                .npc_chat(n.node(), text.to_owned())
                .map(|_| ())
                .map_err(fail),
            Actor::Player(_) => Err(Error::Binding(
                "not ported in the live world: Player.sendChat".into(),
            )),
        }
    }
    fn projectile(&mut self, npc: &P, _: i32, p: &P, graphic: i32) -> Result<()> {
        // Projectile.create(npc, player, id): heights 40 and 36, delay 41,
        // speed 46 + distance * 5, angle 5; then send().
        let projectile = self
            .live
            .projectile_speed_based(npc, p, graphic, 40, 36, 41, 5, 5.0)
            .map_err(fail)?;
        self.live.projectile_send(projectile).map_err(fail)
    }
    fn submit(&mut self, pulse: Pulse<P, P>) -> Result<()> {
        // `GameWorld.getPulser().submit(pulse)`.
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            "content.minigame.sorceress.Pulse".into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.garden.pulses.push((handle, pulse));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Index)
    }

    fn local_players(&mut self, [x, y, z]: Loc) -> Result<Vec<P>> {
        // RegionManager.getLocalPlayers(location): the rendering distance.
        crate::world::npc_behaviour::Host::local_players(
            self.live,
            doors::Location::new(x, y, z),
            15,
        )
        .map_err(fail)
    }
    fn projectile_clipped(&mut self, npc: &P, _: i32, p: &P) -> Result<bool> {
        crate::world::combat_pulse::handler::is_projectile_clipped(self.live, npc, Some(p), false)
            .map_err(fail)
    }
    fn base_configure(&mut self, _: &P, _: i32) -> Result<()> {
        // NPC.configure: the start-up world configured the spawned NPC.
        Ok(())
    }
    fn movement_path(&mut self, npc: &P, _: i32, path: &[Loc]) -> Result<()> {
        // configureMovementPath: the path, its index 0, path-bound.
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        let mut f = row.brain.fields.write();
        f.path = Some(Shared::new(
            path.iter()
                .map(|&[x, y, z]| Some(doors::Location::new(x, y, z)))
                .collect(),
        ));
        f.path_index = 0;
        f.path_bound = true;
        Ok(())
    }
    fn set_walks(&mut self, npc: &P, _: i32, walks: bool) -> Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        row.brain.fields.write().walks = walks;
        Ok(())
    }
    fn base_tick(&mut self, npc: &P, _: i32) -> Result<()> {
        self.live.npc_tick_of(npc).map_err(fail)
    }
    fn npc_location(&mut self, npc: &P) -> Result<Option<Loc>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(npc.node())
            .map_err(fail)?
            .map(|l| l.coordinates()))
    }
    fn npc_direction(&mut self, npc: &P) -> Result<Option<Direction>> {
        let actor = self.live.inner.state.actor(npc.node()).map_err(fail)?;
        Ok(actor.queue.entity().direction.map(direction))
    }

    fn open_dialogue(&mut self, p: &P, key: i32, args: &[i32]) -> Result<bool> {
        let interpreter = self.interpreter(p);
        let args: Vec<Arg<Live>> = args.iter().map(|v| Arg::Int(*v)).collect();
        let opened = interpreter.open(self.live, key, &args).map_err(fail);
        self.live.inner.drain(p);
        opened
    }
    fn send_dialogues(
        &mut self,
        p: &P,
        who: Speaker,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let expr = FacialExpression::or_unset(expr.map(expression));
        let sent = match who {
            Speaker::Player => interpreter
                .send_dialogues_for(self.live, Some(&Entity::Player(p.0.clone())), expr, &lines)
                .map(|_| ()),
            // `sendDialogues(npc, ...)` of a base NPC: its own id.
            Speaker::Npc(id) | Speaker::Id(id) => interpreter
                .send_dialogues(self.live, id, expr, false, &lines)
                .map(|_| ()),
        };
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_dialogue(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(options);
        let sent = interpreter
            .send_options(self.live, Some(text(title)), &lines)
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_item_message(&mut self, p: &P, item: i32, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter
            .send_item_message_id(self.live, item, &lines)
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn close(&mut self, p: &P) -> Result<()> {
        // DialoguePlugin.end: `interpreter.close()`.
        let ended = match self.plugin.clone() {
            Some(plugin) => plugin.end(self.live).map_err(fail),
            None => {
                let interpreter = self.interpreter(p);
                interpreter.close(self.live).map(|_| ()).map_err(fail)
            }
        };
        self.live.inner.drain(p);
        ended
    }
}

fn dialogue_error(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("{class}: {other:?}")),
    }
}

/// One of the content's dialogue classes as a native DialoguePlugin.
pub struct GardenTalk {
    dialogue: Dialogue,
    talk: Mutex<Talk<P>>,
}
impl GardenTalk {
    fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            talk: Mutex::new(Talk::new(dialogue)),
        }
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Garden<'_>, &P, &mut Talk<P>) -> Result<T>,
    ) -> d::Result<T> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut talk = self.talk.lock().map_err(|_| d::Error::Null)?.clone();
        let mut h = Garden {
            live: host,
            gate: None,
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &player, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.talk.lock().map_err(|_| d::Error::Null)? = talk;
        result.map_err(|e| dialogue_error(self.dialogue.class_name(), e))
    }
}
impl PluginBody<Live> for GardenTalk {
    fn class_name(&self) -> &str {
        self.dialogue.class_name()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(self.dialogue.ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, GardenTalk::new(self.dialogue)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let args: Vec<sg::Arg<P>> = args
            .iter()
            .map(|a| match a {
                Arg::Npc(n) => {
                    let id = host.inner.npcs.rows.get(&n.node()).map_or(-1, |r| r.id);
                    sg::Arg::Npc(n.clone(), id)
                }
                Arg::Int(v) => sg::Arg::Int(*v),
                _ => sg::Arg::Other,
            })
            .collect();
        if let Some(sg::Arg::Npc(n, _)) = args.first() {
            this.set_npc(Some(n.clone()));
        }
        self.run(host, this, |h, p, talk| talk.open(h, p, &args))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, talk| talk.handle(h, p, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// GardenObjectsPlugin's `defineListeners`, SorceressApprenticePlugin's
    /// `newInstance`, the dialogue classes' `init()` and
    /// SorceressElementalNPC's `configure` on the spawned elementals, as
    /// the class scan names them.
    pub fn install_sorceress_garden(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let err = |class: &str, e: Error| format!("{class}: {e:?}");
        if interfaces.contains(&sg::LISTENER_CLASS) {
            sg::define_listeners(&mut Garden::new(self)).map_err(|e| err(sg::LISTENER_CLASS, e))?;
            self.round.garden.installed = true;
        }
        for class in initializable {
            let dialogue = match class {
                sg::DEL_MONTY_CLASS => Dialogue::DelMonty,
                sg::OSMAN_CLASS => Dialogue::Osman,
                sg::SORCERESS_CLASS => Dialogue::Sorceress,
                sg::APPRENTICE_PLUGIN_CLASS => {
                    sg::apprentice_new_instance(&mut Garden::new(self))
                        .map_err(|e| err(class, e))?;
                    continue;
                }
                sg::ELEMENTAL_CLASS => {
                    let ids = sg::elemental_ids();
                    let elementals: Vec<(P, i32)> = self
                        .inner
                        .npcs
                        .rows
                        .iter()
                        .filter(|(_, row)| ids.contains(&row.id))
                        .map(|(node, row)| (*node, row.id))
                        .collect::<Vec<_>>()
                        .into_iter()
                        .filter_map(|(node, id)| {
                            self.inner.state.retain_node(node).ok().map(|h| (P(h), id))
                        })
                        .collect();
                    for (npc, id) in elementals {
                        sg::configure(&mut Garden::new(self), &npc, id)
                            .map_err(|e| err(class, e))?;
                        self.round.garden.elementals.insert(npc.node(), id);
                    }
                    continue;
                }
                _ => continue,
            };
            sg::init_dialogue(&mut Garden::new(self), dialogue).map_err(|e| err(class, e))?;
        }
        Ok(())
    }

    /// A handler of `defineListeners` on its node.
    pub fn garden_on(&mut self, handler: Handler, player: &Node, node: &Node) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(Error::Binding("a garden handler without a player".into()));
        };
        let id = match node {
            Node::Scenery(object) => object.read().id,
            _ => return Err(Error::Cast),
        };
        let p = P(player.clone());
        let result = sg::handle(&mut Garden::new(self), handler, &p, id);
        self.inner.drain(&p);
        result
    }

    /// SorceressGardenObject's or SorceressApprenticePlugin's scenery
    /// `handle(player, node, option)`.
    pub fn garden_scenery(
        &mut self,
        plugin: GardenPlugin,
        p: &P,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let (id, at) = {
            let o = object.read();
            (o.id, o.location.coordinates())
        };
        let mut h = Garden::new(self);
        h.gate = Some(object.clone());
        let result = match plugin {
            GardenPlugin::Gate => sg::gate(&mut h, p, id, at),
            GardenPlugin::Ladder => sg::apprentice_option(&mut h, p, None, option),
        };
        self.inner.drain(p);
        result
    }

    /// SorceressApprenticePlugin's NPC `handle(player, node, option)`.
    pub fn garden_apprentice(&mut self, p: &P, npc: &P, option: &str) -> Result<bool> {
        let id = self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
        let result = sg::apprentice_option(&mut Garden::new(self), p, Some((npc, id)), option);
        self.inner.drain(p);
        result
    }

    /// SqirkJuicePlugin's `handle(event)`: the used item.
    pub fn garden_juice(&mut self, p: &P, used: i32) -> Result<bool> {
        let result = sg::juice(&mut Garden::new(self), p, used);
        self.inner.drain(p);
        result
    }

    /// The player's "garden" logout listener, if it has one.
    pub fn garden_logout_listener(&mut self, p: &P) -> std::result::Result<(), String> {
        let Some(listener) = self.round.garden.logout.remove(&p.node()) else {
            return Ok(());
        };
        sg::logout(&mut Garden::new(self), p, listener).map_err(|e| format!("{e:?}"))
    }

    /// SorceressElementalNPC's `tick()`: `Some` when the NPC is one.
    pub fn elemental_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let id = *self.round.garden.elementals.get(&npc.node())?;
        let result = sg::tick(&mut Garden::new(self), npc, id);
        self.drain_all();
        Some(result.map_err(|e| crate::world::npc::Error::Binding(format!("{e:?}"))))
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn garden_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.garden.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut task) = pulses.remove(at);
        let owner = task.player();
        // `Pulse.hasInactiveNode()` of a `Pulse(delay, player)`; a pulse
        // without a checked node whose player left has no one to act on.
        let present = self.inner.players.contains_key(&owner.node());
        if !present || (task.check().is_some() && !self.inner.node_active(owner.node())) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let result = task.pulse(&mut Garden::new(self));
        self.drain_all();
        match result {
            Ok(false) => {
                self.round.garden.pulses.push((handle, task));
                Some(Ok(false))
            }
            Ok(true) => {
                pulses::stop_base(&handle);
                Some(Ok(true))
            }
            Err(e) => {
                // Pulse.update catches the body's exception and stops.
                pulses::stop_base(&handle);
                Some(Err(e))
            }
        }
    }

    /// A player removed from the world: its pulses stop.
    pub fn garden_forget(&mut self, node: usize) {
        self.round.garden.pulses.retain(|(handle, task)| {
            let mine = task.player().node() == node;
            if mine {
                pulses::stop_base(handle);
            }
            !mine
        });
        self.round.garden.logout.remove(&node);
    }
}
