//! The package's NPC classes: `PCPortalNPC`, `PCSquireNPC` and the seven
//! pests of `monsters` (`PCBrawlerNPC`, `PCDefilerNPC`, `PCRavagerNPC`,
//! `PCShifterNPC`, `PCSpinnerNPC`, `PCSplatterNPC`, `PCTorcherNPC` with its
//! `TorcherSpell`). Each NPC's own fields are [`Fields`], kept in
//! [`super::World::npcs`]; the overridden members are functions over the
//! package's [`Host`].
use super::{
    Class, Destination, Error, Hitsplat, Host, Loc, Pulse, Result, Source, Style, add_npc,
    add_zeal_gained, end, logical_direction, send_config, send_string, transform, within_distance,
};

/// `PCPortalNPC.getIds()` (`portalIds`).
pub const PORTAL_IDS: [i32; 24] = [
    6142, 6143, 6144, 6145, 6146, 6147, 6148, 6149, 6150, 6151, 6152, 6153, 6154, 6155, 6156, 6157,
    7551, 7552, 7553, 7554, 7555, 7556, 7557, 7558,
];

/// `SPLATTERS`, `SHIFTERS`, `RAVAGERS`, `SPINNERS`, `TORCHERS`, `DEFILERS`,
/// `BRAWLERS` by difficulty.
pub const SPLATTERS: [&[i32]; 3] = [
    &[3727, 3728, 3729],
    &[3728, 3729, 3730],
    &[3729, 3730, 3731],
];
pub const SHIFTERS: [&[i32]; 3] = [
    &[3732, 3733, 3734, 3735, 3736, 3737],
    &[3734, 3735, 3736, 3737, 3738, 3739],
    &[3736, 3737, 3738, 3739, 3740, 3741],
];
pub const RAVAGERS: [&[i32]; 3] = [
    &[3742, 3743, 3744],
    &[3743, 3744, 3745],
    &[3744, 3745, 3746],
];
pub const SPINNERS: [&[i32]; 3] = [
    &[3747, 3748, 3749],
    &[3748, 3749, 3750],
    &[3749, 3750, 3751],
];
pub const TORCHERS: [&[i32]; 3] = [
    &[3752, 3753, 3754, 3755, 3756, 3757],
    &[3754, 3755, 3756, 3757, 3758, 3759],
    &[3756, 3757, 3758, 3759, 3760, 3761],
];
pub const DEFILERS: [&[i32]; 3] = [
    &[3762, 3763, 3764, 3765, 3766, 3767],
    &[3764, 3765, 3766, 3767, 3768, 3769],
    &[3766, 3767, 3768, 3769, 3770, 3771],
];
pub const BRAWLERS: [&[i32]; 3] = [
    &[3772, 3773, 3774],
    &[3773, 3774, 3775],
    &[3774, 3775, 3776],
];

/// `MapDistance.RENDERING.getDistance()`.
pub const RENDERING: i32 = 15;

/// One NPC's class and fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Fields<N, O> {
    pub class: Class,
    /// `session` (set in `init` from the extension).
    pub session: Option<usize>,
    /// PCPortalNPC's and PCSquireNPC's `updateLifepoints` (the portal's
    /// starts true).
    pub update_lifepoints: bool,
    /// PCPortalNPC's `spinners`.
    pub spinners: [Option<N>; 3],
    /// PCRavagerNPC's and PCSpinnerNPC's `portalIndex`.
    pub portal_index: i32,
    /// PCRavagerNPC's `target`, `nextAttack` and `offLimits`.
    pub target: Option<O>,
    pub next_attack: i32,
    pub off_limits: Option<[i32; 4]>,
    /// PCSplatterNPC's `exploding`.
    pub exploding: bool,
}

impl<N, O> Fields<N, O> {
    pub fn new(class: Class) -> Self {
        Self {
            class,
            session: None,
            update_lifepoints: class == Class::Portal,
            spinners: [None, None, None],
            portal_index: 0,
            target: None,
            next_attack: 0,
            off_limits: None,
            exploding: false,
        }
    }
}

/// The NPC's fields, if it was constructed as one of the package's classes.
pub fn fields<'a, H: Host>(h: &'a mut H, n: &H::N) -> Option<&'a mut Fields<H::N, H::O>> {
    let world = h.world();
    let at = *world.npc_index.get(n)?;
    world.npcs.get_mut(at).map(|(_, f)| f)
}

