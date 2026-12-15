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
//! The Ourania ladders climb through the global handlers'
//! `ClimbActionHandler.climb`; the law ruins' Entrana check is
//! `world::entrana` over [`EntranaHost`].
//!
//! Refused by name (docs/runecrafting.md): the abyss's squeeze-through
//! gaps (the overlay and the minimap state). The binding has no corpus of
//! its own: the live_world `runecrafting` and `ourania` scenarios walk it.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::world::packet_handlers::use_with::{Event, HandlerData, OBJECT_TYPE};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics, Priority},
        doors::Location,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
        runecrafting::{
            self as rc, Error, Loc, Result, WorldPulse, craft, enchant, plugin, pouch, ruins,
        },
    },
};

/// The RunecraftingPlugin object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct RunecraftingPlugin;
impl option_handler::NativeOptionHandler for RunecraftingPlugin {}
/// RunePouchPlugin's handler object.
pub struct RunePouchPlugin;
impl option_handler::NativeOptionHandler for RunePouchPlugin {}

/// The plugin and the world pulses it submitted.
#[derive(Default)]
pub struct RunecraftingWorld {
    pub plugin: Option<option_handler::Handle>,
    /// The pulses, by their pulse object, with the player's node.
    pub pulses: Vec<(pulses::Handle, usize, WorldPulse<P>)>,
    /// The RuneCraftPulses the players' pulse managers run.
    pub crafts: Vec<(pulses::Handle, usize, craft::RuneCraftPulse)>,
    /// `ServerConstants.RUNECRAFTING_FORMULA_REVISION`
    /// (`world.runecrafting_formula_revision`).
    pub formula_revision: i32,
    /// The AbyssalNPC whose `finalizeDeath` runs (its `createDrop`'s NPC).
    pub abyssal: Option<P>,
    /// Whether AbyssPlugin's listeners are installed.
    pub abyss: bool,
}

