//! The combat familiar classes' special moves (`world::summoning::specials`)
//! and the familiar framework's combat services, answered by the live world.
//!
//! A special runs on a [`SpecialHost`]: the live world with the familiar
//! object the special belongs to. Its framework calls go back to the
//! object's `world::familiars` members (`canCombatSpecial`,
//! `sendFamiliarHit`, ...); the entity, projectile, combat and walking calls
//! are the live combat libraries'. The pulses a special submits, and
//! `Familiar.sendFamiliarHit`'s pulse, run on the world pulser
//! (`Submitted::Familiar`).
use super::super::{P, combat::Submitted, host::Live};
use crate::world::{
    animation::{Animation, Priority as AnimPriority},
    combat_pulse as cp,
    combat_swing::{self as cs, BattleState, CombatStyle, Graphics, Kind},
    familiars::{self as fm, Familiar},
    summoning::specials::{
        self as sp, Anim, Error, Gfx, Item, Loc, NodeKind, Priority, Projectile, ProjectileKind,
        Result, SpecialPulse, Style,
    },
};

/// The use-with handler id of the giant ent's and the bunyip's
/// `configureFamiliar` handlers (`specials::plugins`).
pub const USE_WITH_HANDLER: usize = 34;

impl Live {
    /// A configureFamiliar option handler's `handle(player, node, option)`
    /// (`sp::plugins::option`); always true.
    pub fn familiar_option(&mut self, player: &P, npc: &P, class: sp::Class) -> Result<bool> {
        // `(Familiar) node`.
        let familiar = self.familiar_of_npc(npc.node()).ok_or(Error::Cast)?;
        let mut host = SpecialHost {
            live: self,
            familiar: Some(familiar),
            removed: None,
            handler: None,
        };
        sp::plugins::option(&mut host, class, player)
    }
    /// The handler's `handle(event)`: the used item and the familiar's NPC.
    pub fn familiar_use_with(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::super::items::Node>,
    ) -> Result<bool> {
        use super::super::items::Node;
        let Node::Item(item) = &event.used else {
            return Err(Error::Cast);
        };
        let used = {
            let item = item.read();
            sp::items::ItemNode {
                id: item.id(),
                amount: item.amount(),
                slot: item.index,
            }
        };
        let Node::Npc(npc) = &event.with else {
            return Err(Error::Cast);
        };
        let familiar = self.familiar_of_npc(P(npc.clone()).node()).ok_or_else(|| {
            Error::Binding("(Familiar) event.getUsedWith() of a plain NPC".into())
        })?;
        let super::Class::Content(class) = familiar.class() else {
            return Err(Error::Cast);
        };
        let mut host = SpecialHost {
            live: self,
            familiar: Some(familiar),
            removed: None,
            handler: None,
        };
        let result = sp::plugins::use_with(&mut host, class, player, used);
        self.inner.drain(player);
        result
    }
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A familiar framework failure as a special's.
pub(crate) fn framework_error(e: fm::Error) -> Error {
    framework(e)
}
fn framework(e: fm::Error) -> Error {
    match e {
        fm::Error::Null => Error::Null,
        fm::Error::Cast => Error::Cast,
        fm::Error::Index => Error::Index,
        other => Error::Binding(format!("{other:?}")),
    }
}

/// A special's failure as the framework's (`specialMove` is a framework
/// service).
pub fn to_framework(e: Error) -> fm::Error {
    match e {
        Error::Null => fm::Error::Null,
        Error::Cast => fm::Error::Cast,
        Error::Index => fm::Error::Index,
        Error::Binding(s) => fm::Error::Binding(s),
    }
}

/// A pulse submitted by a familiar: a special's own, or
/// `sendFamiliarHit`'s.
pub enum FamiliarPulse {
    Special(SpecialPulse<P>),
    Hit(fm::familiar::HitPulse<Live>),
    /// `Entity.animate(animation, delay)`'s `Pulse(delay, this)`: the
    /// animation once the delay has passed.
    Animate {
        entity: P,
        animation: Animation,
    },
}

/// The live world running one familiar's special move.
pub struct SpecialHost<'a> {
    pub live: &'a mut Live,
    /// The familiar object (`this`); none while a submitted pulse runs.
    pub familiar: Option<Familiar<Live>>,
    /// The charge of the equipment item `equipment_remove` took off: the
    /// original moves that same Item object into the inventory (the forge
    /// regent's `getInventory().add(remove)`), so `inventory_add` of it
    /// keeps its charge. (id, amount, charge).
    pub removed: Option<(i32, i32, i32)>,
    /// The swing handler instance whose overriding member is running (the
    /// dreadfowl's and the titans' own handlers, super::handlers): the
    /// `super` and `this` of its calls.
    pub handler: Option<usize>,
}

impl SpecialHost<'_> {
    /// The scene object a scenery node stands for.
    fn scenery(&self, node: &P) -> Result<crate::world::doors::Handle> {
        self.live.inner.state.scenery(node.node()).map_err(bind)
    }
    fn scenery_id(&self, node: &P) -> Result<i32> {
        Ok(self.scenery(node)?.read().id)
    }
    fn farming<T>(r: std::result::Result<T, crate::world::farming::Error>) -> Result<T> {
        r.map_err(|e| match e {
            crate::world::farming::Error::Null => Error::Null,
            crate::world::farming::Error::Cast => Error::Cast,
            other => bind(other),
        })
    }
    fn familiar(&self) -> Result<Familiar<Live>> {
        self.familiar.clone().ok_or(Error::Null)
    }
    fn target(target: Option<&P>) -> Result<&P> {
        target.ok_or(Error::Null)
    }
}

fn style(s: Style) -> CombatStyle {
    match s {
        Style::Melee => CombatStyle::Melee,
        Style::Magic => CombatStyle::Magic,
        Style::Range => CombatStyle::Range,
    }
}

fn animation(a: Anim) -> Animation {
    let priority = match a.priority {
        Priority::Mid => AnimPriority::Mid,
        Priority::High => AnimPriority::High,
    };
    Animation::with(a.id, 0, Some(priority))
}

fn graphics(g: Gfx, delay: i32) -> Graphics {
    Graphics {
        id: g.id,
        height: g.height,
        delay,
    }
}

