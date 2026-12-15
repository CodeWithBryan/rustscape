//! Summoning pouch and scroll creation in the live world
//! (`world::summoning::creation`, whose library has the JVM corpus
//! `fixtures/summoning`; this binding has none): ObeliskOptionPlugin's
//! "infuse-pouch" and "renew-points" (`SceneryDefinition.setOptionHandler`),
//! SummoningCreationPlugin as the component plugin of 669 and 673 with its
//! amount prompt, its ObeliskHandler in `UseWithHandler.HANDLERS` under the
//! seven obelisk ids, and CreatePulse on the player's pulse manager with its
//! `stop()` when it ends or the manager stops it.
//!
//! Joined: the canonical inventory, the static and dynamic Summoning
//! levels, messages, the interface manager, the run script and access mask
//! frames, the experience, the lock, the animator, graphics, the synth
//! sound, `RegionManager.getObject` over the scene (the object at 2209,
//! 5344, 0 the pulse animates: an AnimateObjectUpdateFlag on its chunk),
//! `SummoningPointsRechargeEvent` (super::super::events) and
//! `CS2Mapping.forId(1186)`, decoded at boot from the cache's enum archive.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics, Priority},
        combat_pulse, combat_swing,
        component_objects::{NativeObject, Plugin},
        doors::Location,
        interface_listeners::Button,
        packet_handlers::use_with::{HandlerData, OBJECT_TYPE},
        summoning::creation::{
            self as creation, Arg, CreatePulse, Error, Host, Input, Object, Prompt, Registration,
            Result,
        },
        summoning::training_room,
    },
};
use rs09_protocol::game::updates;
use std::collections::HashMap;

/// ObeliskHandler's handler id in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const OBELISK_HANDLER: usize = 28;

/// SummoningCreationPlugin, the component plugin of 669 and 673.
pub struct CreationPlugin;
impl NativeObject for CreationPlugin {}
/// ObeliskOptionPlugin, the scenery option handler.
pub struct ObeliskPlugin;
impl option_handler::NativeOptionHandler for ObeliskPlugin {}

/// The amount prompt's script: the player and what its lambda captured.
#[derive(Clone)]
pub struct SummoningScript(pub P, pub Prompt);

