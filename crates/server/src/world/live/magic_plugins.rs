//! The standard book's non-combat `MagicSpell` plugins
//! (`world::spells::plugins`: EnchantSpell, EnchantCrossbowSpell with
//! BoltEnchantingInterface, ChargeSpell with its SpellCharge timer,
//! TelekineticGrabSpell, BountyLocateSpell) over the live world.
//!
//! [`ModernHost`] answers the plugins' services beyond the listeners': the
//! canonical inventory (`replaceSlot`, charged items), the native skills,
//! the update masks and animator, the interfaces (432 and its item zooms),
//! the player's pulse manager (the bolt pulse), the world pulser (the grab
//! pulse), the named locks, the timers (`SpellCharge` is registered by the
//! class scan, super::timers), the ground items (`GroundItemManager`,
//! `PickupHandler.canTake`, the projectile clipping), the live projectiles
//! and the positioned graphics packet.
//!
//! Answered from what this world holds: `SpellBlocks` (BallInteraction's
//! block of item 2407 if the class scan names it), Ahab's beer
//! (`GroundItemManager.get(1917, (3049, 3257, 0), null)`), and the
//! Bounty Hunter extension: `BountyHunterActivity` has no port, so no
//! player carries it and the locate spell answers "You can only use this
//! spell in the Bounty Hunter craters.".
//!
//! Refused by name: `PlayerMonitor.log`, the Mage Training Arena's
//! services (Enchantment Chamber shapes and points, the Telekinetic
//! Theatre's statue; no MTA zone is registered here, so the zone checks
//! answer false first), Ahab's dialogue, and the bounty services after the
//! extension (never reached).
use super::{P, host::Live, items::Node, modern_spells::ModernHost};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    pulses,
    world::{
        action_locks,
        animation::{Animation as NativeAnimation, Graphics as NativeGraphics, Priority},
        combat_pulse as cp,
        doors::Location,
        ground_item::{self as ground, Handle as Ground},
        ground_manager as manager,
        packet_handlers::Container,
        pathfinding::{self as pf, projectile},
        spells::{
            SpellBook,
            modern::{self as m, Animation, Error, Graphics, ItemNode, Result},
            plugins::{self as p, Bounty, CastTarget, Chase, GroundInfo, Pulse, Shape},
        },
    },
};

/// The node a plugin is cast on, as the live world holds it.
pub type PluginTarget = CastTarget<Node, Ground>;

/// BoltEnchantingInterface's class (the component plugin of 432).
pub const BOLT_INTERFACE_CLASS: &str = "content.global.handlers.iface.BoltEnchantingInterface";
/// BallInteraction, whose `newInstance` blocks the telekinetic grab on
/// item 2407.
const BALL_INTERACTION: &str = "content.region.asgarnia.taverley.quest.witchshouse.BallInteraction";
/// `SpecialGroundItems.AHAB_BEER`: item and location.
const AHAB_BEER: (i32, [i32; 3]) = (1917, [3049, 3257, 0]);

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn native_animation(a: Animation) -> NativeAnimation {
    let priority = match a.priority {
        "LOW" => Priority::Low,
        "HIGH" => Priority::High,
        "VERY_HIGH" => Priority::VeryHigh,
        _ => Priority::Mid,
    };
    NativeAnimation::with(a.id, 0, Some(priority))
}

/// BoltEnchantingInterface, the component plugin of 432.
pub struct BoltPlugin;
impl crate::world::component_objects::NativeObject for BoltPlugin {}

/// The scene's clipping flags as the projectile path reads them.
struct Flags<'a>(&'a mut Live);
impl projectile::Context for Flags<'_> {
    fn flag(&mut self, z: i32, x: i32, y: i32, projectile: bool) -> pf::Result<i32> {
        let walk = &mut self.0.walk;
        walk.scene
            .context(&mut walk.maps)
            .clipping(Location::new(x, y, z), projectile)
            .map_err(|e| pf::Error::Binding(e.0))
    }
}
/// A node of size `.0` at `.1`.
struct Footprint(i32, Location);
impl projectile::Footprint for Footprint {
    fn size(&self) -> pf::Result<i32> {
        Ok(self.0)
    }
    fn location(&self) -> pf::Result<Option<Location>> {
        Ok(Some(self.1.clone()))
    }
}

