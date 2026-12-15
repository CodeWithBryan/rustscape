//! The slayer skill (world/slayer) bound to the live world.
//!
//! - `SlayerManager.login` (a login listener): a fresh manager per player,
//!   kept in [`SlayerWorld`], and its `NPCKilled` hook on the player.
//! - The `slayer` section of the save file: `savePlayer`/`parsePlayer`, the
//!   fourth persist-player hook (inner.rs `Rest`).
//! - The kill hook (`SlayerManager.process`): the task count, the slayer
//!   experience, the streak and the points with their messages.
//!
//! Every call the slayer classes make outside themselves is answered by the
//! live library that owns it ([`LiveSlayer`]; the Fist of Guthix gloves'
//! charges are `items::everyday::fog_update_charges`); the ones with no live
//! port (the achievement diary's `finishTask`) are named refusals.
use super::{P, host::Live};
use crate::world::{
    combat_pulse as cp, combat_swing as cs, content_api as api, npc_behaviour as nb,
    player_walk::Node,
    slayer::{self, Error, Manager, Master, Result, combat, combat::Hits, rewards},
};
use std::collections::HashMap;

/// The persist-player class this binding answers.
pub const CLASS: &str = "content.global.skill.slayer.SlayerManager";

/// The players' managers (`getAttribute(player, "slayer-manager")`).
#[derive(Default)]
pub struct SlayerWorld {
    pub managers: HashMap<Node, Manager>,
    /// The slayer NPC classes' boolean attributes of NPCs (RockSlug's
    /// `shouldRun`): NPC attributes have no other live store.
    pub npc_attributes: HashMap<(Node, String), bool>,
}

/// The slayer classes' host over the live world, for one player and (for the
/// kill hook) one killed NPC.
pub struct LiveSlayer<'a> {
    pub live: &'a mut Live,
    pub p: P,
    /// The killed NPC.
    pub npc: Option<Node>,
}

fn host(e: impl std::fmt::Debug) -> Error {
    Error::Host(format!("{e:?}"))
}
fn refused<T>(what: &str) -> Result<T> {
    Err(match crate::world::content::refused(what) {
        crate::world::dialogue::Error::Binding(text) => Error::Host(text),
        other => Error::Host(other.to_string()),
    })
}

/// A slayer error as the dialogue library's: the Java failures as
/// themselves, a host failure or refusal as a binding failure with its text.
pub fn dialogue_error(e: Error) -> crate::world::dialogue::Error {
    use crate::world::dialogue::Error as D;
    match e {
        Error::Null => D::Null,
        Error::Index => D::Index,
        Error::Number => D::Number,
        Error::Cast => D::Cast,
        Error::Host(text) => D::Binding(text),
    }
}

impl LiveSlayer<'_> {
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::ported::content_api::LiveApi<'_>,
            &super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(host)?;
        self.live.with_content_api(|h| f(h, &node)).map_err(host)
    }
}

impl slayer::Host for LiveSlayer<'_> {
    fn instance(&mut self) -> Result<()> {
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Host("RANDOM.nextInt: bound must be positive".into()))
    }
    fn slayer_level(&mut self) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .with_skills(&p, |skills, ctx| {
                skills.level(slayer::manager::SLAYER, false, ctx)
            })
            .map_err(host)?
            .map_err(host)
    }
    fn combat_level(&mut self) -> Result<i32> {
        // Properties.getCurrentCombatLevel (Summoning and the PvP rules), as
        // the live NPC behaviour host answers it.
        crate::world::npc_behaviour::Host::current_combat_level(self.live, &self.p).map_err(host)
    }
    fn quest_requirement(&mut self, quest: &str) -> Result<bool> {
        self.api(|h, p| api::quests::has_quest_requirement(h, p, quest, false))
    }
    fn finish_diary_task(&mut self, _: &str, _: i32, _: i32) -> Result<()> {
        refused("AchievementDiaryManager.finishTask from a slayer assignment (diary content)")
    }
    fn set_varp(&mut self, varp: i32, value: i32) -> Result<()> {
        // ContentAPI setVarp: the player's varp maps and the varp packet.
        let p = self.p.clone();
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                api::vars::set_varp(ctx, owner, varp, value, false)
            })
            .map_err(host);
        self.live.inner.drain(&p);
        set
    }
    fn npc_name(&mut self, id: i32) -> Result<Option<String>> {
        self.live.npc_definition_name(id).map_err(host)
    }
    fn in_equipment(&mut self, id: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_equipment(h, p, id, 1))
    }
    fn update_fog_charges(&mut self) -> Result<()> {
        // `FOGGlovesManager.updateCharges(player)`.
        let p = self.p.clone();
        super::items::everyday::fog_update_charges(self.live, &p, 1)
            .map(|_| ())
            .map_err(host)
    }
    fn npc_max_lifepoints(&mut self) -> Result<i32> {
        let npc = self.npc.ok_or(Error::Null)?;
        let row = self.live.inner.npcs.rows.get(&npc).ok_or(Error::Null)?;
        Ok(row.static_levels[3])
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.api(|h, p| api::services::reward_xp(h, p, skill, xp))
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(host)
    }
    fn send_messages(&mut self, lines: &[String]) -> Result<()> {
        for line in lines {
            self.live.inner.message(&self.p, line).map_err(host)?;
        }
        Ok(())
    }
    fn spell_book(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.spell_book)
            .map_err(host)
    }
}

