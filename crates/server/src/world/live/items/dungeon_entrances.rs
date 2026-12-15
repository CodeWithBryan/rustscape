//! The dungeon entrances written as option handlers and component plugins
//! in the live world (`world::dungeon_entrances`, corpus
//! `fixtures/dungeon-entrances`): each class's scenery handler put on its
//! definitions' keys at boot when the class scan names the class.
//! WildernessInterfacePlugin on component 382 is the region access
//! binding's (super::region_access, put there when the scan reaches
//! WildernessDitchPlugin, whose `newInstance` defines it): the
//! EdgevilleNodePlugin wilderness door keeps its `wildy_gate` attribute in
//! that binding's scenery attributes, and its "Yes" walks the door there.
//!
//! `Entrance` is the library's `Host` over the live world: the player's
//! location, messages, ContentAPI `setVarp` over the player's variables,
//! the animator, ClimbActionHandler's `climb` and `climbLadder`
//! (world::global_handlers), `SceneryBuilder.replace` (permanent, or the
//! scene's temporary replacement for a restore time) over the cache scene,
//! `openComponent` and `close` through the ContentAPI interface calls (the
//! same `open(new Component(id))` and `close()`), the scenery attributes in
//! the region access binding's `scenery_attributes`, ContentAPI
//! `handleAutowalkDoor` over the door binding (super::doors). The library's
//! own WildernessInterfacePlugin (`warning_button`, `handleDitch`) is
//! corpus-checked but not bound here: the region access binding's is. The
//! binding has no JVM corpus of its own.
use super::{super::host::Live, P, doors::Opener};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        content_api as api, doors,
        dungeon_entrances::{
            self as de, Action, Class, Dialogue, Error, Host, Lambda, Listener, Node, Result,
        },
        interaction_listeners::{Function, FunctionKind},
        scenery as builder,
    },
};

/// A class's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct DungeonEntrancePlugin(pub Class);
impl option_handler::NativeOptionHandler for DungeonEntrancePlugin {}

/// The unported listener class whose "pay" on Saniboch answers before
/// SanibochPlugin.
pub const BRIMHAVEN_LISTENERS: &str =
    "content.region.karamja.brimhaven.handlers.BrimhavenDungeonListeners";

/// BrimhavenDungeonListeners' `on(SANIBOCH, IntType.NPC, "pay")`
/// (`defineListeners$6`, his dialogue at stage 10) in the live
/// InteractionListeners registry, refused by name at its arrival. The
/// original's PacketProcessor runs InteractionListeners before an NPC's
/// option handlers and an id's listener before an option-wide one, so this
/// keeps SanibochPlugin and FarmerPayOptionHandler's option-wide "pay" from
/// answering in its place.
pub struct BrimhavenPayRefused;
impl crate::world::component_objects::NativeObject for BrimhavenPayRefused {}

/// What [`BrimhavenPayRefused`] answers.
pub const BRIMHAVEN_PAY_REFUSAL: &str = "BrimhavenDungeonListeners' \"pay\" on Saniboch (his dialogue at \
     stage 10; the class is not ported)";

/// A listener lambda of these classes in the live InteractionListeners
/// registry.
#[derive(Clone, Copy, Debug)]
pub struct DungeonListen(pub Lambda);
impl crate::world::component_objects::NativeObject for DungeonListen {}

/// KalphiteEntranceHandler's UseWithHandler id in this world
/// (`UseWithHandler.handle`, super::milking's `use_handler_handle`).
pub const ROPE_HANDLER: usize = 87;
/// KalphiteEntranceHandler's UseWithHandler as `UseWithHandler.HANDLERS`
/// names it.
pub const ROPE_HANDLER_NAME: &str = "KalphiteEntranceHandler$1";

/// A submitted KalphiteEntranceHandler pulse: its handle, the player and
/// the teleport location its first cycle sets.
#[derive(Clone)]
pub struct TeleportPulse {
    pub handle: pulses::Handle,
    pub player: P,
    pub to: Option<[i32; 3]>,
}

/// A `DialogueAction` of these classes on the player's interpreter.
struct DungeonAction(Action);
impl crate::world::dialogue::DialogueAction<Live> for DungeonAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> crate::world::dialogue::Result<()> {
        let p = P(player.clone());
        let mut host = Entrance {
            live,
            p: p.clone(),
            door: None,
        };
        let result = de::dialogue_action(&mut host, self.0, button);
        live_drain(host.live, &p);
        result.map_err(|e| crate::world::dialogue::Error::Binding(format!("{e:?}")))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn live_drain(live: &mut Live, p: &P) {
    live.inner.drain(p);
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "{}{what}",
        crate::world::content::REFUSED
    )))
}