fn f<'a, H: Host>(h: &'a mut H, n: &H::N) -> Result<&'a mut Fields<H::N, H::O>> {
    fields(h, n).ok_or(Error::Cast)
}

/// `construct(id, location)`: the new NPC's fields.
pub fn construct<H: Host>(h: &mut H, n: &H::N, class: Class) {
    let world = h.world();
    world.npc_index.insert(n.clone(), world.npcs.len());
    world.npcs.push((n.clone(), Fields::new(class)));
}

/// Drops a reclaimed NPC's fields (the host's stand-in for the garbage
/// collection of an NPC nothing references any more).
pub fn forget<P, N: Clone + Eq + std::hash::Hash, O, R>(
    world: &mut super::World<P, N, O, R>,
    n: &N,
) {
    let Some(at) = world.npc_index.remove(n) else {
        return;
    };
    world.npcs.swap_remove(at);
    if let Some((moved, _)) = world.npcs.get(at) {
        world.npc_index.insert(moved.clone(), at);
    }
}

/// The class of an NPC the package constructed.
pub fn class_of<H: Host>(h: &mut H, n: &H::N) -> Option<Class> {
    fields(h, n).map(|f| f.class)
}

/// `init()` of the NPC's class, around `NPC.init` (`super_init`).
pub fn init<H: Host>(
    h: &mut H,
    n: &H::N,
    super_init: impl FnOnce(&mut H) -> Result<()>,
) -> Result<()> {
    let class = f(h, n)?.class;
    match class {
        Class::Portal => {
            h.npc_walks(n, false)?;
            h.npc_respawn(n, false)?;
            h.npc_retaliating(n, false)?;
            super_init(h)?;
            h.npc_attack_animation_none(n)?;
            h.npc_defence_animation_none(n)?;
            h.npc_death_animation_none(n)?;
        }
        Class::Squire => {
            h.npc_respawn(n, false)?;
            h.npc_retaliating(n, false)?;
            super_init(h)?;
            h.npc_defence_animation_none(n)?;
            h.npc_death_animation_none(n)?;
        }
        Class::Brawler | Class::Shifter => {
            h.npc_aggressive(n, true)?;
            super_init(h)?;
            h.npc_combat_distance(n, 1)?;
            h.npc_walk_radius(n, 64)?;
            h.npc_style(n, Style::Melee)?;
        }
        Class::Defiler => {
            h.npc_aggressive(n, true)?;
            super_init(h)?;
            h.npc_combat_distance(n, 10)?;
            h.npc_walk_radius(n, 64)?;
            h.npc_style(n, Style::Range)?;
        }
        Class::Torcher => {
            h.npc_aggressive(n, true)?;
            super_init(h)?;
            h.npc_combat_distance(n, 10)?;
            h.npc_walk_radius(n, 64)?;
            h.npc_style(n, Style::Magic)?;
            h.npc_torcher_spell(n)?;
        }
        Class::Ravager => {
            super_init(h)?;
            h.npc_walk_radius(n, 64)?;
            let s = h.npc_session(n)?;
            f(h, n)?.session = s;
            if let Some(s) = s {
                let region = h.world().sessions.get(s).ok_or(Error::Null)?.region.clone();
                let l = h.base(&region)?;
                f(h, n)?.off_limits = Some([l[0] + 20, l[1] + 26, l[0] + 44, l[1] + 57]);
            }
            return Ok(());
        }
        Class::Spinner => {
            super_init(h)?;
            h.npc_walk_radius(n, 4)?;
        }
        Class::Splatter => {
            super_init(h)?;
            h.npc_walk_radius(n, 64)?;
        }
    }
    let s = h.npc_session(n)?;
    f(h, n)?.session = s;
    Ok(())
}

/// `getDifficultyIndex()`.
pub fn difficulty_index(id: i32) -> usize {
    if id > 7550 {
        2
    } else if id > 6149 {
        1
    } else {
        0
    }
}

/// `getPortalIndex()`.
pub fn portal_index(id: i32) -> i32 {
    if id > 7550 {
        (id - 7551) % 4
    } else if id > 6149 {
        (id - 6150) % 4
    } else {
        (id - 6142) % 4
    }
}

fn session_ticks<H: Host>(h: &mut H, s: usize) -> Result<i32> {
    Ok(h.world().sessions.get(s).ok_or(Error::Null)?.ticks)
}