/// Summoning creation in this world.
#[derive(Default)]
pub struct SummoningWorld {
    /// The running pulses with their player.
    pulses: Vec<(pulses::Handle, usize, CreatePulse)>,
    /// ObeliskOptionPlugin (`this` of `newInstance`).
    pub plugin: Option<option_handler::Handle>,
    /// `CS2Mapping.forId(1186)`'s map: `None` when the cache has no such
    /// enum or it holds no map.
    pub list_mapping: Option<HashMap<i32, String>>,
    /// The training room scenery a running `SummoningTrainingRoom.handle`
    /// was given (its `climbLadder` start).
    pub room_object: Option<crate::world::doors::Handle>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `CS2Mapping.load(buffer)`: the string map of an enum (opcode 5); an
/// integer map (opcode 6) holds no strings and answers an empty map here.
/// `ByteBufferUtils.getString` widens each byte with its sign.
pub fn decode_cs2(data: &[u8]) -> Option<HashMap<i32, String>> {
    let mut at = 0usize;
    let mut next = |n: usize| -> Option<&[u8]> {
        let bytes = data.get(at..at + n)?;
        at += n;
        Some(bytes)
    };
    let mut map = None;
    loop {
        let opcode = next(1)?[0];
        match opcode {
            0 => break,
            1 | 2 => {
                next(1)?;
            }
            3 => while next(1)?[0] != 0 {},
            4 => {
                next(4)?;
            }
            5 | 6 => {
                let size = u16::from_be_bytes(next(2)?.try_into().ok()?);
                let mut entries = HashMap::new();
                for _ in 0..size {
                    let key = i32::from_be_bytes(next(4)?.try_into().ok()?);
                    if opcode == 5 {
                        let mut text = String::new();
                        loop {
                            let b = next(1)?[0];
                            if b == 0 {
                                break;
                            }
                            let c = (b as i8) as i16 as u16;
                            text.push(char::from_u32(c as u32).unwrap_or('\u{fffd}'));
                        }
                        entries.insert(key, text);
                    } else {
                        next(4)?;
                    }
                }
                map = Some(entries);
            }
            _ => {}
        }
    }
    map
}

/// `creation::Host` over the live world, for one player.
struct Summoner<'a> {
    live: &'a mut Live,
    p: P,
}
impl Summoner<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}
impl Host for Summoner<'_> {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_interface(self.live, &self.p.0, id).map_err(fail)
    }
    fn close_interface(&mut self) -> Result<()> {
        crate::world::player_death::Host::close_interface(self.live, &self.p.0).map_err(fail)
    }
    fn run_script(&mut self, id: i32, types: &str, args: &[Arg]) -> Result<()> {
        let objects: Vec<updates::ScriptArg> = args
            .iter()
            .map(|a| match a {
                Arg::Int(i) => updates::ScriptArg::Int(*i),
                Arg::Text(t) => updates::ScriptArg::Text(t.as_bytes().to_vec()),
            })
            .collect();
        let inner = &mut self.live.inner;
        let counter = inner.canonical(&self.p).player.manager().packet_count(1);
        let frame =
            updates::run_client_script(id, types.as_bytes(), &objects, counter).map_err(fail)?;
        inner.queue_native(&self.p, frame);
        Ok(())
    }
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        length: i32,
    ) -> Result<()> {
        let inner = &mut self.live.inner;
        let counter = inner.canonical(&self.p).player.manager().packet_count(1);
        let frame = updates::interface_events(
            iface.wrapping_shl(16) | child,
            offset,
            length,
            hash,
            counter,
        );
        inner.queue_native(&self.p, frame);
        Ok(())
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn static_level(&mut self) -> Result<i32> {
        combat_swing::Host::static_level(self.live, &self.p, creation::SUMMONING).map_err(fail)
    }
    fn level(&mut self) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, creation::SUMMONING).map_err(fail)
    }
    fn set_level(&mut self, level: i32) -> Result<()> {
        let p = self.p.clone();
        let set = self
            .live
            .with_skills(&p, |skills, ctx| {
                skills.set_level(creation::SUMMONING, level, ctx)
            })
            .map_err(fail)?;
        self.live.inner.drain(&p);
        set.map_err(fail)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn remove_all(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        // `Container.remove(Item...)`: every item is tried; the container
        // is refreshed after each here, once after all in the original.
        let node = self.node();
        let mut all = true;
        for &(id, amount) in items {
            let mut everyday = Everyday(Ctx(self.live));
            let item = everyday.native(id, amount);
            if !everyday.remove_from_inventory(&node, &item).map_err(fail)? {
                all = false;
            }
        }
        self.live.inner.drain(&self.p);
        Ok(all)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map(|_| ()).map_err(fail)
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        let added =
            combat_pulse::Host::add_experience(self.live, &self.p, creation::SUMMONING, xp, true);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.live
            .entity_visualize(&self.p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(Animation::with(-1, 0, Some(Priority::High))),
                None,
            )
            .map_err(fail)
    }
    fn visualize(&mut self, animation: i32, graphics: i32) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(Animation::new(animation)),
                Some(Graphics::new(graphics, 0, 0)),
            )
            .map_err(fail)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // `playAudio(player, id)`: the synth sound, once, no delay.
        self.live
            .inner
            .queue_native(&self.p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn object_at(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<Object>> {
        // RegionManager.getObject(location): the region loaded, the first
        // object of any id and type on the tile.
        let walk = &mut self.live.walk;
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)?;
        Ok(object.map(|o| {
            let o = o.read();
            Object {
                id: o.id,
                location: o.location.coordinates(),
            }
        }))
    }
    fn scenery_animation(&mut self, object: Object, animation: i32) -> Result<()> {
        let [x, y, z] = object.location;
        let walk = &mut self.live.walk;
        let handle = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), object.id, -1)
            .map_err(fail)?
            .ok_or_else(|| Error::Binding("the animated object is gone".into()))?;
        let animated = {
            let o = handle.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, animation)
            .map_err(Error::Binding)
    }
    fn dispatch_recharge(&mut self, obelisk: i32) -> Result<()> {
        // player.dispatch(SummoningPointsRechargeEvent(node)).
        let p = self.p.0.clone();
        self.live
            .entity_event(
                &p,
                super::super::events::LiveEvent::SummoningPointsRecharge { obelisk },
            )
            .map_err(fail)
    }
    fn cs2_map(&mut self, _: i32) -> Result<Option<HashMap<i32, String>>> {
        // CS2Mapping.forId(1186), decoded at boot.
        Ok(self.live.round.summoning.list_mapping.clone())
    }
    fn examine(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self.live.inner.items.for_id(id).read().examine.clone())
    }
    fn send_input(&mut self, prompt: Prompt) -> Result<()> {
        let p = self.p.clone();
        self.live
            .summoning_prompt(&p, "Enter the amount:", SummoningScript(p.clone(), prompt))
            .map_err(fail)
    }
    fn run_pulse(&mut self, pulse: CreatePulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_summoning_pulse(&p, pulse)
    }
}

