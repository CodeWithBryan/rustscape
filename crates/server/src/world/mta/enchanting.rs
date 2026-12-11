//! `impl/EnchantingZone`: the Enchantment Chamber (its zone, the shape
//! piles, the orb hole, the dragonstone spawns, the bonus shape pulse).
use super::{Cont, Host, Result, Room, WorldPulse};

pub const CLASS: &str = "content.minigame.mta.impl.EnchantingZone";
pub const NAME: &str = "Enchantment Chamber";
pub const ITEMS: [i32; 6] = [6899, 6898, 6900, 6901, 6903, 6902];
/// `configure`'s borders (zero-plane check on).
pub const BORDERS: [i32; 5] = [3335, 9612, 3389, 9663, 0];
pub const GUARDIAN: i32 = 3100;
pub const GUARDIAN_AT: super::Loc = [3361, 9647, 0];
/// The orb hole, the orb, the dragonstone.
pub const HOLE: i32 = 10803;
pub const ORB: i32 = 6902;
pub const DRAGONSTONE: i32 = 6903;
pub const PULSE_DELAY: i32 = 36;
pub const INTERFACE: i32 = 195;
/// `RUNES`: three of each.
pub const RUNES: [i32; 3] = [560, 565, 564];
/// `STONES`: the dragonstones' spawns.
pub const STONES: [super::Loc; 6] = [
    [3354, 9645, 0],
    [3353, 9635, 0],
    [3359, 9632, 0],
    [3375, 9633, 0],
    [3374, 9643, 0],
    [3373, 9651, 0],
];
pub const ORB_ATTRIBUTE: &str = "mta-orb";

/// `Shapes`, in ordinal order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Cube,
    Cylinder,
    Pentamid,
    Icosahedron,
}
impl Shape {
    pub const ALL: [Shape; 4] = [
        Shape::Cube,
        Shape::Cylinder,
        Shape::Pentamid,
        Shape::Icosahedron,
    ];
    pub fn object(self) -> i32 {
        match self {
            Shape::Cube => 10799,
            Shape::Cylinder => 10800,
            Shape::Pentamid => 10802,
            Shape::Icosahedron => 10801,
        }
    }
    pub fn item(self) -> i32 {
        match self {
            Shape::Cube => 6899,
            Shape::Cylinder => 6898,
            Shape::Pentamid => 6901,
            Shape::Icosahedron => 6900,
        }
    }
    pub fn child(self) -> i32 {
        1 + self as i32
    }
    pub fn name(self) -> &'static str {
        match self {
            Shape::Cube => "CUBE",
            Shape::Cylinder => "CYLINDER",
            Shape::Pentamid => "PENTAMID",
            Shape::Icosahedron => "ICOSAHEDRON",
        }
    }
    pub fn for_item(id: i32) -> Option<Shape> {
        Self::ALL.into_iter().find(|s| s.item() == id)
    }
    pub fn for_id(id: i32) -> Option<Shape> {
        Self::ALL.into_iter().find(|s| s.object() == id)
    }
}

/// The room's statics.
#[derive(Clone, Debug)]
pub struct Statics<P, N> {
    pub players: Vec<P>,
    pub guardian: Option<N>,
    /// `BONUS_SHAPE` (drawn at the class's load: [`class_load`]).
    pub bonus: Option<Shape>,
}
impl<P, N> Default for Statics<P, N> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
            guardian: None,
            bonus: None,
        }
    }
}

fn st<H: Host>(h: &mut H) -> &mut Statics<H::P, H::N> {
    &mut h.statics().enchanting
}

/// The class's static initialiser: `BONUS_SHAPE = getRandomElement(...)`.
pub fn class_load<H: Host>(h: &mut H) -> Result<()> {
    let pick = Shape::ALL[h.random(4)? as usize];
    st(h).bonus = Some(pick);
    Ok(())
}

/// `configure()`.
pub fn configure<H: Host>(h: &mut H) -> Result<()> {
    h.pulse_stop(WorldPulse::Enchanting)?;
    h.register_borders(Room::Enchanting, BORDERS, true)
}

/// `Shapes.forItem(item) == BONUS_SHAPE` for EnchantSpell: none when the
/// item is no shape.
pub fn shape_is_bonus<H: Host>(h: &mut H, item: i32) -> Option<bool> {
    let bonus = st(h).bonus;
    Shape::for_item(item).map(|s| Some(s) == bonus)
}