fn squire_of<H: Host>(h: &mut H, s: usize) -> Result<H::N> {
    h.world()
        .sessions
        .get(s)
        .ok_or(Error::Null)?
        .squire
        .clone()
        .ok_or(Error::Null)
}

fn portal_of<H: Host>(h: &mut H, s: usize, index: i32) -> Result<H::N> {
    let session = h.world().sessions.get(s).ok_or(Error::Null)?;
    usize::try_from(index)
        .ok()
        .and_then(|i| session.portals.get(i).cloned())
        .ok_or(Error::Index)?
        .ok_or(Error::Null)
}

/// `tick()` of the NPC's class (`super.tick()` first).
pub fn tick<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    let class = f(h, n)?.class;
    h.super_tick(n)?;
    let session = f(h, n)?.session;
    match class {
        Class::Portal => {
            if let Some(s) = session {
                let ticks = session_ticks(h, s)?;
                let players = h.players_in_region_of(n)?;
                if (ticks % 35).wrapping_sub(players) == 0 && h.npcs_in_region_of(n)? < 100 {
                    portal_spawn_npcs(h, n, s)?;
                }
                if f(h, n)?.update_lifepoints && session_ticks(h, s)? % 10 == 0 {
                    let lp = h.npc_lifepoints(n)?;
                    let color = if lp > 50 {
                        "<col=00FF00>"
                    } else {
                        "<col=FF0000>"
                    };
                    let id = h.npc_id(n)?;
                    send_string(h, s, &format!("{color}{lp}"), 13 + portal_index(id))?;
                    f(h, n)?.update_lifepoints = false;
                }
            }
        }
        Class::Squire => {
            if f(h, n)?.update_lifepoints
                && let Some(s) = session
                && session_ticks(h, s)? % 10 == 0
            {
                let lp = h.npc_lifepoints(n)?;
                if lp > 50 {
                    send_string(h, s, &lp.to_string(), 1)?;
                } else {
                    send_string(h, s, &format!("<col=FF0000>{lp}"), 1)?;
                }
                f(h, n)?.update_lifepoints = false;
            }
        }
        Class::Defiler | Class::Torcher => {
            if let Some(s) = session
                && !h.npc_in_combat(n)?
                && !h.npc_attacking(n)?
            {
                let squire = squire_of(h, s)?;
                h.npc_attack(n, &squire)?;
            }
        }
        Class::Shifter => shifter_tick(h, n, session)?,
        Class::Spinner => {
            if let Some(s) = session
                && h.next_int(10)? < 2
            {
                let index = f(h, n)?.portal_index;
                let portal = portal_of(h, s, index)?;
                if h.npc_active(&portal)?
                    && h.npc_lifepoints(&portal)? > 0
                    && h.npc_lifepoints(&portal)? < h.npc_max_lifepoints(&portal)?
                {
                    let here = h.npc_location(n)?;
                    let center = h.npc_center(&portal)?;
                    if within_distance(here, center, 5) {
                        spinner_heal(h, n)?;
                    }
                    h.npc_move(n, Destination::Node(portal), false)?;
                }
            }
        }
        Class::Splatter => {
            if f(h, n)?.exploding || session.is_none() {
                return Ok(());
            }
            if h.npc_attacking(n)? {
                return Ok(());
            }
            let s = session.ok_or(Error::Null)?;
            let barricades = h
                .world()
                .sessions
                .get(s)
                .ok_or(Error::Null)?
                .barricades
                .clone();
            for o in barricades {
                let at = h.object_location(&o)?;
                if h.next_to(at, n)? {
                    splatter_commence_death(h, n)?;
                    break;
                }
            }
        }
        Class::Ravager => ravager_tick(h, n, session)?,
        Class::Brawler => {}
    }
    Ok(())
}

/// `onImpact(entity, state)` of the NPC's class: the portal's and squire's
/// flag, `super.onImpact`, then the zeal of a player's hit.
pub fn on_impact<H: Host>(
    h: &mut H,
    n: &H::N,
    entity: Option<&Source<H::P, H::N>>,
    hits: Option<(i32, i32)>,
) -> Result<()> {
    let class = f(h, n)?.class;
    if matches!(class, Class::Portal | Class::Squire) {
        f(h, n)?.update_lifepoints = true;
    }
    // The state is read after `super.onImpact`, as the original does.
    let hits = h.super_on_impact(n, hits)?;
    if class == Class::Squire {
        return Ok(());
    }
    let session = f(h, n)?.session;
    if session.is_some()
        && let Some((estimated, secondary)) = hits
        && let Some(Source::Player(p)) = entity
    {
        let mut total = 0i32;
        if estimated > 0 {
            total = total.wrapping_add(estimated);
        }
        if secondary > 0 {
            total = total.wrapping_add(secondary);
        }
        add_zeal_gained(h, p, total)?;
    }
    Ok(())
}