impl Live {
    /// `SummoningCreationPlugin.newInstance(null)` (`ComponentDefinition.put`
    /// of 669 and 673, then ObeliskHandler's `newInstance`) and
    /// `ObeliskOptionPlugin.newInstance(null)`, each if the class scan names
    /// it; `CS2Mapping.forId(1186)` from the cache's archive 17.
    pub fn install_summoning(
        &mut self,
        enums: Option<&rs09_cache::archive::Archive>,
    ) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let creation_scanned = scanned.contains(&creation::CREATION_CLASS);
        let option_scanned = scanned.contains(&creation::OBELISK_OPTION_CLASS);
        let mut obelisk_handler = None;
        for registration in creation::registrations() {
            match registration {
                Registration::Component(id) if creation_scanned => {
                    self.inner.registry.for_id(id).write().plugin =
                        Some(Plugin::new(CreationPlugin));
                }
                Registration::Define(_) if creation_scanned => {
                    obelisk_handler = Some(Shared::new(HandlerData {
                        name: "ObeliskHandler".into(),
                        allowed_nodes: Some(creation::OBELISK_ITEMS.to_vec()),
                        dynamic: false,
                        handler: OBELISK_HANDLER,
                    }));
                }
                Registration::Obelisk(id) => {
                    if let Some(handler) = &obelisk_handler {
                        self.item_actions
                            .use_handlers
                            .add_handler(id, OBJECT_TYPE, handler);
                    }
                }
                Registration::Option(name) if option_scanned => {
                    let plugin = self
                        .round
                        .summoning
                        .plugin
                        .get_or_insert_with(|| {
                            option_handler::Handler::new(
                                creation::OBELISK_OPTION_CLASS,
                                ObeliskPlugin,
                            )
                        })
                        .clone();
                    option_handler::set_option_handler(
                        &self.walk.scenery.defaults(),
                        Some(name.into()),
                        Some(plugin),
                    );
                }
                _ => {}
            }
        }
        let id = creation::LIST_MAPPING as u32;
        if let Some(archive) = enums
            && let Ok(Some(data)) = archive.file(id >> 8, id & 0xff, [0; 4])
        {
            self.round.summoning.list_mapping = decode_cs2(&data);
        }
        Ok(())
    }

    /// ObeliskOptionPlugin's handler object.
    pub fn is_obelisk_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<ObeliskPlugin>().is_some()
    }

    /// `ObeliskOptionPlugin.handle(player, node, option)`.
    pub fn obelisk_option(&mut self, player: &P, obelisk: i32, option: &str) -> Bound<bool> {
        let mut host = Summoner {
            live: self,
            p: player.clone(),
        };
        let result = creation::obelisk_option(&mut host, obelisk, option);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `ObeliskHandler.handle(event)`: a pouch used on an obelisk.
    pub fn obelisk_use(&mut self, player: &P) -> Bound<bool> {
        let mut host = Summoner {
            live: self,
            p: player.clone(),
        };
        let result = creation::obelisk_use(&mut host);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `SummoningCreationPlugin.handle`: a button of 669 or 673.
    pub fn summoning_button(&mut self, player: &P, component: i32, button: Button) -> Bound<bool> {
        let mut host = Summoner {
            live: self,
            p: player.clone(),
        };
        let result = creation::handle(
            &mut host,
            component,
            button.opcode,
            button.button,
            button.slot,
        );
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// The amount prompt answered.
    pub fn summoning_amount(&mut self, script: &SummoningScript, value: &Input) -> Result<()> {
        let p = script.0.clone();
        let mut host = Summoner {
            live: self,
            p: p.clone(),
        };
        let result = creation::input(&mut host, script.1, value);
        self.inner.drain(&p);
        result
    }

    /// `PulseManager.run(pulse)`: the constructor leaves the pulse stopped;
    /// `start()` runs it when the requirements hold.
    fn run_summoning_pulse(&mut self, p: &P, mut pulse: CreatePulse) -> Result<()> {
        self.round
            .summoning
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        // `SkillPulse(player, null)`: `Pulse(1, player, null)`.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            creation::PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = Summoner { live, p: p.clone() };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            let pulses = &mut self.round.summoning.pulses;
            pulses.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A creation pulse by identity: `Some` with whether the runner drops
    /// it.
    pub fn summoning_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.summoning.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Summoner { live: self, p };
        let delay = task.delay;
        match task.pulse(&mut host) {
            Ok(false) => {
                if task.delay != delay {
                    // `setDelay(4)`.
                    handle.write().delay = task.delay;
                }
                let pulses = &mut self.round.summoning.pulses;
                pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            Ok(true) => {
                // `Pulse.update()` stops a finished pulse.
                let stopped = task.stop(&mut host);
                pulses::stop_base(&handle);
                Some(stopped.map(|()| true).map_err(bind))
            }
            // A Java exception in the body (the null object of a world
            // without the scenery at 2209, 5344): `Pulse.update()` prints it
            // and stops the pulse; an exception of `stop()` there escapes.
            Err(Error::Null | Error::Cast) => {
                let stopped = task.stop(&mut host);
                pulses::stop_base(&handle);
                Some(stopped.map(|()| true).map_err(bind))
            }
            Err(error) => {
                pulses::stop_base(&handle);
                Some(Err(bind(error)))
            }
        }
    }

    /// A creation pulse a pulse manager stopped: `CreatePulse.stop()`.
    pub fn summoning_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.summoning.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Summoner { live: self, p };
        Some(task.stop(&mut host).map_err(bind))
    }
}

/// SummoningTrainingRoom, the per-id scenery option handler of the
/// training room (`world::summoning::training_room`).
pub struct RoomPlugin;
impl option_handler::NativeOptionHandler for RoomPlugin {}

/// `training_room::Host` over the live world, for one player.
struct Room<'a>(Summoner<'a>);
impl training_room::Host for Room<'_> {
    type Error = Error;
    fn quest_stage(&mut self) -> Result<i32> {
        // QuestRepository.getStage: the stage the save holds for Wolf
        // Whistle's index, 0 without one.
        let index = WOLF_WHISTLE_INDEX;
        let stage = self
            .0
            .live
            .inner
            .with_profile(&self.0.p, |profile| {
                profile.persisted.quests.stages.get(index).copied()
            })
            .map_err(fail)?;
        Ok(stage.unwrap_or(0))
    }
    fn set_varp(&mut self, idx: i32, value: i32, save: bool) -> Result<()> {
        let p = self.0.p.clone();
        let set = self.0.live.inner.variables(&p, |ctx, owner| {
            crate::player::variables::set_varp(ctx, Some(owner), idx, value, save)
        });
        self.0.live.inner.drain(&p);
        set.map_err(fail)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.0.send_message(text)
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.0
            .live
            .inner
            .canonical(&self.0.p)
            .player
            .attributes()
            .boolean(key, false)
            .map_err(fail)
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        // GameAttributes.setAttribute: a "/save:" key is stored without
        // its prefix and saved.
        self.0
            .live
            .inner
            .canonical(&self.0.p)
            .player
            .attributes()
            .set_boolean(key, true);
        Ok(())
    }
    fn in_cutscene(&mut self) -> Result<bool> {
        // `player.getAttribute("in-cutscene", null) != null`: FluffyCutscene
        // sets it (super::super::activities).
        let p = self.0.p.clone();
        Ok(self.0.live.has_in_cutscene(&p))
    }
    fn cutscene_stop(&mut self) -> Result<()> {
        // `((CutscenePlugin) getAttribute("in-cutscene")).stop(true)`.
        let p = self.0.p.clone();
        let cutscene = self.0.live.in_cutscene_of(&p).ok_or(Error::Cast)?;
        let stopped = self.0.live.cutscene_stop_of(&cutscene, true);
        self.0.live.inner.drain(&p);
        stopped.map_err(fail)
    }
    fn remove(&mut self, item: (i32, i32)) -> Result<bool> {
        self.0.remove_all(&[item])
    }
    fn contains(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        Host::contains(&mut self.0, id, amount)
    }
    fn has_space_for(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        let item = Everyday(Ctx(self.0.live)).native(id, amount);
        let inventory = self.0.live.inner.canonical(&self.0.p).player.inventory();
        inventory.has_space_for(Some(&item)).map_err(fail)
    }
    fn add(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        let node = self.0.node();
        let added = Everyday(Ctx(self.0.live)).add_to_inventory(&node, id, amount);
        self.0.live.inner.drain(&self.0.p);
        added.map_err(fail)
    }
    fn has_familiar(&mut self) -> Result<bool> {
        Ok(self.0.live.has_familiar_of(self.0.p.node()))
    }
    fn climb_ladder(&mut self, _: i32, option: &str) -> Result<()> {
        let object = self
            .0
            .live
            .round
            .summoning
            .room_object
            .clone()
            .ok_or(Error::Null)?;
        let p = self.0.p.clone();
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.0.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(object)),
            Some(option),
        );
        self.0.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()> {
        let p = self.0.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.0.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(animation),
            destination,
            &[],
        );
        self.0.live.inner.drain(&p);
        climbed.map_err(fail)
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        let p = self.0.p.clone();
        let live = &mut *self.0.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(live, Some(&super::super::talk::lines(lines)));
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn send_player_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        // sendDialogues(player, null, lines...): the player speaks (-1)
        // with no expression.
        let p = self.0.p.clone();
        let live = &mut *self.0.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_dialogues_for(
            live,
            Some(&crate::world::dialogue::Entity::Player(p.0.clone())),
            crate::world::dialogue::FacialExpression::or_unset(None),
            &super::super::talk::lines(lines),
        );
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn activity_start(&mut self, name: &str) -> Result<()> {
        // ActivityManager.start(player, name, false) (super::super::activities);
        // its answer is ignored.
        let p = self.0.p.clone();
        let started = self.0.live.activity_start(&p, name, false);
        self.0.live.drain_all();
        started.map(|_| ()).map_err(fail)
    }
}

