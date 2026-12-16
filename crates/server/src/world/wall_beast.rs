//! `WallBeastBehavior` and `WallBeastNTrigger`
//! (content/region/misthalin/lumbridge/handlers/WallBeastBehavior.kt): the
//! Lumbridge Swamp Caves' holes in the wall (2058). A player stepping onto
//! one of seven tiles is stopped and faced to the nearest hole; the hole's
//! queued script grabs them (without a spiny or slayer helmet: two
//! animations, a 13 to 18 hit) or, with one, turns into the attackable wall
//! beast (7823) for 300 ticks.
//!
//! | original | here |
//! |---|---|
//! | `WallBeastBehavior.onCreation`, `onDeathFinished` | [`on_creation`], [`on_death_finished`] |
//! | `WallBeastNTrigger.defineAreaBorders` | [`BORDERS`] |
//! | `WallBeastNTrigger.areaEnter` and its two `queueScript` lambdas | [`area_enter`], [`run`] over [`Script`] |
//! | `findNearestNPC`, `isHelmetInEquipment` | [`find_nearest_npc`], [`is_helmet_in_equipment`] |
//!
//! Every call outside these bodies is a [`Host`] method with no default,
//! made in the original's order. Differential corpus: `fixtures/wall-beast`.

/// `NPCs.HOLE_IN_THE_WALL_2058`.
pub const HOLE: i32 = 2058;
/// `NPCs.WALL_BEAST_7823`.
pub const WALL_BEAST: i32 = 7823;
/// The behaviour's ids (`NPCBehavior(HOLE_IN_THE_WALL_2058, WALL_BEAST_7823)`).
pub const IDS: [i32; 2] = [HOLE, WALL_BEAST];
/// `isHelmetInEquipment`'s items, in its order: the spiny helmet, the slayer
/// helmet, the spiked helmet, the slayer helmet (e) and its charged form.
pub const HELMETS: [i32; 5] = [4551, 13263, 13105, 14636, 14637];
/// `defineAreaBorders()`: seven single tiles `[x1, y1, x2, y2]`, in order.
pub const BORDERS: [[i32; 4]; 7] = [
    [3161, 9546, 3161, 9546],
    [3164, 9555, 3164, 9555],
    [3162, 9573, 3162, 9573],
    [3198, 9553, 3198, 9553],
    [3198, 9571, 3198, 9571],
    [3215, 9559, 3215, 9559],
    [3216, 9587, 3216, 9587],
];
/// The MapArea's zone name (`simpleName + "MapArea"`).
pub const ZONE: &str = "WallBeastNTriggerMapArea";
/// The two lambdas' classes (`queueScript`'s scripts).
pub const BEAST_LAMBDA: &str =
    "content.region.misthalin.lumbridge.handlers.WallBeastNTrigger$areaEnter$1";
pub const PLAYER_LAMBDA: &str =
    "content.region.misthalin.lumbridge.handlers.WallBeastNTrigger$areaEnter$2";