impl Live {
    /// Runs `f` on the player's manager with the live host. A player the
    /// login listener never reached has none: `getAttribute`'s default, a
    /// fresh manager, is used and dropped, as in the original.
    pub fn with_slayer<T>(
        &mut self,
        p: &P,
        npc: Option<Node>,
        f: impl FnOnce(&mut Manager, &mut LiveSlayer<'_>) -> Result<T>,
    ) -> Result<T> {
        let node = p.node();
        let stored = self.inner.slayer.managers.remove(&node);
        let had = stored.is_some();
        let mut manager = stored.unwrap_or_default();
        let result = f(
            &mut manager,
            &mut LiveSlayer {
                live: self,
                p: p.clone(),
                npc,
            },
        );
        if had {
            self.inner.slayer.managers.insert(node, manager);
        }
        result
    }

    /// `SlayerManager.login(player)`: a new manager for the player and its
    /// `NPCKilled` hook.
    pub fn slayer_login(&mut self, p: &P) {
        self.inner
            .slayer
            .managers
            .insert(p.node(), Manager::default());
        self.inner.hook_entity(
            p.node(),
            crate::world::entity_events::EventClass::NpcKill,
            super::events::LiveHook::Slayer,
        );
    }

    /// The kill hook: `SlayerManager.process(player, NPCKillEvent(npc))`.
    pub fn slayer_kill(&mut self, p: &P, npc: Node) -> Result<()> {
        let id = self
            .inner
            .npcs
            .rows
            .get(&npc)
            .map(|row| row.id)
            .ok_or(Error::Null)?;
        self.with_slayer(p, Some(npc), |m, h| m.process(h, id))
    }

    /// `SlayerManager.getInstance(player).flags`: a fresh manager's for a
    /// player the login listener never reached.
    pub fn slayer_flags(&self, p: &P) -> slayer::Flags {
        self.inner
            .slayer
            .managers
            .get(&p.node())
            .map(|m| m.flags.clone())
            .unwrap_or_default()
    }

    /// The player's manager, read (a copy).
    pub fn slayer_manager(&self, p: &P) -> Option<Manager> {
        self.inner.slayer.managers.get(&p.node()).cloned()
    }

    /// `SlayerManager.getInstance(player).generate(master)`.
    pub fn slayer_generate(&mut self, p: &P, master: Master) -> Result<()> {
        self.with_slayer(p, None, |m, h| m.generate(h, master))
    }
}

/// The index of SlayerManager among the persist-player hooks
/// (`scan.listeners.persistPlayer`), if the scan lists it.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == CLASS)
}

/// The host of the save hooks: they call nothing outside the manager but
/// `getInstance` (whose manager is the caller's).
pub struct Recorded;

impl slayer::Host for Recorded {
    fn instance(&mut self) -> Result<()> {
        Ok(())
    }
    fn next_int(&mut self, _: i32) -> Result<i32> {
        unreachable!("the save hooks draw nothing")
    }
    fn slayer_level(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no level")
    }
    fn combat_level(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no level")
    }
    fn quest_requirement(&mut self, _: &str) -> Result<bool> {
        unreachable!("the save hooks read no quest")
    }
    fn finish_diary_task(&mut self, _: &str, _: i32, _: i32) -> Result<()> {
        unreachable!("the save hooks finish no diary task")
    }
    fn set_varp(&mut self, _: i32, _: i32) -> Result<()> {
        unreachable!("the save hooks send no varp")
    }
    fn npc_name(&mut self, _: i32) -> Result<Option<String>> {
        unreachable!("the save hooks read no name")
    }
    fn in_equipment(&mut self, _: i32) -> Result<bool> {
        unreachable!("the save hooks read no equipment")
    }
    fn update_fog_charges(&mut self) -> Result<()> {
        unreachable!("the save hooks charge no gloves")
    }
    fn npc_max_lifepoints(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no NPC")
    }
    fn reward_xp(&mut self, _: i32, _: f64) -> Result<()> {
        unreachable!("the save hooks reward nothing")
    }
    fn send_message(&mut self, _: &str) -> Result<()> {
        unreachable!("the save hooks send no message")
    }
    fn send_messages(&mut self, _: &[String]) -> Result<()> {
        unreachable!("the save hooks send no message")
    }
    fn spell_book(&mut self) -> Result<i32> {
        unreachable!("the save hooks read no spell book")
    }
}

/// A slayer failure as the save file's error.
pub fn save_error(e: Error) -> crate::player::save::Error {
    use crate::player::save::Error as S;
    match e {
        Error::Null => S::Null,
        Error::Index => S::Index,
        Error::Number => S::Number,
        Error::Cast => S::Type,
        Error::Host(s) => S::Host(s),
    }
}

/// The slayer package's combat bodies (`slayer::combat`) over the live
/// world: `SlayerEquipmentFlags` and the slayer NPC classes.
pub struct LiveCombat<'a> {
    pub live: &'a mut Live,
}

impl LiveCombat<'_> {
    fn api_node(&self, n: &P) -> Result<super::ported::content_api::Node> {
        let actor = if self.live.inner.is_player_node(n.node()) {
            crate::world::content::everyday::Actor::Player(&n.0)
        } else {
            crate::world::content::everyday::Actor::Npc(n)
        };
        self.live.content_api_actor(actor).map_err(host)
    }
    fn api<T>(
        &mut self,
        n: &P,
        f: impl FnOnce(
            &mut super::ported::content_api::LiveApi<'_>,
            &super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.api_node(n)?;
        self.live.with_content_api(|h| f(h, &node)).map_err(host)
    }
}