/// `finalizeDeath(killer)` of the NPC's class. PCSplatterNPC's is empty
/// (no `super`).
pub fn finalize_death<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    let class = f(h, n)?.class;
    if class == Class::Splatter {
        return Ok(());
    }
    h.super_finalize_death(n)?;
    if class != Class::Portal {
        return Ok(());
    }
    let Some(s) = f(h, n)?.session else {
        return Ok(());
    };
    let mut value = 0i32;
    let mut end_session = true;
    for i in 0..4 {
        let portal = portal_of(h, s, i)?;
        if !h.npc_active(&portal)? {
            value |= 1 << i;
        } else {
            end_session = false;
        }
    }
    if value > 0 {
        send_config(h, s, value << 28)?;
        if end_session {
            end(h, s, true)?;
            return Ok(());
        }
    }
    let spinners = f(h, n)?.spinners.clone();
    for spinner in spinners.into_iter().flatten() {
        if h.npc_active(&spinner)? {
            spinner_explode(h, &spinner)?;
        }
    }
    let id = h.npc_id(n)?;
    send_string(h, s, "<col=FF0000>0", 13 + portal_index(id))?;
    let squire = squire_of(h, s)?;
    h.npc_heal(&squire, 50)?;
    // ((PCSquireNPC) session.getSquire()).FlagInterfaceUpdate()
    f(h, &squire)?.update_lifepoints = true;
    Ok(())
}

/// PCSquireNPC's `isAttackable(entity, style, message)`.
pub fn squire_attackable<H: Host>(h: &mut H, n: &H::N, by_player: bool) -> Result<bool> {
    if h.npc_dead(n)? || by_player {
        return Ok(false);
    }
    Ok(true)
}

/// `shouldPreventStacking(mover)`: the portal and the brawler always, the
/// other pests against an NPC; the squire keeps NPC's.
pub fn prevents_stacking(class: Class, mover_is_npc: bool) -> Option<bool> {
    match class {
        Class::Portal | Class::Brawler => Some(true),
        Class::Squire => None,
        _ => Some(mover_is_npc),
    }
}

/// `TorcherSpell.getMaximumImpact(entity, victim, state)`.
pub fn torcher_max_impact(combat_level: i32) -> i32 {
    combat_level / 7
}

// --- PCPortalNPC.spawnNPCs ---------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Pests {
    Splatters,
    Shifters,
    Ravagers,
    Spinners,
    Torchers,
    Defilers,
    Brawlers,
}

