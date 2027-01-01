//! `processUseWith` (`world::packet_handlers::use_with`) over the live world:
//! item on item, NPC, player, scenery and ground item, with the zone monitor,
//! the native `InteractionListeners` (`run_use`), PluginInteractionManager (no
//! plugins) and `UseWithHandler.HANDLERS` (the world's registry, which holds
//! CowMilkingPlugin's BucketHandler, super::milking; a key without a
//! handler is the original's null).
//! An unhandled item-on-item use runs `runUnhandledAction` ("Nothing
//! interesting happens." a tick later, as a world pulse). An unhandled use on
//! an NPC, a player or a scene object runs `UseWithHandler$1`: a
//! `MovementPulse` of the canonical movement toward the node (the scene
//! object's canonical node for scenery) whose arrival sends "Nothing
//! interesting happens." (super::super::talk's approaches). The movement to
//! a ground item and morphing scenery (`getChild` through varbits/varps) are
//! refused by name. An item-on-item use with a `HANDLERS` list runs
//! `UseWithHandler$2` as the player's STANDARD pulse a tick later
//! (super::herblore_tools' GrindItemPlugin and HerbTarPlugin are the two
//! handlers keyed by an item). The debug lines
//! use the ported `NPC`, `Player` and `Scenery` `toString`.
use super::{Ctx, Node, err, refused};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        interaction_listeners::{self as listeners, Kind},
        packet_handlers::{
            Error, Result,
            use_with::{self, Body, Event, HandlerList, UseHandler},
        },
    },
};

/// A use-with pulse the player's pulse manager runs.
pub enum UsePulse {
    /// A `MovementPulse` toward the target whose arrival runs the body
    /// ([`super::super::round::Pending`]).
    Movement(crate::world::movement::Movement),
    /// `UseWithHandler$2`: the item-on-item `Pulse(1, player, used, with)`
    /// with its body.
    Items(Body<Node>),
}

