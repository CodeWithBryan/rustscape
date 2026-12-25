//! Dragon Slayer's content in the live world (`world::dragon_slayer`, corpus
//! `fixtures/dragon-slayer`): DragonSlayerPlugin on its scenery, item and
//! NPC definitions' keys (with its `getDestination`, run in the walk host),
//! CrandorMapPlugin and DSMagicDoorPlugin as UseWithHandlers, DSListeners'
//! cell door and Wormbrain's destination in the InteractionListeners
//! registry, `handleMagicDoor`'s and ElvargNPC's pulses on the world
//! pulser, and the NPC classes' `finalizeDeath` (the maze keys, the zombie
//! rats', Wormbrain's and Melzar's drops, Elvarg's head), ElvargNPC's
//! `commenceDeath` and the `isAttackable` checks of WormbrainNPC and
//! ElvargNPC on the spawned NPCs of their ids.
//!
//! [`Ds`] answers the library's Host over this world. The quest stage is
//! the quest framework's (world::live::quests), the saved flags and planks
//! the player's saved quest data (player/saved_data).
//!
//! Named deviations: the NPC classes are the start-up world's spawned NPCs
//! of their ids (constructed as base NPCs); their members run where the
//! base NPC's do. MeldarMadNPC's `init` levels, its tick chatter and both
//! swing handlers (MeldarSwingHandler's cabbages and spells,
//! ElvargCombatSwingHandler's dragonfire) are not ported: Melzar and Elvarg
//! fight as their definitions' plain NPCs. ForceMovement's deprecated
//! constructor-and-`run(player, 10)` is the static `run` with path speed 10
//! (the same walk animation, direction and speeds).
use super::{super::host::Live, Ctx, Node as INode, P, doors::Opener};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        dialogue::FacialExpression,
        doors,
        dragon_slayer::{
            self as ds, Class, Container, Direction, Error, Kind, Loc, Node, Pulse, PulseKind,
            Result, Scenery, Style, Who,
        },
        interaction_listeners::{Function, FunctionKind},
        packet_handlers::{Container as Held, use_with::HandlerData},
        scenery as builder,
    },
};
use rs09_game_core::direction::Direction as WorldDirection;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler ids of CrandorMapPlugin and DSMagicDoorPlugin
/// (items::milking dispatches them).
pub const MAP_HANDLER: usize = 90;
pub const DOOR_HANDLER: usize = 91;

/// DSMagicDoorPlugin's `getDestination` as the function of a movement's
/// destination override (`Approaches::destinations`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicDoorDestination;
impl crate::world::component_objects::NativeObject for MagicDoorDestination {}

/// DragonSlayerPlugin's handler object on the definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsPlugin;
impl option_handler::NativeOptionHandler for DsPlugin {}

/// DSListeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DsListener {
    /// `on(CELL_DOOR_40184, SCENERY, "open")`.
    CellDoor,
    /// `setDest(NPC, [745], "talk-to")`.
    WormbrainDest,
}
impl crate::world::component_objects::NativeObject for DsListener {}
pub const LISTENERS_CLASS: &str = "content.region.misthalin.varrock.quest.dragonslayer.DSListeners";
/// The quest class whose `newInstance` defines the plugins.
pub const QUEST_CLASS: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";
pub const ELVARG_CLASS: &str = "content.region.misthalin.varrock.quest.dragonslayer.ElvargNPC";

/// This binding's state.
#[derive(Default)]
pub struct DsWorld {
    /// The submitted world pulses, with the player each was made for.
    pulses: Vec<(pulses::Handle, P, Pulse<P>)>,
    /// The NPC classes the scan registered.
    pub classes: Vec<Class>,
}

/// `world::dragon_slayer`'s Host over the live world.
pub struct Ds<'a> {
    live: &'a mut Live,
}

fn world_direction(d: Direction) -> WorldDirection {
    match d {
        Direction::NorthWest => WorldDirection::NorthWest,
        Direction::North => WorldDirection::North,
        Direction::NorthEast => WorldDirection::NorthEast,
        Direction::West => WorldDirection::West,
        Direction::East => WorldDirection::East,
        Direction::SouthWest => WorldDirection::SouthWest,
        Direction::South => WorldDirection::South,
        Direction::SouthEast => WorldDirection::SouthEast,
    }
}