impl combat::Host for LiveCombat<'_> {
    type Node = P;
    fn is_player(&self, node: &P) -> bool {
        self.live.inner.is_player_node(node.node())
    }
    fn equipment_flags(&mut self, player: &P) -> Result<i32> {
        Ok(self.live.slayer_flags(player).equipment_flags)
    }
    fn set_equipment_flags(&mut self, player: &P, flags: i32) -> Result<()> {
        // A player the login listener never reached: getInstance's fresh
        // manager takes the flags and is dropped.
        if let Some(m) = self.live.inner.slayer.managers.get_mut(&player.node()) {
            m.flags.equipment_flags = flags;
        }
        Ok(())
    }
    fn tott_active(&mut self, player: &P) -> Result<bool> {
        // SkillcapePerks.isActive(TRICKS_OF_THE_TRADE) (super::skillcapes).
        self.live
            .inner
            .perk_active(player, crate::world::skillcapes::Perk::TricksOfTheTrade)
            .map_err(Error::Host)
    }
    fn attribute(&mut self, node: &P, key: &str, default: bool) -> Result<bool> {
        if !self.live.inner.is_player_node(node.node()) {
            let attributes = &self.live.inner.slayer.npc_attributes;
            return Ok(*attributes
                .get(&(node.node(), key.to_owned()))
                .unwrap_or(&default));
        }
        match self.api(node, |h, n| {
            api::state::get_attribute(h, n, key, api::Value::Bool(default))
        })? {
            api::Value::Bool(b) => Ok(b),
            _ => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, node: &P, key: &str, value: bool) -> Result<()> {
        if !self.live.inner.is_player_node(node.node()) {
            let attributes = &mut self.live.inner.slayer.npc_attributes;
            attributes.insert((node.node(), key.to_owned()), value);
            return Ok(());
        }
        self.api(node, |h, n| {
            api::state::set_attribute(h, n, key, &api::Value::Bool(value))
        })
    }
    fn remove_attribute(&mut self, node: &P, key: &str) -> Result<()> {
        if !self.live.inner.is_player_node(node.node()) {
            let attributes = &mut self.live.inner.slayer.npc_attributes;
            attributes.remove(&(node.node(), key.to_owned()));
            return Ok(());
        }
        self.api(node, |h, n| api::state::remove_attribute(h, n, key))
    }
    fn equipment(&mut self, player: &P, slot: i32) -> Result<Option<i32>> {
        Ok(self
            .live
            .equipment_slot(player, slot)
            .map(|item| item.read().id()))
    }
    fn spell_book(&mut self, player: &P) -> Result<i32> {
        self.live
            .inner
            .with_profile(player, |profile| profile.spell_book)
            .map_err(host)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Host("RANDOM.nextInt: bound must be positive".into()))
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn next_attack(&mut self, entity: &P) -> Result<i32> {
        Ok(self.live.inner.combat_entry(entity).state.next_attack)
    }
    fn set_next_attack(&mut self, entity: &P, ticks: i32) -> Result<()> {
        cp::pulse::set_next_attack(self.live, entity, ticks).map_err(host)
    }
    fn stop_combat(&mut self, entity: &P) -> Result<()> {
        cp::pulse::stop(self.live, entity).map_err(host)
    }
    fn reset_walking(&mut self, entity: &P) -> Result<()> {
        self.live.walk_reset(entity).map_err(host)
    }
    fn lock_movement(&mut self, entity: &P, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        state
            .locks(&entity.0)
            .map_err(host)?
            .lock_kind(
                crate::world::action_locks::Kind::Movement,
                ticks,
                state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(host)
    }
    fn animate_high(&mut self, entity: &P, id: i32) -> Result<()> {
        let animation = crate::world::animation::Animation::with(
            id,
            0,
            Some(crate::world::animation::Priority::High),
        );
        cp::Host::animate(self.live, entity, Some(&animation)).map_err(host)
    }
    fn static_level(&mut self, entity: &P, skill: i32) -> Result<i32> {
        cs::Host::static_level(self.live, entity, skill).map_err(host)
    }
    fn level(&mut self, entity: &P, skill: i32) -> Result<i32> {
        cs::Host::level(self.live, entity, skill).map_err(host)
    }
    fn update_level(&mut self, entity: &P, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        cp::Host::update_level(self.live, entity, skill, amount, maximum)
            .map(|_| ())
            .map_err(host)
    }
    fn lifepoints(&mut self, entity: &P) -> Result<i32> {
        cs::Host::lifepoints(self.live, entity).map_err(host)
    }
    fn set_lifepoints(&mut self, entity: &P, value: i32) -> Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get_mut(&entity.node())
            .ok_or(Error::Null)?;
        row.lifepoints = value;
        Ok(())
    }
    fn heal(&mut self, entity: &P, amount: i32) -> Result<()> {
        cp::Host::heal(self.live, entity, amount)
            .map(|_| ())
            .map_err(host)
    }
    fn walk_to_spawn(&mut self, npc: &P) -> Result<()> {
        let spawn = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .and_then(|row| row.brain.fields.read().spawn.clone())
            .ok_or(Error::Null)?;
        // forceWalk(npc, spawn, "smart"): Pathfinder.find(npc, spawn, true,
        // SMART).walk(npc), through the live walk (ContentAPI's Pathfinder
        // and Path members are not bound live).
        let [x, y, z] = spawn.coordinates();
        let dest = crate::world::doors::Location::new(x, y, z);
        let node = npc.node();
        self.live
            .with_walk(|world| {
                let path = world.find_path(node, dest, crate::world::movement::SMART, true)?;
                world.walk_path(node, path)
            })
            .map_err(host)
    }
    fn remove_item(&mut self, player: &P, id: i32) -> Result<bool> {
        self.api(player, |h, n| {
            api::items::remove_item(h, n, &api::Value::Int(id), api::Container::Inventory)
        })
    }
    fn inventory_remove(&mut self, player: &P, id: i32) -> Result<bool> {
        // player.getInventory().remove(new Item(id)): ContentAPI removeItem
        // of an id is that call.
        self.remove_item(player, id)
    }
    fn send_message(&mut self, player: &P, text: &str) -> Result<()> {
        self.live.inner.message(player, text).map_err(host)
    }
    fn manual_hit(&mut self, source: &P, victim: &P, amount: i32) -> Result<()> {
        cp::impact::manual_hit(
            self.live,
            victim,
            Some(source),
            amount,
            Some(cp::HitsplatType::Normal),
        )
        .map(|_| ())
        .map_err(host)
    }
    fn equipment_contains(&mut self, player: &P, id: i32) -> Result<bool> {
        // Container.containsItem(new Item(id)): an amount of at least one,
        // ContentAPI inEquipment(player, id, 1).
        self.api(player, |h, n| api::items::in_equipment(h, n, id, 1))
    }
    fn decrement_prayer_points(&mut self, player: &P, amount: f64) -> Result<()> {
        cp::Host::decrement_prayer_points(self.live, player, amount).map_err(host)
    }
    fn inventory_replace(&mut self, player: &P, id: i32, slot: i32) -> Result<()> {
        // Container.replace(new Item(id), slot): the slot's item swapped
        // and the container refreshed.
        let mut target = self.live.inner.canonical(player).player.inventory();
        if !(0..target.capacity()).contains(&slot) {
            return Err(Error::Index);
        }
        let item = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.live.inner.items,
        ));
        let canonical = self.live.inner.canonical(player).player.clone();
        let inner = &mut self.live.inner;
        let replaced = canonical.apply(
            &mut inner.state,
            &mut inner.frames,
            super::now_millis,
            |_, defs, ctx| target.replace(Some(&item), slot, true, defs, ctx),
        );
        inner.drain(player);
        replaced.map(|_| ()).map_err(host)
    }
    fn inventory_add(&mut self, player: &P, id: i32) -> Result<bool> {
        // Container.add(new Item(id)): ContentAPI addItem of one.
        self.api(player, |h, n| {
            api::items::add_item(h, n, id, 1, api::Container::Inventory)
        })
    }
    fn location(&mut self, entity: &P) -> Result<[i32; 3]> {
        let at = self
            .live
            .cloc(entity)
            .ok_or(Error::Host("a null location".into()))?;
        Ok(at.coordinates())
    }
    fn pathable_random(&mut self, target: &P, radius: i32, center: [i32; 3]) -> Result<[i32; 3]> {
        self.live
            .pathable_random_local(target.node(), radius, center)
            .map_err(Error::Host)
    }
    fn graphics(&mut self, entity: &P, id: i32) -> Result<()> {
        // Entity.graphics(Graphics.create(id)): the animator's graphics.
        cs::Host::graphics(
            self.live,
            entity,
            cs::Graphics {
                id,
                height: 0,
                delay: 0,
            },
        )
        .map_err(host)
    }
    fn teleport_after(&mut self, entity: &P, at: [i32; 3], ticks: i32) -> Result<()> {
        // Entity.teleport(location, ticks): Pulse(ticks, this) whose body is
        // teleport(location).
        self.live
            .submit_combat(
                ticks,
                vec![Some(entity.node())],
                "core.game.node.entity.Entity$1",
                super::combat::Submitted::Teleport(entity.clone(), at),
            )
            .map_err(Error::Host)
    }
}