/// `spawnNPCs()`.
pub fn portal_spawn_npcs<H: Host>(h: &mut H, n: &H::N, s: usize) -> Result<()> {
    let here = h.npc_location(n)?;
    let squire = squire_of(h, s)?;
    let there = h.npc_location(&squire)?;
    let dir = logical_direction(here, there);
    let id = h.npc_id(n)?;
    let index = difficulty_index(id);
    let mut amount = index as i32 + 1;
    amount = amount.wrapping_add(h.players_in_region_of(n)? / 10);
    if difficulty_index(h.npc_id(n)?) == 0 {
        amount = amount.wrapping_add(((index as i32 + 1) * 3) / 2);
    }
    let mut i = 0;
    while i < amount {
        let mut kind = Pests::Shifters;
        match h.next_int(7)? {
            0 => kind = Pests::Splatters,
            1 => kind = Pests::Shifters,
            2 => kind = Pests::Ravagers,
            3 => {
                let mut spawn = false;
                let spinners = f(h, n)?.spinners.clone();
                for npc in spinners {
                    match npc {
                        None => {
                            spawn = true;
                            break;
                        }
                        Some(npc) => {
                            if !h.npc_active(&npc)? {
                                spawn = true;
                                break;
                            }
                        }
                    }
                }
                kind = if spawn {
                    Pests::Spinners
                } else {
                    Pests::Torchers
                };
            }
            4 => kind = Pests::Torchers,
            5 => kind = Pests::Defilers,
            // `brawlers` is never filled: its first slot is null.
            6 => kind = Pests::Brawlers,
            _ => {}
        }
        let ids = match kind {
            Pests::Splatters => SPLATTERS[index],
            Pests::Shifters => SHIFTERS[index],
            Pests::Ravagers => RAVAGERS[index],
            Pests::Spinners => SPINNERS[index],
            Pests::Torchers => TORCHERS[index],
            Pests::Defilers => DEFILERS[index],
            Pests::Brawlers => BRAWLERS[index],
        };
        let mut x = dir.0 * 3;
        let mut y = dir.1 * 3;
        if x == 0 {
            x = i;
        } else {
            y = i;
        }
        let pick = h.next_int(ids.len() as i32)?;
        let at = transform(h.npc_location(n)?, x, y, 0);
        let pest = h.npc_create(ids[pick as usize], at)?;
        add_npc(h, s, &pest)?;
        if kind == Pests::Ravagers {
            let portal = portal_index(h.npc_id(n)?);
            f(h, &pest)?.portal_index = portal;
        } else if kind == Pests::Spinners {
            for j in 0..3 {
                let slot = f(h, n)?.spinners[j].clone();
                let free = match slot {
                    None => true,
                    Some(spinner) => !h.npc_active(&spinner)?,
                };
                if free {
                    let portal = portal_index(h.npc_id(n)?);
                    f(h, &pest)?.portal_index = portal;
                    f(h, n)?.spinners[j] = Some(pest.clone());
                    break;
                }
            }
        }
        h.npc_walks(&pest, true)?;
        h.npc_respawn(&pest, false)?;
        i += 1;
    }
    Ok(())
}

// --- PCSpinnerNPC -------------------------------------------------------------

/// `heal()`.
pub fn spinner_heal<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    let s = f(h, n)?.session.ok_or(Error::Null)?;
    let index = f(h, n)?.portal_index;
    let portal = portal_of(h, s, index)?;
    if !h.npc_active(&portal)? || h.npc_lifepoints(&portal)? < 1 {
        return Ok(());
    }
    h.npc_face_temporary(n, &portal, 1)?;
    h.npc_visualize(n, 3911, 658)?;
    let max = h.npc_max_lifepoints(&portal)?;
    h.npc_heal(&portal, max / 10)?;
    // ((PCPortalNPC) portal).updateLifepoints = true
    f(h, &portal)?.update_lifepoints = true;
    Ok(())
}

/// `explode()`.
pub fn spinner_explode<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    h.npc_death_animate(n)?;
    let at = h.npc_location(n)?;
    for p in h.local_players(at, 1)? {
        h.hit_player(&p, n, 5, Hitsplat::Poison)?;
        h.apply_poison(&p, n, 1)?;
    }
    h.submit(Pulse::SpinnerClear(n.clone()), 1)
}

// --- PCSplatterNPC --------------------------------------------------------------

/// `commenceDeath(killer)`.
pub fn splatter_commence_death<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    f(h, n)?.exploding = true;
    let id = h.npc_id(n)?;
    h.npc_visualize(n, 3888, 649i32.wrapping_add(id.wrapping_sub(3727)))?;
    h.submit(Pulse::SplatterExplode(n.clone()), 1)
}

fn is_target(id: i32) -> bool {
    !super::INVALID_OBJECT_IDS.contains(&id)
}

/// The barricade a blow turns `o` into: its id, and whether it is
/// destroyed (`!isTarget(newId)`).
fn blown<H: Host>(h: &mut H, o: &H::O) -> Result<(i32, bool)> {
    let id = h.object_id(o)?;
    let new_id = id.wrapping_add(if id < 14233 { 3 } else { 4 });
    Ok((new_id, !is_target(new_id)))
}

