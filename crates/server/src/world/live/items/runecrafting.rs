//! Runecrafting in the live world (`world::runecrafting`, corpus
//! `fixtures/runecrafting`): RunecraftingPlugin's scenery, NPC and item
//! options and EssenceTeleport, with the world pulses they submit kept here
//! and run by the world's pulser.
//!
//! `Crafter` is the library's `Host` over the live world for one player:
//! the quest framework (`QuestRepository.isComplete`, `hasRequirement`),
//! the rights, messages, the action locks, the teleport location, the
//! player's and the NPC's animator, the NPC's temporary face and forced
//! chat, `playGlobalAudio`, the projectile chunk flags, varps, the
//! canonical inventory and saved global data (the abyss charges and the
//! essence teleporter), `RandomFunction.RANDOM` and the TeleportEvent.
//!
//! Refused by name (docs/runecrafting.md): the abyss's squeeze-through
//! gaps (the overlay and the minimap state) and the Ourania ladders
//! (`ClimbActionHandler.climb` from content). The binding has no corpus of
//! its own: the live_world `runecrafting` scenario walks it.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics},
        doors::Location,
        packet_handlers::Container as Held,
        runecrafting::{self as rc, Error, Loc, Result, WorldPulse, plugin},
    },
};

/// The RunecraftingPlugin object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct RunecraftingPlugin;
impl option_handler::NativeOptionHandler for RunecraftingPlugin {}

/// The plugin and the world pulses it submitted.
#[derive(Default)]
pub struct RunecraftingWorld {
    pub plugin: Option<option_handler::Handle>,
    /// The pulses, by their pulse object, with the player's node.
    pub pulses: Vec<(pulses::Handle, usize, WorldPulse<P>)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}

/// `world::runecrafting`'s host over the live world for one player.
pub struct Crafter<'a> {
    pub live: &'a mut Live,
    pub p: P,
}
impl Crafter<'_> {
    fn player(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn quest<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::live::quests::QuestHost<'_>,
            crate::world::quests::Player,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let p = self.p.clone();
        self.live.inner.quest_call(&p, f).map_err(fail)
    }
    fn with_inventory<T>(
        &mut self,
        f: impl FnOnce(&crate::inventory::container::Container) -> T,
    ) -> Result<T> {
        let node = self.player();
        let inventory = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        Ok(f(&inventory))
    }
}