/// The slayer NPC class of an NPC id, where the live world binds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlayerClass {
    Banshee,
    Gargoyle,
    Kurask,
    DesertLizard,
    AberrantSpectre,
    Basilisk,
    Cockatrice,
    BugSwarm,
    CaveHorror,
    DustDevil,
    AbyssalDemon,
}

impl SlayerClass {
    /// `getIds()` of each class (`AbstractNPC.forId`).
    pub fn for_id(id: i32) -> Option<Self> {
        if id == combat::BANSHEE {
            Some(Self::Banshee)
        } else if slayer::Task::GARGOYLES.row().ids.contains(&id) {
            Some(Self::Gargoyle)
        } else if combat::KURASKS.contains(&id) {
            Some(Self::Kurask)
        } else if combat::DESERT_LIZARDS.contains(&id) {
            Some(Self::DesertLizard)
        } else if slayer::Task::ABERRANT_SPECTRES.row().ids.contains(&id) {
            Some(Self::AberrantSpectre)
        } else if combat::BASILISKS.contains(&id) {
            Some(Self::Basilisk)
        } else if combat::COCKATRICES.contains(&id) {
            Some(Self::Cockatrice)
        } else if id == combat::BUG_SWARM {
            Some(Self::BugSwarm)
        } else if combat::CAVE_HORRORS.contains(&id) {
            Some(Self::CaveHorror)
        } else if slayer::Task::DUST_DEVILS.row().ids.contains(&id) {
            Some(Self::DustDevil)
        } else if slayer::Task::ABYSSAL_DEMONS.row().ids.contains(&id) {
            Some(Self::AbyssalDemon)
        } else {
            None
        }
    }

    /// The handler object the class's `getSwingHandler` answers, where it
    /// overrides it.
    pub fn handler(self) -> Option<SlayerHandler> {
        Some(match self {
            Self::Banshee => SlayerHandler::Banshee,
            Self::AberrantSpectre => SlayerHandler::AberrantSpectre,
            Self::Basilisk | Self::Cockatrice => SlayerHandler::MirrorShield,
            Self::CaveHorror => SlayerHandler::CaveHorror,
            Self::DustDevil => SlayerHandler::DustDevil,
            Self::AbyssalDemon => SlayerHandler::AbyssalDemon,
            _ => return None,
        })
    }
}

/// The slayer classes' swing handler objects: one each, shared by every
/// NPC of the class (static fields; `MirrorShieldHandler.SINGLETON` is
/// shared by the basilisks and the cockatrices).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SlayerHandler {
    /// `BansheeNPC.COMBAT_HANDLER`, a MeleeSwingHandler.
    Banshee,
    /// `AberrantSpectreNPC.COMBAT_HANDLER`, a MagicSwingHandler.
    AberrantSpectre,
    /// `MirrorShieldHandler.SINGLETON`, a MeleeSwingHandler.
    MirrorShield,
    /// `CaveHorrorNPC.COMBAT_HANDLER`, a MeleeSwingHandler.
    CaveHorror,
    /// `DustDevilNPC.COMBAT_HANDLER`, a MeleeSwingHandler.
    DustDevil,
    /// `AbyssalDemonNPC.SWING_HANDLER`, a MeleeSwingHandler.
    AbyssalDemon,
}

impl SlayerHandler {
    /// The subclass's name and its base handler.
    fn class(self) -> (&'static str, cs::HandlerKind) {
        match self {
            Self::Banshee => (
                "content.global.skill.slayer.BansheeNPC$1",
                cs::HandlerKind::Melee,
            ),
            Self::AberrantSpectre => (
                "content.global.skill.slayer.AberrantSpectreNPC$1",
                cs::HandlerKind::Magic,
            ),
            Self::MirrorShield => (
                "content.global.skill.slayer.MirrorShieldHandler",
                cs::HandlerKind::Melee,
            ),
            Self::CaveHorror => (
                "content.global.skill.slayer.CaveHorrorNPC$1",
                cs::HandlerKind::Melee,
            ),
            Self::DustDevil => (
                "content.global.skill.slayer.DustDevilNPC$1",
                cs::HandlerKind::Melee,
            ),
            Self::AbyssalDemon => (
                "content.global.skill.slayer.AbyssalDemonNPC$1",
                cs::HandlerKind::Melee,
            ),
        }
    }

    /// The members the subclass overrides.
    pub fn overrides(self) -> cp::Overrides<Live> {
        let mut o = cp::Overrides::none();
        match self {
            Self::Banshee => {
                o.impact = Some(banshee_impact);
                o.is_attackable = Some(magic_is_attackable);
            }
            Self::AberrantSpectre => o.impact = Some(aberrant_impact),
            Self::MirrorShield => o.impact = Some(mirror_impact),
            Self::CaveHorror => {
                o.impact = Some(cave_horror_impact);
                o.is_attackable = Some(melee_is_attackable);
            }
            Self::DustDevil => {
                o.impact = Some(dust_devil_impact);
                o.is_attackable = Some(magic_is_attackable);
            }
            Self::AbyssalDemon => o.swing = Some(abyssal_swing),
        }
        o
    }
}

/// A battle state's members as `combat::Hits`.
pub fn hits_of(live: &mut Live, state: &cs::BattleState<Live>) -> Hits {
    let spell = state
        .spell
        .and_then(|spell| cp::Host::spell_id(live, &spell).ok());
    Hits {
        estimated: state.estimated_hit,
        secondary: state.secondary_hit,
        weapon: state.weapon.as_ref().map(|w| w.id),
        ammunition: state.ammunition.as_ref().map(|a| a.item_id),
        spell,
    }
}

fn combat_error(e: Error) -> cs::Error {
    cs::Error::Binding(format!("{e:?}"))
}

impl Live {
    /// The NPC's slayer class (by its id).
    pub fn slayer_class(&self, npc: &P) -> Option<SlayerClass> {
        let row = self.inner.npcs.rows.get(&npc.node())?;
        if row.class.is_some() {
            return None;
        }
        SlayerClass::for_id(row.id)
    }

