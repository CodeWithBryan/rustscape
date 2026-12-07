//! `TrapCreatePulse` and `TrapDismantlePulse` (`SkillPulse` over
//! `Pulse(1, player, node)`) and `TrapSetting.getCatchPulse`'s `Pulse(1)`,
//! each with `Pulse.update`: a body that throws is printed and stops the
//! pulse.
use super::{
    Error, HUNTER, Host, Loc, Placement, Result, SettingClass, Target, Trap, Who, clear, data,
    exceeds_trap_limit, fail_id, final_id, get_instance, has_items, instance, is_owner,
    limit_message, register, set_object, transform_id, with_wrapper, wrapper,
};
use rs09_game_core::java_lower::lowercase_root;

/// `Pulse`'s fields.
#[derive(Clone, Debug)]
pub struct Base {
    pub running: bool,
    pub ticks_passed: i32,
    pub delay: i32,
}
impl Base {
    pub fn new(delay: i32) -> Self {
        Self {
            running: true,
            ticks_passed: 0,
            delay,
        }
    }
}

/// What a thrown exception does inside `Pulse.update`: stop and drop.
fn thrown(e: &Error) -> bool {
    !matches!(e, Error::Binding(_))
}

#[derive(Clone, Debug)]
pub enum Kind<S, G> {
    Create {
        trap: Trap,
        node: Target<S, G>,
        start: Loc,
        ground: Option<G>,
    },
    Dismantle {
        trap: Trap,
        object: S,
        wrapper: Option<u64>,
    },
}

/// A `TrapCreatePulse` or `TrapDismantlePulse`.
#[derive(Clone, Debug)]
pub struct SkillPulse<S, G> {
    pub base: Base,
    pub ticks: i32,
    /// The constructor's `HunterManager.getInstance(player)`.
    pub instance: Option<usize>,
    pub kind: Kind<S, G>,
}

fn node_name<H: Host>(h: &mut H, node: &Target<H::Scenery, H::Ground>) -> Result<String> {
    let name = match node {
        Target::Item(id) | Target::Ground(_, id, _) => h.item_name(*id)?,
        Target::Scenery(s) => {
            let id = h.placement(s)?.id;
            h.scenery_name(id)?
        }
    };
    Ok(lowercase_root(&name))
}

impl<S: Clone, G: Clone> SkillPulse<S, G> {
    /// `new TrapCreatePulse(player, node, trap)`.
    pub fn create<H: Host<Scenery = S, Ground = G>>(
        h: &mut H,
        p: &H::Player,
        trap: Trap,
        node: Target<S, G>,
    ) -> Result<Self> {
        let start = match &node {
            Target::Ground(_, _, at) => *at,
            _ => h.player_location(p)?,
        };
        let instance = get_instance(h, p)?;
        let mut pulse = Self {
            base: Base {
                running: false,
                ..Base::new(1)
            },
            ticks: 0,
            instance,
            kind: Kind::Create {
                trap,
                node,
                start,
                ground: None,
            },
        };
        if pulse.check(h, p)? {
            let me = Who::Player(p.clone());
            match trap {
                Trap::BirdSnare => h.audio(p, 2646, 40, None, 8)?,
                Trap::BoxTrap => h.audio(p, 2636, 20, None, 8)?,
                Trap::NetTrap => {
                    h.lock(&me, 3)?;
                    h.audio(p, 2644, 0, None, 8)?;
                }
                Trap::RabbitSnare => h.audio(p, 2647, 0, None, 8)?,
                Trap::DeadFall => {
                    h.lock(&me, 6)?;
                    h.audio(p, 2645, 130, None, 8)?;
                }
                Trap::ImpBox => {}
            }
        }
        Ok(pulse)
    }

    /// `new TrapDismantlePulse(player, object, wrapper)`.
    pub fn dismantle<H: Host<Scenery = S, Ground = G>>(
        h: &mut H,
        p: &H::Player,
        object: S,
        w: Option<u64>,
    ) -> Result<Self> {
        let trap = wrapper(h, w.ok_or(Error::Null)?)?.kind;
        let instance = get_instance(h, p)?;
        let mut pulse = Self {
            base: Base {
                running: false,
                ..Base::new(1)
            },
            ticks: 0,
            instance,
            kind: Kind::Dismantle {
                trap,
                object,
                wrapper: w,
            },
        };
        if pulse.check(h, p)? {
            let me = Who::Player(p.clone());
            let (lock, delay) = match trap {
                Trap::BirdSnare => (5, 50),
                Trap::BoxTrap => (4, 50),
                Trap::NetTrap => (5, 20),
                Trap::RabbitSnare | Trap::DeadFall => (4, 80),
                Trap::ImpBox => (0, -1),
            };
            if delay >= 0 {
                h.lock(&me, lock)?;
                h.audio(p, 2632, delay, None, 8)?;
            }
        }
        Ok(pulse)
    }