impl use_with::Context for Ctx<'_> {
    type Pulse = UsePulse;
    fn object(&mut self, x: i32, y: i32, z: i32, id: i32, shape: i32) -> Result<Option<Node>> {
        // RegionManager.getObject(z, x, y, id): the cache scene's object
        // (the same lookup as processSceneryAction's).
        let walk = &mut self.0.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), id, shape)
            .map(|found| found.map(Node::Scenery))
            .map_err(|e| err(e.0))
    }
    fn scenery_child(&mut self, scenery: &Node, player: &Node) -> Result<Option<Node>> {
        // Scenery.getChild(player): a morph's child by the player's varbit
        // or varp, as for scenery options.
        let Node::Scenery(object) = scenery else {
            return Err(Error::Cast);
        };
        let p = self.player_of(player)?;
        let live = &mut *self.0;
        let inner = &mut live.inner;
        let mut morphs = super::super::scenery::Morphs {
            state: &mut inner.state,
            frames: &mut inner.frames,
            players: &inner.players,
            varbits: &inner.varbits,
        };
        crate::world::scenery_node::child(
            &mut live.walk.scene.definitions,
            &mut morphs,
            object,
            Some(p.node()),
        )
        .map(|child| Some(Node::Scenery(child)))
        .map_err(err)
    }
    fn zone_use_with(&mut self, player: &Node, _: &Node, _: &Node) -> Result<bool> {
        let p = self.player_of(player)?;
        let monitor = self.0.monitor(&p.0);
        if monitor.zones().is_empty() {
            // ZoneMonitor.useWith with no zone: false.
            return Ok(false);
        }
        // None of the six installed zones (ZoneBuilder.startup's) overrides
        // handleUseWith, so each answers false. A zone that does needs the
        // inventory item as a canonical node first.
        self.0.inner.not_ported.default_answer(
            "ZoneMonitor.useWith inside a region zone (no installed region zone overrides handleUseWith: false)",
        );
        Ok(false)
    }
    fn listeners_use(
        &mut self,
        used: &Node,
        with: &Node,
        kind: Kind,
        player: &Node,
    ) -> Result<bool> {
        let registry = self.0.item_actions.listeners.clone();
        registry
            .run_use(self, used.clone(), with.clone(), kind, player.clone())
            .map_err(|e| match e {
                listeners::Error::Null => Error::Null,
                e => err(e),
            })
    }
    fn plugin_use(&mut self, _: &Node, _: &Event<Node>) -> Result<bool> {
        self.0.inner.not_ported.default_answer(
            "PluginInteractionManager for use-with (content plugins not ported: false)",
        );
        Ok(false)
    }
    fn handlers(&mut self, key: i32) -> Result<Option<HandlerList>> {
        // UseWithHandler.HANDLERS: filled by the content UseWithHandler
        // classes this world installs (super::milking's BucketHandler).
        let list = self.0.item_actions.use_handlers.get(key);
        if list.is_none() {
            self.0.inner.not_ported.default_answer(
                "UseWithHandler.HANDLERS for a key no installed handler registered (most content use-with handlers are not ported: null)",
            );
        }
        Ok(list)
    }
    fn close_interface(&mut self, player: &Node) -> Result<()> {
        let p = self.player_of(player)?;
        // With the world's interface context (super::super::global_ui).
        self.0
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(err)
    }
    fn unhandled(&mut self, player: &Node) -> Result<()> {
        // PulseManager.runUnhandledAction(player, STANDARD): a Pulse(1)
        // whose body sends "Nothing interesting happens."; here a world
        // pulse (the canonical PulseManager does not take content bodies).
        let p = self.player_of(player)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            "core.game.system.task.PulseManager$runUnhandledAction$1".into(),
        ));
        self.0
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(err)?;
        self.0
            .item_actions
            .use_pulses
            .push((handle, player.clone()));
        Ok(())
    }
    fn movement(
        &mut self,
        player: &Node,
        destination: &Node,
        handler: Option<&UseHandler>,
        body: Body<Node>,
    ) -> Result<UsePulse> {
        // DSMagicDoorPlugin's getDestination: the tile before the magic door
        // (super::dragon_slayer), the pulse's override as setDest's is.
        let override_method = match handler {
            Some(h) if h.read().handler == super::dragon_slayer::DOOR_HANDLER => {
                let Node::Player(p) = player else {
                    return Err(Error::Cast);
                };
                Some(self.0.magic_door_destination_token(p.node))
            }
            // DSlayerDrainPlugin's getDestination: (3225, 3495)
            // (super::super::demon_slayer).
            Some(h) if h.read().handler == super::super::demon_slayer::DRAIN_HANDLER => {
                let Node::Player(p) = player else {
                    return Err(Error::Cast);
                };
                Some(self.0.drain_destination_token(p.node))
            }
            _ => None,
        };
        if let Some(handler) = handler
            && override_method.is_none()
            && ![
                super::milking::BUCKET_HANDLER,
                super::smelting::SMELT_HANDLER,
                super::smithing::SMITH_HANDLER,
                // JewelleryCraftPlugin has no `getDestination` either; it is
                // the first handler of furnace 21303.
                super::crafting_jewellery::JEWELLERY_HANDLER,
                // Neither PotteryPlugin nor FireUseHandler has one.
                super::crafting_pottery::WHEEL_HANDLER,
                super::crafting_pottery::FIRE_HANDLER,
                // RopeSwing has no `getDestination` either.
                super::agility::ROPE_SWING_HANDLER,
                // HuntingItemUseWithHandler has none; it is the only handler
                // of the set traps.
                super::hunter::USE_HANDLER,
                // Neither RockHammerHandler nor IcecoolerPlugin has one.
                super::super::slayer::ROCK_HAMMER_HANDLER,
                super::super::slayer::ICE_COOLER_HANDLER,
                // MakeStewPlugin has none either.
                super::cooking_recipes::STEW_HANDLER,
                // CombinationRunePlugin has none; it is the only handler of
                // the altars.
                super::runecrafting::COMBINATION_HANDLER,
                // ObeliskHandler has none; it is the only handler of the
                // obelisks.
                super::summoning::OBELISK_HANDLER,
                // HouseServantPlugin has none either.
                super::super::servants::HOUSE_SERVANT_HANDLER,
                // FamiliarFeedPlugin has none either.
                super::super::familiars::pets::FEED_HANDLER,
                // Nor do the giant ent's and the bunyip's configureFamiliar
                // handlers.
                super::super::familiars::specials::USE_WITH_HANDLER,
                // Neither BoneOfferPlugin nor ShieldBlessingPlugin has one.
                super::super::chapel::BONE_OFFER_HANDLER,
                super::super::chapel::SHIELD_BLESSING_HANDLER,
                // Nor does ArmourStand.
                super::super::benches::ARMOUR_STAND_HANDLER,
                // Nor does EctoplasmFillPlugin, the only handler of the slime.
                super::skill_items::ECTOPLASM_HANDLER,
                // Nor does AnimationRoom's handler, the only one of the
                // animator.
                super::warriors_guild::ANIMATOR_HANDLER,
                // Nor does ImpJarCreatePlugin, the only handler of the lamp
                // oil still (5908's children and 5909).
                super::skill_items::IMP_JAR_HANDLER,
                // Nor does KalphiteEntranceHandler's, the only handler of the
                // tunnel entrances 3827 and 23609.
                super::dungeon_entrances::ROPE_HANDLER,
                // Nor does PickaxeOnRubble, the only handler of the cellar
                // wall (super::super::lost_tribe).
                super::super::lost_tribe::RUBBLE_HANDLER,
                // Nor does RestlessGhostSkull, the only handler of the
                // coffins (super::super::restless_ghost).
                super::super::restless_ghost::SKULL_HANDLER,
                // Nor does BKCabbagePlugin, the only handler of the hole
                // (super::super::black_knights_fortress).
                super::super::black_knights_fortress::CABBAGE_HANDLER,
            ]
            .contains(&handler.read().handler)
            // Nor do the gnome cooking handlers (super::gnome_restaurant).
            && super::gnome_restaurant::use_class(handler.read().handler).is_none()
        {
            return refused("a UseWithHandler's MovementPulse with a getDestination override");
        }
        // `new MovementPulse(player, event.getUsedWith())`: the two-argument
        // constructor, whose destination flag is ENTITY for an NPC or a
        // player and null otherwise (scenery: the path to the object
        // itself); its arrival runs `body`. The three-argument constructor
        // with a handler is the same pulse while the handler's
        // `getDestination` is UseWithHandler's null (BucketHandler's).
        let Node::Player(p) = player else {
            return Err(Error::Cast);
        };
        let flag = match destination {
            Node::Npc(_) | Node::Player(_) => Some(crate::world::movement::Flag::Entity),
            Node::Scenery(_) => None,
            Node::Item(_) | Node::Ground(_) => {
                return refused("UseWithHandler's MovementPulse to an item");
            }
        };
        self.0
            .approach_movement(
                p.clone(),
                destination,
                flag,
                override_method,
                super::super::round::Pending::UseWith(body),
            )
            .map(UsePulse::Movement)
            .map_err(err)
    }
    fn delayed(&mut self, _: &Event<Node>, body: Body<Node>) -> Result<UsePulse> {
        Ok(UsePulse::Items(body))
    }
    fn run_pulse(&mut self, player: &Node, pulse: UsePulse) -> Result<()> {
        // player.getPulseManager().run(pulse, STANDARD).
        match pulse {
            UsePulse::Movement(pulse) => self.0.run_listener_movement(pulse).map_err(err),
            UsePulse::Items(body) => {
                // `new Pulse(1, player, used, with)`: the two items are
                // never inactive, the player leaving stops the pulse.
                let p = self.player_of(player)?;
                let handle = Shared::new(pulses::Pulse::new(
                    1,
                    Some(Shared::new(vec![Some(p.node())])),
                    pulses::Class::Other,
                    body.class_name().into(),
                ));
                if self.0.run_standard_pulse(&p, handle.clone()).map_err(err)? {
                    let pulses = &mut self.0.item_actions.use_item_pulses;
                    pulses.retain(|(h, _)| h.read().running);
                    pulses.push((handle, body));
                }
                Ok(())
            }
        }
    }
    fn dispatch_use(&mut self, player: &Node, used: i32, with: i32) -> Result<()> {
        // event.getPlayer().dispatch(UseWithEvent(used, with)).
        let p = self.player_of(player)?;
        self.0
            .entity_event(
                &p.0,
                super::super::events::LiveEvent::UseWith { used, with },
            )
            .map_err(err)
    }
    fn use_handle(&mut self, handler: &UseHandler, event: &Event<Node>) -> Result<bool> {
        let id = handler.read().handler;
        let p = self.player_of(&event.player)?;
        match self.0.use_handler_handle(id, &p, event) {
            Some(result) => {
                self.0.inner.drain(&p);
                result.map_err(err)
            }
            None => refused("UseWithHandler.handle of a handler this world did not install"),
        }
    }
    fn face_location(&mut self, node: &Node, from: Option<[i32; 3]>) -> Result<Option<[i32; 3]>> {
        // Node.getFaceLocation(fromLoc) of a scene object, an NPC or a
        // player: its location and size.
        let [x, y, z] = from.ok_or(Error::Null)?;
        let (location, size) = match node {
            Node::Scenery(object) => {
                let object = object.read();
                (object.location.clone(), object.node_size)
            }
            Node::Npc(h) | Node::Player(h) => {
                let state = &self.0.inner.state;
                let location = state
                    .node_location(h.node)
                    .map_err(err)?
                    .ok_or(Error::Null)?;
                let size = state.actor(h.node).map_err(err)?.view.size;
                (location, size)
            }
            _ => {
                return refused("Node.getFaceLocation of a use-with target that is an item");
            }
        };
        Ok(Some(
            crate::world::legacy_interaction::node_face_location(
                &location,
                size,
                &crate::world::doors::Location::new(x, y, z),
            )
            .coordinates(),
        ))
    }
    fn face(&mut self, player: &Node, location: Option<[i32; 3]>) -> Result<()> {
        // player.faceLocation(location).
        let p = self.player_of(player)?;
        let masks = self.0.inner.canonical(&p).player.masks();
        masks
            .face_location(location.map(|[x, y, z]| crate::world::doors::Location::new(x, y, z)))
            .map_err(err)?;
        Ok(())
    }
}