/// Wolf Whistle's quest index (`Quests.WOLF_WHISTLE`).
const WOLF_WHISTLE_INDEX: i32 = 146;

impl Live {
    /// `SummoningTrainingRoom.newInstance(null)`, if the class scan names
    /// it: the handler on its seven "option:" keys.
    /// Then `ActivityManager.register(new FluffyCutscene())`
    /// (super::super::activities).
    pub fn install_training_room(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&training_room::CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(training_room::CLASS, RoomPlugin);
        for (id, key) in training_room::OPTIONS {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                key.to_owned(),
                crate::definitions::property::Property::OptionHandler(plugin.clone()),
            );
        }
        self.register_fluffy()
    }

    /// `SummoningTrainingRoom.handle(player, node, option)`.
    pub fn training_room_option(
        &mut self,
        player: &P,
        object: &crate::world::doors::Handle,
        option: &str,
    ) -> Bound<bool> {
        let (id, location) = {
            let o = object.read();
            (o.id, o.location.coordinates())
        };
        self.round.summoning.room_object = Some(object.clone());
        let mut host = Room(Summoner {
            live: self,
            p: player.clone(),
        });
        let result = training_room::handle(&mut host, id, location, option);
        self.round.summoning.room_object = None;
        self.inner.drain(player);
        result.map_err(bind)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_string_enum_decodes() {
        // opcode 1, 2, then 5 with two entries, then 0.
        let mut data = vec![1, 0x24, 2, 0x73, 5, 0, 2];
        data.extend(12047i32.to_be_bytes());
        data.extend(b"Wolf\0");
        data.extend(7i32.to_be_bytes());
        data.extend([0xe9, 0]);
        data.push(0);
        let map = super::decode_cs2(&data).unwrap();
        assert_eq!(map[&12047], "Wolf");
        assert_eq!(map[&7], "\u{ffe9}");
        assert_eq!(super::decode_cs2(&[0]), None);
    }
}