/// What TimSort throws when the comparator breaks its contract (a large
/// enough repository of holes within a tile of each other).
pub const CONTRACT: &str = "java.lang.IllegalArgumentException";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A null dereference (a null location: Kotlin's parameter check).
    Null,
    /// A binding failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// What the two classes reach outside themselves.
pub trait Host {
    /// An entity.
    type N: Clone;
    /// `entity is Player`.
    fn is_player(&mut self, entity: &Self::N) -> Result<bool>;
    /// `Repository.npcs`, in its iteration order.
    fn npcs(&mut self) -> Result<Vec<Self::N>>;
    /// `npc.id`.
    fn npc_id(&mut self, npc: &Self::N) -> Result<i32>;
    /// `entity.location` (`None` for null).
    fn location(&mut self, entity: &Self::N) -> Result<Option<[i32; 3]>>;
    /// `self.walkRadius = radius`.
    fn set_walk_radius(&mut self, npc: &Self::N, radius: i32) -> Result<()>;
    /// `self.isNeverWalks = value`.
    fn set_never_walks(&mut self, npc: &Self::N, value: bool) -> Result<()>;
    /// `self.reTransform()`.
    fn re_transform(&mut self, npc: &Self::N) -> Result<()>;
    /// ContentAPI `inEquipment(player, id)` (amount 1).
    fn in_equipment(&mut self, player: &Self::N, id: i32) -> Result<bool>;
    /// ContentAPI `lock(entity, duration)`.
    fn lock(&mut self, entity: &Self::N, duration: i32) -> Result<()>;
    /// ContentAPI `stopWalk(entity)`.
    fn stop_walk(&mut self, entity: &Self::N) -> Result<()>;
    /// `entity.getPulseManager().current is MovementPulse`.
    fn current_is_movement(&mut self, entity: &Self::N) -> Result<bool>;
    /// `movementPulse.stop()` of that current pulse.
    fn stop_movement(&mut self, entity: &Self::N) -> Result<()>;
    /// ContentAPI `face(entity, location)` (duration -1: `faceLocation`).
    fn face(&mut self, entity: &Self::N, at: [i32; 3]) -> Result<()>;
    /// ContentAPI `queueScript(entity, delay, QueueStrength.STRONG)` with
    /// one of the two lambdas.
    fn queue_script(&mut self, entity: &Self::N, delay: i32, script: Script<Self::N>)
    -> Result<()>;
    /// ContentAPI `animate(entity, id)`.
    fn animate(&mut self, entity: &Self::N, id: i32) -> Result<()>;
    /// ContentAPI `delayScript(entity, ticks)` (the active script's next
    /// execution).
    fn delay_script(&mut self, entity: &Self::N, ticks: i32) -> Result<()>;
    /// ContentAPI `stopExecuting(entity)`: true (the scripts do not
    /// persist).
    fn stop_executing(&mut self, entity: &Self::N) -> Result<bool>;
    /// ContentAPI `transformNpc(npc, id, restoreTicks)`.
    fn transform_npc(&mut self, npc: &Self::N, id: i32, restore: i32) -> Result<()>;
    /// Kotlin's `(from until until).random()` over `Random.Default`.
    fn random_int(&mut self, from: i32, until: i32) -> Result<i32>;
    /// ContentAPI `impact(entity, amount, HitsplatType.NORMAL)`.
    fn impact(&mut self, entity: &Self::N, amount: i32) -> Result<()>;
}

/// Which of `areaEnter`'s two lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The hole's (`queueScript(nearbyWallbeast, 2, STRONG)`).
    Beast,
    /// The player's (`queueScript(entity, 2, STRONG)`).
    Player,
}

/// A queued lambda with what it captured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script<N> {
    pub side: Side,
    /// `nearbyWallbeast`.
    pub beast: N,
    /// `entity`.
    pub player: N,
}
impl<N> Script<N> {
    pub fn lambda(&self) -> &'static str {
        match self.side {
            Side::Beast => BEAST_LAMBDA,
            Side::Player => PLAYER_LAMBDA,
        }
    }
}

/// `onCreation(self)`.
pub fn on_creation<H: Host + ?Sized>(h: &mut H, npc: &H::N) -> Result<()> {
    h.set_walk_radius(npc, 0)?;
    h.set_never_walks(npc, true)
}

/// `onDeathFinished(self, entity)`.
pub fn on_death_finished<H: Host + ?Sized>(h: &mut H, npc: &H::N) -> Result<()> {
    h.re_transform(npc)
}

fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    // Location.getDistance: Int arithmetic, then sqrt of the double.
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// `findNearestNPC(location, npcId)`: the filtered repository sorted by
/// `(distance(a) - distance(b)).toInt()` (not transitive: JDK TimSort,
/// comparison for comparison), then the first.
pub fn find_nearest_npc<H: Host + ?Sized>(
    h: &mut H,
    location: [i32; 3],
    id: i32,
) -> Result<Option<H::N>> {
    let mut found = Vec::new();
    for npc in h.npcs()? {
        if h.npc_id(&npc)? == id {
            found.push(npc);
        }
    }
    // sortedWith: a collection of one or none is copied unsorted.
    if found.len() > 1 {
        crate::world::java_sort::sort(&mut found, |a, b| {
            let a = h.location(a)?.ok_or(Error::Null)?;
            let b = h.location(b)?.ok_or(Error::Null)?;
            // Double.toInt(): saturating, NaN to 0 (Rust's `as`).
            Ok((distance(a, location) - distance(b, location)) as i32)
        })
        .map_err(|e| match e {
            crate::world::java_sort::SortError::Compare(e) => e,
            // TimSort's "Comparison method violates its general contract!".
            crate::world::java_sort::SortError::Contract => Error::Binding(CONTRACT.into()),
        })?;
    }
    Ok(found.into_iter().next())
}

/// `isHelmetInEquipment(entity)`: the five helmets, short-circuited in order.
pub fn is_helmet_in_equipment<H: Host + ?Sized>(h: &mut H, player: &H::N) -> Result<bool> {
    for id in HELMETS {
        if h.in_equipment(player, id)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `areaEnter(entity)`.
pub fn area_enter<H: Host + ?Sized>(h: &mut H, entity: &H::N) -> Result<()> {
    if !h.is_player(entity)? {
        return Ok(());
    }
    // findNearestNPC's non-null location parameter.
    let at = h.location(entity)?.ok_or(Error::Null)?;
    let Some(beast) = find_nearest_npc(h, at, HOLE)? else {
        return Ok(());
    };
    h.lock(entity, 2)?;
    h.stop_walk(entity)?;
    if h.current_is_movement(entity)? {
        h.stop_movement(entity)?;
    }
    // face(entity, nearbyWallbeast.location): a non-null Node parameter.
    let to = h.location(&beast)?.ok_or(Error::Null)?;
    h.face(entity, to)?;
    h.queue_script(
        &beast,
        2,
        Script {
            side: Side::Beast,
            beast: beast.clone(),
            player: entity.clone(),
        },
    )?;
    h.queue_script(
        entity,
        2,
        Script {
            side: Side::Player,
            beast,
            player: entity.clone(),
        },
    )
}

/// One execution of a queued lambda at `stage`: its return (true stops it).
pub fn run<H: Host + ?Sized>(h: &mut H, script: &Script<H::N>, stage: i32) -> Result<bool> {
    let Script {
        side,
        beast,
        player,
    } = script;
    match side {
        Side::Beast => match stage {
            0 => {
                let anim = if is_helmet_in_equipment(h, player)? {
                    1805
                } else {
                    1806
                };
                h.animate(beast, anim)?;
                h.delay_script(beast, 1)?;
                Ok(false)
            }
            1 => {
                if is_helmet_in_equipment(h, player)? {
                    // Only a helmet lets the wall beast be attacked.
                    h.transform_npc(beast, WALL_BEAST, 300)?;
                    h.stop_executing(beast)
                } else {
                    h.animate(beast, 1807)?;
                    h.delay_script(beast, 4)?;
                    Ok(false)
                }
            }
            2 => {
                h.animate(beast, 1808)?;
                h.stop_executing(beast)
            }
            _ => h.stop_executing(beast),
        },
        Side::Player => match stage {
            0 => {
                if is_helmet_in_equipment(h, player)? {
                    return h.stop_executing(player);
                }
                h.lock(player, 5)?;
                h.delay_script(player, 1)?;
                Ok(false)
            }
            1 => {
                h.animate(player, 1810)?;
                h.delay_script(player, 4)?;
                Ok(false)
            }
            2 => {
                let amount = h.random_int(13, 19)?;
                h.impact(player, amount)?;
                h.animate(player, 1811)?;
                h.stop_executing(player)
            }
            _ => h.stop_executing(player),
        },
    }
}