impl super::super::host::Live {
    /// `processUseWith`.
    pub fn use_with(&mut self, player: &super::super::P, request: use_with::UseWith) -> Result<()> {
        let node = Node::Player(player.0.clone());
        use_with::process(&mut Ctx(self), &node, request)
    }
    /// `processSlotSwitch`.
    pub fn slot_switch(
        &mut self,
        player: &super::super::P,
        request: crate::world::packet_handlers::slot_switch::SlotSwitch,
    ) -> Result<()> {
        let node = Node::Player(player.0.clone());
        crate::world::packet_handlers::slot_switch::process(&mut Ctx(self), &node, request)
    }
    /// A use-with pulse's body, if this world submitted it.
    pub fn use_pulse(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let items = &mut self.item_actions.use_item_pulses;
        if let Some(at) = items.iter().position(|(h, _)| h.same(pulse)) {
            // UseWithHandler$2's body.
            let (_, body) = items.remove(at);
            return Some(use_with::pulse(&mut Ctx(self), &body));
        }
        let at = self
            .item_actions
            .use_pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let (_, player) = self.item_actions.use_pulses.remove(at);
        let ctx = Ctx(self);
        let result = match ctx.player_of(&player) {
            Ok(p) => ctx
                .0
                .inner
                .message(&p, crate::world::legacy_interaction::NOTHING)
                .map_err(err),
            // The player left: the pulse's check stops it.
            Err(_) => Ok(()),
        };
        Some(result.map(|()| true))
    }
}