fn library_direction(d: WorldDirection) -> Direction {
    match d {
        WorldDirection::NorthWest => Direction::NorthWest,
        WorldDirection::North => Direction::North,
        WorldDirection::NorthEast => Direction::NorthEast,
        WorldDirection::West => Direction::West,
        WorldDirection::East => Direction::East,
        WorldDirection::SouthWest => Direction::SouthWest,
        WorldDirection::South => Direction::South,
        WorldDirection::SouthEast => Direction::SouthEast,
    }
}

/// The library's view of a scene object.
pub fn scenery_of(object: &doors::Handle) -> Scenery {
    let o = object.read();
    Scenery {
        id: o.id,
        at: o.location.coordinates(),
        rotation: o.rotation,
    }
}

impl Ds<'_> {
    pub(crate) fn new(live: &mut Live) -> Ds<'_> {
        Ds { live }
    }
    fn item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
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
        let node = INode::Player(p.0.clone());
        let done = Ctx(self.live).with_container(&node, Held::Inventory, f);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    /// The scene's object of the library's scenery (the one there with the
    /// id), or a new one constructed for a SceneryBuilder call.
    fn object(&mut self, s: &Scenery) -> Result<Option<doors::Handle>> {
        let [x, y, z] = s.at;
        let walk = &mut self.live.walk;
        let found = walk
            .scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)?;
        Ok(found.filter(|o| o.read().id == s.id))
    }
    fn api<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut crate::world::live::ported::content_api::LiveApi<'_>,
            &crate::world::live::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(p);
        result
    }
    fn quest_stage_of(&mut self, p: &P, quest: &str) -> Result<i32> {
        let ordinal = super::super::quests::ordinal(quest).map_err(fail)?;
        let done = self
            .live
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::api::get_quest_stage(h, me, ordinal)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn who_node(w: &Who<P, P>) -> P {
        match w {
            Who::Player(p) | Who::Npc(p) => p.clone(),
        }
    }
    fn face_at(&mut self, who: &P, [x, y, z]: Loc) -> Result<()> {
        let at = doors::Location::new(x, y, z);
        if self.live.inner.is_npc_node(who.node()) {
            return self
                .live
                .npc_face_location(who.node(), Some(at))
                .map(|_| ())
                .map_err(fail);
        }
        self.live
            .inner
            .canonical(who)
            .player
            .masks()
            .face_location(Some(at))
            .map(|_| ())
            .map_err(fail)
    }
    fn ds_data<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut Live,
            &crate::world::dialogue::NodeHandle,
        ) -> crate::world::dialogue::Result<T>,
    ) -> Result<T> {
        f(self.live, &p.0).map_err(fail)
    }
    fn replace(&mut self, remove: &Scenery, to: &Scenery) -> Result<()> {
        let Some(old) = self.object(remove)? else {
            return Err(Error::Binding(format!(
                "SceneryBuilder.replace: no scenery {} at {:?}",
                remove.id, remove.at
            )));
        };
        let (location, shape) = {
            let o = old.read();
            (o.location.clone(), o.shape)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            to.id,
            location,
            shape,
            to.rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&old),
            Some(&construct),
            builder::ReplaceMode::default(),
        )
        .map(|_| ())
        .map_err(fail)
    }
}