    /// `SlayerEquipmentFlags.updateFlags(player)`.
    pub fn slayer_update_flags(&mut self, p: &P) -> Result<()> {
        combat::update_flags(&mut LiveCombat { live: self }, p)
    }

    /// `SlayerEquipmentFlags.getDamAccBonus(player)`.
    pub fn slayer_bonus(&mut self, p: &P) -> Result<f64> {
        combat::dam_acc_bonus(&mut LiveCombat { live: self }, p)
    }

    /// `getSlayerTask(player)`: the active task's fields.
    pub fn slayer_active_task(&mut self, p: &P) -> Result<Option<slayer::Task>> {
        match self.inner.slayer.managers.get(&p.node()) {
            Some(m) => m.active_task(),
            None => Ok(None),
        }
    }

    /// The class's `checkImpact` body after `NPC.checkImpact`.
    pub fn slayer_check_impact(
        &mut self,
        npc: &P,
        state: &mut cs::BattleState<Live>,
    ) -> cs::Result<()> {
        let class = match self.slayer_class(npc) {
            // BansheeNPC, CaveHorrorNPC and AbyssalDemonNPC keep NPC.checkImpact.
            Some(SlayerClass::Banshee | SlayerClass::CaveHorror | SlayerClass::AbyssalDemon)
            | None => return Ok(()),
            Some(c) => c,
        };
        let mut hits = hits_of(self, state);
        let attacker = state.entity.clone();
        let attacker = attacker.as_ref();
        let mut h = LiveCombat { live: self };
        match class {
            SlayerClass::Gargoyle => combat::gargoyle_check_impact(&mut h, npc, &mut hits),
            SlayerClass::Kurask => combat::kurask_check_impact(&mut h, attacker, &mut hits),
            SlayerClass::AberrantSpectre => {
                combat::aberrant_check_impact(&mut h, attacker, &mut hits)
            }
            SlayerClass::Basilisk | SlayerClass::Cockatrice => {
                combat::mirror_check_impact(&mut h, attacker, &mut hits)
            }
            SlayerClass::BugSwarm => combat::bug_swarm_check_impact(&mut h, attacker, &mut hits),
            SlayerClass::DustDevil => combat::dust_devil_check_impact(&mut h, attacker, &mut hits),
            SlayerClass::DesertLizard => combat::lizard_check_impact(&mut h, npc, &mut hits),
            SlayerClass::Banshee | SlayerClass::CaveHorror | SlayerClass::AbyssalDemon => {
                return Ok(());
            }
        }
        .map_err(combat_error)?;
        state.estimated_hit = hits.estimated;
        state.secondary_hit = hits.secondary;
        Ok(())
    }

    /// `BansheeNPC.onImpact` after `NPC.onImpact`.
    pub fn banshee_on_impact(
        &mut self,
        npc: &P,
        state: &mut cs::BattleState<Live>,
    ) -> cs::Result<()> {
        let mut hits = hits_of(self, state);
        let attacker = state.entity.clone();
        combat::banshee_on_impact(
            &mut LiveCombat { live: self },
            npc,
            attacker.as_ref(),
            &mut hits,
        )
        .map_err(combat_error)?;
        state.estimated_hit = hits.estimated;
        state.secondary_hit = hits.secondary;
        Ok(())
    }

    /// A slayer class's handler object: made the first time an NPC of the
    /// class is asked for it (making it draws nothing), then the same slot.
    pub fn slayer_handler(&mut self, kind: SlayerHandler) -> usize {
        if let Some((handler, _)) = self
            .content
            .slayer_handlers
            .iter()
            .find(|(_, k)| **k == kind)
        {
            return *handler;
        }
        let (class, base) = kind.class();
        self.inner.combat.handlers.push(super::combat::HandlerSlot {
            handler: cs::Handler::new(base, &[]),
            specials: cp::Specials::default(),
            class,
            special: None,
        });
        let handler = self.inner.combat.handlers.len() - 1;
        self.content.slayer_handlers.insert(handler, kind);
        handler
    }
}

/// `BansheeNPC.COMBAT_HANDLER.impact`: the scream, then the melee body.
pub fn banshee_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    let mut hits = hits_of(live, state);
    combat::banshee_impact(&mut LiveCombat { live }, victim, &mut hits).map_err(combat_error)?;
    state.estimated_hit = hits.estimated;
    state.secondary_hit = hits.secondary;
    cp::handler::impact_super(live, r, entity, victim, state)
}

/// `isAttackable` of BansheeNPC's and DustDevilNPC's handlers:
/// `CombatStyle.MAGIC.getSwingHandler().isAttackable(entity, victim)`.
pub fn magic_is_attackable(
    live: &mut Live,
    _: &usize,
    entity: &P,
    victim: &P,
) -> cs::Result<cs::InteractionType> {
    cp::handler::is_attackable(live, &super::combat::MAGIC, entity, victim)
}

/// CaveHorrorNPC's handler's `isAttackable`: MELEE's.
pub fn melee_is_attackable(
    live: &mut Live,
    _: &usize,
    entity: &P,
    victim: &P,
) -> cs::Result<cs::InteractionType> {
    cp::handler::is_attackable(live, &super::combat::MELEE, entity, victim)
}

/// The `impact` of a slayer handler: `body` on the battle state, then the
/// base handler's impact (`super.impact`).
fn impact_then_super(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
    body: impl FnOnce(&mut LiveCombat<'_>, Option<&P>, &mut Hits) -> Result<()>,
) -> cs::Result<()> {
    let mut hits = hits_of(live, state);
    body(&mut LiveCombat { live }, victim, &mut hits).map_err(combat_error)?;
    state.estimated_hit = hits.estimated;
    state.secondary_hit = hits.secondary;
    cp::handler::impact_super(live, r, entity, victim, state)
}

/// `AbyssalDemonNPC.SWING_HANDLER.swing`: the teleport, then the melee
/// body over this handler instance.
pub fn abyssal_swing(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<i32> {
    let npc = entity.ok_or(cs::Error::Null)?;
    combat::abyssal_swing(&mut LiveCombat { live }, npc, victim).map_err(combat_error)?;
    let mut instance = cp::Host::handler(live, r).clone();
    let delay = instance.swing(live, entity, victim, state);
    *cp::Host::handler(live, r) = instance;
    delay
}

/// `AberrantSpectreNPC.COMBAT_HANDLER.impact`: the stench, then the magic
/// body.
pub fn aberrant_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    impact_then_super(live, r, entity, victim, state, |h, v, _| {
        combat::aberrant_impact(h, v)
    })
}

/// `MirrorShieldHandler.impact`: the gaze, then the melee body.
pub fn mirror_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    impact_then_super(live, r, entity, victim, state, |h, v, s| {
        combat::mirror_impact(h, v, s)
    })
}