    /// `checkRequirements()`.
    pub fn check<H: Host<Scenery = S, Ground = G>>(
        &mut self,
        h: &mut H,
        p: &H::Player,
    ) -> Result<bool> {
        match &self.kind {
            Kind::Create {
                trap, node, start, ..
            } => {
                let (trap, start) = (*trap, *start);
                let s = trap.setting();
                if h.static_level(&Who::Player(p.clone()), HUNTER)? < s.level {
                    let name = node_name(h, node)?;
                    h.message(
                        p,
                        &format!(
                            "You need a Hunter level of at least {} in order to setup a {name}.",
                            s.level
                        ),
                    )?;
                    return Ok(false);
                }
                let m = self.instance.ok_or(Error::Null)?;
                if exceeds_trap_limit(h, p, m, trap)? {
                    let text = limit_message(h, p, trap)?;
                    h.message(p, &text)?;
                    return Ok(false);
                }
                let at = h.player_location(p)?;
                if h.object_at(at)?.is_some() {
                    h.message(p, "You can't lay a trap here.")?;
                    return Ok(false);
                }
                if h.player_location(p)? != start {
                    return Ok(false);
                }
                if s.object_trap && !has_items(h, p, trap)? {
                    return Ok(false);
                }
                Ok(true)
            }
            Kind::Dismantle {
                object, wrapper: w, ..
            } => {
                let object = object.clone();
                let owner = match w {
                    None => false,
                    Some(_) => {
                        self.instance.ok_or(Error::Null)?;
                        is_owner(h, p, &object)?
                    }
                };
                if !owner {
                    h.message(p, "This isn't your trap!")?;
                    return Ok(false);
                }
                let w = wrapper(h, w.ok_or(Error::Null)?)?;
                let count = w.items.len() as i32 + if w.kind.setting().object_trap { 0 } else { 1 };
                let difference = count.wrapping_sub(h.free_slots(p)?);
                if h.free_slots(p)? < count {
                    h.message(
                        p,
                        &format!(
                            "You don't have enough inventory space. You need {difference} more free slot{}.",
                            if difference > 1 { "s" } else { "" }
                        ),
                    )?;
                    return Ok(false);
                }
                Ok(true)
            }
        }
    }

    /// `SkillPulse.start()`.
    pub fn start<H: Host<Scenery = S, Ground = G>>(
        &mut self,
        h: &mut H,
        p: &H::Player,
    ) -> Result<()> {
        if !self.check(h, p)? {
            return Ok(());
        }
        self.base.running = true;
        let me = Who::Player(p.clone());
        match &mut self.kind {
            Kind::Create {
                trap, node, ground, ..
            } => {
                // setUp().
                h.lock(&me, 1)?;
                h.walk_reset(&me)?;
                if !trap.setting().object_trap {
                    match node {
                        Target::Ground(g, ..) => *ground = Some(g.clone()),
                        Target::Item(id) => {
                            let id = *id;
                            if h.remove_item(p, id, 1)? {
                                let at = h.player_location(p)?;
                                let g = h.new_ground(p, id, 1, at)?;
                                h.create_ground(&g)?;
                                *ground = Some(g);
                            }
                        }
                        Target::Scenery(_) => {
                            return Err(Error::Binding(
                                "a ClassCastException: a scenery as an item trap's node".into(),
                            ));
                        }
                    }
                }
                h.message(p, "You begin setting up the trap.")
            }
            Kind::Dismantle {
                wrapper: w, trap, ..
            } => {
                let w = w.ok_or(Error::Null)?;
                let duration = h.animation_duration(trap.setting().dismantle_animation)?;
                let ticks = wrapper(h, w)?.ticks.wrapping_add(duration).wrapping_add(1);
                let now = h.ticks()?;
                with_wrapper(h, w, |w| {
                    w.ticks = ticks;
                    w.busy_ticks = now.wrapping_add(ticks);
                })
            }
        }
    }