/// MysteriousRuinListener's use-with lambda (a talisman on the ruins).
pub struct RuinUse;
/// TalismanEnchantingListener's use-with lambda, with its altar.
pub struct EnchantUse(pub &'static rc::Altar);
impl crate::world::component_objects::NativeObject for EnchantUse {}
impl crate::world::component_objects::NativeObject for RuinUse {}
/// One of AbyssPlugin's `on` lambdas.
pub struct AbyssOn(pub rc::abyss::Listener);
impl crate::world::component_objects::NativeObject for AbyssOn {}
/// MysteriousRuinListener's "enter" lambda.
pub struct RuinEnter;
impl crate::world::component_objects::NativeObject for RuinEnter {}
/// MysteriousRuinListener's equip and unequip lambdas.
pub struct RuinEquip;
impl crate::world::component_objects::NativeObject for RuinEquip {}

/// `EquipmentContainer.SLOT_HAT` and `SLOT_WEAPON`.
const SLOT_HAT: i32 = 0;
const SLOT_WEAPON: i32 = 3;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
/// CombinationRunePlugin's handler id in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const COMBINATION_HANDLER: usize = 20;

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
    fn with_equipment<T>(
        &mut self,
        f: impl FnOnce(&crate::inventory::container::Container) -> T,
    ) -> Result<T> {
        let node = self.player();
        let equipment = Ctx(self.live)
            .container(&node, Held::Equipment)
            .map_err(fail)?;
        Ok(f(&equipment))
    }
    fn amount_of(&mut self, id: i32) -> Result<i32> {
        let items = self.live.inner.items.clone();
        self.with_inventory(|c| c.amount_id(id, &items))
    }
    fn diaries<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::super::subclasses::Diaries<'_>,
            &P,
        ) -> crate::world::player_managers::Result<T>,
    ) -> Result<T> {
        let p = self.p.clone();
        let result = super::super::subclasses::with_diaries(self.live, &p, f);
        self.live.inner.drain(&p);
        result.map_err(fail)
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
    fn climb(&mut self, to: Loc) -> Result<()> {
        // ClimbActionHandler.climb(player, null, destination).
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            None,
            to,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map_err(fail)
    }
    fn run_rune_craft(&mut self, mut pulse: craft::RuneCraftPulse) -> Result<()> {
        // `SkillPulse(player, node)`: `Pulse(1, player, node)`. The player
        // leaving stops the pulse (super::super::round).
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            craft::PULSE_CLASS.into(),
        ));
        let p = self.p.clone();
        let mut started = Ok(());
        let submitted = self
            .live
            .run_content_pulse(&p, handle.clone(), |live| {
                let mut host = Crafter { live, p: p.clone() };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            let owner = p.node();
            self.live
                .round
                .runecrafting
                .crafts
                .push((handle, owner, pulse));
        }
        Ok(())
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.amount_of(id)
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        self.amount_of(id)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.inner.items.for_id(id).read().name.clone();
        name.ok_or(Error::Null)
    }
    fn attribute_int(&mut self, key: &str, default: i32) -> Result<i32> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.integer(key, default).map_err(|_| Error::Cast)
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn player_animate(&mut self, id: i32, priority: &str) -> Result<()> {
        let priority = match priority {
            "HIGH" => Priority::High,
            "MID" => Priority::Mid,
            _ => Priority::Low,
        };
        let p = self.p.clone();
        self.live
            .entity_visualize(&p, Some(Animation::with(id, 0, Some(priority))), None)
            .map_err(fail)
    }
    fn animate_api(&mut self, id: i32, _forced: bool) -> Result<()> {
        // ContentAPI animate(entity, id, false): `entity.animate(Animation(id))`.
        let p = self.p.clone();
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // `playAudio(player, id)`: the synth sound, once, no delay.
        self.live
            .inner
            .queue_native(&self.p, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI removeItem(player, Item(id, amount), INVENTORY).
        let node = self.player();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        everyday.remove_from_inventory(&node, &item).map_err(fail)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.player();
        crate::world::global_items2::Host::add_item_or_drop(
            &mut Everyday(Ctx(self.live)),
            &node,
            id,
            amount,
        )
        .map_err(fail)
    }
    fn increment_attribute(&mut self, key: &str, amount: i32) -> Result<()> {
        // attributes.setAttribute(key, attributes.getAttribute(key, 0) + amount).
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        let read = key.strip_prefix("/save:").unwrap_or(key);
        let current = attributes.integer(read, 0).map_err(|_| Error::Cast)?;
        attributes.set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Int(
                current.wrapping_add(amount),
            )),
        );
        Ok(())
    }
    fn next_double(&mut self) -> Result<f64> {
        Ok(self.live.inner.generators.shared_next_double())
    }
    fn math_random(&mut self) -> Result<f64> {
        Ok(self.live.inner.generators.math_random())
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        crate::world::combat_pulse::Host::add_experience(self.live, &self.p, skill, xp, true)
            .map_err(fail)
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.with_equipment(|c| c.contains(id, amount))
    }
    fn fog_charges(&mut self, charges: i32) -> Result<i32> {
        // `FOGGlovesManager.updateCharges(player, charges)`.
        super::everyday::fog_update_charges(self.live, &self.p, charges).map_err(fail)
    }
    fn gop_team(&mut self) -> Result<bool> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        if attributes.contains_key(craft::GOP_TEAM) {
            return refuse("the Great Orb Project's team (OrbProjUtils)");
        }
        Ok(false)
    }
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        let kind = diary_kind(diary)?;
        self.diaries(|h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(kind),
                level,
                task,
            )
        })
    }
    fn diary_complete(&mut self, diary: &str, level: i32) -> Result<bool> {
        let kind = diary_kind(diary)?;
        self.diaries(|h, owner| {
            use crate::world::player_managers::diary;
            let manager = diary::Host::diaries(h, owner)?;
            let found = manager.diaries.iter().find(|d| d.kind == kind);
            diary::level_complete(
                found.ok_or(crate::world::player_managers::Error::Null)?,
                level,
            )
        })
    }
    fn formula_revision(&mut self) -> Result<i32> {
        Ok(self.live.round.runecrafting.formula_revision)
    }
    fn equipment_contains(&mut self, id: i32) -> Result<bool> {
        self.with_equipment(|c| c.contains(id, 1))
    }
    fn equipment_item(&mut self, slot: i32) -> Result<Option<i32>> {
        self.with_equipment(|c| c.get(slot).map(|i| i.read().id()))
    }
    fn equipment_charge(&mut self, slot: i32) -> Result<i32> {
        self.with_equipment(|c| c.get(slot).map(|i| i.read().charge()))?
            .ok_or(Error::Null)
    }
    fn set_equipment_charge(&mut self, slot: i32, charge: i32) -> Result<()> {
        let item = self.with_equipment(|c| c.get(slot))?.ok_or(Error::Null)?;
        item.write().set_charge(charge);
        Ok(())
    }
    fn equipment_remove(&mut self, id: i32, _fire: bool) -> Result<bool> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let p = self.p.clone();
        super::super::equipment::remove(self.live, &p, &item).map_err(fail)
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::api::is_quest_complete(h, me, ordinal))
    }
    fn can_enter_entrana(&mut self) -> Result<bool> {
        // ItemDefinition.canEnterEntrana(player) (world::entrana).
        let mut host = EntranaHost {
            live: &mut *self.live,
            p: self.p.clone(),
        };
        crate::world::entrana::can_enter_entrana(&mut host).map_err(|e| match e {
            crate::world::entrana::Error::Null => Error::Null,
            crate::world::entrana::Error::Cast => Error::Cast,
            other => Error::Binding(format!("canEnterEntrana: {other:?}")),
        })
    }
    fn item_from_equipment(&mut self, slot: &str) -> Result<Option<i32>> {
        let slot = match slot {
            "HEAD" => SLOT_HAT,
            "WEAPON" => SLOT_WEAPON,
            other => return refuse(&format!("getItemFromEquipment of {other}")),
        };
        self.equipment_item(slot)
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varp(ctx, owner, index, value, save)
            })
            .map_err(fail)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varbit(ctx, owner, id, value, save)
            })
            .map_err(fail)
    }
    fn queue_script(&mut self, delay: i32, strength: &str, script: ruins::Script) -> Result<()> {
        use crate::scripts::Strength;
        let strength = match strength {
            "SOFT" => Strength::Soft,
            "STRONG" => Strength::Strong,
            _ => Strength::Weak,
        };
        let lambda = match script {
            ruins::Script::Teleport(_) => SCRIPT_TELEPORT,
            ruins::Script::UpdateVarbits => SCRIPT_VARBITS,
            ruins::Script::Enchant { .. } => SCRIPT_ENCHANT,
            ruins::Script::Obstacle(_) => SCRIPT_OBSTACLE,
        };
        let function = Function::new(
            FunctionKind::Void,
            lambda,
            super::super::scripts::Queued::Ruin(script),
        );
        let call = super::super::scripts::ScriptCall::Queue(function, delay, strength, false);
        self.live
            .script_call(&self.p, call)
            .map(|_| ())
            .map_err(fail)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.live
            .script_call(&self.p, super::super::scripts::ScriptCall::Stop)
            .map_err(fail)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        Ok(self.amount_of(id)? >= amount)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        let p = self.p.clone();
        self.live.content_send_dialogue(&p, message).map_err(fail)
    }
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        // player.dialogueInterpreter.sendOptions(title, *options).
        let lines = crate::world::dialogue::Lines::new(
            options
                .iter()
                .map(|o| Some(o.encode_utf16().collect()))
                .collect(),
        );
        let interpreter = self.live.interpreter_of(&self.p);
        let sent =
            interpreter.send_options(self.live, Some(title.encode_utf16().collect()), &lines);
        self.live.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn add_dialogue_action(&mut self, altar: &'static rc::Altar) -> Result<()> {
        // player.dialogueInterpreter.addAction(action).
        let action: crate::world::dialogue::Action<Live> =
            std::sync::Arc::new(EnchantAction(altar));
        self.live.interpreter_of(&self.p).add_action(Some(action));
        Ok(())
    }
    fn visualize(&mut self, anim: i32, priority: &str, gfx: i32, height: i32) -> Result<()> {
        let priority = match priority {
            "HIGH" => Priority::High,
            "MID" => Priority::Mid,
            _ => Priority::Low,
        };
        let p = self.p.clone();
        self.live
            .entity_visualize(
                &p,
                Some(Animation::with(anim, 0, Some(priority))),
                Some(Graphics::new(gfx, height, 0)),
            )
            .map_err(fail)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        rc::Host::inventory_add(self, id, amount)
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.live
            .script_call(&self.p, super::super::scripts::ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn skill_level(&mut self, skill: i32) -> Result<i32> {
        // Skills.getLevel: the dynamic level.
        rc::Host::dyn_level(self, skill)
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.with_inventory(|c| c.free_slots())
    }
    fn replace_all_items(&mut self, id: i32, replace: i32) -> Result<()> {
        // A summoned beast of burden's container is one of the containers.
        let burden = self
            .live
            .inner
            .familiars
            .managers
            .get(&self.p.node())
            .and_then(|m| m.familiar())
            .is_some_and(|f| f.is_burden_beast());
        if burden {
            return refuse("replaceAllItems with a beast of burden summoned (its container)");
        }
        let stackable = self.live.inner.items.for_id(id).read().is_stackable();
        for which in 0..4 {
            self.replace_in(which, id, replace, stackable)?;
        }
        Ok(())
    }
    fn kotlin_random_double(&mut self) -> Result<f64> {
        // Kotlin's Random.Default is the world thread's ThreadLocalRandom
        // (nextDouble() = nextDouble(0.0, 1.0)); RandomFunction.RANDOM is not
        // advanced.
        self.live
            .inner
            .generators
            .thread_local_next_double(0.0, 1.0)
            .map_err(|_| fail("ThreadLocalRandom.nextDouble: bad range"))
    }
    fn teleport_permitted(&mut self, [x, y, z]: Loc) -> Result<bool> {
        let live = &mut *self.live;
        live.walk
            .scene
            .context(&mut live.walk.maps)
            .teleport_permitted(Some(&Location::new(x, y, z)))
            .map_err(|e| fail(e.0))
    }
    fn object_at(&mut self, [x, y, z]: Loc) -> Result<bool> {
        let live = &mut *self.live;
        let object = live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(|e| fail(e.0))?;
        Ok(object.is_some())
    }
    fn npc_visualize(&mut self, npc: &P, anim: i32, gfx: i32) -> Result<()> {
        self.live
            .entity_visualize(
                npc,
                Some(Animation::new(anim)),
                Some(Graphics::new(gfx, 0, 0)),
            )
            .map_err(fail)
    }
    fn npc_reset_masks(&mut self, _: &P) -> Result<()> {
        // As NPC behaviour's: the NPC masks are not joined here.
        self.live
            .inner
            .not_ported
            .skip("NPC update masks reset (NPC masks not joined)");
        Ok(())
    }
    fn decrement_prayer_points(&mut self, amount: f64) -> Result<()> {
        let p = self.p.clone();
        crate::world::combat_pulse::Host::decrement_prayer_points(self.live, &p, amount)
            .map_err(fail)
    }
    fn remove_timer(&mut self, class: &str) -> Result<()> {
        // removeTimer<Skulled>: the class's timers are its identifier's.
        if class != "Skulled" {
            return refuse(&format!("removeTimer<{class}>"));
        }
        super::super::timers::remove_timer(self.live, &self.p.0, "skulled").map_err(fail)
    }
    fn register_skulled(&mut self, interval: i32) -> Result<()> {
        super::super::timers::register_spawned(self.live, &self.p.0, "skulled", interval)
            .map_err(fail)
    }
    fn open_npc_dialogue(&mut self, npc: &P) -> Result<()> {
        // player.dialogueInterpreter.open(node.id, node, true).
        let id = rc::Host::npc_id(self, npc)?;
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(
            self.live,
            id,
            &[
                crate::world::dialogue::Arg::Npc(npc.clone()),
                crate::world::dialogue::Arg::Bool(true),
            ],
        );
        self.live.drain_all();
        opened.map(|_| ()).map_err(fail)
    }
    fn tool_animation(&mut self, pickaxe: bool) -> Result<Option<(i32, &'static str)>> {
        use crate::world::live::items::woodcutting::{PLAYER, Target};
        let p = self.p.clone();
        let tool = self
            .live
            .gather_at(&p, Target::None, "abyss", |g| {
                if pickaxe {
                    crate::world::gathering::tools::get_pickaxe(g, PLAYER)
                } else {
                    crate::world::gathering::tools::get_hatchet(g, PLAYER)
                }
            })
            .map_err(fail)?;
        // SkillingTool's `Animation(id)`: MID priority.
        Ok(tool.map(|t| (t.animation, "MID")))
    }
    fn node_name(&mut self, node: &rc::Node) -> Result<Option<String>> {
        let live = &mut *self.live;
        let definition = live.walk.scene.definitions.for_id(node.id);
        let name = definition.read().name.clone();
        Ok(name)
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) -> Result<()> {
        // SystemLogger: FINE lines are below the world's log level.
        if level != "FINE" {
            self.live.inner.log_line(format!("{origin}: {message}"));
        }
        Ok(())
    }
    fn stat_level(&mut self, skill: i32) -> Result<i32> {
        let levels = self
            .live
            .inner
            .with_profile(&self.p, |profile| profile.skills.static_levels)
            .map_err(fail)?;
        levels.get(skill as usize).copied().ok_or(Error::Index)
    }
    fn has_item(&mut self, id: i32) -> Result<bool> {
        // Player.hasItem: the inventory, the bank, then the equipment.
        let node = self.player();
        for held in [Held::Inventory, Held::Bank, Held::Equipment] {
            let container = Ctx(self.live).container(&node, held).map_err(fail)?;
            let items = self.live.inner.items.clone();
            if container.amount_id(id, &items) >= 1 {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        let read = key.strip_prefix("/save:").unwrap_or(key);
        attributes.boolean(read, default).map_err(|_| Error::Cast)
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Bool(value)),
        );
        Ok(())
    }
    fn create_drop(&mut self, id: i32) -> Result<()> {
        use crate::world::drop_tables::drop::{self, Host as _};
        let npc = self
            .live
            .round
            .runecrafting
            .abyssal
            .clone()
            .ok_or(Error::Null)?;
        let at = self.live.npc_location(&npc.0).map_err(fail)?;
        // `new Item(id)`.
        let items = self.live.inner.items.clone();
        let item = Shared::new(crate::inventory::item::Item::new(id, 1, 1000, &items));
        let player = self.p.0.clone();
        drop::create_drop(self.live, Some(item), Some(&player), &npc.0, at).map_err(fail)
    }
    fn open_dialogue(&mut self, key: i32, _item: i32) -> Result<()> {
        // player.dialogueInterpreter.open(key, Item(item)): no dialogue has
        // RunePouchPlugin's key, so the interpreter only records it.
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(
            self.live,
            key,
            &[crate::world::dialogue::Arg::Other("Item")],
        );
        self.live.drain_all();
        opened.map(|_| ()).map_err(fail)
    }
}

impl Crafter<'_> {
    /// One container of `replaceAllItems`: 0 the inventory, 1 the
    /// equipment, 2 and 3 the primary and secondary banks.
    fn replace_in(&mut self, which: u8, id: i32, replace: i32, stackable: bool) -> Result<()> {
        use crate::inventory::item::Item as NativeItem;
        let player = self.live.inner.canonical(&self.p).player.clone();
        let mut target = match which {
            0 => player.inventory(),
            1 => player.equipment(),
            2 => player.bank_primary().container(),
            _ => player.bank_secondary().container(),
        };
        let bank = which >= 2;
        let inner = &mut self.live.inner;
        let result = player.apply(
            &mut inner.state,
            &mut inner.frames,
            super::super::now_millis,
            |_, defs, ctx| -> crate::inventory::Result<()> {
                let probe = Shared::new(NativeItem::new(id, 1, 1000, defs));
                let found = target.get_all(Some(&probe))?;
                let at = |h: &crate::inventory::item::Handle| {
                    let h = h.read();
                    (h.amount(), h.index)
                };
                if !stackable && !bank {
                    for found in &found {
                        let (amount, slot) = at(found);
                        let new = Shared::new(NativeItem::new(replace, amount, 1000, defs));
                        target.replace(Some(&new), slot, true, defs, ctx)?;
                    }
                } else if let Some(first) = found.first() {
                    let count = found
                        .iter()
                        .fold(0i32, |n, h| n.wrapping_add(h.read().amount()));
                    let new = Shared::new(NativeItem::new(replace, count, 1000, defs));
                    target.replace(Some(&new), at(first).1, true, defs, ctx)?;
                    for extra in found.iter().skip(1) {
                        let slot = at(extra).1;
                        target.remove(Some(extra), Some(slot), true, defs, ctx)?;
                    }
                }
                Ok(())
            },
        );
        inner.drain(&self.p);
        result.map_err(fail)
    }
}