/// The pulse's `pulse()`.
pub fn pulse<H: Host>(h: &mut H) -> Result<bool> {
    if st(h).players.is_empty() {
        return Ok(true);
    }
    let shape = loop {
        let s = Shape::ALL[h.random(4)? as usize];
        if Some(s) != st(h).bonus {
            break s;
        }
    };
    st(h).bonus = Some(shape);
    let players = st(h).players.clone();
    for p in players {
        if !h.is_active(&p)? {
            continue;
        }
        set_as_bonus(h, &p, shape)?;
    }
    if let Some(g) = st(h).guardian.clone() {
        let name = shape.name().to_lowercase().replace('_', " ");
        h.npc_chat(
            &g,
            &format!("The bonus shape has changed to the {}.", name.trim()),
        )?;
    }
    Ok(false)
}

/// `Shapes.setAsBonus(player)`.
pub fn set_as_bonus<H: Host>(h: &mut H, p: &H::P, shape: Shape) -> Result<()> {
    for s in Shape::ALL {
        h.send_interface_config(p, INTERFACE, s.child(), true)?;
    }
    h.send_interface_config(p, INTERFACE, shape.child(), false)
}

/// `enter(entity)` for a player (then MTAZone's).
pub fn enter<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    enter_npc(h)?;
    if !st(h).players.contains(p) {
        st(h).players.push(p.clone());
        if !h.pulse_running(WorldPulse::Enchanting)? {
            h.pulse_start(WorldPulse::Enchanting)?;
        }
        create_ground_spawns(h, p)?;
        let bonus = st(h).bonus.ok_or(super::Error::Null)?;
        set_as_bonus(h, p, bonus)?;
        super::update(h, p, Room::Enchanting)?;
    }
    super::zone_enter(h, p, Room::Enchanting)
}

/// `enter(entity)` for an NPC: only the guardian lookup.
pub fn enter_npc<H: Host>(h: &mut H) -> Result<bool> {
    if st(h).guardian.is_none() {
        let g = h.find_npc(GUARDIAN_AT, GUARDIAN, 20)?;
        st(h).guardian = g;
    }
    Ok(true)
}

/// `leave(entity, logout)` for a player.
pub fn leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if let Some(i) = st(h).players.iter().position(|q| q == p) {
        st(h).players.remove(i);
    }
    super::zone_leave(h, p, Room::Enchanting, logout)
}

/// `interact(e, target, option)` for a player.
pub fn interact<H: Host>(h: &mut H, p: &H::P, target: i32) -> Result<bool> {
    if let Some(shape) = Shape::for_id(target) {
        take(h, p, shape)?;
        return Ok(true);
    }
    if target == HOLE {
        deposit(h, p)?;
        return Ok(true);
    }
    super::zone_interact(h, p, Room::Enchanting, target)
}

/// `createGroundSpawns(player)`.
pub fn create_ground_spawns<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if let Some(items) = h.spawns(p)?.clone() {
        for item in &items {
            h.ground_set_dropper(item, p)?;
        }
        return Ok(());
    }
    *h.spawns(p)? = Some(Vec::new());
    for at in STONES {
        let item = h.ground_dragonstone(p, at)?;
        if let Some(list) = h.spawns(p)?.as_mut() {
            list.push(item.clone());
        }
        h.ground_create(&item)?;
    }
    Ok(())
}

/// The dragonstones' `getRespawnPulse`'s delay: 45 in dev mode, else
/// `random(700, 800)`.
pub fn respawn_delay<H: Host>(h: &mut H) -> Result<i32> {
    if h.dev_mode()? {
        return Ok(45);
    }
    Ok(700 + h.random(100)?)
}

/// `deposit(player)`.
fn deposit<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if !h.contains_item(p, Cont::Inventory, ORB, 1)? {
        return h.message(p, "You don't have any orbs to deposit.");
    }
    let amount = h.amount(p, Cont::Inventory, ORB)?;
    h.animate(p, 832)?;
    h.remove(p, Cont::Inventory, ORB, amount)?;
    let mut prev = h.attr_int(p, ORB_ATTRIBUTE, 0)?.wrapping_add(amount);
    if prev >= 20 {
        prev = 0;
        let rune = RUNES[h.random(3)? as usize];
        h.add_or_drop(p, rune, 3)?;
        h.send_dialogue(
            p,
            &["Congratulations! You've been rewarded with an item for your efforts."],
        )?;
    }
    h.set_attr_int(p, ORB_ATTRIBUTE, prev)
}

/// `Shapes.take(player, object)`.
fn take<H: Host>(h: &mut H, p: &H::P, shape: Shape) -> Result<()> {
    if !h.has_space_for(p, Cont::Inventory, shape.item(), 1)? {
        return h.message(p, "You have no space left in your inventory.");
    }
    h.lock(p, 1)?;
    h.add(p, Cont::Inventory, shape.item(), 1)?;
    h.animate(p, 827)
}