impl rc::Host for Crafter<'_> {
    type Npc = P;

    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn quest_repository_complete(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::repository::is_complete(h, me, ordinal))
    }
    fn is_administrator(&mut self) -> Result<bool> {
        let rights = self
            .live
            .inner
            .with_profile(&self.p, |profile| profile.details.rights())
            .map_err(fail)?
            .map_err(fail)?;
        Ok(rights == crate::player::details::Rights::Administrator)
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::api::has_requirement(h, me, ordinal, true))
    }
    fn player_location(&mut self) -> Result<Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self) -> Result<()> {
        self.live
            .inner
            .state
            .locks(&self.p.0)
            .map_err(fail)?
            .unlock();
        Ok(())
    }
    fn teleport(&mut self, to: Loc) -> Result<()> {
        // `properties.teleportLocation = to`.
        let actor = self.live.inner.state.actor(self.p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(location(to));
        Ok(())
    }
    fn player_graphics(&mut self, id: i32, height: i32) -> Result<()> {
        let p = self.p.clone();
        self.live
            .entity_visualize(&p, None, Some(Graphics::new(id, height, 0)))
            .map_err(fail)
    }
    fn varp(&mut self, id: i32) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::get_varp(ctx, owner, id)
            })
            .map_err(fail)
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.with_inventory(|c| c.contains(id, amount))
    }
    fn inventory_slot(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        self.with_inventory(|c| c.slot(Some(&item), false))
    }
    fn inventory_item(&mut self, slot: i32) -> Result<Option<i32>> {
        self.with_inventory(|c| c.get(slot).map(|i| i.read().id()))
    }
    fn item_charge(&mut self, slot: i32) -> Result<i32> {
        self.with_inventory(|c| c.get(slot).map(|i| i.read().charge()))?
            .ok_or(Error::Null)
    }
    fn set_item_charge(&mut self, slot: i32, charge: i32) -> Result<()> {
        let item = self.with_inventory(|c| c.get(slot))?.ok_or(Error::Null)?;
        item.write().set_charge(charge);
        Ok(())
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.player();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        everyday.remove_from_inventory(&node, &item).map_err(fail)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.player();
        Everyday(Ctx(self.live))
            .add_to_inventory(&node, id, amount)
            .map_err(fail)
    }
    fn reset_abyss(&mut self) -> Result<()> {
        self.live
            .inner
            .with_profile(&self.p, |profile| {
                profile
                    .saved
                    .global
                    .abyss_data
                    .iter_mut()
                    .for_each(|c| *c = false)
            })
            .map_err(fail)
    }
    fn has_abyss_charge(&mut self, index: i32) -> Result<bool> {
        self.live
            .inner
            .with_profile(&self.p, |profile| {
                profile.saved.global.abyss_data.get(index as usize).copied()
            })
            .map_err(fail)?
            .ok_or(Error::Index)
    }
    fn set_abyss_charge(&mut self, index: i32) -> Result<()> {
        self.live
            .inner
            .with_profile(&self.p, |profile| {
                profile
                    .saved
                    .global
                    .abyss_data
                    .get_mut(index as usize)
                    .map(|c| *c = true)
            })
            .map_err(fail)?
            .ok_or(Error::Index)
    }
    fn essence_teleporter(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.saved.global.essence_teleporter)
            .map_err(fail)
    }
    fn set_essence_teleporter(&mut self, id: i32) -> Result<()> {
        self.live
            .inner
            .with_profile(&self.p, |profile| {
                profile.saved.global.essence_teleporter = id
            })
            .map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(maxValue): 0 without a draw below 1.
        if bound <= 0 {
            return Ok(0);
        }
        let drawn = self.live.inner.generators.shared_next_int(bound);
        drawn.ok_or_else(|| fail("RandomFunction.RANDOM.nextInt"))
    }
    fn dispatch_teleport(&mut self, _: &P, _: Loc) -> Result<()> {
        // player.dispatch(TeleportEvent(TELE_OTHER, NPC, npc, location)).
        let p = self.p.0.clone();
        self.live
            .entity_event(&p, super::super::events::LiveEvent::Teleport)
            .map_err(fail)
    }
    fn global_audio(&mut self, at: Loc, id: i32, delay: i32, loops: i32) -> Result<()> {
        // Audio.defaultAudioRadius: 8.
        self.live
            .global_audio_full(location(at), id, delay, loops, 8)
            .map_err(fail)
    }
    fn projectile_to_player(&mut self, npc: &P, id: i32) -> Result<()> {
        // Projectile.create(npc, player, id): heights 40 and 36, delay 41,
        // speed 46 + distance * 5, angle 5, distance size << 5.
        let p = self.p.clone();
        let projectile = self
            .live
            .projectile_speed_based(npc, &p, id, 40, 36, 41, 5, 5.0)
            .map_err(fail)?;
        self.live.projectile_send(projectile).map_err(fail)
    }
    fn projectile_between(&mut self, from: Loc, to: Loc, id: i32, n: [i32; 6]) -> Result<()> {
        let projectile = super::super::combat::projectiles::Projectile {
            source_location: Some(location(from)),
            victim: None,
            end_location: Some(location(to)),
            id,
            start_height: n[0],
            end_height: n[1],
            start_delay: n[2],
            speed: n[3],
            angle: n[4],
            distance: n[5],
        };
        self.live.projectile_send(projectile).map_err(fail)
    }
    fn submit(&mut self, pulse: WorldPulse<P>) -> Result<()> {
        let checks = pulse
            .checks_player()
            .then(|| Shared::new(vec![Some(self.p.node())]));
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            checks,
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let owner = self.p.node();
        self.live
            .round
            .runecrafting
            .pulses
            .push((handle, owner, pulse));
        Ok(())
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        let row = self.live.inner.npcs.rows.get(&npc.node());
        row.map(|row| row.id).ok_or(Error::Null)
    }
    fn npc_animate(&mut self, npc: &P, id: i32) -> Result<()> {
        self.live
            .entity_visualize(npc, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn npc_face_player(&mut self, npc: &P, ticks: i32) -> Result<()> {
        let p = self.p.clone();
        crate::world::combat_pulse::Host::face_temporary(self.live, npc, Some(&p), ticks)
            .map_err(fail)
    }
    fn npc_graphics(&mut self, npc: &P, id: i32, height: i32) -> Result<()> {
        self.live
            .entity_visualize(npc, None, Some(Graphics::new(id, height, 0)))
            .map_err(fail)
    }
    fn npc_chat(&mut self, npc: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(npc.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn open_overlay(&mut self, _: i32) -> Result<()> {
        refuse("RunecraftingPlugin's squeeze-through (the abyss: its overlay 115)")
    }
    fn close_interfaces(&mut self) -> Result<()> {
        refuse("RunecraftingPlugin's squeeze-through (the abyss)")
    }
    fn close_overlay(&mut self) -> Result<()> {
        refuse("RunecraftingPlugin's squeeze-through (the abyss)")
    }
    fn minimap_state(&mut self, _: i32) -> Result<()> {
        refuse("RunecraftingPlugin's squeeze-through (the abyss: MinimapState)")
    }
    fn climb(&mut self, _: Loc) -> Result<()> {
        refuse("RunecraftingPlugin's climb (the Ourania ladders: ClimbActionHandler.climb)")
    }
    fn run_craft_pulse(&mut self, _: &'static rc::Altar) -> Result<()> {
        refuse("RuneCraftPulse (the altars' craft-rune)")
    }
}

impl Live {
    /// `RunecraftingPlugin.newInstance(null)`, if the class scan names it:
    /// its scenery, NPC and item options. RunePouchPlugin's and
    /// CombinationRunePlugin's registrations wait for their ports.
    pub fn install_runecrafting(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&rc::PLUGIN_CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(rc::PLUGIN_CLASS, RunecraftingPlugin);
        for registration in plugin::registrations() {
            match registration {
                plugin::Registration::Scenery(id, key) => {
                    let definition = self.walk.scene.definitions.for_id(id);
                    let handlers = definition.read().handlers.clone();
                    handlers
                        .write()
                        .insert(key.to_owned(), Property::OptionHandler(plugin.clone()));
                }
                plugin::Registration::Npc(id, key) => {
                    self.walk
                        .npc_definition_handlers
                        .insert((id, key.to_owned()), plugin.clone());
                }
                plugin::Registration::Item(id, key) if !(5509..=5515).contains(&id) => {
                    let definition = self.inner.items.for_id(id);
                    definition
                        .write()
                        .handlers
                        .insert(key.to_owned(), Property::OptionHandler(plugin.clone()));
                }
                // RunePouchPlugin and CombinationRunePlugin.
                plugin::Registration::Item(..)
                | plugin::Registration::Define(_)
                | plugin::Registration::UseWith(_) => {}
            }
        }
        self.round.runecrafting.plugin = Some(plugin);
        Ok(())
    }

    /// RunecraftingPlugin's handler object.
    pub fn is_runecrafting_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<RunecraftingPlugin>().is_some()
    }

    /// `RunecraftingPlugin.handle(player, node, option)`.
    pub fn runecrafting_handle(
        &mut self,
        player: &P,
        node: &rc::Node,
        npc: Option<&P>,
        option: &str,
    ) -> Result<bool> {
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let handled = plugin::handle(&mut host, node, npc, option);
        self.inner.drain(player);
        handled
    }

    /// `EssenceTeleport.teleport(npc, player)`.
    pub fn essence_teleport_spell(&mut self, npc: &P, player: &P) -> Result<()> {
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let sent = rc::essence::teleport(&mut host, npc);
        self.inner.drain(player);
        sent
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn runecrafting_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.runecrafting.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = task.pulse(&mut host);
        self.inner.drain(&p);
        if matches!(result, Ok(false)) {
            self.round.runecrafting.pulses.push((handle, owner, task));
        }
        Some(result)
    }

    /// The player's pulses end with the player.
    pub fn runecrafting_logout(&mut self, node: usize) {
        self.round.runecrafting.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                pulses::stop_base(handle);
            }
            *owner != node
        });
    }
}