    /// `SkillPulse.stop()`: the animation reset, then the base flag.
    pub fn stop<H: Host<Scenery = S, Ground = G>>(
        &mut self,
        h: &mut H,
        p: &H::Player,
    ) -> Result<()> {
        h.reset_animation(p)?;
        self.base.running = false;
        Ok(())
    }

    /// `Pulse.update()`: whether the pulse is done.
    pub fn update<H: Host<Scenery = S, Ground = G>>(
        &mut self,
        h: &mut H,
        p: &H::Player,
    ) -> Result<bool> {
        let node = match &self.kind {
            Kind::Create {
                node: Target::Scenery(s),
                ..
            } => Some(s.clone()),
            Kind::Dismantle { object, .. } => Some(object.clone()),
            _ => None,
        };
        if let Some(node) = node
            && !h.scenery_active(&node)?
        {
            self.stop(h, p)?;
            return Ok(true);
        }
        if !self.base.running {
            return Ok(true);
        }
        self.base.ticks_passed += 1;
        if self.base.ticks_passed < self.base.delay {
            return Ok(false);
        }
        self.base.ticks_passed = 0;
        match self.pulse(h, p) {
            Ok(true) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Ok(false) => Ok(!self.base.running),
            Err(e) if thrown(&e) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    /// `SkillPulse.pulse()`.
    fn pulse<H: Host<Scenery = S, Ground = G>>(
        &mut self,
        h: &mut H,
        p: &H::Player,
    ) -> Result<bool> {
        if !self.check(h, p)? {
            return Ok(true);
        }
        let (animation, divisor_extra) = match &self.kind {
            Kind::Create { trap, .. } => (trap.setting().setup_animation, 0),
            Kind::Dismantle { trap, .. } => (trap.setting().dismantle_animation, 1),
        };
        if self.ticks < 1 {
            h.force_animation(p, animation)?;
        }
        self.ticks += 1;
        let divisor = h.animation_duration(animation)?.wrapping_add(divisor_extra);
        if divisor == 0 {
            return Err(Error::Arithmetic);
        }
        if self.ticks % divisor != 0 {
            return Ok(false);
        }
        let me = Who::Player(p.clone());
        match &self.kind {
            Kind::Create {
                trap, node, ground, ..
            } => {
                let (trap, node, ground) = (*trap, node.clone(), ground.clone());
                let s = trap.setting();
                // buildObject(player, node).
                let object = match s.class {
                    SettingClass::Net | SettingClass::Deadfall => {
                        let Target::Scenery(n) = &node else {
                            return Err(Error::Binding(
                                "an object trap's node is not a scenery".into(),
                            ));
                        };
                        let at = h.placement(n)?;
                        let id = if s.class == SettingClass::Net {
                            data::net_for_id(at.id).ok_or(Error::Null)?.bent
                        } else {
                            let index = s
                                .node_ids
                                .iter()
                                .position(|i| *i == at.id)
                                .ok_or(Error::Index)?;
                            s.object_ids[index]
                        };
                        h.new_scenery(Placement { id, ..at })?
                    }
                    _ => {
                        let at = h.player_location(p)?;
                        h.new_scenery(Placement {
                            id: s.object_ids[0],
                            location: at,
                            kind: 10,
                            rotation: 0,
                        })?
                    }
                };
                if matches!(node, Target::Ground(..)) || ground.is_some() {
                    h.destroy_ground(ground.as_ref())?;
                }
                if !s.object_trap {
                    h.move_step(&me)?;
                } else if let Target::Scenery(n) = &node {
                    h.remove_scenery(n)?;
                }
                let object = h.add_scenery(&object)?;
                let m = self.instance.ok_or(Error::Null)?;
                register(h, p, m, trap, &node, object)?;
                Ok(true)
            }
            Kind::Dismantle { wrapper: w, .. } => {
                let id = w.ok_or(Error::Null)?;
                if clear(h, id, 1)? {
                    let m = self.instance.ok_or(Error::Null)?;
                    h.hunting().managers[m].traps.retain(|t| *t != id);
                    let w = wrapper(h, id)?;
                    if let Some(node) = w.reward {
                        h.add_experience(p, HUNTER, w.kind.nodes()[node].experience)?;
                    }
                    h.message(p, "You dismantle the trap.")?;
                }
                Ok(true)
            }
        }
    }
}

/// The catch pulse of `TrapSetting.getCatchPulse`.
#[derive(Clone, Debug)]
pub struct CatchPulse<P, N> {
    pub wrapper: u64,
    pub player: P,
    pub node: usize,
    pub npc: N,
    pub success: bool,
    pub counter: i32,
    pub base: Base,
}

impl<P: Clone + PartialEq + std::fmt::Debug, N: Clone + PartialEq + std::fmt::Debug>
    CatchPulse<P, N>
{
    /// `Pulse.update()`.
    pub fn update<H: Host<Player = P, Npc = N>>(&mut self, h: &mut H) -> Result<bool> {
        if !self.base.running {
            return Ok(true);
        }
        self.base.ticks_passed += 1;
        if self.base.ticks_passed < self.base.delay {
            return Ok(false);
        }
        self.base.ticks_passed = 0;
        match self.pulse(h) {
            Ok(true) => {
                self.base.running = false;
                Ok(true)
            }
            Ok(false) => Ok(!self.base.running),
            Err(e) if thrown(&e) => {
                self.base.running = false;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    /// `handleCatch(counter, ...)` of the setting.
    fn handle_catch<H: Host<Player = P, Npc = N>>(
        &self,
        h: &mut H,
        class: SettingClass,
    ) -> Result<()> {
        let npc = Who::Npc(self.npc.clone());
        match (class, self.counter) {
            (SettingClass::MagicBox, 2) if self.success => {
                let at = h.npc_location(&self.npc)?;
                h.positioned_graphic(&self.player, 932, at)
            }
            (SettingClass::MagicBox, 3) => h.move_step(&npc),
            (SettingClass::Net, 2) => {
                let secondary = wrapper(h, self.wrapper)?.secondary;
                match secondary {
                    Some(s) => h.remove_scenery(&s).map(|_| ()),
                    None => Ok(()),
                }
            }
            (SettingClass::Net, 3) => {
                h.move_step(&npc)?;
                let failed = wrapper(h, self.wrapper)?.net.ok_or(Error::Null)?.failed;
                set_object(h, self.wrapper, failed)
            }
            _ => Ok(()),
        }
    }

    fn pulse<H: Host<Player = P, Npc = N>>(&mut self, h: &mut H) -> Result<bool> {
        self.counter += 1;
        let kind = wrapper(h, self.wrapper)?.kind;
        let class = kind.setting().class;
        let npc = Who::Npc(self.npc.clone());
        match self.counter {
            2 => {
                self.handle_catch(h, class)?;
                if self.success {
                    let id = transform_id(h, self.wrapper, self.node)?;
                    let now = h.ticks()?;
                    h.npc_set_hunter(&self.npc, now.wrapping_add(6))?;
                    h.npc_finalize_death(&self.npc, &self.player)?;
                    if id != -1 {
                        let id = transform_id(h, self.wrapper, self.node)?;
                        set_object(h, self.wrapper, id)?;
                    }
                    let spawn = h.npc_spawn(&self.npc)?;
                    h.npc_teleport_location(&self.npc, spawn)?;
                    return Ok(false);
                }
                h.move_step(&npc)?;
                let id = fail_id(h, self.wrapper)?;
                set_object(h, self.wrapper, id)?;
                Ok(false)
            }
            3 => {
                self.handle_catch(h, class)?;
                if self.success {
                    let now = h.ticks()?;
                    let node = self.node;
                    with_wrapper(h, self.wrapper, |w| {
                        w.ticks = now.wrapping_add(100);
                        w.reward = Some(node);
                        w.items.extend_from_slice(kind.nodes()[node].rewards);
                    })?;
                    let id = final_id(h, self.wrapper, self.node)?;
                    set_object(h, self.wrapper, id)?;
                    let object = wrapper(h, self.wrapper)?.object;
                    let at = Some(h.placement(&object)?.location);
                    let p = &self.player;
                    match kind {
                        Trap::BirdSnare => {
                            h.audio(p, 2637, 0, at, 10)?;
                            h.audio(p, 2625, 20, at, 10)?;
                        }
                        Trap::BoxTrap => h.audio(p, 2627, 0, at, 10)?,
                        Trap::NetTrap => {
                            h.audio(p, 2652, 0, at, 10)?;
                            h.audio(p, 739, 20, at, 10)?;
                        }
                        Trap::DeadFall => h.audio(p, 2631, 0, at, 10)?,
                        _ => {}
                    }
                    return Ok(true);
                }
                h.move_step(&npc)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// `instance()` re-exported for the live binding's dismantle check.
pub fn manager_of<H: Host>(h: &mut H, p: &H::Player) -> Result<usize> {
    instance(h, p)
}