/// TalismanEnchantingListener's dialogue action for an altar
/// (`handleTalismanUse`'s `addDialogueAction` lambda).
struct EnchantAction(&'static rc::Altar);
impl crate::world::dialogue::DialogueAction<Live> for EnchantAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> crate::world::dialogue::Result<()> {
        use crate::world::dialogue::Error as D;
        let p = P(player.clone());
        let mut host = Crafter { live, p: p.clone() };
        let result = enchant::dialogue_action(&mut host, self.0, button);
        host.live.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => D::Null,
            Error::Cast => D::Cast,
            Error::Index => D::Index,
            Error::Binding(text) => D::Binding(text),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The queued lambdas' classes.
const SCRIPT_OBSTACLE: &str =
    "content.global.skill.runecrafting.abyss.AbyssPlugin$Companion$handleObstacle$1";
const SCRIPT_ENCHANT: &str =
    "content.global.skill.runecrafting.TalismanEnchantingListener$enchantTalisman$1";
const SCRIPT_TELEPORT: &str =
    "content.global.skill.runecrafting.MysteriousRuinListener$submitTeleportScript$1";
const SCRIPT_VARBITS: &str =
    "content.global.skill.runecrafting.MysteriousRuinListener$defineListeners$3$1";

/// `DiaryType`'s ordinal of a name the content uses.
fn diary_kind(name: &str) -> Result<usize> {
    match name {
        "KARAMJA" => Ok(0),
        "VARROCK" => Ok(1),
        "LUMBRIDGE" => Ok(2),
        "FALADOR" => Ok(3),
        other => Err(Error::Binding(format!("DiaryType {other}"))),
    }
}

impl Live {
    /// `RunecraftingPlugin.newInstance(null)`, if the class scan names it:
    /// its scenery, NPC and item options, RunePouchPlugin's item options and
    /// CombinationRunePlugin's use-with handlers.
    pub fn install_runecrafting(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&rc::PLUGIN_CLASS) {
            return Ok(());
        }
        let plugin = option_handler::Handler::new(rc::PLUGIN_CLASS, RunecraftingPlugin);
        let pouches = option_handler::Handler::new(pouch::PLUGIN_CLASS, RunePouchPlugin);
        let mut combination = None;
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
                // CombinationRunePlugin: its constructor's used items, then
                // `addHandler(altar.getObjectId(), OBJECT_TYPE, this)` for
                // every altar.
                plugin::Registration::Define(plugin::COMBINATION_CLASS) => {
                    combination = Some(Shared::new(HandlerData {
                        name: "CombinationRunePlugin".into(),
                        allowed_nodes: Some(craft::COMBINATION_USED.to_vec()),
                        dynamic: false,
                        handler: COMBINATION_HANDLER,
                    }));
                }
                plugin::Registration::UseWith(id) => {
                    let handler = combination
                        .as_ref()
                        .ok_or("CombinationRunePlugin's addHandler before its definition")?;
                    self.item_actions
                        .use_handlers
                        .add_handler(id, OBJECT_TYPE, handler);
                }
                // RunePouchPlugin's "fill", "empty", "check" and "drop".
                plugin::Registration::Item(id, key) => {
                    let definition = self.inner.items.for_id(id);
                    definition
                        .write()
                        .handlers
                        .insert(key.to_owned(), Property::OptionHandler(pouches.clone()));
                }
                plugin::Registration::Define(_) => {}
            }
        }
        self.round.runecrafting.plugin = Some(plugin);
        Ok(())
    }

    /// `CombinationRunePlugin.handle(event)`: the used item on an altar.
    pub fn combination_rune_handle(&mut self, player: &P, event: &Event<Node>) -> Result<bool> {
        // `event.getUsedItem()` and `(Scenery) event.getUsedWith()`.
        let used = match &event.used {
            Node::Item(item) => {
                let item = item.read();
                craft::Used {
                    id: item.id(),
                    amount: item.amount(),
                }
            }
            _ => return Err(Error::Null),
        };
        let with = match &event.with {
            Node::Scenery(object) => object.read().id,
            _ => return Err(Error::Cast),
        };
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let handled = craft::combination_handle(&mut host, used, with);
        self.inner.drain(player);
        handled
    }

    /// RunePouchPlugin's handler object.
    pub fn is_rune_pouch_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<RunePouchPlugin>().is_some()
    }

    /// `RunePouchPlugin.handle(player, item, option)` over the player's
    /// persisted pouches.
    pub fn rune_pouch_handle(&mut self, player: &P, id: i32, option: &str) -> Result<bool> {
        self.with_pouches(player, |host, pouches| {
            pouch::handle(host, pouches, id, option)
        })
    }

    /// `player.pouchManager.repair()` (DarkMageDialogue): every pouch.
    pub fn pouch_repair_all(&mut self, player: &P) -> Result<bool> {
        self.with_pouches(player, |host, pouches| pouch::repair(host, pouches, None))
    }

    /// `player.pouchManager.repair(targetPouchId)` (WizardKorvakDialogue):
    /// that pouch alone.
    pub fn pouch_repair(&mut self, player: &P, id: i32) -> Result<bool> {
        self.with_pouches(player, |host, pouches| {
            pouch::repair(host, pouches, Some(id))
        })
    }

    /// Runs `f` over the player's persisted pouches (taken out of the
    /// profile for the call and put back after it).
    fn with_pouches<T>(
        &mut self,
        player: &P,
        f: impl FnOnce(&mut Crafter<'_>, &mut pouch::Pouches<'_>) -> Result<T>,
    ) -> Result<T> {
        let empty = crate::player::persisted::pouches::Manager {
            pouches: Vec::new(),
        };
        let mut manager = self
            .inner
            .with_profile(player, |profile| {
                std::mem::replace(&mut profile.persisted.pouches, empty)
            })
            .map_err(fail)?;
        let items = self.inner.items.clone();
        let factory = crate::inventory::container::Factory {
            null_item: self.inner.factory.null_item.clone(),
        };
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let mut pouches = pouch::Pouches {
            manager: &mut manager,
            factory: &factory,
            items: &items,
        };
        let answer = f(&mut host, &mut pouches);
        self.inner
            .with_profile(player, |profile| profile.persisted.pouches = manager)
            .map_err(fail)?;
        self.inner.drain(player);
        answer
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

    /// `MysteriousRuinListener.defineListeners`.
    pub fn define_ruin_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let class = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", ruins::LISTENER_CLASS);
        let lambda = |n: i32| format!("{}$defineListeners${n}", ruins::LISTENER_CLASS);
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        for registration in ruins::registrations() {
            match registration {
                ruins::Registration::UseWith { used, with } => registry
                    .add_use_arrays(
                        scenery,
                        &used,
                        &with,
                        Function::new(FunctionKind::UseWith, lambda(1), RuinUse),
                    )
                    .map_err(|e| class(&e))?,
                ruins::Registration::On { ids, option } => registry
                    .add_ids(
                        &casing,
                        &ids,
                        scenery,
                        &[option.encode_utf16().collect()],
                        Function::new(FunctionKind::On, lambda(2), RuinEnter),
                    )
                    .map_err(|e| class(&e))?,
                ruins::Registration::Equip(ids) => {
                    let f = Function::new(FunctionKind::On, lambda(3), RuinEquip);
                    for id in ids {
                        registry
                            .add_equip(id, f.clone(), true)
                            .map_err(|e| class(&e))?;
                    }
                }
                ruins::Registration::Unequip(ids) => {
                    let f = Function::new(FunctionKind::On, lambda(4), RuinEquip);
                    for id in ids {
                        registry
                            .add_equip(id, f.clone(), false)
                            .map_err(|e| class(&e))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `AbyssPlugin.defineListeners`: its `on` lambdas (the three classes
    /// it defines are installed by their own ports: the dialogues through
    /// the content kit, AbyssalNPC's death in `abyssal_finalize_death`).
    pub fn define_abyss_listener(&mut self) -> std::result::Result<(), String> {
        use rc::abyss::{self, Registration};
        let casing = super::super::global::RootCasing;
        let class = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", abyss::PLUGIN_CLASS);
        let registry = self.item_actions.listeners.clone();
        for registration in abyss::registrations() {
            let Registration::On {
                id,
                kind,
                option,
                listener,
            } = registration
            else {
                continue;
            };
            let kind = match kind {
                rc::Kind::Npc => listeners::Kind::Npc,
                _ => listeners::Kind::Scenery,
            }
            .ordinal();
            let f = Function::new(FunctionKind::On, listener.class(), AbyssOn(listener));
            let option: Vec<u16> = option.encode_utf16().collect();
            match id {
                Some(id) => registry.add_ids(&casing, &[id], kind, &[option], f),
                None => registry.add_generic(&casing, &option, kind, f),
            }
            .map_err(|e| class(&e))?;
        }
        self.round.runecrafting.abyss = true;
        Ok(())
    }

    /// One of AbyssPlugin's `on` lambdas.
    pub fn abyss_on(
        &mut self,
        listener: rc::abyss::Listener,
        player: &Node,
        node: &Node,
    ) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(Error::Cast);
        };
        let p = P(player.clone());
        let (target, npc) = match node {
            Node::Scenery(s) => {
                let s = s.read();
                (
                    rc::Node {
                        kind: rc::Kind::Scenery,
                        id: s.id,
                        location: Some(s.location.coordinates()),
                    },
                    None,
                )
            }
            Node::Npc(n) => {
                let npc = P(n.clone());
                let id = self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
                (
                    rc::Node {
                        kind: rc::Kind::Npc,
                        id,
                        location: None,
                    },
                    Some(npc),
                )
            }
            _ => return Err(Error::Cast),
        };
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = rc::abyss::handle(&mut host, listener, &target, npc.as_ref());
        self.inner.drain(&p);
        result
    }

    /// `AbyssalNPC.finalizeDeath(killer)`: the base death, then the pouch
    /// roll of a player killer (when AbyssPlugin defined the class).
    pub fn abyssal_finalize_death(&mut self, npc: &P, killer: &P) -> Result<bool> {
        if !self.round.runecrafting.abyss {
            return Ok(false);
        }
        let id = self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
        if !rc::abyss::ABYSSAL_IDS.contains(&id) {
            return Ok(false);
        }
        crate::world::npc_death::npc_finalize_death(self, &npc.0, &killer.0).map_err(fail)?;
        let is_player = self.inner.is_player_node(killer.node());
        self.round.runecrafting.abyssal = Some(npc.clone());
        let mut host = Crafter {
            live: self,
            p: killer.clone(),
        };
        let result = rc::abyss::abyssal_finalize_death(&mut host, is_player);
        self.round.runecrafting.abyssal = None;
        self.inner.drain(killer);
        result.map(|_| true)
    }

    /// The talisman used on the ruins.
    pub fn ruin_use(&mut self, player: &Node, used: &Node, with: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Item(item), Node::Scenery(scenery)) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let (used, with) = (item.read().id(), scenery.read().id);
        let p = P(player.clone());
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = ruins::handle_talisman(&mut host, used, with);
        self.inner.drain(&p);
        result
    }

    /// "enter" on the ruins.
    pub fn ruin_enter(&mut self, player: &Node, node: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Scenery(scenery)) = (player, node) else {
            return Err(Error::Cast);
        };
        let id = scenery.read().id;
        let p = P(player.clone());
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = ruins::handle_tiara_or_staff(&mut host, id);
        self.inner.drain(&p);
        result
    }

    /// A tiara or talisman staff equipped or unequipped.
    pub fn ruin_equip(&mut self, player: &Node) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(Error::Cast);
        };
        let p = P(player.clone());
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = ruins::equip_changed(&mut host);
        self.inner.drain(&p);
        result
    }

    /// A script MysteriousRuinListener queued.
    pub fn ruin_script(
        &mut self,
        p: &P,
        script: ruins::Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let class = match script {
            ruins::Script::Enchant { .. } => enchant::LISTENER_CLASS,
            ruins::Script::Obstacle(_) => rc::abyss::PLUGIN_CLASS,
            _ => ruins::LISTENER_CLASS,
        };
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        script
            .run(&mut host, stage)
            .map_err(|e| crate::scripts::Error::Binding(format!("{class}: {e:?}")))
    }

    /// TalismanEnchantingListener's `defineListeners`: for every altar with
    /// a talisman, `onUseWith(SCENERY, [talisman, TIARA, STAFF], altar)`.
    pub fn define_enchant_listener(&mut self) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        let lambda = format!("{}$defineListeners$1$1", enchant::LISTENER_CLASS);
        for (altar, used) in enchant::registrations() {
            registry
                .add_use_arrays(
                    scenery,
                    &used,
                    &[altar.object],
                    Function::new(FunctionKind::UseWith, lambda.clone(), EnchantUse(altar)),
                )
                .map_err(|e| format!("{}: {e:?}", enchant::LISTENER_CLASS))?;
        }
        Ok(())
    }

    /// A talisman, tiara or staff used on an altar.
    pub fn enchant_use(
        &mut self,
        altar: &'static rc::Altar,
        player: &Node,
        used: &Node,
    ) -> Result<bool> {
        let (Node::Player(player), Node::Item(item)) = (player, used) else {
            return Err(Error::Cast);
        };
        let used = item.read().id();
        let p = P(player.clone());
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = enchant::handle_use(&mut host, altar, used);
        self.inner.drain(&p);
        result
    }

    /// A RuneCraftPulse a pulse manager stopped: `SkillPulse.stop()`
    /// (`resetAnimation` is false, `message(1)` says nothing).
    pub fn rune_craft_stopped(&mut self, pulse: &pulses::Handle) -> bool {
        let crafts = &mut self.round.runecrafting.crafts;
        let Some(at) = crafts.iter().position(|(h, ..)| h.same(pulse)) else {
            return false;
        };
        crafts.remove(at);
        true
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn runecrafting_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        if let Some(at) = self
            .round
            .runecrafting
            .crafts
            .iter()
            .position(|(h, ..)| h.same(pulse))
        {
            let (handle, owner, mut task) = self.round.runecrafting.crafts.remove(at);
            if !self.inner.players.contains_key(&owner) {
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
            // Pulse.update itself stops and finishes on what the body threw.
            let result = task.update(&mut host);
            self.inner.drain(&p);
            match result {
                Ok(false) => self.round.runecrafting.crafts.push((handle, owner, task)),
                _ => pulses::stop_base(&handle),
            }
            return Some(result);
        }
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
        self.round.runecrafting.crafts.retain(|(handle, owner, _)| {
            if *owner == node {
                pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round.runecrafting.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                pulses::stop_base(handle);
            }
            *owner != node
        });
    }
}