/// `CaveHorrorNPC.COMBAT_HANDLER.impact`: the howl, then the melee body.
pub fn cave_horror_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    impact_then_super(live, r, entity, victim, state, |h, v, s| {
        combat::cave_horror_impact(h, v, s)
    })
}

/// `DustDevilNPC.COMBAT_HANDLER.impact`: the dust, then the melee body.
pub fn dust_devil_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    impact_then_super(live, r, entity, victim, state, |h, v, s| {
        combat::dust_devil_impact(h, v, s)
    })
}

/// `TurothBehavior` and `RockSlug` (their `beforeDamageReceived`; the
/// rockslug's `tick` runs from `Live::npc_tick_of`, super::npcs).
pub struct Turoth;
pub struct RockSlug;

impl nb::Behaviour<Live> for Turoth {
    fn before_damage_received(
        &self,
        h: &mut Live,
        _: &P,
        attacker: &P,
        state: &mut cs::BattleState<Live>,
    ) -> cs::Result<()> {
        let mut hits = hits_of(h, state);
        combat::turoth_before_damage(&mut LiveCombat { live: h }, attacker, &mut hits)
            .map_err(combat_error)?;
        state.estimated_hit = hits.estimated;
        state.secondary_hit = hits.secondary;
        Ok(())
    }
}

impl nb::Behaviour<Live> for RockSlug {
    fn before_damage_received(
        &self,
        h: &mut Live,
        npc: &P,
        _: &P,
        state: &mut cs::BattleState<Live>,
    ) -> cs::Result<()> {
        let mut hits = hits_of(h, state);
        combat::rockslug_before_damage(&mut LiveCombat { live: h }, npc, &mut hits)
            .map_err(combat_error)?;
        state.estimated_hit = hits.estimated;
        state.secondary_hit = hits.secondary;
        Ok(())
    }
}

/// The behaviour `NPCBehavior.forId` answers for a slayer NPC id.
pub fn behaviour_for(id: i32) -> Option<std::sync::Arc<dyn nb::Behaviour<Live>>> {
    if slayer::Task::TUROTHS.row().ids.contains(&id) {
        return Some(std::sync::Arc::new(Turoth));
    }
    if slayer::Task::ROCK_SLUGS.row().ids.contains(&id) {
        return Some(std::sync::Arc::new(RockSlug));
    }
    if let Some(class) = crate::world::dragonfire::dragons::BehaviourClass::for_id(id) {
        return Some(std::sync::Arc::new(Switching(class)));
    }
    None
}

/// SkeletalWyvernBehavior and WaterfiendBehavior (world::dragonfire::dragons).
pub struct Switching(crate::world::dragonfire::dragons::BehaviourClass);

impl nb::Behaviour<Live> for Switching {
    fn swing_handler_override(&self, h: &mut Live, npc: &P, original: usize) -> cs::Result<usize> {
        super::dragons::behaviour_swing_handler(h, npc, self.0, original)
    }
}

/// `NPC.task` (`Tasks.forId(id)` as `configure` sets it) for the NPC
/// behaviour's checks.
pub fn npc_task_level(id: i32) -> Option<nb::SlayerTask> {
    slayer::Task::for_id(id).map(|t| nb::SlayerTask {
        level_req: t.row().level_req,
    })
}

/// `NPC.getTask()` as the combat handlers read it.
pub fn combat_task(task: slayer::Task) -> cs::SlayerTask {
    let row = task.row();
    cs::SlayerTask {
        ids: row.ids.to_vec(),
        level_req: row.level_req,
        dragon: row.dragon,
        undead: row.undead,
        kalphites: task == slayer::Task::KALPHITES,
    }
}

/// `GargoyleNPC.RockHammerHandler` among the world's use-with handlers
/// (super::items::milking's `use_handler_handle`).
pub const ROCK_HAMMER_HANDLER: usize = 23;
/// `DesertLizardPlugin.IcecoolerPlugin`.
pub const ICE_COOLER_HANDLER: usize = 24;
/// `BuglanternPlugin.LightLanternPlugin`.
pub const LANTERN_LIGHT_HANDLER: usize = 37;
/// BuglanternPlugin and its anonymous extinguish handler.
pub const LANTERN_CLASS: &str = "content.global.skill.slayer.BuglanternPlugin";
pub const EXTINGUISH_CLASS: &str = "content.global.skill.slayer.BuglanternPlugin$1";
/// The extinguish handler object.
pub struct LanternExtinguish;
impl crate::definitions::option_handler::NativeOptionHandler for LanternExtinguish {}
/// The scanned classes.
pub const GARGOYLE_CLASS: &str = "content.global.skill.slayer.GargoyleNPC";
pub const LIZARD_CLASS: &str = "content.global.skill.slayer.DesertLizardPlugin";
pub const ROCKSLUG_CLASS: &str = "content.global.skill.slayer.RockSlug";
/// `RockSlug.defineListeners`' `onUseWith` handler (`::handleSaltUsage`).
pub const SALT_LAMBDA: &str = "content.global.skill.slayer.RockSlug$defineListeners$1";

/// The salt's `onUseWith` handler.
pub struct SaltUse;
impl crate::world::component_objects::NativeObject for SaltUse {}