/// `explode()`.
pub fn splatter_explode<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    let maximum = h.npc_combat_level(n)? / 3;
    let minimum = maximum / 2;
    if let Some(s) = f(h, n)?.session {
        let barricades = h
            .world()
            .sessions
            .get(s)
            .ok_or(Error::Null)?
            .barricades
            .clone();
        for o in barricades {
            let at = h.object_location(&o)?;
            if h.next_to(at, n)? {
                let (new_id, destroyed) = blown(h, &o)?;
                let rotation = h.object_rotation(&o)?;
                let kind = if destroyed { 22 } else { h.object_type(&o)? };
                let target = h.object_transform(&o, new_id, rotation, kind)?;
                let list = &mut h.world().sessions.get_mut(s).ok_or(Error::Null)?.barricades;
                if let Some(i) = list.iter().position(|b| *b == o) {
                    list.remove(i);
                    list.push(target.clone());
                    h.replace(&o, &target)?;
                }
            }
        }
    }
    let at = h.npc_location(n)?;
    for p in h.local_players(at, 1)? {
        let hit = h.random_between(minimum, maximum)?;
        h.hit_player(&p, n, hit, Hitsplat::Default)?;
    }
    for npc in h.local_npcs(at, 1)? {
        if npc != *n {
            let hit = h.random_between(minimum, maximum)?;
            h.hit_npc(&npc, Source::Npc(n.clone()), hit, Hitsplat::Default, None)?;
        }
    }
    h.npc_clear(n)
}

// --- PCShifterNPC ----------------------------------------------------------------

fn shifter_tick<H: Host>(h: &mut H, n: &H::N, session: Option<usize>) -> Result<()> {
    if let Some(s) = session
        && !h.npc_in_combat(n)?
        && !h.npc_attacking(n)?
        && h.next_int(50)? < 2
    {
        let squire = squire_of(h, s)?;
        h.npc_attack(n, &squire)?;
    }
    if h.npc_attacking(n)? {
        let here = h.npc_location(n)?;
        let victim = h.npc_victim_location(n)?.ok_or(Error::Null)?;
        if !within_distance(here, victim, 5) {
            let active = match session {
                None => true,
                Some(s) => h.world().sessions.get(s).ok_or(Error::Null)?.active,
            };
            if active {
                let destination = shifter_destination(h, victim)?;
                // teleport(session, this, ...) with a null session reads
                // session.getRegion() only when the destination is set.
                shifter_teleport(h, session, n, destination)?;
            }
        }
    }
    Ok(())
}

/// `getDestination(victim)`: the tiles two around the victim, off its row
/// and column, shuffled; the first one a teleport may land on.
fn shifter_destination<H: Host>(h: &mut H, victim: Loc) -> Result<Option<Loc>> {
    let mut locations = Vec::with_capacity(20);
    for x in -2..3 {
        for y in -2..3 {
            if x != 0 && y != 0 {
                locations.push(transform(victim, x, y, 0));
            }
        }
    }
    for i in (2..=locations.len()).rev() {
        let j = h.next_int(i as i32)?;
        locations.swap(i - 1, j as usize);
    }
    for l in locations {
        if h.teleport_permitted(l)? {
            return Ok(Some(l));
        }
    }
    Ok(None)
}

/// `PCShifterNPC.teleport(session, entity, destination)`.
pub fn shifter_teleport<H: Host>(
    h: &mut H,
    session: Option<usize>,
    n: &H::N,
    destination: Option<Loc>,
) -> Result<()> {
    let Some(destination) = destination else {
        return Ok(());
    };
    if let Some(s) = session {
        let region = h.world().sessions.get(s).ok_or(Error::Null)?.region.clone();
        if super::region_id_of(destination) != h.region_id(&region)? {
            return Ok(());
        }
    }
    let at = h.npc_location(n)?;
    h.graphics_at(654, at)?;
    h.npc_teleport(n, destination)?;
    h.npc_walk_reset(n)?;
    h.npc_lock_movement(n, 2)?;
    h.npc_lock(n, 3)?;
    h.submit(Pulse::ShifterArrive(n.clone(), destination), 1)
}

/// The shifter's arrival pulse.
pub fn shifter_arrive<H: Host>(h: &mut H, n: &H::N, destination: Loc) -> Result<bool> {
    h.npc_animate(n, 3904)?;
    h.graphics_at(654, destination)?;
    Ok(true)
}

// --- PCRavagerNPC ----------------------------------------------------------------