impl sp::Host for SpecialHost<'_> {
    type Node = P;
    type State = BattleState<Live>;

    fn this(&mut self) -> Result<P> {
        // A submitted pulse names its nodes; `this` is never read there.
        Ok(self.familiar()?.npc())
    }
    fn owner(&mut self) -> Result<P> {
        self.familiar()?.owner().ok_or(Error::Null)
    }
    fn kind(&mut self, node: &P) -> NodeKind {
        match self.live.ckind(node) {
            Kind::Npc | Kind::Familiar => NodeKind::Npc,
            Kind::Player => NodeKind::Player,
            Kind::Other if self.scenery(node).is_ok() => NodeKind::Scenery,
            Kind::Other => NodeKind::Other,
        }
    }
    fn location(&mut self, node: &P) -> Result<Option<Loc>> {
        Ok(self.live.cloc(node).map(|l| l.coordinates()))
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        Ok(row.id)
    }
    fn walk_radius(&mut self, npc: &P) -> Result<i32> {
        // NPC.getWalkRadius(): the spawn's radius (or its override).
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        let f = row.brain.fields.read();
        Ok(f.walk_radius_override.unwrap_or(f.radius))
    }
    fn in_cutscene(&mut self) -> Result<bool> {
        // SpiritWolfNPC's `cutscene` field: the owner's "in-cutscene" when
        // the wolf was constructed.
        let familiar = self.familiar()?;
        Ok(self
            .live
            .round
            .activities
            .wolves
            .contains_key(&familiar.npc().node()))
    }
    fn wolf_dialogue(&mut self) -> Result<bool> {
        let owner = sp::Host::owner(self)?;
        Ok(self.live.wolf_dialogue_of(&owner).is_some())
    }
    fn can_attack(&mut self, target: Option<&P>) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar
            .can_attack(self.live, Self::target(target)?)
            .map_err(framework)
    }
    fn can_combat_special(&mut self, target: Option<&P>) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar
            .can_combat_special(self.live, Self::target(target)?, true)
            .map_err(framework)
    }
    fn visualize_special_move(&mut self) -> Result<()> {
        let familiar = self.familiar()?;
        familiar
            .visualize_special_move(self.live)
            .map_err(framework)
    }
    fn send_familiar_hit(
        &mut self,
        target: Option<&P>,
        max_hit: i32,
        graphics: Option<Gfx>,
    ) -> Result<()> {
        let familiar = self.familiar()?;
        familiar
            .send_familiar_hit(
                self.live,
                Self::target(target)?,
                max_hit,
                graphics.map(|g| g.id),
            )
            .map_err(framework)
    }
    fn familiar_projectile(&mut self, target: Option<&P>, id: i32) -> Result<()> {
        let familiar = self.familiar()?;
        familiar
            .projectile(self.live, Self::target(target)?, id)
            .map_err(framework)
    }
    fn message(&mut self, player: &P, text: &str) -> Result<()> {
        fm::Host::packet_message(self.live, player, text).map_err(framework)
    }
    fn play_audio(&mut self, player: &P, sound: i32) -> Result<()> {
        fm::Host::play_audio(self.live, player, sound).map_err(framework)
    }
    fn face_temporary(
        &mut self,
        entity: &P,
        target: Option<&P>,
        reset: Option<&P>,
        ticks: i32,
    ) -> Result<()> {
        // Entity.faceTemporary(entity, reset, ticks): face, then a pulse of
        // ticks + 1 faces the reset entity.
        self.live.entity_face(entity, target).map_err(bind)?;
        self.live
            .submit_combat(
                ticks.wrapping_add(1),
                vec![Some(entity.node())],
                "core.game.node.entity.Entity$faceTemporary$1",
                Submitted::FaceTo(entity.clone(), reset.cloned()),
            )
            .map_err(bind)
    }
    fn visualize(&mut self, entity: &P, anim: Anim, gfx: Gfx) -> Result<()> {
        cp::Host::visualize_entity(
            self.live,
            entity,
            Some(&animation(anim)),
            Some(graphics(gfx, 0)),
        )
        .map_err(bind)
    }
    fn animate(&mut self, entity: &P, anim: Anim) -> Result<()> {
        cp::Host::animate(self.live, entity, Some(&animation(anim))).map_err(bind)
    }
    fn graphics(&mut self, entity: &P, gfx: Gfx, delay: i32) -> Result<()> {
        cs::Host::graphics(self.live, entity, graphics(gfx, delay)).map_err(bind)
    }
    fn projectile(&mut self, source: &P, target: Option<&P>, p: Projectile) -> Result<()> {
        // Projectile.magic/ranged: speed (int) (46 + distance * 10 / 5)
        // unless setSpeed replaced it.
        let factor = match p.kind {
            ProjectileKind::Magic => 10.0,
            ProjectileKind::Ranged => 5.0,
            // Projectile.create(source, victim, id): speed (int) (46 +
            // distance * 5).
            ProjectileKind::Create if p.speed.is_none() => 5.0,
            ProjectileKind::Create => {
                // Projectile.create(..., startDelay, speed): angle 5.
                let projectile = self.live.projectile_create(
                    source,
                    Some(Self::target(target)?),
                    p.id,
                    p.start_height,
                    p.end_height,
                    p.delay,
                    p.speed.unwrap_or(0),
                    p.angle,
                );
                return self.live.projectile_send(projectile).map_err(bind);
            }
        };
        let mut projectile = self
            .live
            .projectile_speed_based(
                source,
                Self::target(target)?,
                p.id,
                p.start_height,
                p.end_height,
                p.delay,
                p.angle,
                factor,
            )
            .map_err(bind)?;
        if let Some(speed) = p.speed {
            projectile.speed = speed;
        }
        self.live.projectile_send(projectile).map_err(bind)
    }
    fn next_attack(&mut self, entity: &P, ticks: i32) -> Result<()> {
        cp::pulse::set_next_attack(self.live, entity, ticks).map_err(bind)?;
        self.live.sync_combat();
        Ok(())
    }
    fn static_level(&mut self, entity: &P, skill: i32) -> Result<i32> {
        cs::Host::static_level(self.live, entity, skill).map_err(bind)
    }
    fn update_level(&mut self, entity: &P, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        cp::Host::update_level(self.live, entity, skill, amount, maximum)
            .map(|_| ())
            .map_err(bind)
    }
    fn stun(&mut self, entity: &P, ticks: i32) -> Result<()> {
        crate::world::special_attacks::melee::stun(self.live, entity, ticks).map_err(bind)
    }
    fn walk_to(&mut self, entity: &P, destination: Loc) -> Result<()> {
        // Pathfinder.find(entity, destination) (SMART, near) then
        // path.walk(entity), through the live walk.
        let [x, y, z] = destination;
        let dest = crate::world::doors::Location::new(x, y, z);
        let node = entity.node();
        self.live
            .with_walk(|world| {
                let path = world.find_path(node, dest, crate::world::movement::SMART, true)?;
                world.walk_path(node, path)
            })
            .map_err(bind)
    }
    fn cutscene_stop(&mut self, fade: bool) -> Result<()> {
        let familiar = self.familiar()?;
        let cutscene = self
            .live
            .round
            .activities
            .wolves
            .get(&familiar.npc().node())
            .cloned()
            .ok_or(Error::Null)?;
        self.live.cutscene_stop_of(&cutscene, fade).map_err(bind)
    }
    fn wolf_dialogue_handle(&mut self) -> Result<()> {
        let owner = sp::Host::owner(self)?;
        let dialogue = self.live.wolf_dialogue_of(&owner).ok_or(Error::Null)?;
        dialogue.handle(self.live, 0, 0).map(|_| ()).map_err(bind)
    }
    fn battle_state(&mut self, attacker: &P, victim: &P) -> Result<BattleState<Live>> {
        fm::Host::battle_state(self.live, attacker, victim).map_err(framework)
    }
    fn accurate_impact(&mut self, s: Style, attacker: &P, victim: &P) -> Result<bool> {
        fm::Host::accurate_impact(self.live, style(s), attacker, victim).map_err(framework)
    }
    fn set_estimated_hit(&mut self, state: &mut BattleState<Live>, hit: i32) -> Result<()> {
        state.estimated_hit = hit;
        Ok(())
    }
    fn handle_impact(
        &mut self,
        target: &P,
        source: &P,
        hit: i32,
        s: Style,
        state: &mut BattleState<Live>,
    ) -> Result<()> {
        fm::Host::handle_impact(self.live, target, source, hit, style(s), state).map_err(framework)
    }
    fn forager_produce(&mut self, item: Item) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar
            .produce_item_base(self.live, &item)
            .map_err(framework)
    }
    fn is_owner_attackable(&mut self) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar.is_owner_attackable(self.live).map_err(framework)
    }
    fn call(&mut self) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar.call(self.live).map_err(framework)
    }
    fn lock(&mut self, entity: &P, ticks: i32) -> Result<()> {
        // Entity.lock(time): locks.lock(time).
        let state = &mut self.live.inner.state;
        let locks = state.locks(&entity.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn update_level_by(&mut self, entity: &P, skill: i32, amount: i32) -> Result<()> {
        // Skills.updateLevel(skill, amount): the maximum is the static
        // level plus the amount, or minus it for a drain.
        let level = cs::Host::static_level(self.live, entity, skill).map_err(bind)?;
        let maximum = if amount >= 0 {
            level.wrapping_add(amount)
        } else {
            level.wrapping_sub(amount)
        };
        sp::Host::update_level(self, entity, skill, amount, maximum)
    }
    fn heal(&mut self, entity: &P, amount: i32) -> Result<()> {
        cp::Host::heal(self.live, entity, amount)
            .map(|_| ())
            .map_err(bind)
    }
    fn add_experience(&mut self, player: &P, skill: i32, experience: f64) -> Result<()> {
        fm::Host::add_experience(self.live, player, skill, experience, None).map_err(framework)
    }
    fn object_at(&mut self, location: Loc) -> Result<bool> {
        let [x, y, z] = location;
        let live = &mut *self.live;
        Ok(live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map_err(|e| bind(e.0))?
            .is_some())
    }
    fn ground_item(&mut self, item: Item, location: Loc, player: &P) -> Result<()> {
        // GroundItemManager.create(item, location, player): new
        // GroundItem(item, location, 200, player).
        fm::Host::ground_item(self.live, &item, Some(location), 200, player).map_err(framework)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        fm::Host::random(self.live, max).map_err(framework)
    }
    fn randomize(&mut self, max: i32) -> Result<i32> {
        fm::Host::randomize(self.live, max).map_err(framework)
    }
    fn level(&mut self, entity: &P, skill: i32) -> Result<i32> {
        cs::Host::level(self.live, entity, skill).map_err(bind)
    }
    fn lifepoints(&mut self, entity: &P) -> Result<i32> {
        cs::Host::lifepoints(self.live, entity).map_err(bind)
    }
    fn maximum_lifepoints(&mut self, entity: &P) -> Result<i32> {
        cs::Host::maximum_lifepoints(self.live, entity).map_err(bind)
    }
    fn heal_no_restrictions(&mut self, entity: &P, amount: i32) -> Result<()> {
        if let Some(row) = self.live.inner.npcs.rows.get_mut(&entity.node()) {
            row.lifepoints = row.lifepoints.wrapping_add(amount);
            return Ok(());
        }
        self.live
            .with_skills(entity, |skills, _| skills.heal_no_restrictions(amount))
            .map_err(bind)
    }
    fn decrement_prayer_points(&mut self, entity: &P, amount: f64) -> Result<()> {
        if self.live.inner.is_npc_node(entity.node()) {
            // Abyssal Drain or the spirit saratrice's gaze on an NPC: an
            // NPC's Skills.prayerPoints has no place in the NPC rows and
            // nothing here reads it (as the spell host, live/magic.rs).
            self.live
                .inner
                .not_ported
                .skip("Skills.decrementPrayerPoints of an NPC (prayer points are not kept in the NPC rows)");
            return Ok(());
        }
        cp::Host::decrement_prayer_points(self.live, entity, amount).map_err(bind)
    }
    fn run_energy(&mut self, player: &P) -> Result<f64> {
        if !self.live.inner.is_player_node(player.node()) {
            return Err(Error::Cast);
        }
        Ok(self
            .live
            .inner
            .canonical(player)
            .player
            .settings()
            .fields
            .read()
            .run_energy)
    }
    fn update_run_energy(&mut self, player: &P, amount: f64) -> Result<()> {
        // Settings.updateRunEnergy(drain): energy - drain, kept in 0..100.
        if !self.live.inner.is_player_node(player.node()) {
            return Err(Error::Cast);
        }
        let settings = self.live.inner.canonical(player).player.settings();
        let mut ctx = crate::world::live::inner::SettingsContext {
            inner: &mut self.live.inner,
            p: player.clone(),
        };
        settings.update_run_energy(&mut ctx, amount).map_err(bind)?;
        self.live.inner.drain(player);
        Ok(())
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        fm::Host::random_range(self.live, a, b).map_err(framework)
    }
    fn attack_animation(&mut self, entity: &P) -> Result<Option<Anim>> {
        let anim = cp::Host::attack_animation(self.live, entity).map_err(bind)?;
        Ok(anim.map(|a| Anim {
            id: a.id(),
            priority: match a.priority() {
                Some(AnimPriority::High) | Some(AnimPriority::VeryHigh) => Priority::High,
                _ => Priority::Mid,
            },
        }))
    }
    fn bonuses(&mut self, entity: &P) -> Result<Vec<i32>> {
        cs::Host::bonuses(self.live, entity)
            .map_err(bind)?
            .ok_or(Error::Null)
    }
    fn combat_attack(&mut self, entity: &P, target: Option<&P>) -> Result<()> {
        fm::Host::combat_attack(self.live, entity, Self::target(target)?).map_err(framework)
    }
    fn apply_poison(&mut self, victim: &P, source: &P, severity: i32) -> Result<()> {
        cp::Host::apply_poison(self.live, victim, source, severity).map_err(bind)
    }
    fn manual_hit(&mut self, victim: &P, source: &P, hit: i32) -> Result<()> {
        cp::impact::manual_hit(
            self.live,
            victim,
            Some(source),
            hit,
            Some(crate::world::combat_pulse::impact::HitsplatType::Normal),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn charged(&mut self) -> Result<bool> {
        Ok(self.familiar()?.charged())
    }
    fn charge(&mut self) -> Result<()> {
        self.familiar()?.charge();
        Ok(())
    }
    fn is_charged(&mut self) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar.is_charged(self.live).map_err(framework)
    }
    fn cure_poison(&mut self, entity: &P) -> Result<()> {
        self.live
            .with_timers(entity, |natives, manager| {
                crate::timers::content::cure_poison(natives, manager)
            })
            .map_err(bind)
    }
    fn remove_timer(&mut self, entity: &P, identifier: &str) -> Result<()> {
        super::super::timers::remove_timer(self.live, &entity.0, identifier).map_err(bind)
    }
    fn local_entities(&mut self, at: Loc, distance: i32) -> Result<Vec<P>> {
        crate::world::special_attacks::Host::local_entities(self.live, at, distance).map_err(bind)
    }
    fn can_combat_special_quiet(&mut self, target: Option<&P>) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar
            .can_combat_special(self.live, Self::target(target)?, false)
            .map_err(framework)
    }
    fn send_chat(&mut self, entity: &P, text: &str) -> Result<()> {
        fm::Host::send_chat(self.live, entity, text).map_err(framework)
    }
    fn execute_special_move(&mut self, node: Option<&P>) -> Result<bool> {
        let familiar = self.familiar()?;
        familiar
            .execute_special_move(self.live, &fm::FamiliarSpecial::new(node.cloned()))
            .map_err(framework)
    }
    fn dismiss(&mut self) -> Result<()> {
        let familiar = self.familiar()?;
        familiar.dismiss(self.live).map_err(framework)
    }
    fn set_charged(&mut self, charged: bool) -> Result<()> {
        self.familiar()?.set_charged(charged);
        Ok(())
    }
    fn lock_indefinitely(&mut self, entity: &P) -> Result<()> {
        // Entity.lock(): locks.lock() (Integer.MAX_VALUE - ticks).
        let state = &mut self.live.inner.state;
        let locks = state.locks(&entity.0).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn unlock(&mut self, entity: &P) -> Result<()> {
        let state = &mut self.live.inner.state;
        state.locks(&entity.0).map_err(bind)?.unlock();
        Ok(())
    }
    fn set_teleport_location(&mut self, entity: &P, location: Loc) -> Result<()> {
        fm::Host::set_teleport_location(self.live, entity, location).map_err(framework)
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn field(&mut self, name: &'static str) -> Result<i32> {
        Ok(self.familiar()?.class_field(name))
    }
    fn set_field(&mut self, name: &'static str, value: i32) -> Result<()> {
        self.familiar()?.set_class_field(name, value);
        Ok(())
    }
    fn inventory(&mut self, player: &P) -> Result<Vec<Option<Item>>> {
        let store = fm::Host::inventory(self.live, player).map_err(framework)?;
        fm::Host::to_array(self.live, &store).map_err(framework)
    }
    fn inventory_remove(&mut self, player: &P, item: Item) -> Result<bool> {
        let store = fm::Host::inventory(self.live, player).map_err(framework)?;
        fm::Host::remove(self.live, &store, &item, None).map_err(framework)
    }
    fn inventory_add(&mut self, player: &P, item: Item) -> Result<bool> {
        // The equipment item the special just took off goes in as that same
        // object, its charge kept (a dragonfire shield's).
        let charge = match self.removed.take() {
            Some((id, amount, charge)) if id == item.id && amount == item.amount => charge,
            _ => {
                let store = fm::Host::inventory(self.live, player).map_err(framework)?;
                return fm::Host::add(self.live, &store, &item, None).map_err(framework);
            }
        };
        let handle = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            item.id,
            item.amount,
            charge,
            &self.live.inner.items,
        ));
        self.live
            .on_inventory(player, |c, defs, ctx| {
                c.add_two(Some(&handle), true, defs, ctx)
            })
            .map_err(framework)
    }
    fn free_slots(&mut self, player: &P) -> Result<i32> {
        let store = fm::Host::inventory(self.live, player).map_err(framework)?;
        fm::Host::free_slots(self.live, &store).map_err(framework)
    }
    fn equipment(&mut self, player: &P, slot: i32) -> Result<Option<Item>> {
        if !self.live.inner.is_player_node(player.node()) {
            return Err(Error::Cast);
        }
        let c = self.live.inner.canonical(player).player.equipment();
        Ok(c.get(slot).map(|h| {
            let h = h.read();
            Item::new(h.id(), h.amount())
        }))
    }
    fn equipment_remove(&mut self, player: &P, item: Item) -> Result<bool> {
        // Container.remove(item): the slot is getSlot(item). The item is the
        // equipped object itself (`getEquipment().get(slot)`), so its charge
        // is the equipped one's.
        let charge = if self.live.inner.is_player_node(player.node()) {
            let c = self.live.inner.canonical(player).player.equipment();
            (0..c.capacity())
                .filter_map(|slot| c.get(slot))
                .map(|h| {
                    let h = h.read();
                    (h.id(), h.charge())
                })
                .find(|(id, _)| *id == item.id)
                .map_or(1000, |(_, charge)| charge)
        } else {
            1000
        };
        let handle = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            item.id,
            item.amount,
            charge,
            &self.live.inner.items,
        ));
        let removed = self
            .live
            .on_equipment(player, |c, defs, ctx| {
                c.remove(Some(&handle), None, true, defs, ctx)
            })
            .map_err(framework)?;
        self.removed = removed.then_some((item.id, item.amount, charge));
        Ok(removed)
    }
    fn consumable(&mut self, id: i32) -> Result<bool> {
        Ok(self.live.round.eat.table.lookup(id).is_some())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        fm::Host::item_definition_name(self.live, id).map_err(framework)
    }
    fn positioned_graphic(
        &mut self,
        player: &P,
        id: i32,
        height: i32,
        delay: i32,
        location: Loc,
    ) -> Result<()> {
        // PacketDispatch.sendPositionedGraphic: nothing is sent to a player
        // without a scene.
        if !self.live.inner.is_player_node(player.node()) {
            return Err(Error::Null);
        }
        self.live
            .send_positioned_graphic(player, [id, height, delay], location);
        Ok(())
    }
    fn teleport_permitted(&mut self, location: Loc) -> Result<bool> {
        let [x, y, z] = location;
        let live = &mut *self.live;
        live.walk
            .scene
            .context(&mut live.walk.maps)
            .teleport_permitted(Some(&crate::world::doors::Location::new(x, y, z)))
            .map_err(|e| bind(e.0))
    }
    fn animate_delayed(&mut self, entity: &P, anim: Anim, delay: i32) -> Result<()> {
        let priority = match anim.priority {
            Priority::Mid => AnimPriority::Mid,
            Priority::High => AnimPriority::High,
        };
        // Entity.animate(animation, delay): a world pulse of that delay on
        // the entity animates it, the animation's own delay stays 0.
        let animation = Animation::with(anim.id, 0, Some(priority));
        self.live
            .submit_combat(
                delay,
                vec![Some(entity.node())],
                "core.game.node.entity.Entity$animate",
                Submitted::Familiar(FamiliarPulse::Animate {
                    entity: entity.clone(),
                    animation,
                }),
            )
            .map_err(bind)
    }
    fn attribute_int(&mut self, player: &P, key: &str, default: i32) -> Result<i32> {
        fm::Host::attribute_int(self.live, player, key, default).map_err(framework)
    }
    fn set_attribute_int(&mut self, player: &P, key: &str, value: i32) -> Result<()> {
        fm::Host::set_attribute_int(self.live, player, key, value).map_err(framework)
    }
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        // Collections.shuffle's own java.util.Random: the world's draws.
        fm::Host::random(self.live, bound).map_err(framework)
    }
    fn inventory_replace(&mut self, player: &P, item: Item, slot: i32) -> Result<()> {
        // Container.replace(item, slot) of the player's inventory.
        let handle = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            item.id,
            item.amount,
            1000,
            &self.live.inner.items,
        ));
        self.live
            .on_inventory(player, |c, defs, ctx| {
                c.replace(Some(&handle), slot, true, defs, ctx).map(|_| ())
            })
            .map_err(framework)
    }
    fn bankable(&mut self, id: i32) -> Result<bool> {
        fm::Host::item_bankable(self.live, id).map_err(framework)
    }
    fn unnoted(&mut self, id: i32) -> Result<bool> {
        Ok(self.live.inner.items.for_id(id).read().unnoted)
    }
    fn note_change(&mut self, id: i32) -> Result<i32> {
        let note = self.live.inner.items.for_id(id).read().note_id;
        Ok(if note > -1 { note } else { id })
    }
    fn bank_add(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI.addItem(player, id, amount, Container.BANK).
        use crate::world::content_api as api;
        let node = self.live.content_api_player(&player.0).map_err(bind)?;
        self.live
            .with_content_api(|h| api::items::add_item(h, &node, id, amount, api::Container::Bank))
            .map_err(bind)
    }
    fn container_remove(&mut self, player: &P, holder: sp::Holder, item: Item) -> Result<bool> {
        // ContentAPI.removeItem(player, new Item(id, amount), container).
        use crate::world::content_api as api;
        let container = match holder {
            sp::Holder::Inventory => api::Container::Inventory,
            sp::Holder::Bank => api::Container::Bank,
        };
        let node = self.live.content_api_player(&player.0).map_err(bind)?;
        self.live
            .with_content_api(|h| {
                let it = api::new_item(h, item.id, item.amount, 1000)?;
                api::items::remove_item(h, &node, &api::Value::Node(it), container)
            })
            .map_err(bind)
    }
    fn inventory_amount(&mut self, player: &P, id: i32) -> Result<i32> {
        // amountInInventory(player, id): player.inventory.getAmount(id).
        use crate::world::content_api as api;
        let node = self.live.content_api_player(&player.0).map_err(bind)?;
        self.live
            .with_content_api(|h| api::items::amount_in_inventory(h, &node, id))
            .map_err(bind)
    }
    fn burden_amount(&mut self, id: i32) -> Result<i32> {
        let container = self.familiar()?.container().map_err(framework)?;
        fm::Host::get_amount(self.live, &container, &Item::one(id)).map_err(framework)
    }
    fn burden_remove(&mut self, item: Item) -> Result<bool> {
        let container = self.familiar()?.container().map_err(framework)?;
        fm::Host::remove(self.live, &container, &item, None).map_err(framework)
    }
    fn bank_has_space(&mut self, player: &P, items: &[Item]) -> Result<bool> {
        // player.getBank().hasSpaceFor(items...): the items in a new
        // container of 28, then each added to a copy of the bank.
        let handles: Vec<_> = items
            .iter()
            .map(|i| Some(self.live.item_handle(i)))
            .collect();
        let handles = crate::definitions::item::Shared::new(handles);
        self.live
            .on_bank(player, |c, defs, ctx| {
                c.has_space_for_many(&handles, defs, ctx)
            })
            .map_err(framework)
    }
    fn dupe_alert(&mut self, _player: &P, text: &str) -> Result<()> {
        // PlayerMonitor.log(player, DUPE_ALERT, text): the server log.
        eprintln!("[DUPE_ALERT] {text}");
        Ok(())
    }
    fn close_dialogue(&mut self, player: &P) -> Result<()> {
        self.live
            .close_dialogue_of(player)
            .map(|_| ())
            .map_err(bind)
    }
    fn cooked_consumable(&mut self, id: i32) -> Result<bool> {
        // Every Consumables entry carries its consumable.
        match self.live.round.eat.table.lookup(id) {
            Some(_) => Ok(true),
            None => Err(Error::Null),
        }
    }
    fn cook_level(&mut self, id: i32) -> Result<i32> {
        crate::world::cooking::for_id(id)
            .map(|c| c.level)
            .ok_or(Error::Null)
    }
    fn health_effect(&mut self, player: &P, id: i32) -> Result<i32> {
        self.live
            .consumable_health_value(player, id)
            .map_err(bind)?
            .ok_or(Error::Null)
    }
    fn open_jewellery(&mut self, player: &P) -> Result<()> {
        self.live.jewellery_open(player).map_err(bind)
    }
    fn is_owner(&mut self, player: &P) -> Result<bool> {
        let familiar = self.familiar()?;
        let manager = self.live.familiar_manager(player).map_err(framework)?;
        manager.is_owner(self.live, &familiar).map_err(framework)
    }
    fn movement_locked(&mut self, entity: &P) -> Result<bool> {
        self.live
            .locked_kind(entity, crate::world::action_locks::Kind::Movement)
            .map_err(bind)
    }
    fn is_poisoned(&mut self, entity: &P) -> Result<bool> {
        self.live
            .with_timers(entity, |_, manager| {
                crate::timers::content::is_poisoned(manager)
            })
            .map_err(bind)
    }
    fn set_invisible(&mut self, entity: &P, invisible: bool) -> Result<()> {
        fm::Host::set_invisible(self.live, entity, invisible).map_err(framework)
    }
    fn scenery_at(&mut self, location: Loc) -> Result<Option<(i32, String)>> {
        // RegionManager.getObject(location): the first object of any id
        // and type on the tile; Scenery.getName() is its definition's name.
        let [x, y, z] = location;
        let live = &mut *self.live;
        let object = live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map_err(|e| bind(e.0))?;
        Ok(object.map(|o| {
            let id = o.read().id;
            let definition = live.walk.scene.definitions.for_id(id);
            let name = definition.read().name.clone();
            (id, name.unwrap_or_else(|| "null".into()))
        }))
    }
    fn animation_ticks(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn in_zone(&mut self, entity: &P, name: &str) -> Result<bool> {
        let monitor = self.live.monitor(&entity.0);
        monitor.is_in_zone(Some(name)).map_err(bind)
    }
    fn move_step(&mut self, entity: &P) -> Result<()> {
        let [x, y, z] = sp::Host::location(self, entity)?.ok_or(Error::Null)?;
        self.live
            .entity_move_step(entity.node(), crate::world::doors::Location::new(x, y, z))
            .map_err(bind)
    }
    fn face_location(&mut self, entity: &P, location: Loc) -> Result<()> {
        let [x, y, z] = location;
        let at = Some(crate::world::doors::Location::new(x, y, z));
        if self.live.inner.is_npc_node(entity.node()) {
            self.live
                .npc_face_location(entity.node(), at)
                .map_err(bind)?;
            return Ok(());
        }
        self.live
            .inner
            .canonical(entity)
            .player
            .masks()
            .face_location(at)
            .map(|_| ())
            .map_err(bind)
    }
    fn ground_item_kept(&mut self, item: Item, location: Loc, player: &P) -> Result<usize> {
        // GroundItemManager.create(item, location, player): new
        // GroundItem(item, location, 200, player).
        let input = self.live.item_handle(&item);
        let [x, y, z] = location;
        let at = crate::world::doors::Location::new(x, y, z);
        let owner = player.0.clone();
        let ground = super::super::ground_items::World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            let ground =
                crate::world::ground_item::construct(w, &input, Some(at), 200, Some(owner))?;
            crate::world::ground_manager::create(w, &manager, Some(ground))
        })
        .map_err(bind)?;
        self.live.drain_all();
        // Tokens whose ground item is gone (picked up, expired, or its
        // pulse stopped before it ran) are forgotten here, so none is kept
        // past its item.
        let kept = std::mem::take(&mut self.live.inner.familiars.kept_grounds);
        let kept = super::super::ground_items::World::with(self.live, |w| {
            let mut alive = std::collections::BTreeMap::new();
            for (token, handle) in kept {
                if crate::world::ground_item::is_active(w, &handle)? {
                    alive.insert(token, handle);
                }
            }
            Ok::<_, crate::world::ground_item::Error>(alive)
        })
        .map_err(bind)?;
        self.live.inner.familiars.kept_grounds = kept;
        let world = &mut self.live.inner.familiars;
        let token = world.next_kept_ground;
        world.next_kept_ground = token.wrapping_add(1);
        world.kept_grounds.insert(token, ground);
        Ok(token)
    }
    fn ground_active(&mut self, ground: usize) -> Result<bool> {
        // A forgotten token's item is no longer active.
        let Some(ground) = self.live.inner.familiars.kept_grounds.get(&ground).cloned() else {
            return Ok(false);
        };
        super::super::ground_items::World::with(self.live, |w| {
            crate::world::ground_item::is_active(w, &ground)
        })
        .map_err(bind)
    }
    fn ground_destroy(&mut self, ground: usize) -> Result<()> {
        let ground = self
            .live
            .inner
            .familiars
            .kept_grounds
            .remove(&ground)
            .ok_or(Error::Null)?;
        super::super::ground_items::World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            crate::world::ground_manager::destroy(w, &manager, Some(ground))
        })
        .map_err(bind)?;
        self.live.drain_all();
        Ok(())
    }
    fn add_fire(&mut self, player: &P, fire: i32, location: Loc, life: i32) -> Result<()> {
        let [x, y, z] = location;
        self.live
            .firemaking_add_fire(
                player.0.clone(),
                fire,
                crate::world::doors::Location::new(x, y, z),
                life,
            )
            .map(|_| ())
            .map_err(bind)
    }
    fn finish_diary(&mut self, player: &P, kind: i32, level: i32, task: i32) -> Result<()> {
        let finished = super::super::subclasses::with_diaries(self.live, player, |h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(kind as usize),
                level,
                task,
            )
        });
        self.live.inner.drain(player);
        finished.map_err(bind)
    }
    fn is_attacking(&mut self, entity: &P) -> Result<bool> {
        cp::pulse::is_attacking(self.live, entity).map_err(bind)
    }
    fn in_combat(&mut self, entity: &P) -> Result<bool> {
        // Entity.inCombat: the "combat-time" attribute against the clock
        // (the owner, a player).
        if self.live.ckind(entity) != Kind::Player {
            return Err(Error::Binding(
                "Entity.inCombat of an NPC (only the owner's is read)".into(),
            ));
        }
        crate::world::repository::Host::in_combat(self.live, entity).map_err(bind)
    }
    fn next_attack_tick(&mut self, entity: &P) -> Result<i32> {
        Ok(cp::Host::combat_pulse(self.live, entity).next_attack)
    }
    fn magic_can_swing(&mut self, entity: &P, victim: Option<&P>) -> Result<cs::InteractionType> {
        let magic = super::super::combat::style_handler(CombatStyle::Magic);
        cp::handler::can_swing(self.live, &magic, entity, Self::target(victim)?).map_err(bind)
    }
    fn super_can_swing(&mut self, entity: &P, victim: &P) -> Result<cs::InteractionType> {
        let r = self.handler.ok_or(Error::Null)?;
        cp::handler::base_can_swing(self.live, &r, entity, victim).map_err(bind)
    }
    fn super_swing(
        &mut self,
        entity: &P,
        victim: Option<&P>,
        state: &mut BattleState<Live>,
    ) -> Result<i32> {
        let r = self.handler.ok_or(Error::Null)?;
        if self.live.content.familiar_handlers.titans.contains_key(&r) {
            return crate::world::dragonfire::multi::swing(
                self.live,
                &r,
                Some(entity),
                victim,
                state,
            )
            .map_err(bind);
        }
        // MeleeSwingHandler.swing on the instance's own fields.
        let mut instance = cp::Host::handler(self.live, &r).clone();
        let delay = instance.swing(self.live, Some(entity), victim, state);
        *cp::Host::handler(self.live, &r) = instance;
        delay.map_err(bind)
    }
    fn handler_accurate_impact(&mut self, entity: &P, victim: &P) -> Result<bool> {
        // isAccurateImpact(entity, victim): the instance's own type.
        let r = self.handler.ok_or(Error::Null)?;
        let typed = cp::Host::handler(self.live, &r).style;
        cp::handler::is_accurate_impact(self.live, &r, Some(entity), Some(victim), typed, 1.0, 1.0)
            .map_err(bind)
    }
    fn handler_calculate_hit(&mut self, entity: &P, victim: &P) -> Result<i32> {
        let r = self.handler.ok_or(Error::Null)?;
        cp::handler::calculate_hit(self.live, &r, Some(entity), Some(victim), 1.0).map_err(bind)
    }
    fn handler_current_style(&mut self) -> Result<Option<Style>> {
        let r = self.handler.ok_or(Error::Null)?;
        let attack = match self.live.content.dragons.subclasses.get(&r) {
            Some(crate::world::dragonfire::Subclass::Multi(m)) => {
                m.attacks.get(m.current).cloned().ok_or(Error::Index)?
            }
            _ => return Err(Error::Binding("not a MultiSwingHandler".into())),
        };
        // SwitchAttack.getStyle(): its handler's type.
        let typed = crate::world::dragonfire::attack_style(self.live, &attack).map_err(bind)?;
        Ok(typed.map(|s| match s {
            CombatStyle::Melee => Style::Melee,
            CombatStyle::Range => Style::Range,
            CombatStyle::Magic => Style::Magic,
        }))
    }
    fn set_maximum_hit(&mut self, state: &mut BattleState<Live>, max: i32) -> Result<()> {
        state.maximum_hit = max;
        Ok(())
    }
    fn set_style(&mut self, state: &mut BattleState<Live>, s: Option<Style>) -> Result<()> {
        state.style = s.map(style);
        Ok(())
    }
    fn set_targets(
        &mut self,
        state: &mut BattleState<Live>,
        extra: Vec<BattleState<Live>>,
    ) -> Result<()> {
        let mut targets = vec![Some(cs::Target::This)];
        targets.extend(
            extra
                .into_iter()
                .map(|s| Some(cs::Target::State(Box::new(s)))),
        );
        state.targets = Some(targets);
        Ok(())
    }
    fn scenery_name(&mut self, scenery: &P) -> Result<String> {
        // Scenery.getName(): the definition's name.
        let id = self.scenery_id(scenery)?;
        let def = self.live.walk.scene.definitions.for_id(id);
        let name = def.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn walk_from(&mut self, entity: &P, _start: Loc, destination: Loc) -> Result<()> {
        // Pathfinder.find(getLocation(), destination).walk(this): the
        // start is the entity's own location (SMART, near).
        sp::Host::walk_to(self, entity, destination)
    }
    fn clear_pulses(&mut self, entity: &P) -> Result<()> {
        fm::Host::pulse_clear(self.live, entity).map_err(framework)
    }
    fn inventory_add_or_drop(&mut self, player: &P, item: Item) -> Result<bool> {
        // Container.add(item, player): add(item, true, -1), else
        // GroundItemManager.create(item, player) at the player's location.
        let store = fm::Host::inventory(self.live, player).map_err(framework)?;
        if fm::Host::add(self.live, &store, &item, None).map_err(framework)? {
            return Ok(true);
        }
        let at = self.live.cloc(player).ok_or(Error::Null)?.coordinates();
        fm::Host::ground_item(self.live, &item, Some(at), 200, player).map_err(framework)?;
        Ok(false)
    }
    fn farming_patch(&mut self, scenery: &P) -> Result<bool> {
        let owner = sp::Host::owner(self)?;
        let id = self.scenery_id(scenery)?;
        Self::farming(self.live.familiar_patch(&owner, id)).map(|fp| fp.is_some())
    }
    fn regrow_patch(&mut self, owner: &P, scenery: &P) -> Result<()> {
        let id = self.scenery_id(scenery)?;
        let fp = Self::farming(self.live.familiar_patch(owner, id))?.ok_or(Error::Null)?;
        Self::farming(self.live.familiar_regrow(owner, fp))
    }
    fn compost_bin(&mut self, owner: &P, scenery: &P) -> Result<Option<sp::scenery::Bin>> {
        let id = self.scenery_id(scenery)?;
        let bin = Self::farming(self.live.familiar_bin(owner, id))?;
        Ok(bin.map(|(finished, full, closed)| sp::scenery::Bin {
            finished,
            full,
            closed,
        }))
    }
    fn compost_bin_fill(&mut self, owner: &P, scenery: &P, item: Item) -> Result<()> {
        let id = self.scenery_id(scenery)?;
        Self::farming(self.live.familiar_bin_fill(owner, id, item.id, item.amount))
    }
    fn submit(&mut self, delay: i32, pulse: SpecialPulse<P>) -> Result<()> {
        let checks = match &pulse {
            // Pulse(ticks, player, familiar).
            SpecialPulse::Firemake {
                player, familiar, ..
            } => vec![Some(player.node()), Some(familiar.node())],
            // Pulse(1, player, familiar).
            SpecialPulse::Burrow {
                player, familiar, ..
            } => vec![Some(player.node()), Some(familiar.node())],
            SpecialPulse::Howl { wolf, npc } => vec![Some(wolf.node()), Some(npc.node())],
            SpecialPulse::Slime { snail, target, .. } => {
                vec![Some(snail.node()), Some(target.node())]
            }
            SpecialPulse::Stun { .. } => Vec::new(),
            // Pulse(3, owner, this).
            SpecialPulse::Ibis { owner } => {
                vec![Some(owner.node()), Some(self.familiar()?.npc().node())]
            }
            // Pulse(1, familiar.getOwner(), familiar, target).
            SpecialPulse::Gaze {
                familiar, target, ..
            } => vec![
                Some(sp::Host::owner(self)?.node()),
                Some(familiar.node()),
                target.as_ref().map(|t| t.node()),
            ],
            // Pulse(3, owner, this).
            SpecialPulse::Chinchompa { familiar, .. } => {
                vec![Some(sp::Host::owner(self)?.node()), Some(familiar.node())]
            }
            // Pulse(ticks, this, target).
            SpecialPulse::Dreadfowl {
                familiar, target, ..
            } => vec![Some(familiar.node()), Some(target.node())],
            // Pulse(1, owner).
            SpecialPulse::CallToArms { owner, .. } => vec![Some(owner.node())],
            // Pulse(5, owner).
            SpecialPulse::Macaw { owner, .. } => vec![Some(owner.node())],
            // Pulse(4, this).
            SpecialPulse::FruitBat { familiar, .. } => vec![Some(familiar.node())],
            // Pulse(ticks, owner, this) and Pulse(1, owner, BeaverNPC.this).
            SpecialPulse::Beaver {
                familiar, owner, ..
            }
            | SpecialPulse::Multichop {
                familiar, owner, ..
            } => {
                vec![Some(owner.node()), Some(familiar.node())]
            }
        };
        self.live
            .submit_combat(
                delay,
                checks,
                "content.global.skill.summoning.familiar$specialMove$1",
                Submitted::Familiar(FamiliarPulse::Special(pulse)),
            )
            .map_err(bind)
    }
}