impl ModernHost<'_> {
    fn ground_location(ground: &Ground) -> Result<[i32; 3]> {
        Ok(ground
            .read()
            .location
            .clone()
            .ok_or(Error::Null)?
            .coordinates())
    }
    fn locks_kind(&mut self, kind: action_locks::Kind) -> Result<bool> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(bind)?;
        locks
            .is_kind_locked(kind, state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn key(key: &str) -> action_locks::Key {
        Some(key.encode_utf16().collect())
    }
    fn timer_instance(&mut self, identifier: &str) -> Result<Option<crate::timers::Handle>> {
        let p = self.p.clone();
        self.live
            .with_timers(&p, |natives, manager| {
                let registry = natives.registry.clone();
                registry.instance(identifier, &[], manager, &mut (), natives)
            })
            .map_err(bind)
    }
}

impl p::Host for ModernHost<'_> {
    type Ground = Ground;

    fn ground_info(&mut self, ground: &Ground) -> Result<GroundInfo> {
        let item = ground::as_item(ground);
        let item = item.read();
        Ok(GroundInfo {
            id: item.id(),
            amount: item.amount(),
            charge: item.charge(),
            at: Self::ground_location(ground)?,
        })
    }
    fn node_location(&mut self, node: &Node) -> Result<Option<[i32; 3]>> {
        Ok(match node {
            Node::Player(h) | Node::Npc(h) => {
                self.live.cloc(&P(h.clone())).map(|l| l.coordinates())
            }
            Node::Scenery(s) => Some(s.read().location.coordinates()),
            Node::Ground(g) => Some(Self::ground_location(g)?),
            Node::Item(_) => None,
        })
    }
    fn is_ahab_beer(&mut self, ground: &Ground) -> bool {
        let (id, [x, y, z]) = AHAB_BEER;
        let beer = super::ground_items::World::with(self.live, |w| {
            manager::get(w, id, Some(Location::new(x, y, z)), None)
        });
        matches!(beer, Ok(Some(beer)) if beer.same(ground))
    }
    fn spell_book(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.spell_book)
            .map_err(bind)
    }
    fn face_temporary(&mut self, target: Option<&Node>, _: i32, ticks: i32) -> Result<()> {
        let target = match target {
            None => self.p.clone(),
            Some(Node::Player(h) | Node::Npc(h)) => P(h.clone()),
            Some(_) => return Err(Error::Cast),
        };
        let p = self.p.clone();
        cp::Host::face_temporary(self.live, &p, Some(&target), ticks).map_err(bind)
    }
    fn level_assist(&mut self, skill: i32, discard_assist: bool) -> Result<i32> {
        crate::world::combat_swing::Host::level_with(self.live, &self.p, skill, discard_assist)
            .map_err(bind)
    }
    fn autocast(&mut self) -> Result<Option<i32>> {
        let p = self.p.clone();
        Ok(self.live.autocast_key(&p).map_err(bind)?.map(|(_, id)| id))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        // RandomFunction.getRandom: (int) (Math.random() * (max + 1)).
        let drawn = self.live.inner.generators.math_random();
        Ok((drawn * f64::from(max.wrapping_add(1))) as i32)
    }
    fn random_int(&mut self, max: i32) -> Result<i32> {
        // RandomFunction.random(maxValue): RANDOM.nextInt, 0 without a
        // positive bound.
        if max <= 0 {
            return Ok(0);
        }
        crate::world::combat_swing::Host::next_int(self.live, max)
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
    fn graphics(&mut self, graphics: Option<Graphics>) -> Result<()> {
        let Some(g) = graphics else {
            return Ok(());
        };
        let p = self.p.clone();
        self.live
            .entity_visualize(&p, None, Some(NativeGraphics::new(g.id, g.height, g.delay)))
            .map_err(bind)
    }
    fn animate(&mut self, animation: Option<Animation>) -> Result<()> {
        let Some(a) = animation else {
            return Ok(());
        };
        let p = self.p.clone();
        self.live
            .entity_visualize(&p, Some(native_animation(a)), None)
            .map_err(bind)
    }
    fn add_experience_mod(&mut self, skill: i32, amount: f64, player_mod: bool) -> Result<()> {
        let p = self.p.clone();
        let added =
            cp::Host::add_experience(self.live, &p, skill, amount, player_mod).map_err(bind);
        self.live.inner.drain(&p);
        added
    }
    fn inventory_add_charged(&mut self, id: i32, amount: i32, charge: i32) -> Result<bool> {
        let item = Shared::new(NativeItem::new(id, amount, charge, &self.live.inner.items));
        let node = Node::Player(self.p.0.clone());
        let added = super::items::Ctx(self.live)
            .with_container(&node, Container::Inventory, |c, defs, ctx| {
                c.add(Some(&item), true, -1, defs, ctx)
            })
            .map_err(bind);
        self.live.inner.drain(&self.p);
        added
    }
    fn replace_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<Option<ItemNode>> {
        // ContentAPI replaceSlot(player, slot, Item(id, amount)) with no
        // current item: `inventory.replace(item, slot)`.
        let item = Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items));
        let node = Node::Player(self.p.0.clone());
        let old = super::items::Ctx(self.live)
            .with_container(&node, Container::Inventory, |c, defs, ctx| {
                let item = (id != 65535 && amount > 0).then_some(&item);
                c.replace(item, slot, true, defs, ctx)
            })
            .map_err(bind);
        self.live.inner.drain(&self.p);
        Ok(old?.map(|old| {
            let old = old.read();
            ItemNode {
                id: old.id(),
                amount: old.amount(),
                slot: old.index,
            }
        }))
    }
    fn monitor(&mut self, _: &str, _: &str) -> Result<()> {
        refuse("PlayerMonitor.log (the enchant's slot-replacement alert)")
    }
    fn shape_for(&mut self, item: i32) -> Result<Option<Shape>> {
        // EnchantingZone.Shapes.forItem (super::items::mta): the bonus shape
        // is read from the arena's statics, built when it is installed.
        if !self.live.round.mta.installed {
            return refuse("EnchantingZone.Shapes (MageTrainingArenaPlugin is not installed)");
        }
        Ok(self.live.mta_shape_is_bonus(item).map(
            |bonus| {
                if bonus { Shape::Bonus } else { Shape::Shape }
            },
        ))
    }
    fn mta_points(&mut self, index: i32, points: i32) -> Result<()> {
        if !self.live.round.mta.installed {
            return refuse(
                "EnchantingZone.incrementPoints (MageTrainingArenaPlugin is not installed)",
            );
        }
        let p = self.p.clone();
        self.live
            .mta_enchant_points(&p, index, points)
            .map_err(bind)
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        let opened = crate::world::player_death::Host::open_interface(self.live, &self.p.0, id)
            .map_err(bind);
        self.live.inner.drain(&self.p);
        opened
    }
    fn close_interface(&mut self) -> Result<bool> {
        let p = self.p.clone();
        self.live.close_interfaces_of(&p).map_err(bind)
    }
    fn item_zoom(
        &mut self,
        item: i32,
        amount: i32,
        zoom: i32,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        // DisplayModel ITEM: the amount when positive, else the zoom.
        let value = if amount > 0 { amount } else { zoom };
        let counter = self
            .live
            .inner
            .canonical(&self.p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_object(
            iface.wrapping_shl(16) | child,
            item,
            value,
            counter,
        );
        self.live.inner.queue_native(&self.p, frame);
        Ok(())
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        Ok(inventory.contains(id, amount))
    }
    fn run_pulse(&mut self, pulse: Pulse<Ground>) -> Result<()> {
        // pulseManager.run(new Pulse(1) { ... }): a STANDARD pulse.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse
                .describe()
                .split(' ')
                .next()
                .unwrap_or_default()
                .to_string(),
        ));
        let p = self.p.clone();
        let submitted = self
            .live
            .run_content_pulse(&p, handle.clone(), |_| true)
            .map_err(Error::Binding)?;
        if submitted {
            self.live.round.magic.track_plugin_pulse(handle, p, pulse);
        }
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: Pulse<Ground>) -> Result<()> {
        // GameWorld.Pulser.submit(new Pulse(delay, entity) { ... }).
        let Pulse::Grab { delay, .. } = &pulse else {
            return Err(Error::Cast);
        };
        let handle = Shared::new(pulses::Pulse::new(
            *delay,
            Some(Shared::new(vec![Some(self.p.node())])),
            pulses::Class::Other,
            "content.minigame.mta.TelekineticGrabSpell$1".into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(bind)?;
        let p = self.p.clone();
        self.live.round.magic.track_plugin_pulse(handle, p, pulse);
        Ok(())
    }
    fn is_locked(&mut self, key: &str) -> Result<bool> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(bind)?;
        locks
            .is_locked(&Self::key(key), state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn lock_named(&mut self, key: &str, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(bind)?;
        locks
            .lock_custom(Self::key(key), ticks, None, state, &mut action_locks::Clock)
            .map(|_| ())
            .map_err(bind)
    }
    fn remove_timer(&mut self, identifier: &str) -> Result<()> {
        let node = self.p.0.clone();
        super::timers::remove_timer(self.live, &node, identifier).map_err(bind)
    }
    fn spawn_timer(&mut self, identifier: &str) -> Result<bool> {
        Ok(self.timer_instance(identifier)?.is_some())
    }
    fn register_timer(&mut self, identifier: &str, _: i32) -> Result<()> {
        let timer = self.timer_instance(identifier)?;
        let p = self.p.clone();
        let registered = self
            .live
            .with_timers(&p, |natives, manager| {
                manager.register_optional(timer.as_ref(), &mut (), natives)
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        registered
    }
    fn interaction_locked(&mut self) -> Result<bool> {
        self.locks_kind(action_locks::Kind::Interaction)
    }
    fn component_locked(&mut self) -> Result<bool> {
        self.locks_kind(action_locks::Kind::Component)
    }
    fn projectile_clipped(&mut self, ground: &Ground, check_close: bool) -> Result<bool> {
        // CombatSwingHandler.isProjectileClipped(player, item, checkClose).
        let here = self.live.cloc(&self.p).ok_or(Error::Null)?;
        let [x, y, z] = Self::ground_location(ground)?;
        let size = ground.read().node_size;
        projectile::can_reach(
            &mut Flags(self.live),
            &Footprint(1, here),
            Some(&Footprint(size, Location::new(x, y, z))),
            check_close,
        )
        .map_err(bind)
    }
    fn can_take(&mut self, ground: &Ground, kind: i32) -> Result<bool> {
        let player = self.p.0.clone();
        let taken = super::ground_items::World::with(self.live, |w| {
            crate::world::pickup::can_take(w, Some(&player), Some(ground), kind)
        })
        .map_err(bind);
        self.live.inner.drain(&self.p);
        taken
    }
    fn spell_blocked(&mut self, spell_id: i32, ground: &Ground) -> Result<bool> {
        // SpellBlocks.isBlocked(spellId, node): the names of the registered
        // nodes; BallInteraction registers Item(2407) under the grab.
        if spell_id != p::GRAB_SPELL
            || !crate::startup::scan::section("scan.initializable").contains(&BALL_INTERACTION)
        {
            return Ok(false);
        }
        let id = ground::as_item(ground).read().id();
        let name = |h: &mut Self, id: i32| -> Option<String> { m::Host::item_name(h, id) };
        Ok(name(self, id) == name(self, 2407))
    }
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()> {
        m::Host::dialogue(self, text)
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        if id != crate::world::spells::lunar::SWAP_DIALOGUE {
            return refuse(
                "Ahab's dialogue (DialogueInterpreter.open(2692)) from the telekinetic grab",
            );
        }
        // Spellbook Swap: dialogueInterpreter.open(3264731), the native
        // SpellbookSwapDialogue (super::spellbook_swap).
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, id, &[]);
        self.live.inner.drain(&p);
        match opened.map_err(bind)? {
            true => Ok(()),
            false => {
                refuse("SpellbookSwapDialogue (not registered: the class scan does not name it)")
            }
        }
    }
    fn send_projectile(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        id: i32,
        start_height: i32,
        end_height: i32,
        start_delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()> {
        let at = |[x, y, z]: [i32; 3]| Location::new(x, y, z);
        let projectile = super::combat::projectiles::Projectile {
            source_location: Some(at(start)),
            victim: None,
            end_location: Some(at(end)),
            id,
            start_height,
            end_height,
            start_delay,
            speed,
            angle,
            distance,
        };
        self.live.projectile_send(projectile).map_err(bind)
    }
    fn ground_item(&mut self, id: i32, at: [i32; 3]) -> Result<Option<Ground>> {
        let [x, y, z] = at;
        let player = self.p.0.clone();
        super::ground_items::World::with(self.live, |w| {
            manager::get(w, id, Some(Location::new(x, y, z)), Some(player))
        })
        .map_err(bind)
    }
    fn ground_active(&mut self, ground: &Ground) -> Result<bool> {
        super::ground_items::World::with(self.live, |w| ground::is_active(w, ground)).map_err(bind)
    }
    fn destroy_ground(&mut self, ground: &Ground) -> Result<()> {
        let destroyed = super::ground_items::World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            manager::destroy(w, &manager, Some(ground.clone()))
        });
        self.live.inner.drain(&self.p);
        destroyed.map(|_| ()).map_err(bind)
    }
    fn positioned_graphics(&mut self, graphics: Graphics, at: [i32; 3]) -> Result<()> {
        // PacketDispatch.sendPositionedGraphics (super::graphics).
        let shape = [graphics.id, graphics.height, graphics.delay];
        if !self.live.send_positioned_graphic(&self.p, shape, at) {
            return Err(Error::Null);
        }
        Ok(())
    }
    fn move_statue(&mut self) -> Result<()> {
        if !self.live.round.mta.installed {
            return refuse("TelekineticZone.moveStatue (MageTrainingArenaPlugin is not installed)");
        }
        let p = self.p.clone();
        self.live.mta_move_statue(&p).map_err(bind)
    }
    fn bounty(&mut self) -> Result<Option<Bounty>> {
        // entity.getExtension(BountyHunterActivity.class): the activity is
        // not ported, so no player carries the extension.
        Ok(None)
    }
    fn stunned(&mut self) -> Result<bool> {
        refuse("isStunned from the bounty locate (Bounty Hunter)")
    }
    fn in_combat(&mut self) -> Result<bool> {
        refuse("inCombat from the bounty locate (Bounty Hunter)")
    }
    fn bounty_chase(&mut self, _: Chase) -> Result<()> {
        refuse("the bounty locate's MovementPulse (Bounty Hunter)")
    }
    fn teleport_location_near(&mut self, _: [i32; 3], _: i32) -> Result<Option<[i32; 3]>> {
        refuse("RegionManager.getTeleportLocation from the bounty locate (Bounty Hunter)")
    }
    fn teleport_with_audio(&mut self, _: Option<[i32; 3]>, _: i32) -> Result<bool> {
        refuse("the bounty locate's teleport (Bounty Hunter)")
    }
    fn stop_teleport(&mut self) -> Result<()> {
        refuse("the bounty locate's teleport (Bounty Hunter)")
    }
}

fn message(e: Error) -> String {
    match e {
        Error::Binding(s) => s,
        other => other.class().to_string(),
    }
}

impl super::magic::MagicWorld {
    /// Tracks a plugin pulse (dropping the entries of pulses that ended
    /// without their body, a pulse manager having stopped them).
    pub fn track_plugin_pulse(&mut self, handle: pulses::Handle, p: P, pulse: Pulse<Ground>) {
        self.plugin_pulses.retain(|(h, _, _)| h.read().running);
        self.plugin_pulses.push((handle, p, pulse));
    }
}

impl Live {
    /// `MagicSpell.castSpell(player, book, spellId, target)` for a spell a
    /// non-combat plugin registers (`world::spells::plugins`).
    pub fn cast_plugin(
        &mut self,
        player: &P,
        book: SpellBook,
        spell_id: i32,
        target: &PluginTarget,
    ) -> std::result::Result<bool, String> {
        let mut h = ModernHost {
            live: self,
            p: player.clone(),
        };
        let result = p::cast_spell(&mut h, book, spell_id, target);
        self.drain_all();
        result.map_err(message)
    }

    /// `BoltEnchantingInterface.handle`: a button of 432.
    pub fn bolt_button(&mut self, player: &P, button: i32) -> std::result::Result<bool, String> {
        let mut h = ModernHost {
            live: self,
            p: player.clone(),
        };
        let result = p::bolt_interface(&mut h, button);
        self.drain_all();
        result.map_err(message)
    }

    /// A plugin pulse by identity (the bolt pulse, the grab pulse): `Some`
    /// with whether the runner drops it.
    pub fn plugin_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.round.magic.plugin_pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, player, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&player.node()) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let mut h = ModernHost {
            live: self,
            p: player.clone(),
        };
        h.live.round.magic.current_plugin_pulse = Some(handle.clone());
        let result = p::pulse(&mut h, &mut task);
        self.round.magic.current_plugin_pulse = None;
        self.drain_all();
        if matches!(result, Ok(false)) {
            self.round.magic.plugin_pulses.push((handle, player, task));
        }
        Some(result.map_err(message))
    }

    /// `BoltEnchantingInterface.newInstance(null)`
    /// (`ComponentDefinition.put(432, this)`), if the class scan names it.
    pub fn install_bolt_interface(&mut self) {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&BOLT_INTERFACE_CLASS) {
            self.inner.registry.for_id(p::BOLT_INTERFACE).write().plugin =
                Some(crate::world::component_objects::Plugin::new(BoltPlugin));
        }
    }
}