impl Live {
    /// `MysteriousRuinListener.checkReq(player, altar)` for the altar named
    /// `name` (TeleTabs' runecrafting tablets, super::super::house_tablet).
    pub fn ruin_check_req(&mut self, p: &P, name: &str) -> std::result::Result<bool, String> {
        let altar = crate::world::runecrafting::data::altar_named(name)
            .ok_or_else(|| format!("no runecrafting altar {name}"))?;
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        crate::world::runecrafting::ruins::check_req(&mut host, altar)
            .map_err(|e| format!("MysteriousRuinListener.checkReq: {e:?}"))
    }
}

/// `ItemDefinition.canEnterEntrana`'s services over the live world: the
/// familiar manager, the canonical inventory and equipment, the definitions'
/// `equipment_slot` and `bonuses` and their inventory options.
struct EntranaHost<'a> {
    live: &'a mut Live,
    p: P,
}
impl EntranaHost<'_> {
    fn definition(&self, id: i32) -> crate::definitions::item::Handle {
        self.live.inner.items.for_id(id)
    }
}
impl crate::world::entrana::Host for EntranaHost<'_> {
    fn has_familiar(&mut self) -> crate::world::entrana::Result<bool> {
        Ok(self.live.has_familiar_of(self.p.node()))
    }
    fn has_pet(&mut self) -> crate::world::entrana::Result<bool> {
        let manager = self.live.familiar_manager(&self.p).map_err(|e| {
            crate::world::entrana::Error::Refused(format!("FamiliarManager: {e:?}"))
        })?;
        Ok(manager.has_pet())
    }
    fn to_array(
        &mut self,
        holder: crate::world::entrana::Holder,
    ) -> crate::world::entrana::Result<Vec<Option<i32>>> {
        let held = match holder {
            crate::world::entrana::Holder::Inventory => Held::Inventory,
            crate::world::entrana::Holder::Equipment => Held::Equipment,
        };
        let node = Node::Player(self.p.0.clone());
        let container = Ctx(self.live)
            .container(&node, held)
            .map_err(|e| crate::world::entrana::Error::Refused(format!("{e:?}")))?;
        Ok((0..container.capacity())
            .map(|slot| container.get(slot).map(|item| item.read().id()))
            .collect())
    }
    fn skillcape_perks(&mut self) -> crate::world::entrana::Result<bool> {
        // GameWorld.settings.skillcape_perks: the world configuration's.
        Ok(self.live.inner.settings.skillcape_perks)
    }
    fn equip_slot(&mut self, id: i32) -> crate::world::entrana::Result<i32> {
        let definition = self.definition(id);
        let definition = definition.read();
        match definition.handlers.get("equipment_slot") {
            Some(crate::definitions::property::Property::Int(slot)) => Ok(*slot),
            None => Ok(-1),
            Some(_) => Err(crate::world::entrana::Error::Cast),
        }
    }
    fn bonuses(&mut self, id: i32) -> crate::world::entrana::Result<Option<Vec<i32>>> {
        let definition = self.definition(id);
        let definition = definition.read();
        match definition.handlers.get("bonuses") {
            Some(crate::definitions::property::Property::IntArray(values)) => {
                Ok(Some(values.read().clone()))
            }
            None => Ok(None),
            Some(_) => Err(crate::world::entrana::Error::Cast),
        }
    }
    fn options(&mut self, id: i32) -> crate::world::entrana::Result<Option<Vec<Option<String>>>> {
        let definition = self.definition(id);
        let definition = definition.read();
        Ok(definition.options.as_ref().map(|o| o.read().clone()))
    }
}

/// `ItemDefinition.canEnterEntrana(player)` for the world's other bindings
/// (super::vinesweeper's portal).
pub fn can_enter_entrana(
    live: &mut Live,
    p: &P,
) -> std::result::Result<bool, crate::world::entrana::Error> {
    let mut host = EntranaHost { live, p: p.clone() };
    crate::world::entrana::can_enter_entrana(&mut host)
}