/// A submitted familiar pulse's body.
pub fn run(live: &mut Live, pulse: &FamiliarPulse) -> std::result::Result<bool, String> {
    match pulse {
        FamiliarPulse::Special(pulse) => {
            // A pulse that calls the familiar's own members (the gaze's
            // sendFamiliarHit) runs on its familiar object.
            let familiar = match pulse {
                SpecialPulse::Gaze { familiar, .. }
                | SpecialPulse::Chinchompa { familiar, .. }
                | SpecialPulse::Burrow { familiar, .. }
                | SpecialPulse::Multichop { familiar, .. } => live.familiar_of_npc(familiar.node()),
                _ => None,
            };
            let mut host = SpecialHost {
                live,
                familiar,
                removed: None,
                handler: None,
            };
            let result = sp::pulse(&mut host, pulse).map_err(|e| format!("{e:?}"));
            // A finished firemake pulse releases its log's token (it is
            // still kept when the log was picked up before the fire).
            if let (SpecialPulse::Firemake { ground, .. }, false) =
                (pulse, matches!(result, Ok(false)))
            {
                live.inner.familiars.kept_grounds.remove(ground);
            }
            result
        }
        FamiliarPulse::Hit(hit) => hit.pulse(live).map_err(|e| format!("{e:?}")),
        FamiliarPulse::Animate { entity, animation } => {
            cp::Host::animate(live, entity, Some(animation))
                .map(|_| true)
                .map_err(|e| format!("{e:?}"))
        }
    }
}