/// The scenery of the option as the library sees it.
pub fn node_of(object: &doors::Handle) -> Node {
    let o = object.read();
    Node {
        id: o.id,
        location: o.location.coordinates(),
        rotation: o.rotation,
    }
}

/// `world::dungeon_entrances`'s host over the live world, for one player
/// and the scenery of the option, when there is one.
struct Entrance<'a> {
    live: &'a mut Live,
    p: P,
    door: Option<doors::Handle>,
}

impl Entrance<'_> {
    fn object(&mut self, node: &Node) -> Result<doors::Handle> {
        // The node itself: the option's scenery, or the one an attribute holds.
        if let Some(door) = &self.door
            && node_of(door) == *node
        {
            return Ok(door.clone());
        }
        let [x, y, z] = node.location;
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)?
            .ok_or(Error::Null)
    }
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::live::ported::content_api::LiveApi<'_>,
            &crate::world::live::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(&self.p);
        result
    }
    fn replace_with(&mut self, node: &Node, to: i32, mode: builder::ReplaceMode) -> Result<()> {
        let remove = self.object(node)?;
        let (location, shape, rotation) = {
            let o = remove.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            to,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(&mut world, Some(&remove), Some(&construct), mode)
            .map(|_| ())
            .map_err(fail)
    }
}