impl ds::Host for Ds<'_> {
    type P = P;
    type N = P;

    fn option_handler(&mut self, kind: Kind, id: i32, option: &str, _: Class) -> Result<()> {
        let key = format!("option:{option}");
        let handler = || option_handler::Handler::new(ds::PLUGIN_CLASS, DsPlugin);
        match kind {
            Kind::Scenery => {
                let definition = self.live.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    key,
                    crate::definitions::property::Property::OptionHandler(handler()),
                );
            }
            Kind::Item => {
                self.live.inner.items.for_id(id).write().handlers.insert(
                    key,
                    crate::definitions::property::Property::OptionHandler(handler()),
                );
            }
            Kind::Npc => self
                .live
                .put_content_npc_handler(id, &key, ds::PLUGIN_CLASS),
        }
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()> {
        let handler = Shared::new(HandlerData {
            name: class.simple_name().into(),
            allowed_nodes: Some(allowed.to_vec()),
            dynamic: false,
            handler: if class == Class::CrandorMap {
                MAP_HANDLER
            } else {
                DOOR_HANDLER
            },
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn abstract_npc(&mut self, class: Class, _: &[i32]) -> Result<()> {
        // The spawned NPCs of the class's ids answer its overrides.
        let classes = &mut self.live.round.dragon_slayer.classes;
        if !classes.contains(&class) {
            classes.push(class);
        }
        Ok(())
    }
    fn on_scenery(&mut self, id: i32, options: &[&str]) -> Result<()> {
        let registry = self.live.item_actions.listeners.clone();
        let casing = super::super::global::RootCasing;
        let options: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let function = Function::new(
            FunctionKind::On,
            format!("{LISTENERS_CLASS}$defineListeners$1"),
            DsListener::CellDoor,
        );
        registry
            .add_ids(
                &casing,
                &[id],
                crate::world::interaction_listeners::Kind::Scenery.ordinal(),
                &options,
                function,
            )
            .map_err(fail)
    }
    fn set_dest_npc(&mut self, ids: &[i32], options: &[&str]) -> Result<()> {
        let registry = self.live.item_actions.listeners.clone();
        let casing = super::super::global::RootCasing;
        let options: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let function = Function::new(
            FunctionKind::Destination,
            format!("{LISTENERS_CLASS}$defineListeners$2"),
            DsListener::WormbrainDest,
        );
        registry
            .add_destinations(
                &casing,
                crate::world::interaction_listeners::Kind::Npc.ordinal(),
                Some(ids),
                &options,
                function,
            )
            .map_err(fail)
    }
    fn define_plugin(&mut self, _: &str) -> Result<()> {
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
    fn quest_stage(&mut self, p: &P) -> Result<i32> {
        self.quest_stage_of(
            p,
            crate::world::content::varrock::dragon_slayer::DRAGON_SLAYER,
        )
    }
    fn api_quest_stage(&mut self, p: &P, quest: &str) -> Result<i32> {
        self.quest_stage_of(p, quest)
    }
    fn contains_item(&mut self, p: &P, c: Container, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        match c {
            Container::Inventory => player.inventory().contains_item(Some(&item)).map_err(fail),
            Container::Bank => player
                .bank()
                .container()
                .contains_item(Some(&item))
                .map_err(fail),
        }
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn ground_create(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        let item = self.item(id, amount);
        self.live.content_drop(&item, &p.0).map_err(fail)
    }
    fn ground_create_at(
        &mut self,
        p: Option<&P>,
        id: i32,
        amount: i32,
        [x, y, z]: Loc,
    ) -> Result<()> {
        let item = self.item(id, amount);
        self.live
            .ground_create(
                item,
                Some(doors::Location::new(x, y, z)),
                p.map(|p| p.0.clone()),
            )
            .map(drop)
            .map_err(fail)
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        let sent = self.live.inner.message(p, text).map_err(fail);
        self.live.inner.drain(p);
        sent
    }
    fn api_message(&mut self, p: &P, text: &str) -> Result<()> {
        let lines = crate::world::content_api::ui::split_lines(text, 86).map_err(fail)?;
        for line in lines {
            self.live.inner.message(p, &line).map_err(fail)?;
        }
        self.live.inner.drain(p);
        Ok(())
    }
    fn autowalk_door(&mut self, p: &P, door: &Scenery) -> Result<()> {
        let object = self.object(door)?.ok_or(Error::Null)?;
        let player = p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &object).map_err(fail)?;
        let done = doors::autowalk(&mut opener, player, &object, end)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn climb(&mut self, p: &P, animation: i32, to: Loc) -> Result<()> {
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(animation),
            to,
            &[],
        );
        self.live.inner.drain(p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn climb_ladder(&mut self, p: &P, ladder: &Scenery, option: &str) -> Result<()> {
        let ladder = self.object(ladder)?.ok_or(Error::Null)?;
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(ladder)),
            Some(option),
        );
        self.live.inner.drain(p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn force_movement(
        &mut self,
        p: &P,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
    ) -> Result<()> {
        let direction = crate::world::force_movement::direction(start, end);
        self.live
            .force_movement_run(p, start, end, animation, direction, speed)
            .map_err(fail)
    }
    fn agility_walk(&mut self, p: &P, start: Loc, end: Loc) -> Result<()> {
        let walk = crate::world::agility::Walk {
            course_index: 0,
            start,
            end,
            animation: None,
            experience: 0.0,
            message: None,
            infinite_run: false,
        };
        self.live.agility_walk(p, walk).map_err(fail)
    }
    fn finish_karamja_task(&mut self, p: &P, level: i32, index: i32) -> Result<()> {
        let done = self
            .live
            .diary_finish_task(p, "KARAMJA", level, index)
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn ds_attribute(&mut self, p: &P, name: &str) -> Result<bool> {
        self.ds_data(p, |l, n| {
            crate::world::content::varrock::ds_data::Host::ds_attribute(l, n, name)
        })
    }
    fn set_ds_attribute(&mut self, p: &P, name: &str, value: bool) -> Result<()> {
        self.ds_data(p, |l, n| {
            crate::world::content::varrock::ds_data::Host::set_ds_attribute(l, n, name, value)
        })
    }
    fn ds_item(&mut self, p: &P, name: &str) -> Result<bool> {
        self.ds_data(p, |l, n| {
            crate::world::content::varrock::ds_data::Host::ds_item(l, n, name)
        })
    }
    fn set_ds_item(&mut self, p: &P, index: usize) -> Result<()> {
        self.live
            .inner
            .with_profile(p, |profile| {
                if let Some(flag) = profile.saved.quest.dragon_slayer.get_mut(index) {
                    *flag = true;
                }
            })
            .map_err(fail)
    }
    fn ds_planks(&mut self, p: &P) -> Result<i32> {
        self.ds_data(p, |l, n| {
            crate::world::content::varrock::ds_data::Host::ds_planks(l, n)
        })
    }
    fn set_ds_planks(&mut self, p: &P, planks: i32) -> Result<()> {
        self.ds_data(p, |l, n| {
            crate::world::content::varrock::ds_data::Host::set_ds_planks(l, n, planks)
        })
    }
    fn set_varp(&mut self, p: &P, varp: i32, value: i32) -> Result<()> {
        // ContentAPI setVarp(player, varp, value): save false.
        let done = self
            .live
            .inner
            .variables(p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), varp, value, false)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        self.api(p, |h, n| {
            crate::world::content_api::ui::open_interface(h, n, id)
        })
    }
    fn scenery_animation(&mut self, p: &P, object: Option<&Scenery>, animation: i32) -> Result<()> {
        // sendSceneryAnimation(object, animation): the AnimateObjectPacket to
        // the player alone.
        let object = object.ok_or(Error::Null)?;
        let found = self.object(object)?.ok_or(Error::Null)?;
        let animated = {
            let o = found.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        let last = self
            .live
            .inner
            .canonical(p)
            .render
            .read()
            .last_scene
            .clone()
            .map(|l| l.coordinates());
        let frame = crate::world::command_packets::animate_object(animated, animation, last)
            .map_err(fail)?;
        let (origin, rest) = frame.payload.split_at(2);
        let (opcode, body) = rest.split_first().ok_or(Error::Null)?;
        let zone = rs09_protocol::game::Frame {
            opcode: frame.opcode,
            payload: origin.to_vec(),
        };
        let anim = rs09_protocol::game::Frame {
            opcode: *opcode,
            payload: body.to_vec(),
        };
        self.live.inner.queue_native(p, zone);
        self.live.inner.queue_native(p, anim);
        Ok(())
    }
    fn face(&mut self, p: &P, n: &P) -> Result<()> {
        self.live.entity_face(p, Some(n)).map_err(fail)
    }
    fn player_attack(&mut self, p: &P, n: &P) -> Result<()> {
        self.live.combat_attack(p, n).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self
            .live
            .inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }

    fn send_dialogue(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_item_message(&mut self, p: &P, id: i32, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let item = self.item(id, 1);
        let sent = interpreter
            .send_item_message(self.live, &item, &lines)
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_npc_dialogues(&mut self, p: &P, n: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let id = self
            .live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .map(|row| row.id)
            .ok_or(Error::Null)?;
        let sent = interpreter
            .send_dialogues(
                self.live,
                id,
                FacialExpression::or_unset(None),
                false,
                &lines,
            )
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn open_dialogue(&mut self, p: &P, key: i32, npc: Option<&P>, flag: bool) -> Result<()> {
        use crate::world::dialogue::Arg as DArg;
        let interpreter = self.live.interpreter_of(p);
        let mut args: Vec<DArg<Live>> = vec![];
        if let Some(n) = npc {
            args.push(DArg::Npc(n.clone()));
        }
        if flag {
            args.push(DArg::Bool(true));
        }
        let opened = interpreter
            .open(self.live, key, &args)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(p);
        opened
    }

    fn animate(&mut self, who: &Who<P, P>, id: i32) -> Result<()> {
        let animation = crate::world::animation::Animation::new(id);
        let node = Self::who_node(who);
        self.live
            .entity_visualize(&node, Some(animation), None)
            .map_err(fail)
    }
    fn face_location(&mut self, who: &Who<P, P>, at: Loc) -> Result<()> {
        let node = Self::who_node(who);
        self.face_at(&node, at)
    }
    fn lock(&mut self, who: &Who<P, P>, ticks: Option<i32>) -> Result<()> {
        let node = Self::who_node(who);
        // Entity.lock(): the lock without an end (Integer.MAX_VALUE), as
        // the activity host's: a timed lock of i32::MAX ticks would wrap
        // the clock past tick zero and unlock at once.
        let Some(ticks) = ticks else {
            let state = &mut self.live.inner.state;
            let locks = state.locks(&node.0).map_err(fail)?;
            return locks
                .lock_forever(state, &mut crate::world::action_locks::Clock)
                .map_err(fail);
        };
        self.api(&node, |h, n| {
            crate::world::content_api::state::lock(h, n, ticks)
        })
    }
    fn unlock(&mut self, who: &Who<P, P>) -> Result<()> {
        // Entity.unlock(): locks.unlock(), as the activity host's (the
        // ContentAPI binding does not bind Entity.unlock).
        let node = Self::who_node(who);
        let state = &mut self.live.inner.state;
        state.locks(&node.0).map_err(fail)?.unlock();
        Ok(())
    }

    fn npc_id(&mut self, n: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn npc_location(&mut self, n: &P) -> Result<Loc> {
        ds::Host::location(self, n)
    }
    fn npc_centre(&mut self, n: &P) -> Result<Loc> {
        // getCenterLocation(): the location plus half the size.
        let [x, y, z] = ds::Host::location(self, n)?;
        let size = self
            .live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .map(|row| row.definition.read().size)
            .unwrap_or(1);
        let offset = size >> 1;
        Ok([x + offset, y + offset, z])
    }
    fn npc_attack(&mut self, n: &P, p: &P) -> Result<()> {
        self.live.combat_attack(n, p).map_err(fail)
    }
    fn open_shop(&mut self, n: &P, p: &P) -> Result<()> {
        self.live.npc_open_shop(n, p).map(|_| ()).map_err(fail)
    }
    fn send_chat(&mut self, n: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(n.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn set_direction(&mut self, n: &P, d: Direction) -> Result<()> {
        let actor = self.live.inner.state.actor(n.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction = Some(world_direction(d));
        Ok(())
    }
    fn direction(&mut self, n: &P) -> Result<Direction> {
        let actor = self.live.inner.state.actor(n.node()).map_err(fail)?;
        let d = actor.queue.entity().direction;
        Ok(d.map_or(Direction::South, library_direction))
    }
    fn set_level(&mut self, _: &P, _: i32, _: i32) -> Result<()> {
        Err(fail(crate::world::content::refused(
            "MeldarMadNPC.init's levels",
        )))
    }
    fn super_init(&mut self, _: &P) -> Result<()> {
        Ok(())
    }
    fn super_finalize_death(&mut self, n: &P, killer: Option<&Who<P, P>>) -> Result<()> {
        let killer = killer.map(Self::who_node).ok_or(Error::Null)?;
        crate::world::npc_death::npc_finalize_death(self.live, &n.0, &killer.0).map_err(fail)
    }
    fn super_tick_actions(&mut self, _: &P) -> Result<()> {
        Ok(())
    }
    fn super_attackable(
        &mut self,
        n: &P,
        entity: &Who<P, P>,
        style: Option<Style>,
        message: bool,
    ) -> Result<bool> {
        let attacker = Self::who_node(entity);
        let style = style.map(|s| match s {
            Style::Melee => crate::world::combat_swing::CombatStyle::Melee,
            Style::Range => crate::world::combat_swing::CombatStyle::Range,
            Style::Magic => crate::world::combat_swing::CombatStyle::Magic,
        });
        crate::world::npc_behaviour::combat::is_attackable(self.live, n, &attacker, style, message)
            .map_err(fail)
    }
    fn is_dead(&mut self, _: &P) -> Result<bool> {
        Err(fail(crate::world::content::refused(
            "MeldarMadNPC.handleTickActions",
        )))
    }
    fn is_attacking(&mut self, _: &P) -> Result<bool> {
        Err(fail(crate::world::content::refused(
            "MeldarMadNPC.handleTickActions",
        )))
    }

    fn get_object(&mut self, [x, y, z]: Loc) -> Result<Option<Scenery>> {
        let walk = &mut self.live.walk;
        let found = walk
            .scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)?;
        Ok(found.map(|o| scenery_of(&o)))
    }
    fn local_npcs(&mut self, [x, y, z]: Loc) -> Result<Vec<P>> {
        let nodes = self
            .live
            .local(
                doors::Location::new(x, y, z),
                15,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(fail)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn scenery_centre(&mut self, object: &Scenery) -> Result<Loc> {
        // getCenterLocation(): the location plus half the definition's size.
        let definition = self.live.walk.scene.definitions.for_id(object.id);
        let (sx, sy) = {
            let d = definition.read();
            (d.size_x, d.size_y)
        };
        let (sx, sy) = if object.rotation % 2 == 1 {
            (sy, sx)
        } else {
            (sx, sy)
        };
        let [x, y, z] = object.at;
        Ok([x + (sx >> 1), y + (sy >> 1), z])
    }
    fn scenery_replace(&mut self, remove: &Scenery, construct: &Scenery) -> Result<()> {
        self.replace(remove, construct)
    }
    fn scenery_add(&mut self, object: &Scenery) -> Result<()> {
        let [x, y, z] = object.at;
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            object.id,
            doors::Location::new(x, y, z),
            10,
            object.rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(&construct), -1, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn scenery_remove(&mut self, object: Option<&Scenery>) -> Result<()> {
        let object = object.ok_or(Error::Null)?;
        let Some(found) = self.object(object)? else {
            return Ok(());
        };
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(&found))
            .map(|_| ())
            .map_err(fail)
    }
    fn submit(&mut self, p: &P, pulse: Pulse<P>) -> Result<()> {
        let class = match pulse.kind {
            PulseKind::MagicDoor { .. } => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer$Companion$handleMagicDoor$1"
            }
            PulseKind::ElvargFace { .. } => {
                "content.region.misthalin.varrock.quest.dragonslayer.ElvargNPC$1"
            }
            PulseKind::ElvargHead { .. } => {
                "content.region.misthalin.varrock.quest.dragonslayer.ElvargNPC$2"
            }
        };
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .round
            .dragon_slayer
            .pulses
            .push((handle, p.clone(), pulse));
        Ok(())
    }
    fn random(&mut self, a: i32, b: Option<i32>) -> Result<i32> {
        // RandomFunction.random(a, b) (b exclusive) and random(a).
        let (low, n) = match b {
            Some(b) => (a, b - a),
            None => (0, a),
        };
        if n <= 0 {
            return Ok(low);
        }
        self.live
            .inner
            .generators
            .shared_next_int(n)
            .map(|v| low + v)
            .ok_or_else(|| Error::Binding("RandomFunction.random bound".into()))
    }
}

impl Live {
    /// The classes' registrations as the class scan names them: DragonSlayer's
    /// `newInstance` definitions when it names the quest, ElvargNPC (scanned
    /// on its own too), DSListeners when scan.contentInterfaces names it.
    pub fn install_dragon_slayer(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let err = |class: Class, e: Error| format!("{}: {e:?}", class.simple_name());
        for name in initializable {
            if name == QUEST_CLASS {
                for class in Class::ALL {
                    if class == Class::Listeners {
                        continue;
                    }
                    ds::define(&mut Ds::new(self), class).map_err(|e| err(class, e))?;
                }
                // definePlugins' DragonSlayerCutscene: ActivityManager.register,
                // whose register() defines DSNedDialogue (super::super::ds_cutscene).
                self.register_dragon_slayer_cutscene()?;
            } else if name == ELVARG_CLASS {
                ds::define(&mut Ds::new(self), Class::Elvarg).map_err(|e| err(Class::Elvarg, e))?;
            }
        }
        if interfaces.contains(&LISTENERS_CLASS) {
            ds::define(&mut Ds::new(self), Class::Listeners)
                .map_err(|e| err(Class::Listeners, e))?;
        }
        Ok(())
    }

    /// DragonSlayerPlugin's `handle(player, node, option)` on a scenery.
    pub fn ds_scenery(&mut self, p: &P, object: &doors::Handle, option: &str) -> Result<bool> {
        let node = Node::Scenery(scenery_of(object));
        let result = ds::plugin(&mut Ds::new(self), p, &node, option);
        self.inner.drain(p);
        result
    }
    /// DragonSlayerPlugin's `handle(player, node, option)` on an item.
    pub fn ds_item_option(&mut self, p: &P, id: i32, option: &str) -> Result<bool> {
        let result = ds::plugin(&mut Ds::new(self), p, &Node::Item(id), option);
        self.inner.drain(p);
        result
    }
    /// DragonSlayerPlugin's `handle(player, node, option)` on an NPC.
    pub fn ds_npc_option(&mut self, p: &P, npc: &P, option: &str) -> Result<bool> {
        let result = ds::plugin(&mut Ds::new(self), p, &Node::Npc(npc.clone()), option);
        self.inner.drain(p);
        result
    }
    /// DSMagicDoorPlugin's `getDestination(player, node)` for the
    /// use-with movement pulse of `player`: a destination override token
    /// whose tile is the door's (cleared at the arrival, as setDest's).
    pub fn magic_door_destination_token(
        &mut self,
        player: crate::world::player_walk::Node,
    ) -> usize {
        let [x, y, z] = ds::magic_door_destination();
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Destination,
            "DSMagicDoorPlugin",
            MagicDoorDestination,
        );
        let approaches = &mut self.walk.approaches;
        approaches.next_token = approaches.next_token.wrapping_add(1);
        let token = approaches.next_token;
        if let Some(old) = approaches.player_tokens.insert(player, token) {
            approaches.destinations.remove(&old);
        }
        approaches
            .destinations
            .insert(token, (function, Some(doors::Location::new(x, y, z))));
        token
    }
    /// DragonSlayerPlugin's `getDestination(player, node)`.
    pub fn ds_destination(&mut self, p: &P, target: &Node<P>) -> Result<Option<Loc>> {
        ds::destination(&mut Ds::new(self), p, target)
    }
    /// CrandorMapPlugin's or DSMagicDoorPlugin's `handle(event)`.
    pub fn ds_use(&mut self, handler: usize, p: &P, used: i32) -> Result<bool> {
        let mut h = Ds::new(self);
        let result = if handler == MAP_HANDLER {
            ds::crandor_map(&mut h, p)
        } else {
            ds::magic_door_use(&mut h, p, used)
        };
        self.inner.drain(p);
        result
    }
    /// DSListeners' `on` lambda.
    pub fn ds_listener_on(&mut self, p: &P) -> Result<bool> {
        let result = ds::cell_door(&mut Ds::new(self), p);
        self.inner.drain(p);
        result
    }
    /// DSListeners' `setDest` lambda.
    pub fn ds_listener_dest(&mut self, p: &P, npc: &P) -> Result<Loc> {
        ds::wormbrain_destination(&mut Ds::new(self), p, npc)
    }

    /// The registered class of an NPC by its id.
    fn ds_class(&self, npc: &P) -> Option<Class> {
        let id = self.inner.npcs.rows.get(&npc.node())?.id;
        let class = Class::of_npc(id)?;
        self.round
            .dragon_slayer
            .classes
            .contains(&class)
            .then_some(class)
    }
    /// The NPC classes' `finalizeDeath(killer)`: `None` when the NPC is none
    /// of them.
    pub fn ds_npc_finalize_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        let class = self.ds_class(npc)?;
        let who = if self.inner.is_npc_node(killer.node()) {
            Who::Npc(killer.clone())
        } else {
            Who::Player(killer.clone())
        };
        let mut h = Ds::new(self);
        let result = match class {
            Class::Elvarg => match &who {
                Who::Player(p) => ds::elvarg_death(&mut h, npc, p),
                Who::Npc(_) => Err(Error::Cast),
            },
            Class::MeldarMad => ds::melzar_death(&mut h, npc, &who),
            Class::Wormbrain => ds::wormbrain_death(&mut h, npc, &who),
            Class::ZombieRat => ds::zombie_rat_death(&mut h, npc, &who),
            c => ds::maze_npc_death(&mut h, c, npc, &who),
        };
        self.drain_all();
        Some(result)
    }
    /// ElvargNPC's `commenceDeath(killer)`.
    pub fn ds_npc_commence_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        if self.ds_class(npc)? != Class::Elvarg || self.inner.is_npc_node(killer.node()) {
            return None;
        }
        let result = ds::elvarg_commence_death(&mut Ds::new(self), npc, killer);
        self.drain_all();
        Some(result)
    }
    /// WormbrainNPC's and ElvargNPC's `isAttackable(entity, style, message)`.
    pub fn ds_npc_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
        style: Option<crate::world::combat_swing::CombatStyle>,
        message: bool,
    ) -> Option<Result<bool>> {
        let class = self.ds_class(npc)?;
        if !matches!(class, Class::Elvarg | Class::Wormbrain) {
            return None;
        }
        let who = if self.inner.is_npc_node(attacker.node()) {
            Who::Npc(attacker.clone())
        } else {
            Who::Player(attacker.clone())
        };
        let style = style.map(|s| match s {
            crate::world::combat_swing::CombatStyle::Melee => Style::Melee,
            crate::world::combat_swing::CombatStyle::Range => Style::Range,
            crate::world::combat_swing::CombatStyle::Magic => Style::Magic,
        });
        let mut h = Ds::new(self);
        let result = if class == Class::Elvarg {
            ds::elvarg_attackable(&mut h, npc, &who, style, message)
        } else {
            ds::wormbrain_attackable(&mut h, npc, &who, style, message)
        };
        if let Who::Player(p) = &who {
            self.inner.drain(p);
        }
        Some(result)
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn ds_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.dragon_slayer.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner.node()) {
            // ElvargNPC.finalizeDeath's `Pulse(1)` has no node checks: it
            // runs on after its killer left, acting on a closed session's
            // Player object (which sends nothing and is never saved), so
            // only its world side runs here: the head cut from the corpse
            // and the corpse removed at 12.
            if let ds::PulseKind::ElvargHead { object, counter } = &mut task.kind {
                *counter += 1;
                let (object, now) = (*object, *counter);
                let mut h = Ds::new(self);
                let result = match now {
                    4 => ds::Host::scenery_replace(&mut h, &object, &object.transform(25203))
                        .map(|_| false),
                    12 => ds::Host::get_object(&mut h, object.at)
                        .and_then(|there| ds::Host::scenery_remove(&mut h, there.as_ref()))
                        .map(|_| true),
                    _ => Ok(false),
                };
                if let Ok(false) = result {
                    self.round.dragon_slayer.pulses.push((handle, owner, task));
                    return Some(Ok(false));
                }
                pulses::stop_base(&handle);
                return Some(result);
            }
            // `Pulse.hasInactiveNode()`: the player the pulse acts on left.
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let result = task.pulse(&mut Ds::new(self), &owner);
        self.drain_all();
        match result {
            Ok(false) => {
                self.round.dragon_slayer.pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            Ok(true) => {
                pulses::stop_base(&handle);
                Some(Ok(true))
            }
            Err(e) => {
                pulses::stop_base(&handle);
                Some(Err(e))
            }
        }
    }
}

/// Whether an option handler object is DragonSlayerPlugin's.
pub fn is_ds_plugin(handler: &option_handler::Handle) -> bool {
    handler.read().value::<DsPlugin>().is_some()
}