impl Live {
    /// `GargoyleNPC.newInstance` (`RockHammerHandler`) and
    /// `DesertLizardPlugin.newInstance` (`IcecoolerPlugin`): their
    /// UseWithHandlers keyed by the NPC ids, when the scan names the class.
    pub fn install_slayer_handlers(&mut self) -> std::result::Result<(), String> {
        use crate::world::packet_handlers::use_with::{HandlerData, NPC_TYPE};
        let scanned = crate::startup::scan::section("scan.initializable");
        let gargoyles = slayer::Task::GARGOYLES.row().ids.to_vec();
        let plugins = [
            (
                GARGOYLE_CLASS,
                "RockHammerHandler",
                combat::ROCK_HAMMER,
                ROCK_HAMMER_HANDLER,
                gargoyles,
            ),
            (
                LIZARD_CLASS,
                "IcecoolerPlugin",
                combat::ICE_COOLER,
                ICE_COOLER_HANDLER,
                combat::DESERT_LIZARDS.to_vec(),
            ),
        ];
        for (class, name, item, id, npcs) in plugins {
            if !scanned.contains(&class) {
                continue;
            }
            let handler = crate::definitions::item::Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(vec![item]),
                dynamic: false,
                handler: id,
            });
            for npc in npcs {
                self.item_actions
                    .use_handlers
                    .add_handler(npc, NPC_TYPE, &handler);
            }
        }
        if scanned.contains(&LANTERN_CLASS) {
            // BuglanternPlugin.newInstance: LightLanternPlugin (the
            // tinderbox on the unlit lantern), then the lit lantern's
            // "extinguish" handler.
            let handler = crate::definitions::item::Shared::new(HandlerData {
                name: "LightLanternPlugin".into(),
                allowed_nodes: Some(vec![combat::TINDERBOX]),
                dynamic: false,
                handler: LANTERN_LIGHT_HANDLER,
            });
            self.item_actions.use_handlers.add_handler(
                combat::UNLIT_LANTERN,
                crate::world::packet_handlers::use_with::ITEM_TYPE,
                &handler,
            );
            let extinguish = crate::definitions::option_handler::Handler::new(
                EXTINGUISH_CLASS,
                LanternExtinguish,
            );
            self.inner
                .items
                .for_id(combat::LIT_LANTERN)
                .write()
                .handlers
                .insert(
                    "option:extinguish".into(),
                    crate::definitions::property::Property::OptionHandler(extinguish),
                );
        }
        Ok(())
    }

    /// The lit bug lantern's "extinguish" handler object.
    pub fn is_lantern_extinguish(handle: &crate::definitions::option_handler::Handle) -> bool {
        handle.read().value::<LanternExtinguish>().is_some()
    }

    /// `BuglanternPlugin$1.handle(player, node, option)`.
    pub fn lantern_extinguish(&mut self, player: &P) -> Result<bool> {
        combat::lantern_extinguish(&mut LiveCombat { live: self }, player)
    }

    /// `LightLanternPlugin.handle(event)`: `slot` is
    /// `event.getUsedItem().getSlot()`.
    pub fn lantern_light(&mut self, player: &P, slot: i32) -> Result<bool> {
        combat::lantern_light(&mut LiveCombat { live: self }, player, slot)
    }

    /// `RockSlug.defineListeners`: the bag of salt on a rockslug.
    pub fn define_rockslug_listener(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{self as listeners, Function, FunctionKind};
        self.item_actions
            .listeners
            .clone()
            .add_use_ids(
                listeners::Kind::Npc.ordinal(),
                combat::BAG_OF_SALT,
                slayer::Task::ROCK_SLUGS.row().ids,
                Function::new(FunctionKind::UseWith, SALT_LAMBDA, SaltUse),
            )
            .map_err(|e| format!("{ROCKSLUG_CLASS}: {e:?}"))
    }

    /// The two handlers' `handle(event)`: the used-with node is an NPC
    /// (`(NPC) event.getUsedWith()` holds, they are keyed by NPC_TYPE).
    pub fn slayer_use_handle(&mut self, handler: usize, player: &P, with: &P) -> Result<bool> {
        let mut h = LiveCombat { live: self };
        if handler == ROCK_HAMMER_HANDLER {
            combat::rock_hammer(&mut h, player, with)
        } else {
            combat::ice_cooler(&mut h, player, with)
        }
    }

    /// `RockSlug.handleSaltUsage(player, used, with)`.
    pub fn salt_use(&mut self, player: &P, used: i32, with: Option<&P>) -> Result<bool> {
        combat::salt(&mut LiveCombat { live: self }, player, used, with)
    }
}

// ---------------------------------------------------------------- rewards

/// SlayerMasterPlugin's class: the masters' "option:rewards" handler object.
pub const REWARDS_MASTER_CLASS: &str =
    "content.global.skill.slayer.SlayerRewardPlugin$SlayerMasterPlugin";
/// The use-with handler slot of SlayerHelmCraftPlugin (milking.rs dispatch).
pub const HELM_CRAFT_HANDLER: usize = 25;
/// The helm's anonymous disassemble OptionHandler (its class name).
pub const DISASSEMBLE_CLASS: &str =
    "content.global.skill.slayer.SlayerRewardPlugin$SlayerHelmCraftPlugin$1";
/// The helm's disassemble handler object.
pub struct HelmDisassemble;
impl crate::definitions::option_handler::NativeOptionHandler for HelmDisassemble {}

/// SlayerRewardPlugin, the component plugin of 161, 163 and 164.
pub struct SlayerRewards;
impl crate::world::component_objects::NativeObject for SlayerRewards {}

/// The reward plugin's host over the live world, for one player.
struct LiveRewards<'a> {
    live: &'a mut Live,
    p: P,
    /// The disassemble handler's `node` (the clicked helm).
    item: Option<crate::inventory::item::Handle>,
}

impl LiveRewards<'_> {
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::ported::content_api::LiveApi<'_>,
            &super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(host)?;
        self.live.with_content_api(|h| f(h, &node)).map_err(host)
    }
}

