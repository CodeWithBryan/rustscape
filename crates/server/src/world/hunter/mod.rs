//! The Hunter skill's trap framework (`content.global.skill.hunter`):
//! `Traps`, `TrapSetting` with `MagicBoxSetting`, `DeadfallSetting` and
//! `NetTrapSetting`, `TrapNode` with `BoxTrapNode` and `NetTrapNode`,
//! `TrapWrapper`, `TrapHook`, `HunterManager`, `HunterGear`,
//! `TrapCreatePulse`, `TrapDismantlePulse` (with `SkillPulse` and
//! `Pulse.update`), the trap catch pulse and `HunterNPC`'s overrides.
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter), replayed by
//! `tests/hunter.rs` over these functions with the oracle's declared state.
//! Every outside call is a [`Host`] method; the library's own state (the
//! managers, the wrappers and each trap type's hook list, which the
//! original keeps in the enum constants) is [`Hunting`].
pub mod bnet;
pub mod data;
pub mod falconry;
pub mod imp_box;
pub mod implings;
pub mod pitfall;
pub mod pulses;
pub mod puro;
pub mod tracking;

pub use data::{NetTrap, NodeClass, SettingClass, Trap};
use rs09_game_core::java_lower::lowercase_root;

pub const MANAGER_CLASS: &str = "content.global.skill.hunter.HunterManager";
pub const PLUGIN_CLASS: &str = "content.global.skill.hunter.HunterPlugin";
pub const CREATE_PULSE_CLASS: &str = "content.global.skill.hunter.TrapCreatePulse";
pub const DISMANTLE_PULSE_CLASS: &str = "content.global.skill.hunter.TrapDismantlePulse";
pub const CATCH_PULSE_CLASS: &str = "content.global.skill.hunter.TrapSetting$1";
/// `Skills.HUNTER` and `Skills.SUMMONING`.
pub const HUNTER: i32 = 21;
pub const SUMMONING: i32 = 23;
pub const MANAGER_ATTRIBUTE: &str = "hunter-manager";
pub const TRAP_UID: &str = "trap-uid";
pub const KEBBIT_DIR: &str = "kebbit-dir";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// `NullPointerException`.
    Null,
    /// `IndexOutOfBoundsException`.
    Index,
    /// `ArithmeticException` (a zero animation duration).
    Arithmetic,
    /// `ClassCastException`.
    Cast,
    /// `NoSuchElementException` (Kotlin's `random()` of an empty list).
    NoSuchElement,
    /// A service failed.
    Binding(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/// A tile.
pub type Loc = [i32; 3];

/// `Location.transform(dx, dy, dz)`: the plane wraps as `(z + dz) % 4`.
pub fn transform([x, y, z]: Loc, dx: i32, dy: i32, dz: i32) -> Loc {
    [
        x.wrapping_add(dx),
        y.wrapping_add(dy),
        z.wrapping_add(dz) % 4,
    ]
}
/// `Location.getDistance`.
pub fn distance(a: Loc, b: Loc) -> f64 {
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}
/// `String.hashCode()`.
pub fn java_hash(text: &str) -> i32 {
    text.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// An entity a call is made on.
#[derive(Clone, Debug, PartialEq)]
pub enum Who<P, N> {
    Player(P),
    Npc(N),
}

/// A scenery's placement fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub id: i32,
    pub location: Loc,
    pub kind: i32,
    pub rotation: i32,
}

/// A node `Traps.forNode` and the create pulse are given.
#[derive(Clone, Debug)]
pub enum Target<S, G> {
    /// An inventory item (its id; the amount is one).
    Item(i32),
    /// A ground item, with its id and tile.
    Ground(G, i32, Loc),
    Scenery(S),
}

/// Every call the framework makes outside itself.
pub trait Host {
    type Player: Clone + PartialEq + std::fmt::Debug;
    type Npc: Clone + PartialEq + std::fmt::Debug;
    type Scenery: Clone;
    type Ground: Clone;

    fn hunting(&mut self) -> &mut Hunting<Self::Player, Self::Scenery>;
    fn ticks(&mut self) -> Result<i32>;
    fn dev_mode(&mut self) -> Result<bool>;
    /// `RandomFunction.random(max)` (0 below one, without a draw).
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    fn log_error(&mut self, message: &str) -> Result<()>;

    // The player.
    fn player_name(&mut self, p: &Self::Player) -> Result<String>;
    fn player_location(&mut self, p: &Self::Player) -> Result<Loc>;
    fn static_level(&mut self, who: &Who<Self::Player, Self::Npc>, skill: i32) -> Result<i32>;
    fn add_experience(&mut self, p: &Self::Player, skill: i32, xp: f64) -> Result<()>;
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `player.getAttribute("hunter-manager")`'s read (recorded); the
    /// instance itself is in [`Hunting`].
    fn read_manager_attribute(&mut self, p: &Self::Player) -> Result<()>;
    fn set_manager_attribute(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.hook(Event.getTick(), instance)`.
    fn hook_tick(&mut self, p: &Self::Player) -> Result<()>;
    fn contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn free_slots(&mut self, p: &Self::Player) -> Result<i32>;
    fn remove_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn add_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    fn equipped(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    fn force_animation(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self, p: &Self::Player) -> Result<()>;
    fn visualize(&mut self, p: &Self::Player, animation: i32, graphics: i32) -> Result<()>;
    fn positioned_graphic(&mut self, p: &Self::Player, id: i32, at: Loc) -> Result<()>;
    fn audio(
        &mut self,
        p: &Self::Player,
        id: i32,
        delay: i32,
        at: Option<Loc>,
        radius: i32,
    ) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`.
    fn run_pulse(
        &mut self,
        p: &Self::Player,
        pulse: pulses::SkillPulse<Self::Scenery, Self::Ground>,
    ) -> Result<()>;

    // Entities.
    fn lock(&mut self, who: &Who<Self::Player, Self::Npc>, ticks: i32) -> Result<()>;
    fn walk_reset(&mut self, who: &Who<Self::Player, Self::Npc>) -> Result<()>;
    fn move_step(&mut self, who: &Who<Self::Player, Self::Npc>) -> Result<()>;
    fn face(&mut self, who: &Who<Self::Player, Self::Npc>, at: Loc) -> Result<()>;

    // NPCs.
    fn npc_id(&mut self, n: &Self::Npc) -> Result<i32>;
    fn npc_location(&mut self, n: &Self::Npc) -> Result<Loc>;
    fn npc_invisible(&mut self, n: &Self::Npc) -> Result<bool>;
    fn npc_clear_pulses(&mut self, n: &Self::Npc) -> Result<()>;
    fn npc_finalize_death(&mut self, n: &Self::Npc, killer: &Self::Player) -> Result<()>;
    fn npc_set_hunter(&mut self, n: &Self::Npc, value: i32) -> Result<()>;
    fn npc_hunter(&mut self, n: &Self::Npc) -> Result<i32>;
    fn npc_spawn(&mut self, n: &Self::Npc) -> Result<Loc>;
    fn npc_teleport_location(&mut self, n: &Self::Npc, at: Loc) -> Result<()>;
    /// `NPC.getMovementDestination()` (`super`'s).
    fn npc_base_destination(&mut self, n: &Self::Npc) -> Result<Option<Loc>>;
    /// `NPC.handleDrops(p, killer)` (`super`'s).
    fn npc_base_drops(&mut self, n: &Self::Npc, p: &Self::Player) -> Result<()>;
    fn npc_walk_radius(&mut self, n: &Self::Npc) -> Result<i32>;
    fn pathable_random(&mut self, n: &Self::Npc, radius: i32, center: Loc) -> Result<Loc>;
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()>;
    fn npc_teleport(&mut self, n: &Self::Npc, at: Loc) -> Result<()>;
    /// `world pulser.submit(catch pulse)`.
    fn submit_catch(&mut self, pulse: pulses::CatchPulse<Self::Player, Self::Npc>) -> Result<()>;

    // Definitions.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    fn item_name(&mut self, id: i32) -> Result<String>;
    fn scenery_name(&mut self, id: i32) -> Result<String>;

    // Ground items.
    fn new_ground(
        &mut self,
        p: &Self::Player,
        id: i32,
        amount: i32,
        at: Loc,
    ) -> Result<Self::Ground>;
    fn create_ground(&mut self, g: &Self::Ground) -> Result<()>;
    fn destroy_ground(&mut self, g: Option<&Self::Ground>) -> Result<()>;

    // Scenery.
    fn placement(&mut self, s: &Self::Scenery) -> Result<Placement>;
    fn same(&mut self, a: &Self::Scenery, b: &Self::Scenery) -> bool;
    /// `new Scenery(id, location, type, rotation)`.
    fn new_scenery(&mut self, at: Placement) -> Result<Self::Scenery>;
    fn scenery_active(&mut self, s: &Self::Scenery) -> Result<bool>;
    /// `SceneryBuilder.add(object)`: the constructed object.
    fn add_scenery(&mut self, s: &Self::Scenery) -> Result<Self::Scenery>;
    fn remove_scenery(&mut self, s: &Self::Scenery) -> Result<bool>;
    fn object_at(&mut self, at: Loc) -> Result<Option<Self::Scenery>>;
    fn set_scenery_attribute(&mut self, s: &Self::Scenery, key: &str, value: i32) -> Result<()>;
    fn scenery_attribute(&mut self, s: &Self::Scenery, key: &str, default: i32) -> Result<i32>;
}

/// A `TrapWrapper`.
#[derive(Clone, Debug)]
pub struct Wrapper<P, S> {
    pub id: u64,
    pub items: Vec<(i32, i32)>,
    pub player: P,
    pub kind: Trap,
    pub net: Option<&'static NetTrap>,
    pub original_id: i32,
    pub object: S,
    pub secondary: Option<S>,
    /// The hook (an index into the trap type's hooks by identity: its wrapper).
    pub hooked: bool,
    pub reward: Option<usize>,
    pub smoked: bool,
    pub baited: bool,
    pub failed: bool,
    pub busy_ticks: i32,
    pub ticks: i32,
    /// The manager the wrapper's constructor read (`instance`), for its uid.
    pub uid: i32,
}

/// A `TrapHook`: its wrapper and locations.
#[derive(Clone, Debug)]
pub struct Hook {
    pub wrapper: u64,
    pub locations: Vec<Loc>,
}

/// A `HunterManager`: its player and its traps (wrapper ids, in order).
#[derive(Clone, Debug)]
pub struct Manager<P> {
    pub player: P,
    pub traps: Vec<u64>,
}

/// The framework's state: the managers (with the one each player's
/// attribute holds and the ones its tick hooks hold), the wrappers and the
/// hook list of each trap type.
#[derive(Clone, Debug)]
pub struct Hunting<P, S> {
    pub managers: Vec<Manager<P>>,
    /// `player.getAttribute("hunter-manager")`: the player and its manager.
    pub attribute: Vec<(P, usize)>,
    /// The tick hooks: the player and the manager.
    pub tick_hooks: Vec<(P, usize)>,
    pub wrappers: std::collections::BTreeMap<u64, Wrapper<P, S>>,
    pub hooks: [Vec<Hook>; 6],
    pub next: u64,
    /// Manager slots nothing holds any more (`retire_managers`), which a
    /// login takes before growing `managers`.
    pub free: Vec<usize>,
}
impl<P, S> Default for Hunting<P, S> {
    fn default() -> Self {
        Self {
            managers: Vec::new(),
            attribute: Vec::new(),
            tick_hooks: Vec::new(),
            wrappers: Default::default(),
            hooks: Default::default(),
            next: 0,
            free: Vec::new(),
        }
    }
}
impl<P: PartialEq, S> Hunting<P, S> {
    pub fn manager_of(&self, p: &P) -> Option<usize> {
        self.attribute.iter().find(|(q, _)| q == p).map(|(_, m)| *m)
    }

    /// Frees the manager slots nothing holds any more: the original's
    /// HunterManager is garbage once its player's attribute and tick hook are
    /// gone and no running pulse (`pinned`: the trap pulses' instances)
    /// refers to it. The slot's trap list goes with it; the wrappers a hook
    /// still holds stay (`reclaim`).
    pub fn retire_managers(&mut self, pinned: impl IntoIterator<Item = usize>) {
        let mut held: std::collections::BTreeSet<usize> = pinned.into_iter().collect();
        held.extend(self.attribute.iter().map(|(_, m)| *m));
        held.extend(self.tick_hooks.iter().map(|(_, m)| *m));
        held.extend(self.free.iter().copied());
        for (m, manager) in self.managers.iter_mut().enumerate() {
            if !held.contains(&m) {
                manager.traps = Vec::new();
                self.free.push(m);
            }
        }
    }

    /// Drops the wrappers nothing holds any more: the original's
    /// TrapWrapper is garbage once no manager's trap list, no hook list and
    /// no running pulse (`pinned`: the catch and dismantle pulses' wrappers)
    /// refers to it.
    pub fn reclaim(&mut self, pinned: impl IntoIterator<Item = u64>) {
        let mut held: std::collections::BTreeSet<u64> = pinned.into_iter().collect();
        held.extend(self.managers.iter().flat_map(|m| m.traps.iter().copied()));
        held.extend(self.hooks.iter().flatten().map(|k| k.wrapper));
        self.wrappers.retain(|id, _| held.contains(id));
    }
}

fn wrapper<H: Host>(h: &mut H, id: u64) -> Result<Wrapper<H::Player, H::Scenery>> {
    h.hunting().wrappers.get(&id).cloned().ok_or(Error::Null)
}
fn with_wrapper<H: Host, T>(
    h: &mut H,
    id: u64,
    f: impl FnOnce(&mut Wrapper<H::Player, H::Scenery>) -> T,
) -> Result<T> {
    h.hunting().wrappers.get_mut(&id).map(f).ok_or(Error::Null)
}

/// `HunterManager.getInstance(player)`.
pub fn get_instance<H: Host>(h: &mut H, p: &H::Player) -> Result<Option<usize>> {
    h.read_manager_attribute(p)?;
    Ok(h.hunting().manager_of(p))
}
fn instance<H: Host>(h: &mut H, p: &H::Player) -> Result<usize> {
    get_instance(h, p)?.ok_or(Error::Null)
}

/// `HunterManager.login(player)`.
pub fn login<H: Host>(h: &mut H, p: &H::Player) -> Result<()> {
    let state = h.hunting();
    let manager = Manager {
        player: p.clone(),
        traps: Vec::new(),
    };
    let m = match state.free.pop() {
        Some(m) => {
            state.managers[m] = manager;
            m
        }
        None => {
            state.managers.push(manager);
            state.managers.len() - 1
        }
    };
    h.hook_tick(p)?;
    h.hunting().tick_hooks.push((p.clone(), m));
    h.set_manager_attribute(p)?;
    let state = h.hunting();
    state.attribute.retain(|(q, _)| q != p);
    state.attribute.push((p.clone(), m));
    Ok(())
}

/// `HunterManager.logout(player)`.
pub fn logout<H: Host>(h: &mut H, p: &H::Player) -> Result<()> {
    let Some(m) = get_instance(h, p)? else {
        return Ok(());
    };
    let traps = h.hunting().managers[m].traps.clone();
    for id in traps {
        if clear(h, id, 0)? {
            h.hunting().managers[m].traps.retain(|t| *t != id);
        }
    }
    Ok(())
}

/// `HunterManager.process(entity, TickEvent)`: the manager a tick hook holds.
pub fn process<H: Host>(h: &mut H, m: usize) -> Result<()> {
    let traps = h.hunting().managers[m].traps.clone();
    for id in traps {
        if cycle(h, id)? {
            h.hunting().managers[m].traps.retain(|t| *t != id);
        }
    }
    Ok(())
}

/// `getUid()`: the player's name's hash.
fn uid<H: Host>(h: &mut H, p: &H::Player) -> Result<i32> {
    Ok(java_hash(&h.player_name(p)?))
}

/// `isOwner(object)`.
pub fn is_owner<H: Host>(h: &mut H, p: &H::Player, object: &H::Scenery) -> Result<bool> {
    let held = h.scenery_attribute(object, TRAP_UID, 0)?;
    Ok(held == uid(h, p)?)
}

/// `getWrapper(object)` of a manager.
pub fn get_wrapper<H: Host>(h: &mut H, m: usize, object: &H::Scenery) -> Result<Option<u64>> {
    let traps = h.hunting().managers[m].traps.clone();
    for id in traps {
        let w = wrapper(h, id)?;
        if h.same(&w.object, object) || w.secondary.as_ref().is_some_and(|s| h.same(s, object)) {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// `getMaximumTraps()`.
pub fn maximum_traps<H: Host>(h: &mut H, p: &H::Player) -> Result<i32> {
    let level = h.static_level(&Who::Player(p.clone()), HUNTER)?;
    Ok(match level {
        l if l >= 80 => 5,
        l if l >= 60 => 4,
        l if l >= 40 => 3,
        l if l >= 20 => 2,
        _ => 1,
    })
}

/// `exceedsTrapLimit(trap)`.
fn exceeds_trap_limit<H: Host>(h: &mut H, p: &H::Player, m: usize, trap: Trap) -> Result<bool> {
    if trap.setting().class == SettingClass::Deadfall {
        // DeadfallSetting.exceedsLimit: getInstance(player).getTrapAmount() > 0.
        let m = instance(h, p)?;
        if !h.hunting().managers[m].traps.is_empty() {
            return Ok(true);
        }
    }
    let size = h.hunting().managers[m].traps.len() as i32;
    Ok(size + 1 > maximum_traps(h, p)?)
}

/// `getLimitMessage(player)`.
fn limit_message<H: Host>(h: &mut H, p: &H::Player, trap: Trap) -> Result<String> {
    if trap.setting().class == SettingClass::Deadfall {
        return Ok("You can only have one deadfall trap at a time.".into());
    }
    instance(h, p)?;
    let max = maximum_traps(h, p)?;
    let single = maximum_traps(h, p)? == 1;
    Ok(format!(
        "You don't have a high enough Hunter level to set up more than {max} trap{}",
        if single { "." } else { "s." }
    ))
}

/// `TrapSetting.getName()`.
fn setting_name<H: Host>(h: &mut H, trap: Trap) -> Result<String> {
    let s = trap.setting();
    let name = if s.object_trap {
        h.scenery_name(s.node_ids[0])?
    } else {
        h.item_name(s.node_ids[0])?
    };
    Ok(lowercase_root(&name))
}

/// `getTimeUpMessage()`.
fn time_up_message<H: Host>(h: &mut H, trap: Trap) -> Result<String> {
    let s = trap.setting();
    if s.class == SettingClass::Net {
        return Ok("The net trap that you constructed has collapsed.".into());
    }
    Ok(format!(
        "The {} {}",
        setting_name(h, trap)?,
        if s.object_trap {
            "trap that you constructed has collapsed."
        } else {
            "that you laid has fallen over."
        }
    ))
}

/// `hasItems(player)` of the setting.
fn has_items<H: Host>(h: &mut H, p: &H::Player, trap: Trap) -> Result<bool> {
    let s = trap.setting();
    let mut all = true;
    for &(id, amount) in s.items {
        if !h.contains(p, id, amount)? {
            all = false;
            break;
        }
    }
    match s.class {
        SettingClass::Net if !all => {
            h.message(p, "You need a net and a rope to set a net trap.")?;
            Ok(false)
        }
        SettingClass::Deadfall => {
            if !all {
                h.message(p, "You need a knife in order to set a deadfall trap.")?;
                return Ok(false);
            }
            for log in data::LOGS {
                if h.contains(p, log, 1)? {
                    return Ok(true);
                }
            }
            h.message(p, "You need logs in order to set a deadfall trap.")?;
            Ok(false)
        }
        _ => Ok(all),
    }
}

/// `TrapWrapper.cycle()`.
fn cycle<H: Host>(h: &mut H, id: u64) -> Result<bool> {
    let w = wrapper(h, id)?;
    if w.ticks < h.ticks()? && clear(h, id, 0)? {
        if w.reward.is_none() {
            let text = time_up_message(h, w.kind)?;
            h.message(&w.player, &text)?;
        }
        return Ok(true);
    }
    Ok(false)
}

/// `TrapSetting.clear(wrapper, type)` with the subclasses' overrides.
pub fn clear<H: Host>(h: &mut H, id: u64, kind: i32) -> Result<bool> {
    let w = wrapper(h, id)?;
    let object = w.object.clone();
    return_items(h, &object, &w, kind)?;
    h.hunting().hooks[w.kind.ordinal()]
        .iter()
        .position(|k| k.wrapper == id && w.hooked)
        .map(|at| h.hunting().hooks[w.kind.ordinal()].remove(at));
    let w = wrapper(h, id)?;
    h.remove_scenery(&w.object)?;
    match w.kind.setting().class {
        SettingClass::Net => {
            if let Some(secondary) = &w.secondary
                && h.scenery_active(secondary)?
            {
                h.remove_scenery(secondary)?;
            }
            let net = w.net.ok_or(Error::Null)?;
            let back = transformed(h, &w.object, net.original)?;
            h.add_scenery(&back)?;
        }
        SettingClass::Deadfall => {
            let at = if w.reward.is_some() {
                w.original_id
            } else {
                h.placement(&w.object)?.id
            };
            let s = w.kind.setting();
            let index = s.object_ids.iter().position(|o| *o == at);
            let node = index.and_then(|i| s.node_ids.get(i)).ok_or(Error::Index)?;
            let back = transformed(h, &w.object, *node)?;
            h.add_scenery(&back)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `Scenery.transform(id)`.
fn transformed<H: Host>(h: &mut H, s: &H::Scenery, id: i32) -> Result<H::Scenery> {
    let at = h.placement(s)?;
    h.new_scenery(Placement { id, ..at })
}

/// `returnItems(object, wrapper, type)`.
fn return_items<H: Host>(
    h: &mut H,
    object: &H::Scenery,
    w: &Wrapper<H::Player, H::Scenery>,
    kind: i32,
) -> Result<()> {
    let s = w.kind.setting();
    let ground = kind == 0;
    let p = &w.player;
    if !s.object_trap {
        if ground {
            let at = h.placement(object)?.location;
            let (id, amount) = s.items[0];
            let g = h.new_ground(p, id, amount, at)?;
            h.create_ground(&g)?;
            return Ok(());
        }
        // addTool (MagicBoxSetting: only while nothing is caught).
        if s.class != SettingClass::MagicBox || w.reward.is_none() {
            let (id, amount) = s.items[0];
            h.add_item(p, id, amount)?;
        }
        for &(id, amount) in &w.items {
            h.add_item(p, id, amount)?;
        }
    } else if !ground {
        for &(id, amount) in &w.items {
            h.add_item(p, id, amount)?;
        }
    }
    if s.class == SettingClass::Net && kind == 0 {
        let at = h.placement(object)?.location;
        for &(id, amount) in s.items {
            let g = h.new_ground(p, id, amount, at)?;
            h.create_ground(&g)?;
        }
    }
    Ok(())
}

/// `TrapWrapper.setObject(id)`.
fn set_object<H: Host>(h: &mut H, id: u64, object_id: i32) -> Result<()> {
    let w = wrapper(h, id)?;
    let new = transformed(h, &w.object, object_id)?;
    h.remove_scenery(&w.object)?;
    let added = h.add_scenery(&new)?;
    with_wrapper(h, id, |w| w.object = added.clone())?;
    h.set_scenery_attribute(&added, TRAP_UID, w.uid)
}

/// `HunterManager.register(trap, node, object)`.
pub fn register<H: Host>(
    h: &mut H,
    p: &H::Player,
    m: usize,
    trap: Trap,
    node: &Target<H::Scenery, H::Ground>,
    object: H::Scenery,
) -> Result<()> {
    // new TrapWrapper(player, trap, object).
    let original_id = h.placement(&object)?.id;
    let ticks = h.ticks()?.wrapping_add(100);
    let mi = instance(h, p)?;
    let owner = h.hunting().managers[mi].player.clone();
    let uid = uid(h, &owner)?;
    h.set_scenery_attribute(&object, TRAP_UID, uid)?;
    let state = h.hunting();
    let id = state.next;
    state.next += 1;
    state.wrappers.insert(
        id,
        Wrapper {
            id,
            items: Vec::new(),
            player: p.clone(),
            kind: trap,
            net: None,
            original_id,
            object: object.clone(),
            secondary: None,
            hooked: false,
            reward: None,
            smoked: false,
            baited: false,
            failed: false,
            busy_ticks: 0,
            ticks,
            uid,
        },
    );
    setting_reward(h, p, node, id)?;
    // trap.addHook(wrapper): settings.createHook(wrapper).
    let w = wrapper(h, id)?;
    let locations = match trap.setting().class {
        SettingClass::Net => vec![
            h.placement(w.secondary.as_ref().ok_or(Error::Null)?)?
                .location,
        ],
        SettingClass::Deadfall => {
            let at = h.placement(&w.object)?;
            let l = at.location;
            match at.rotation {
                0 => vec![transform(l, 1, -1, 0), transform(l, 1, 1, 0)],
                2 => vec![transform(l, 0, 1, 0), transform(l, 0, -1, 0)],
                3 => vec![transform(l, 1, 1, 0), transform(l, -1, 1, 0)],
                _ => vec![transform(l, -1, 0, 0), transform(l, 1, 0, 0)],
            }
        }
        _ => vec![h.placement(&w.object)?.location],
    };
    h.hunting().hooks[trap.ordinal()].push(Hook {
        wrapper: id,
        locations,
    });
    with_wrapper(h, id, |w| w.hooked = true)?;
    h.hunting().managers[m].traps.push(id);
    Ok(())
}

/// `TrapSetting.reward(player, node, wrapper)` with the overrides.
fn setting_reward<H: Host>(
    h: &mut H,
    p: &H::Player,
    node: &Target<H::Scenery, H::Ground>,
    id: u64,
) -> Result<()> {
    let w = wrapper(h, id)?;
    match w.kind.setting().class {
        SettingClass::Net => {
            let object = h.placement(&w.object)?;
            let Target::Scenery(node) = node else {
                return Err(Error::Binding("a net trap set on a non-scenery".into()));
            };
            let at = h.placement(node)?;
            let net = data::net_for_id(at.id);
            with_wrapper(h, id, |w| w.net = net)?;
            let net = net.ok_or(Error::Null)?;
            let me = h.player_location(p)?;
            let n = at.location;
            let (rotation, increment, x) = if me[0] < n[0] {
                (3, -1, true)
            } else if me[0] > n[0] {
                (1, 1, true)
            } else if me[1] < n[1] {
                (2, -1, false)
            } else {
                (0, 1, false)
            };
            let tile = transform(
                object.location,
                if x { increment } else { 0 },
                if !x { increment } else { 0 },
                0,
            );
            let secondary = h.new_scenery(Placement {
                id: net.net,
                location: tile,
                kind: 10,
                rotation,
            })?;
            let secondary = h.add_scenery(&secondary)?;
            with_wrapper(h, id, |w| w.secondary = Some(secondary.clone()))?;
            let uid = uid(h, &w.player)?;
            h.set_scenery_attribute(&secondary, TRAP_UID, uid)?;
            h.move_step(&Who::Player(p.clone()))?;
            let items = w.kind.setting().items;
            with_wrapper(h, id, |w| w.items.extend_from_slice(items))?;
            // inventory.remove(Item...).
            remove_all(h, p, items)?;
        }
        SettingClass::Deadfall => {
            let mut log = None;
            for id in data::LOGS {
                if h.contains(p, id, 1)? {
                    log = Some(id);
                    break;
                }
            }
            h.remove_item(p, log.ok_or(Error::Null)?, 1)?;
        }
        _ => {}
    }
    Ok(())
}

/// `Container.remove(Item...)`.
fn remove_all<H: Host>(h: &mut H, p: &H::Player, items: &[(i32, i32)]) -> Result<bool> {
    let mut all = true;
    for &(id, amount) in items {
        all &= h.remove_item(p, id, amount)?;
    }
    Ok(all)
}

/// `Traps.create(player, node)`.
pub fn create<H: Host>(
    h: &mut H,
    p: &H::Player,
    trap: Trap,
    node: Target<H::Scenery, H::Ground>,
) -> Result<()> {
    let pulse = pulses::SkillPulse::create(h, p, trap, node)?;
    h.run_pulse(p, pulse)
}

/// `Traps.dismantle(player, object)`.
pub fn dismantle<H: Host>(h: &mut H, p: &H::Player, object: &H::Scenery) -> Result<()> {
    let m = get_instance(h, p)?;
    if !is_owner(h, p, object)? {
        return h.message(p, "This isn't your trap!");
    }
    let m = m.ok_or(Error::Null)?;
    if get_wrapper(h, m, object)?.is_none() {
        return h.log_error("NO WRAPPER (HUNTER DISMANTLE)");
    }
    let at = h.placement(object)?.location;
    h.face(&Who::Player(p.clone()), at)?;
    let w = get_wrapper(h, m, object)?;
    let pulse = pulses::SkillPulse::dismantle(h, p, object.clone(), w)?;
    h.run_pulse(p, pulse)
}

/// `Traps.investigate(player, object)`: `TrapSetting.investigate`.
pub fn investigate<H: Host>(h: &mut H, p: &H::Player, object: &H::Scenery) -> Result<()> {
    let m = get_instance(h, p)?;
    if !is_owner(h, p, object)? {
        return h.message(p, "This isn't your trap.");
    }
    let m = m.ok_or(Error::Null)?;
    let id = get_wrapper(h, m, object)?.ok_or(Error::Null)?;
    let smoked = wrapper(h, id)?.smoked;
    h.message(
        p,
        &format!(
            "This trap {} been smoked.",
            if smoked { "has" } else { "hasn't" }
        ),
    )
}

/// `TrapWrapper.smoke()`.
pub fn smoke<H: Host>(h: &mut H, id: u64) -> Result<()> {
    let w = wrapper(h, id)?;
    let p = w.player.clone();
    if w.smoked {
        return h.message(&p, "This trap has already been smoked.");
    }
    if h.static_level(&Who::Player(p.clone()), HUNTER)? < 39 {
        return h.message(
            &p,
            "You need a Hunter level of at least 39 to be able to smoke traps.",
        );
    }
    with_wrapper(h, id, |w| w.smoked = true)?;
    h.lock(&Who::Player(p.clone()), 4)?;
    h.visualize(&p, 5208, 931)?;
    h.message(
        &p,
        "You use the smoke from the torch to remove your scent from the trap.",
    )
}

/// `TrapWrapper.bait(item)`.
pub fn bait<H: Host>(h: &mut H, id: u64, item: i32) -> Result<()> {
    let w = wrapper(h, id)?;
    let p = w.player.clone();
    if w.baited {
        return h.message(&p, "This trap has already been baited.");
    }
    if !w.kind.setting().bait_ids.contains(&item) {
        return h.message(&p, "You can't use that on this trap.");
    }
    with_wrapper(h, id, |w| w.baited = true)?;
    h.remove_item(&p, item, 1).map(|_| ())
}

/// `HunterPlugin.HuntingItemUseWithHandler.handle(event)`: bait or a lit
/// torch (594) used on a set trap. The original refuses its owner ("This
/// isn't your trap!", the `isOwner` test is not negated) and fails with a
/// NullPointerException on anyone else's trap (the user's manager has no
/// wrapper for it).
pub fn use_with_trap<H: Host>(
    h: &mut H,
    p: &H::Player,
    object: &H::Scenery,
    item: i32,
) -> Result<()> {
    instance(h, p)?;
    if is_owner(h, p, object)? {
        return h.message(p, "This isn't your trap!");
    }
    let m = instance(h, p)?;
    let id = get_wrapper(h, m, object)?.ok_or(Error::Null)?;
    if item == 594 {
        smoke(h, id)
    } else {
        bait(h, id, item)
    }
}

/// `HuntingItemUseWithHandler.getIds()`: every trap's bait ids in table
/// order, then the lit torch.
pub fn use_with_ids() -> Vec<i32> {
    let mut ids: Vec<i32> = data::TRAPS
        .iter()
        .flat_map(|t| t.setting().bait_ids.iter().copied())
        .collect();
    ids.push(594);
    ids
}

/// `HunterGear.getChanceRate(player)` (the count of worn pieces is not
/// reset between gear types, as in the original).
pub fn gear_chance<H: Host>(h: &mut H, p: &H::Player) -> Result<f64> {
    let mut contained = 0;
    for (rate, items) in data::GEAR {
        for &item in items {
            if h.equipped(p, item)? {
                contained += 1;
            }
            if contained == items.len() {
                return Ok(rate);
            }
        }
    }
    Ok(0.0)
}

/// `TrapWrapper.getChanceRate()`.
fn chance_rate<H: Host>(h: &mut H, id: u64) -> Result<f64> {
    let w = wrapper(h, id)?;
    let mut chance = 0.0;
    if w.baited {
        chance += 1.0;
    }
    if w.smoked {
        chance += 1.0;
    }
    Ok(chance + gear_chance(h, &w.player)?)
}

/// `TrapHook.getChanceLocation()`.
fn chance_location<H: Host>(h: &mut H, hook: &Hook) -> Result<Option<Loc>> {
    let chance = chance_rate(h, hook.wrapper)?;
    let roll = h.random(99)?;
    let base = if h.dev_mode()? { 100.0 } else { 55.0 };
    if base + chance > f64::from(roll) {
        let len = hook.locations.len() as i32;
        let index = if len < 1 { 0 } else { h.next_int(len)? };
        return hook
            .locations
            .get(index as usize)
            .copied()
            .map(Some)
            .ok_or(Error::Index);
    }
    Ok(None)
}

/// `TrapNode.canCatch(wrapper, npc)` with the node classes' overrides.
fn node_can_catch<H: Host>(
    h: &mut H,
    trap: Trap,
    node: usize,
    id: u64,
    npc: &H::Npc,
) -> Result<bool> {
    let n = &trap.nodes()[node];
    let w = wrapper(h, id)?;
    let p = Who::Player(w.player.clone());
    match n.class {
        NodeClass::Never => return Ok(false),
        NodeClass::Box(level) | NodeClass::Net(level) => {
            if h.static_level(&p, SUMMONING)? < level {
                return Ok(false);
            }
        }
        NodeClass::Grenwall => {
            h.message(
                &w.player,
                "Note: Giving 0 xp for grenwalls until this area and its requirements are implemented.",
            )?;
            // super: BoxTrapNode's Summoning check (level 1).
            if h.static_level(&p, SUMMONING)? < 1 {
                return Ok(false);
            }
        }
        NodeClass::Plain => {}
    }
    let busy = w.busy_ticks > h.ticks()?;
    if w.reward.is_some() || busy || w.failed {
        return Ok(false);
    }
    Ok(h.static_level(&p, HUNTER)? >= n.level && !h.npc_invisible(npc)?)
}

/// `Traps.catchNpc(wrapper, npc)` of the wrapper's own type.
pub fn catch_npc<H: Host>(h: &mut H, id: u64, npc: &H::Npc) -> Result<()> {
    let w = wrapper(h, id)?;
    let trap = w.kind;
    let npc_id = h.npc_id(npc)?;
    let Some(node) = trap.for_npc(npc_id) else {
        return Ok(());
    };
    if !node_can_catch(h, trap, node, id, npc)? {
        return Ok(());
    }
    if trap.setting().class == SettingClass::Deadfall {
        // DeadfallSetting.canCatch: the side the kebbit comes from.
        let at = h.placement(&w.object)?;
        let me = h.npc_location(npc)?;
        let [x, y, _] = at.location;
        let dir = match at.rotation {
            0 => i32::from(me[1] < y),
            2 => i32::from(me[1] >= y),
            3 => i32::from(me[0] > x),
            _ => i32::from(me[0] <= x),
        };
        h.face(&Who::Npc(npc.clone()), at.location)?;
        h.set_scenery_attribute(&w.object, KEBBIT_DIR, dir)?;
    }
    // TrapSetting.catchNpc.
    let success = if trap.setting().class == SettingClass::Deadfall {
        true
    } else {
        let level = f64::from(h.static_level(&Who::Player(w.player.clone()), HUNTER)?);
        let req = f64::from(trap.nodes()[node].level);
        let chance = ((level * 50.0 - req * 17.0) / req / 3.0 * 4.0).ceil();
        let roll = h.random(99)?;
        chance >= f64::from(roll)
    };
    let ticks = if success { 3 } else { 2 };
    h.lock(&Who::Npc(npc.clone()), ticks)?;
    let now = h.ticks()?;
    with_wrapper(h, id, |w| w.busy_ticks = now.wrapping_add(ticks))?;
    h.walk_reset(&Who::Npc(npc.clone()))?;
    h.npc_clear_pulses(npc)?;
    with_wrapper(h, id, |w| w.ticks = w.ticks.wrapping_add(4))?;
    with_wrapper(h, id, |w| w.failed = !success)?;
    h.submit_catch(pulses::CatchPulse {
        wrapper: id,
        player: w.player.clone(),
        node,
        npc: npc.clone(),
        success,
        counter: 0,
        base: pulses::Base::new(1),
    })
}

/// `getTransformId(wrapper, node)`.
fn transform_id<H: Host>(h: &mut H, id: u64, node: usize) -> Result<i32> {
    let w = wrapper(h, id)?;
    let n = &w.kind.nodes()[node];
    Ok(match w.kind.setting().class {
        SettingClass::Net => w.net.ok_or(Error::Null)?.catching,
        SettingClass::Deadfall => {
            let dir = h.scenery_attribute(&w.object, KEBBIT_DIR, 0)?;
            n.object_ids[if dir == 0 { 0 } else { 1 }]
        }
        _ => *n.object_ids.first().ok_or(Error::Index)?,
    })
}
/// `getFinalId(wrapper, node)`.
fn final_id<H: Host>(h: &mut H, id: u64, node: usize) -> Result<i32> {
    let w = wrapper(h, id)?;
    let n = &w.kind.nodes()[node];
    Ok(match w.kind.setting().class {
        SettingClass::Net => w.net.ok_or(Error::Null)?.caught,
        SettingClass::Deadfall => *n.object_ids.get(2).ok_or(Error::Index)?,
        _ => *n.object_ids.get(1).ok_or(Error::Index)?,
    })
}
/// `getFailId(wrapper, node)`.
fn fail_id<H: Host>(h: &mut H, id: u64) -> Result<i32> {
    let w = wrapper(h, id)?;
    Ok(match w.kind.setting().class {
        SettingClass::Net => w.net.ok_or(Error::Null)?.failing,
        _ => w.kind.setting().fail_id,
    })
}

/// `HunterNPC.updateLocation(last)`: the NPC at a hooked tile is caught.
pub fn npc_update_location<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    let id = h.npc_id(npc)?;
    let Some((trap, _)) = Trap::get_node(id) else {
        return Ok(());
    };
    let at = h.npc_location(npc)?;
    let hooked = h.hunting().hooks[trap.ordinal()]
        .iter()
        .find(|k| k.locations.contains(&at))
        .map(|k| k.wrapper);
    if let Some(w) = hooked {
        catch_npc(h, w, npc)?;
    }
    Ok(())
}

/// `HunterNPC.getMovementDestination()`.
pub fn npc_movement_destination<H: Host>(h: &mut H, npc: &H::Npc) -> Result<Option<Loc>> {
    match npc_hunter_destination(h, npc)? {
        Some(d) => Ok(Some(d)),
        None => h.npc_base_destination(npc),
    }
}

/// `HunterNPC.getMovementDestination()` up to its `super` calls: `None`
/// where it answers `super.getMovementDestination()`.
pub fn npc_hunter_destination<H: Host>(h: &mut H, npc: &H::Npc) -> Result<Option<Loc>> {
    let id = h.npc_id(npc)?;
    let (trap, node) = Trap::get_node(id).ok_or(Error::Null)?;
    let count = h.hunting().hooks[trap.ordinal()].len() as i32;
    if count == 0 || h.random(170)? > 5 {
        return Ok(None);
    }
    let pick = h.random(count)?;
    let hook = h.hunting().hooks[trap.ordinal()]
        .get(pick as usize)
        .cloned()
        .ok_or(Error::Index)?;
    if !node_can_catch(h, trap, node, hook.wrapper, npc)? {
        return Ok(None);
    }
    let destination = chance_location(h, &hook)?;
    if let Some(d) = destination {
        let at = h.npc_location(npc)?;
        if distance(d, at) <= 24.0 {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

/// `HunterNPC.handleDrops(p, killer)`.
pub fn npc_handle_drops<H: Host>(h: &mut H, npc: &H::Npc, p: &H::Player) -> Result<()> {
    let ticks = h.npc_hunter(npc)?;
    if ticks < h.ticks()? {
        h.npc_base_drops(npc, p)?;
    }
    Ok(())
}

/// The imp teleport of `HunterNPC.tick()` (after `super.tick()`) and
/// `checkImpact` (after `super.checkImpact`): one in `chance`.
pub fn npc_imp_roll<H: Host>(h: &mut H, npc: &H::Npc, chance: i32) -> Result<()> {
    let id = h.npc_id(npc)?;
    if !data::IMPS.contains(&id) {
        return Ok(());
    }
    // RandomFunction.roll(chance).
    if chance > 1 && h.random(chance)? != 1 {
        return Ok(());
    }
    let radius = h.npc_walk_radius(npc)?;
    let spawn = h.npc_spawn(npc)?;
    let to = h.pathable_random(npc, radius, spawn)?;
    // `getLocation() != teleportLocation` compares references: always true.
    let at = h.npc_location(npc)?;
    h.send_graphics(1119, at)?;
    h.npc_teleport(npc, to)
}

pub use pulses::{Base, CatchPulse, SkillPulse};