fn ravager_tick<H: Host>(h: &mut H, n: &H::N, session: Option<usize>) -> Result<()> {
    if session.is_some() && !h.npc_attacking(n)? {
        let s = session.ok_or(Error::Null)?;
        match f(h, n)?.target.clone() {
            None => {
                if ravager_find_target(h, n, s)? {
                    h.npc_pulses_clear(n)?;
                    let target = f(h, n)?.target.clone().ok_or(Error::Null)?;
                    h.npc_move(n, Destination::Object(target), true)?;
                } else if !h.npc_pulse_running(n)? && h.next_int(10)? < 2 {
                    let off = f(h, n)?.off_limits.ok_or(Error::Null)?;
                    let at = h.npc_location(n)?;
                    if at[0] >= off[0] && at[1] >= off[1] && at[0] <= off[2] && at[1] <= off[3] {
                        let index = f(h, n)?.portal_index;
                        let portal = portal_of(h, s, index)?;
                        h.npc_move(n, Destination::Node(portal), true)?;
                    } else {
                        let squire = squire_of(h, s)?;
                        let there = h.npc_location(&squire)?;
                        h.npc_move(n, Destination::Tile(there), true)?;
                    }
                }
            }
            Some(target) => {
                let listed = h
                    .world()
                    .sessions
                    .get(s)
                    .ok_or(Error::Null)?
                    .barricades
                    .contains(&target);
                if !h.object_active(&target)? || !listed {
                    ravager_attack(h, n, None)?;
                } else if f(h, n)?.next_attack < h.ticks()? && {
                    let here = h.npc_location(n)?;
                    let there = h.object_location(&target)?;
                    within_distance(here, there, 1)
                } {
                    h.npc_pulses_clear(n)?;
                    h.npc_walks(n, false)?;
                    h.npc_walk_reset(n)?;
                    h.npc_lock_movement(n, 2)?;
                    let there = h.object_location(&target)?;
                    h.npc_face_location(n, Some(there))?;
                    h.npc_attack_animate(n)?;
                    let (new_id, destroyed) = blown(h, &target)?;
                    let kind = if destroyed {
                        22
                    } else {
                        h.object_type(&target)?
                    };
                    let rotation = h.object_rotation(&target)?;
                    let new_target = h.object_transform(&target, new_id, rotation, kind)?;
                    h.submit(Pulse::RavagerBlow(n.clone(), target, new_target.clone()), 1)?;
                    f(h, n)?.target = Some(new_target);
                    if destroyed {
                        ravager_attack(h, n, None)?;
                    }
                    let ticks = h.ticks()?;
                    f(h, n)?.next_attack = ticks.wrapping_add(5);
                }
            }
        }
    } else {
        ravager_attack(h, n, None)?;
    }
    let none = f(h, n)?.target.is_none();
    h.npc_retaliating(n, none)
}

/// The ravager's blow pulse.
pub fn ravager_blow<H: Host>(h: &mut H, n: &H::N, o: &H::O, new_target: &H::O) -> Result<bool> {
    let s = f(h, n)?.session.ok_or(Error::Null)?;
    if h.npc_region_active(n)? {
        let list = &mut h.world().sessions.get_mut(s).ok_or(Error::Null)?.barricades;
        if let Some(i) = list.iter().position(|b| b == o) {
            list.remove(i);
            list.push(new_target.clone());
            h.replace(o, new_target)?;
        }
    }
    Ok(true)
}

/// `attack(o)`.
fn ravager_attack<H: Host>(h: &mut H, n: &H::N, o: Option<H::O>) -> Result<()> {
    let none = o.is_none();
    f(h, n)?.target = o;
    if none {
        h.npc_walks(n, true)?;
        h.npc_face_location(n, None)?;
    }
    Ok(())
}

/// `findTarget()`.
fn ravager_find_target<H: Host>(h: &mut H, n: &H::N, s: usize) -> Result<bool> {
    let barricades = h
        .world()
        .sessions
        .get(s)
        .ok_or(Error::Null)?
        .barricades
        .clone();
    for o in barricades {
        let there = h.object_location(&o)?;
        let here = h.npc_location(n)?;
        if within_distance(there, here, RENDERING / 3) && is_target(h.object_id(&o)?) {
            ravager_attack(h, n, Some(o))?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// A pulse's `pulse()`.
pub fn pulse<H: Host>(h: &mut H, pulse: &Pulse<H::P, H::N, H::O>) -> Result<bool> {
    match pulse {
        Pulse::Activity(boat) => super::activity_pulse(h, *boat),
        Pulse::Restore(p) => super::restore_pulse(h, p),
        Pulse::RavagerBlow(n, o, new) => ravager_blow(h, n, o, new),
        Pulse::ShifterArrive(n, at) => shifter_arrive(h, n, *at),
        Pulse::SplatterExplode(n) => {
            splatter_explode(h, n)?;
            Ok(true)
        }
        Pulse::SpinnerClear(n) => {
            h.npc_clear(n)?;
            Ok(true)
        }
    }
}