impl Host for Entrance<'_> {
    fn player_location(&mut self) -> Result<[i32; 3]> {
        self.live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.live
            .inner
            .variables(&self.p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
            })
            .map_err(fail)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(crate::world::animation::Animation::new(id)),
                None,
            )
            .map_err(fail)
    }
    fn climb(&mut self, animation: Option<i32>, to: [i32; 3], messages: &[&str]) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            animation,
            to,
            messages,
        );
        self.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()> {
        let ladder = self.object(ladder)?;
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(ladder)),
            Some(option),
        );
        self.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn replace(&mut self, node: &Node, to: i32) -> Result<()> {
        // SceneryBuilder.replace(remove, construct): (true, false).
        self.replace_with(node, to, builder::ReplaceMode::default())
    }
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()> {
        // SceneryBuilder.replace(remove, construct, ticks): clipped.
        self.replace_with(
            node,
            to,
            builder::ReplaceMode::Temporary { clip: true, ticks },
        )
    }
    fn open_component(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_interface(h, p, id))
    }
    fn close_interface(&mut self) -> Result<()> {
        self.api(|h, p| api::ui::close_interface(h, p))
    }
    fn set_attribute(&mut self, key: &str, node: &Node) -> Result<()> {
        // The scenery attributes (`wildy_gate`, `wildy_ditch`) live where
        // the region access binding's WildernessInterfacePlugin reads them
        // (super::region_access::AccessWorld::scenery_attributes).
        let handle = self.object(node)?;
        let kept = crate::world::region_access::Node {
            id: node.id,
            location: node.location,
            rotation: node.rotation,
        };
        self.live
            .round
            .access
            .scenery_attributes
            .insert((self.p.node(), key.to_owned()), (kept, handle));
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<Option<Node>> {
        let kept = self
            .live
            .round
            .access
            .scenery_attributes
            .get(&(self.p.node(), key.to_owned()))
            .cloned();
        Ok(kept.map(|(node, handle)| {
            self.door = Some(handle);
            Node {
                id: node.id,
                location: node.location,
                rotation: node.rotation,
            }
        }))
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.live.inner.remove_attribute(self.p.node(), key);
        self.live
            .round
            .access
            .scenery_attributes
            .remove(&(self.p.node(), key.to_owned()));
        Ok(())
    }
    fn autowalk(&mut self, node: &Node) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let door = self.object(node)?;
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &door).map_err(fail)?;
        doors::autowalk(&mut opener, player, &door, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn force_movement(&mut self, _: [i32; 3], _: [i32; 3], _: i32, _: i32) -> Result<()> {
        refuse(
            "WildernessInterfacePlugin.handleDitch's ForceMovement.run (the wilderness ditch, \
             WildernessDitchPlugin, is not ported)",
        )
    }
    fn clear_end_animation(&mut self) -> Result<()> {
        refuse("WildernessInterfacePlugin.handleDitch's setEndAnimation")
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, _: i32) -> Result<()> {
        // ContentAPI playAudio(player, id, delay, loops) with no location:
        // the player's own sound packet (the radius is read only for a
        // located sound).
        self.live.inner.queue_native(
            &self.p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        Ok(())
    }
    fn used_option(&mut self) -> Result<String> {
        self.api(|h, p| api::state::get_used_option(h, p))
    }
    fn replace_scenery(&mut self, node: &Node, with: i32, ticks: i32) -> Result<()> {
        let scenery = self.object(node)?;
        crate::world::content::listener::ListenerHost::replace_scenery(
            self.live, &scenery, with, ticks, None,
        )
        .map_err(fail)
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_interface(h, p, id))
    }
    fn send_player_dialogue(&mut self, msg: &str, expr: &'static str, hide: bool) -> Result<()> {
        // ContentAPI sendPlayerDialogue: dialogueInterpreter.sendDialogues(
        // player, expr, hideContinue, *splitLines(msg)).
        let expression = crate::world::dialogue::FacialExpression::value_of(expr)
            .ok_or_else(|| Error::Binding(format!("FacialExpression.valueOf({expr})")))?;
        let lines = super::super::talk::content_split_lines(msg).map_err(fail)?;
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogues_for_hidden(
            self.live,
            Some(&crate::world::dialogue::Entity::Player(self.p.0.clone())),
            expression.animation_id(),
            hide,
            &lines,
        );
        self.live.inner.drain(&self.p);
        sent.map(drop).map_err(fail)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        // ContentAPI sendDialogue (super::super::talk).
        self.live
            .content_send_dialogue(&self.p, message)
            .map_err(fail)
    }
    fn add_dialogue_action(&mut self, action: Action) -> Result<()> {
        // player.dialogueInterpreter.addAction(action).
        let action: crate::world::dialogue::Action<Live> =
            std::sync::Arc::new(DungeonAction(action));
        self.live.interpreter_of(&self.p).add_action(Some(action));
        Ok(())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn lumbridge_rope(&mut self) -> Result<bool> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.saved.global.lumbridge_rope)
            .map_err(fail)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        // Container.remove(item): the used item's id and amount.
        self.api(|h, p| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(
                h,
                p,
                &api::Value::Node(item),
                api::api_files::Container::Inventory,
            )
        })
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.api(|h, p| api::state::lock(h, p, ticks))
    }
    fn teleport_pulse(&mut self, delay: i32, to: Option<[i32; 3]>) -> Result<()> {
        // GameWorld.Pulser.submit(new Pulse(delay, player) {...}): the core's
        // Pulse.update counts the delay and stops it with the player; the
        // body is Live::dungeon_pulse_body.
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(vec![Some(self.p.node())])),
            pulses::Class::Other,
            "content.region.desert.handlers.KalphiteEntranceHandler$1".to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.dungeon_pulses.push(TeleportPulse {
            handle,
            player: self.p.clone(),
            to,
        });
        Ok(())
    }
    fn interpreter_open(&mut self, key: i32, stage: i32) -> Result<()> {
        // player.getDialogueInterpreter().open(key, null, stage): its answer
        // is not read.
        let interpreter = self.live.interpreter_of(&self.p);
        let args = [
            crate::world::dialogue::Arg::Null,
            crate::world::dialogue::Arg::Int(stage),
        ];
        interpreter
            .open(self.live, key, &args)
            .map(drop)
            .map_err(fail)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::has_space_for(h, p, &item)
        })
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| {
            api::items::add_item(h, p, id, amount, api::api_files::Container::Inventory)
        })
    }
    fn animate_api(&mut self, id: i32, _: bool) -> Result<()> {
        // ContentAPI animate(entity, anim, forced): `entity.animate(Animation(anim))`
        // (forced or not, the same for a player).
        self.animate(id)
    }
    fn lock_api(&mut self, ticks: i32) -> Result<()> {
        self.lock(ticks)
    }
    fn face(&mut self, _: &Node, duration: i32) -> Result<()> {
        // ContentAPI face(entity, toFace, -1): only a Location or an Entity
        // is faced; a scenery is neither, so nothing happens.
        if duration != -1 {
            return refuse("ContentAPI face of a scenery with a duration (faceTemporary)");
        }
        Ok(())
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &'static str,
        persist: bool,
        script: de::Queued,
    ) -> Result<()> {
        let strength = match strength {
            "WEAK" => crate::scripts::Strength::Weak,
            "NORMAL" => crate::scripts::Strength::Normal,
            "STRONG" => crate::scripts::Strength::Strong,
            "SOFT" => crate::scripts::Strength::Soft,
            other => return Err(Error::Binding(format!("QueueStrength.{other}"))),
        };
        let de::Queued::PalmShake(tree) = script;
        let object = self.object(&tree)?;
        let function = Function::new(
            FunctionKind::Void,
            "content.region.karamja.handlers.KaramjaListeners$defineListeners$5$1",
            super::super::scripts::Queued::Dungeon(script, object),
        );
        let call = super::super::scripts::ScriptCall::Queue(function, delay, strength, persist);
        self.live.script_call(&self.p, call).map(drop).map_err(fail)
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.live
            .script_call(&self.p, super::super::scripts::ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.live
            .script_call(&self.p, super::super::scripts::ScriptCall::Stop)
            .map_err(fail)
    }
    fn pathable_random(&mut self, radius: i32, center: [i32; 3], _: i32) -> Result<[i32; 3]> {
        // getPathableRandomLocalCoordinate(target, radius, center, 3).
        self.live
            .pathable_random_local(self.p.node(), radius, center)
            .map_err(Error::Binding)
    }
    fn produce_ground_item(&mut self, id: i32, amount: i32, [x, y, z]: [i32; 3]) -> Result<()> {
        // produceGroundItem(owner, id, amount, location):
        // GroundItemManager.create(Item(id, amount), location, owner).
        let item = Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ));
        self.live
            .ground_create(
                item,
                Some(doors::Location::new(x, y, z)),
                Some(self.p.0.clone()),
            )
            .map(drop)
            .map_err(fail)
    }
    fn set_teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // `properties.teleportLocation = location`.
        let actor = self.live.inner.state.actor(self.p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(doors::Location::new(x, y, z));
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        // PacketDispatch.sendString.
        self.live
            .inner
            .text(&self.p, text, interface, child)
            .map_err(fail)
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.api(|h, p| api::items::free_slots(h, p))
    }
    fn inventory_add(&mut self, ids: &[i32]) -> Result<bool> {
        // Container.add(items...): each added in turn until one fails.
        for id in ids {
            let id = *id;
            if !self.api(|h, p| {
                api::items::add_item(h, p, id, 1, api::api_files::Container::Inventory)
            })? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn open_dialogue(&mut self, dialogue: Dialogue, args: &[bool]) -> Result<()> {
        // ContentAPI openDialogue: dialogueInterpreter.close(), then the open.
        let interpreter = self.live.interpreter_of(&self.p);
        interpreter.close(self.live).map_err(fail)?;
        match dialogue {
            Dialogue::Key(key) => {
                let args: Vec<_> = args
                    .iter()
                    .map(|b| crate::world::dialogue::Arg::Bool(*b))
                    .collect();
                crate::world::content::listener::ListenerHost::open_dialogue(
                    self.live, &self.p.0, key, &args,
                )
                .map(drop)
                .map_err(fail)
            }
            Dialogue::KnockAtBankDoor => {
                self.live.inner.not_ported.skip(
                    "KnockAtBankDoor (the Varrock West bank door's DialogueFile), from a dungeon entrance listener",
                );
                refuse("KnockAtBankDoor, the Varrock West bank door's DialogueFile")
            }
        }
    }
}

impl Live {
    /// Each class's `newInstance(null)`, if the class scan names it: the
    /// scenery handler lines; WildernessInterfacePlugin's
    /// `ComponentDefinition.put(382, this)` when the scan names
    /// WildernessDitchPlugin.
    pub fn install_dungeon_entrances(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for class in Class::ALL {
            if !scanned.contains(&class.class()) {
                continue;
            }
            let plugin = option_handler::Handler::new(class.class(), DungeonEntrancePlugin(class));
            // UseWithHandler.addHandler(id, OBJECT_TYPE, handler), before
            // the definition lines.
            if !class.use_with().is_empty() {
                let handler = Shared::new(crate::world::packet_handlers::use_with::HandlerData {
                    name: ROPE_HANDLER_NAME.into(),
                    allowed_nodes: Some(vec![de::ROPE]),
                    dynamic: false,
                    handler: ROPE_HANDLER,
                });
                for (id, kind, _) in class.use_with() {
                    self.item_actions
                        .use_handlers
                        .add_handler(*id, *kind, &handler);
                }
            }
            // NPCDefinition.forId(id).getHandlers().put(key, this).
            for (id, key) in class.npc_keys() {
                self.put_content_npc_handler(*id, key, class.class());
            }
            for (id, key) in class.keys() {
                let definition = self.walk.scene.definitions.for_id(*id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    (*key).to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
        }
        Ok(())
    }

    /// The class's `handle(player, node, option)`.
    pub fn dungeon_entrance_handle(
        &mut self,
        player: &P,
        class: Class,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: Some(object.clone()),
        };
        let handled = de::handle(&mut host, class, &node, option);
        self.inner.drain(player);
        handled
    }

    /// Each listener class's `defineListeners()` (ClassScanner's
    /// InteractionListener branch) when `scan.contentInterfaces` names it,
    /// into the world's InteractionListeners registry.
    pub fn define_dungeon_listeners(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let registry = self.item_actions.listeners.clone();
        for listener in Listener::ALL {
            if !scanned.contains(&listener.class()) {
                continue;
            }
            for r in listener.registrations() {
                let options: Vec<Vec<u16>> = r
                    .options
                    .iter()
                    .map(|o| o.encode_utf16().collect())
                    .collect();
                registry
                    .add_ids(
                        &super::super::global::RootCasing,
                        r.ids,
                        r.kind,
                        &options,
                        Function::new(FunctionKind::On, r.lambda.name(), DungeonListen(r.lambda)),
                    )
                    .map_err(|e| format!("{}: {e:?}", listener.class()))?;
            }
        }
        if scanned.contains(&BRIMHAVEN_LISTENERS) {
            let options = vec!["pay".encode_utf16().collect::<Vec<u16>>()];
            registry
                .add_ids(
                    &super::super::global::RootCasing,
                    &[de::SANIBOCH],
                    de::NPC,
                    &options,
                    Function::new(
                        FunctionKind::On,
                        format!("{BRIMHAVEN_LISTENERS}$defineListeners$6"),
                        BrimhavenPayRefused,
                    ),
                )
                .map_err(|e| format!("{BRIMHAVEN_LISTENERS}: {e:?}"))?;
        }
        Ok(())
    }

    /// A listener handler of these classes, at the listener's arrival.
    pub fn dungeon_listen(
        &mut self,
        player: &P,
        lambda: Lambda,
        object: &doors::Handle,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: Some(object.clone()),
        };
        let handled = de::interact(&mut host, lambda, &node);
        self.inner.drain(player);
        handled
    }

    /// KalphiteEntranceHandler's UseWithHandler `handle(event)`.
    pub fn kalphite_rope_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::Node>,
    ) -> Result<bool> {
        let (super::Node::Item(item), super::Node::Scenery(object)) = (&event.used, &event.with)
        else {
            // `(Scenery) event.getUsedWith()` of another node.
            return Err(Error::Binding(
                "ClassCastException: KalphiteEntranceHandler's (Scenery) used-with node".into(),
            ));
        };
        let used = {
            let i = item.read();
            (i.id(), i.amount())
        };
        let node = node_of(object);
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: Some(object.clone()),
        };
        let handled = de::use_rope(&mut host, used, &node);
        self.inner.drain(player);
        handled
    }

    /// A script a lambda of these classes queued, at a stage.
    pub fn dungeon_script_queued(
        &mut self,
        player: &P,
        script: de::Queued,
        object: &doors::Handle,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: Some(object.clone()),
        };
        let done = de::script(&mut host, script, stage);
        self.inner.drain(player);
        done.map_err(|e| crate::scripts::Error::Binding(format!("KaramjaListeners: {e:?}")))
    }

    /// SanibochPlugin's `handle(player, npc, "pay")`. Not reached live
    /// while BrimhavenDungeonListeners is scanned ([`BrimhavenPayRefused`]).
    pub fn saniboch_pay(&mut self, player: &P) -> Result<bool> {
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: None,
        };
        let node = Node {
            id: de::SANIBOCH,
            location: [0, 0, 0],
            rotation: 0,
        };
        let handled = de::handle(&mut host, Class::Saniboch, &node, "pay");
        self.inner.drain(player);
        handled
    }

    /// The body of a KalphiteEntranceHandler pulse, by the pulse's identity:
    /// `setTeleportLocation(dest)`, then done.
    pub fn dungeon_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .round
            .dungeon_pulses
            .iter()
            .position(|t| t.handle.same(pulse))?;
        let owner = self.round.dungeon_pulses.remove(at);
        let actor = match self.inner.state.actor(owner.player.node()) {
            Ok(a) => a,
            Err(e) => return Some(Err(fail(e))),
        };
        actor.queue.state.write().entity.teleport_location =
            owner.to.map(|[x, y, z]| doors::Location::new(x, y, z));
        self.round
            .dungeon_pulses
            .retain(|t| t.handle.read().running);
        Some(Ok(true))
    }
}