impl rewards::Host for LiveRewards<'_> {
    fn instance(&mut self) -> Result<()> {
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(host)
    }
    fn send_messages(&mut self, lines: &[&str]) -> Result<()> {
        for line in lines {
            self.live.inner.message(&self.p, line).map_err(host)?;
        }
        Ok(())
    }
    fn is_admin(&mut self) -> Result<bool> {
        let rights = self
            .live
            .inner
            .with_profile(&self.p, |profile| profile.details.rights())
            .map_err(host)?
            .map_err(host)?;
        Ok(rights == crate::player::details::Rights::Administrator)
    }
    fn available_quest_points(&mut self) -> Result<i32> {
        // QuestRepository.getAvailablePoints(): every quest's points, not
        // the player's.
        super::quests::QuestHost::run(&mut self.live.inner, &self.p, None, |h, _| {
            Ok(crate::world::quests::repository::available_points(h))
        })
        .map_err(host)
    }
    fn opened(&mut self) -> Result<Option<i32>> {
        let manager = self.live.inner.canonical(&self.p).player.manager();
        let opened = manager.fields.read().opened.clone();
        Ok(opened.map(|c| c.read().id))
    }
    fn open(&mut self, id: i32) -> Result<bool> {
        // InterfaceManager.open(Component(id)); Component.open runs the
        // plugin's open, which the caller does (rewards::open_tab).
        let p = self.p.clone();
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::open_id(ui, m, id).map(|_| ())
            })
            .map_err(host)?;
        let plugin = self.live.inner.registry.for_id(id).read().plugin.clone();
        Ok(plugin.is_some_and(|plugin| plugin.value::<SlayerRewards>().is_some()))
    }
    fn send_string(&mut self, text: Option<&str>, interface: i32, child: i32) -> Result<()> {
        let text = text.ok_or(Error::Null)?;
        self.live
            .inner
            .text(&self.p, text, interface, child)
            .map_err(host)
    }
    fn send_interface_config(&mut self, interface: i32, child: i32, hidden: bool) -> Result<()> {
        crate::world::dialogue::Host::send_interface_config(
            self.live,
            self.p.clone(),
            interface,
            child,
            hidden,
        )
        .map_err(host)
    }
    fn npc_name(&mut self, id: i32) -> Result<Option<String>> {
        self.live.npc_definition_name(id).map_err(host)
    }
    fn add_experience(&mut self, skill: i32, experience: f64, multiply: bool) -> Result<()> {
        cp::Host::add_experience(self.live, &self.p, skill, experience, multiply).map_err(host)
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.api(|h, n| api::items::free_slots(h, n))
    }
    fn add_or_drop(&mut self, id: i32, amount: i32) -> Result<bool> {
        // Container.add(item, player): ContentAPI addItemOrDrop is that
        // call for the stackable runes, bolts and arrows and the one ring.
        self.api(|h, n| api::items::add_item_or_drop(h, n, id, amount))?;
        Ok(true)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, n| api::items::add_item(h, n, id, amount, api::Container::Inventory))
    }
    fn remove(&mut self, id: i32, _: i32) -> Result<bool> {
        // remove(new Item(id)): ContentAPI removeItem of an id.
        self.api(|h, n| {
            api::items::remove_item(h, n, &api::Value::Int(id), api::Container::Inventory)
        })
    }
    fn remove_node(&mut self) -> Result<bool> {
        // player.getInventory().remove(node.asItem()): the first slot
        // holding the item's id, with its amount.
        let item = self.item.clone().ok_or(Error::Null)?;
        let node = super::items::Node::Player(self.p.0.clone());
        super::items::Ctx(self.live)
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.remove(Some(&item), None, true, defs, ctx),
            )
            .map_err(host)
    }
    fn contains_items(&mut self, ids: &[i32]) -> Result<bool> {
        // Container.containItems(ids...): each id once.
        for &id in ids {
            if !self.api(|h, n| api::items::in_inventory(h, n, id, 1))? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.api(|h, n| api::services::get_stat_level(h, n, skill))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.api(|h, n| api::state::lock(h, n, ticks))
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        self.api(|h, n| api::quests::has_quest_requirement(h, n, quest, message))
    }
}

impl Live {
    /// Runs `f` on the player's manager with the reward plugin's host (a
    /// fresh manager, dropped, for a player the login listener never
    /// reached), then sends what it queued.
    fn with_rewards<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Manager, &mut LiveRewards<'_>) -> Result<T>,
    ) -> Result<T> {
        self.with_rewards_on(p, None, f)
    }

    /// [`Self::with_rewards`] with the option handler's `node`.
    fn with_rewards_on<T>(
        &mut self,
        p: &P,
        item: Option<crate::inventory::item::Handle>,
        f: impl FnOnce(&mut Manager, &mut LiveRewards<'_>) -> Result<T>,
    ) -> Result<T> {
        let node = p.node();
        let stored = self.inner.slayer.managers.remove(&node);
        let had = stored.is_some();
        let mut manager = stored.unwrap_or_default();
        let result = f(
            &mut manager,
            &mut LiveRewards {
                live: self,
                p: p.clone(),
                item,
            },
        );
        if had {
            self.inner.slayer.managers.insert(node, manager);
        }
        self.inner.drain(p);
        result
    }

    /// `SlayerRewardPlugin.newInstance`: the plugin on 161, 163 and 164,
    /// SlayerMasterPlugin's "option:rewards" on every master and
    /// SlayerHelmCraftPlugin's use-with handler on the spiny helmet, and
    /// the helm's "disassemble" (the anonymous OptionHandler, under
    /// "option:disassemble" in the helm's item definition handlers,
    /// dispatched by super::items' `handler_handle`).
    pub fn install_slayer_rewards(&mut self) {
        use crate::world::component_objects::Plugin as ComponentPlugin;
        for id in [rewards::ASSIGNMENT, rewards::LEARN, rewards::BUY] {
            self.inner.registry.for_id(id).write().plugin =
                Some(ComponentPlugin::new(SlayerRewards));
        }
        for master in slayer::data::MASTERS {
            self.put_content_npc_handler(master.npc, "option:rewards", REWARDS_MASTER_CLASS);
        }
        let handler = crate::definitions::item::Shared::new(
            crate::world::packet_handlers::use_with::HandlerData {
                name: "SlayerHelmCraftPlugin".into(),
                allowed_nodes: Some(rewards::INGREDIENTS.to_vec()),
                dynamic: false,
                handler: HELM_CRAFT_HANDLER,
            },
        );
        self.item_actions.use_handlers.add_handler(
            rewards::SPINY_HELMET,
            crate::world::packet_handlers::use_with::ITEM_TYPE,
            &handler,
        );
        // ItemDefinition.forId(SLAYER_HELM).getHandlers().put("option:disassemble", this).
        let disassemble =
            crate::definitions::option_handler::Handler::new(DISASSEMBLE_CLASS, HelmDisassemble);
        self.inner
            .items
            .for_id(rewards::SLAYER_HELM)
            .write()
            .handlers
            .insert(
                "option:disassemble".into(),
                crate::definitions::property::Property::OptionHandler(disassemble),
            );
    }
    /// The helm's anonymous disassemble handler.
    pub fn is_slayer_helm_disassemble(handle: &crate::definitions::option_handler::Handle) -> bool {
        handle.read().value::<HelmDisassemble>().is_some()
    }
    /// The helm's "disassemble": `handle(player, node, option)`.
    pub fn slayer_helm_disassemble(
        &mut self,
        p: &P,
        item: crate::inventory::item::Handle,
    ) -> Result<bool> {
        self.with_rewards_on(p, Some(item), |_, h| rewards::disassemble(h))
    }
    /// A button of the reward interfaces: `handle(player, component, ...)`.
    pub fn slayer_reward_button(&mut self, p: &P, component: i32, button: i32) -> Result<bool> {
        self.with_rewards(p, |m, h| rewards::handle(h, m, component, button))
    }
    /// SlayerMasterPlugin's "rewards".
    pub fn slayer_master_rewards(&mut self, p: &P) -> Result<bool> {
        self.with_rewards(p, |m, h| rewards::master_rewards(h, m))
    }
    /// SlayerHelmCraftPlugin: a part used on the spiny helmet.
    pub fn slayer_helm_craft(&mut self, p: &P) -> Result<bool> {
        self.with_rewards(p, |m, h| rewards::craft_helm(h, m))
    }
}
