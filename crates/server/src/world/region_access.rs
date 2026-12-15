//! The region access handlers: the scenery option handlers (and the NPC
//! classes they spawn) that let a player walk into a training area.
//!
//! | Original | Here |
//! | --- | --- |
//! | `content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin` (the suits-of-armour gate 2143/2144 in front of the Cauldron of Thunder) | [`Class::TaverlyDungeon`], [`taverly_gate`] |
//! | `content.region.asgarnia.taverley.handlers.ArmourSuitNPC` (453: `init`, its 50-tick pulse, `clear`) | [`suit_init`], [`suit_pulse`], [`suit_clear`] |
//! | `content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin` (the main gate 190, the tree doors 1967/1968, the rocks 9316/9317, `getDestination`) | [`Class::GnomeStronghold`], [`gnome_handle`], [`charge_pulse`], [`destination`] |
//! | `content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener` (PluginInteraction for 1747/1746: `handle`, its MovementPulse's `pulse`) | [`ladder_handle`], [`ladder_pulse`] |
//!
//! Differential corpus: `fixtures/region-access` (oracle/region-access),
//! replayed by `tests/region_access.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.

/// The option handler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    TaverlyDungeon,
    GnomeStronghold,
}
impl Class {
    pub const ALL: [Class; 2] = [Class::TaverlyDungeon, Class::GnomeStronghold];
    /// The handler's class name.
    pub fn class(self) -> &'static str {
        match self {
            Class::TaverlyDungeon => TAVERLY_CLASS,
            Class::GnomeStronghold => GNOME_CLASS,
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::TaverlyDungeon => &[(2143, "option:open"), (2144, "option:open")],
            Class::GnomeStronghold => &[
                (190, "option:open"),
                (1967, "option:open"),
                (1968, "option:open"),
                (9316, "option:climb"),
                (9317, "option:climb"),
            ],
        }
    }
    /// The class by its scanned name.
    pub fn of_class(class: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == class)
    }
}

pub const TAVERLY_CLASS: &str = "content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin";
pub const GNOME_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin";
/// The anonymous pulses that give a gate or tree door its charge back.
pub const GNOME_GATE_PULSE_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin$2";
pub const GNOME_TREE_PULSE_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin$1";
/// `Skills.AGILITY`.
pub const AGILITY: i32 = 16;
pub const ROCKS_MESSAGE: &str = "You must be level 37 agility or higher to climb down the rocks.";
pub const SUIT_CLASS: &str = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC";
/// `ArmourSuitNPC.getIds()`.
pub const SUIT: i32 = 453;
/// The scenery `ArmourSuitNPC.clear` puts back at its spawn (rotation 1).
pub const SUIT_SCENERY: i32 = 818;
pub const SUIT_SCENERY_ROTATION: i32 = 1;
/// `Location.create(2887, 9829 + (i * 3), 0)`.
pub const SUIT_SPOTS: [[i32; 3]; 2] = [[2887, 9829, 0], [2887, 9832, 0]];
pub const SPAWNED_SUITS: &str = "spawned_suits";
pub const SUITS_MESSAGE: &str = "Suddenly the suit of armour comes to life!";
/// ArmourSuitNPC's pulse: `new Pulse(50, this)`.
pub const SUIT_PULSE_DELAY: i32 = 50;
/// The anonymous pulse's class name.
pub const SUIT_PULSE_CLASS: &str = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC$1";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scenery of the option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
    pub rotation: i32,
}

/// TaverlyDungeonPlugin's static `ARMOUR_SUITS` (shared by every player).
#[derive(Debug, Clone)]
pub struct Suits<N> {
    pub npcs: [Option<N>; 2],
}
impl<N> Default for Suits<N> {
    fn default() -> Self {
        Self { npcs: [None, None] }
    }
}

pub trait Host {
    type Npc: Clone;
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<[i32; 3]>;
    /// `player.getAttribute(key, false)`.
    fn attribute_bool(&mut self, key: &str) -> Result<bool>;
    /// `player.setAttribute(key, value)`.
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer unread).
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `npc.isActive()`.
    fn npc_active(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `NPC.create(id, location)`: the registered AbstractNPC's `construct`
    /// (ArmourSuitNPC's `AbstractNPC(id, location)`, walks on) or a plain
    /// NPC; not initialised.
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<Self::Npc>;
    /// `npc.init()`: the NPC's class's override ([`suit_init`] for an
    /// ArmourSuitNPC), else NPC.init.
    fn npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `super.init()`: NPC.init itself.
    fn npc_init_base(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `setRespawn(value)`.
    fn npc_set_respawn(&mut self, npc: &Self::Npc, value: bool) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(50, npc) { ... })`: the
    /// world pulser runs [`suit_pulse`] every 50 ticks while the NPC is
    /// active.
    fn submit_suit_pulse(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn npc_attack_player(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn npc_attacking(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `inCombat()`.
    fn npc_in_combat(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `super.clear()`: NPC.clear itself.
    fn npc_clear_base(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `getProperties().getSpawnLocation()`.
    fn npc_spawn_location(&mut self, npc: &Self::Npc) -> Result<[i32; 3]>;
    /// `RegionManager.getObject(location)`: the id of the object there.
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>>;
    /// `SceneryBuilder.remove(object)` of the object at the tile.
    fn remove_object(&mut self, at: [i32; 3]) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, location, rotation))` (type 10).
    fn add_object(&mut self, id: i32, at: [i32; 3], rotation: i32) -> Result<()>;
    /// `object.getCharge()` of the option's scenery.
    fn charge(&mut self, node: &Node) -> Result<i32>;
    /// `object.setCharge(charge)`.
    fn set_charge(&mut self, node: &Node, charge: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(4) { object.setCharge(1000) })`:
    /// the world pulser runs [`charge_pulse`] for the scenery after 4 ticks.
    fn submit_charge_pulse(&mut self, node: &Node, class: &'static str) -> Result<()>;
    /// `SceneryBuilder.replace(object, object.transform(id), ticks)`.
    fn replace_for(&mut self, node: &Node, id: i32, ticks: i32) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, location), ticks)` (type 10,
    /// rotation 0).
    fn add_for(&mut self, id: i32, at: [i32; 3], ticks: i32) -> Result<()>;
    /// `Pathfinder.find(player, end).walk(player)`.
    fn find_walk(&mut self, end: [i32; 3]) -> Result<()>;
    /// `AgilityHandler.walk(player, courseIndex, start, end, new
    /// Animation(animation), experience, null)`.
    fn agility_walk(
        &mut self,
        course_index: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        experience: f64,
    ) -> Result<()>;
    /// `player.getSkills().hasLevel(skill, level)`.
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool>;
    /// `ForceMovement.run(player, start, end, Animation.create(startAnim),
    /// Animation.create(anim), Direction.SOUTH, pathSpeed)
    /// .setEndAnimation(Animation.RESET)`.
    fn force_move_south(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        path_speed: i32,
    ) -> Result<()>;
}

/// The class's `handle(player, node, option)`.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    class: Class,
    suits: &mut Suits<H::Npc>,
    node: &Node,
) -> Result<bool> {
    match class {
        Class::TaverlyDungeon => taverly_gate(h, suits, node),
        Class::GnomeStronghold => gnome_handle(h, node),
    }
}

/// GnomeStrongholdPlugin's `handle`: always true.
pub fn gnome_handle<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    match node.id {
        9316 | 9317 => {
            let here = h.player_location()?;
            let scale = here[1] <= node.location[1];
            let [x, y, z] = node.location;
            let end = if scale {
                [x + 3, y + 6, z]
            } else {
                [x - 3, y - 6, z]
            };
            if !h.has_level(AGILITY, 37)? {
                h.message(ROCKS_MESSAGE)?;
                return Ok(true);
            }
            let here = h.player_location()?;
            let animation = if scale { 1148 } else { 740 };
            h.force_move_south(here, end, animation, 13)?;
        }
        1967 | 1968 => {
            // openTreeDoor.
            if h.charge(node)? == 88 {
                return Ok(true);
            }
            h.set_charge(node, 88)?;
            let open = if node.id == 1967 { 1969 } else { 1970 };
            h.replace_for(node, open, 4)?;
            let here = h.player_location()?;
            let dy = if h.player_location()?[1] <= 3491 {
                2
            } else {
                -2
            };
            h.agility_walk(-1, here, [here[0], here[1] + dy, here[2]], 1426, 0.0)?;
            h.submit_charge_pulse(node, GNOME_TREE_PULSE_CLASS)?;
        }
        190 => {
            // openGates.
            if h.charge(node)? == 0 {
                return Ok(true);
            }
            h.set_charge(node, 0)?;
            h.replace_for(node, 191, 4)?;
            h.add_for(192, [2462, 3383, 0], 4)?;
            let (start, end) = ([2461, 3382, 0], [2461, 3385, 0]);
            let end = if h.player_location()?[1] > node.location[1] {
                start
            } else {
                end
            };
            h.find_walk(end)?;
            h.submit_charge_pulse(node, GNOME_GATE_PULSE_CLASS)?;
        }
        _ => {}
    }
    Ok(true)
}

/// The body of GnomeStrongholdPlugin's anonymous pulses: the scenery's
/// charge back to 1000; done.
pub fn charge_pulse<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    h.set_charge(node, 1000)?;
    Ok(true)
}

/// The class's `getDestination(player, node)` (the player's location, when
/// there is a player): OptionHandler's null for TaverlyDungeonPlugin;
/// GnomeStrongholdPlugin's gate side (a destination asked without a player
/// is answered as from the north, where the original would throw).
pub fn destination(class: Class, node: &Node, player: Option<[i32; 3]>) -> Option<[i32; 3]> {
    match class {
        Class::TaverlyDungeon => None,
        // GnomeStrongholdPlugin: the main gate's side.
        Class::GnomeStronghold => match (node.id, player) {
            (190, Some(p)) if p[1] < node.location[1] => Some([2461, 3382, 0]),
            (190, _) => Some([2461, 3385, 0]),
            _ => None,
        },
    }
}

/// TaverlyDungeonPlugin's `handle`: from the west, the first open brings
/// the suits that are gone to life (they attack the player) and stops; the
/// next walks through the gate.
pub fn taverly_gate<H: Host + ?Sized>(
    h: &mut H,
    suits: &mut Suits<H::Npc>,
    node: &Node,
) -> Result<bool> {
    if !matches!(node.id, 2143 | 2144) {
        return Ok(false);
    }
    if h.player_location()?[0] < node.location[0] && !h.attribute_bool(SPAWNED_SUITS)? {
        let mut alive = true;
        for (i, spot) in SUIT_SPOTS.into_iter().enumerate() {
            let gone = match &suits.npcs[i] {
                None => true,
                Some(npc) => !h.npc_active(npc)?,
            };
            if gone {
                let npc = h.npc_create(SUIT, spot)?;
                suits.npcs[i] = Some(npc.clone());
                h.npc_init(&npc)?;
                h.npc_attack_player(&npc)?;
                if h.object_at(spot)?.is_some() {
                    h.remove_object(spot)?;
                }
                alive = false;
            }
        }
        if !alive {
            h.set_attribute_bool(SPAWNED_SUITS, true)?;
            h.message(SUITS_MESSAGE)?;
            return Ok(true);
        }
    }
    h.remove_attribute(SPAWNED_SUITS)?;
    h.autowalk(node)?;
    Ok(true)
}

/// ArmourSuitNPC's `init()`: `super.init()`, no respawn, and its pulse.
pub fn suit_init<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.npc_init_base(npc)?;
    h.npc_set_respawn(npc, false)?;
    h.submit_suit_pulse(npc)
}

/// The body of ArmourSuitNPC's pulse (`pulse()`): a suit that is neither
/// attacking nor in combat is cleared, which ends the pulse.
pub fn suit_pulse<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    if !h.npc_attacking(npc)? && !h.npc_in_combat(npc)? {
        suit_clear(h, npc)?;
        return Ok(true);
    }
    Ok(false)
}

/// ArmourSuitNPC's `clear()`: `super.clear()`, then the suit's scenery back
/// at its spawn location.
pub fn suit_clear<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.npc_clear_base(npc)?;
    let at = h.npc_spawn_location(npc)?;
    h.add_object(SUIT_SCENERY, at, SUIT_SCENERY_ROTATION)
}

pub const LADDER_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener";
/// `PluginInteraction(Scenery.LADDER_1747, Scenery.LADDER_1746)`.
pub const LADDERS: [i32; 2] = [1747, 1746];
/// `ClimbActionHandler.CLIMB_UP` and `CLIMB_DOWN`.
pub const CLIMB_UP: i32 = 828;
pub const CLIMB_DOWN: i32 = 827;

/// The listener's MovementPulse: the ladder it faces, the climb's
/// animation and destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LadderClimb {
    pub ladder: [i32; 3],
    pub animation: i32,
    pub destination: [i32; 3],
}

/// What GnomeStrongholdLadderListener asks of the world.
pub trait LadderHost {
    fn interaction_locked(&mut self) -> Result<bool>;
    fn movement_locked(&mut self) -> Result<bool>;
    /// `player.pulseManager.run(MovementPulse(player, node, null, { approach }))`.
    fn run_movement_pulse(
        &mut self,
        node: &Node,
        approach: [i32; 3],
        climb: LadderClimb,
    ) -> Result<()>;
    /// `player.faceLocation(location)`.
    fn face_location(&mut self, at: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climb(player, animation, destination)`.
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()>;
}

/// Whether the listener's `handle` answers for this node (`climbingUp ||
/// climbingDown`): the lower 1747 or the upper 1746 at 2408,3435.
pub fn ladder_is_this(node: &Node) -> bool {
    (node.id == 1747 && node.location == [2408, 3435, 0])
        || (node.id == 1746 && node.location == [2408, 3435, 1])
}

/// GnomeStrongholdLadderListener.handle(player, node): only the lower 1747
/// and the upper 1746 at 2408,3435 answer (false elsewhere, so the option
/// handler runs); a locked player is refused (true).
pub fn ladder_handle<H: LadderHost + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    if !ladder_is_this(node) {
        return Ok(false);
    }
    let up = node.id == 1747;
    if h.interaction_locked()? || h.movement_locked()? {
        return Ok(true);
    }
    let (lower_landing, upper_landing) = ([2408, 3434, 0], [2408, 3436, 1]);
    let (approach, destination, animation) = if up {
        (lower_landing, upper_landing, CLIMB_UP)
    } else {
        (upper_landing, lower_landing, CLIMB_DOWN)
    };
    h.run_movement_pulse(
        node,
        approach,
        LadderClimb {
            ladder: node.location,
            animation,
            destination,
        },
    )?;
    Ok(true)
}

/// The MovementPulse's `pulse()`: face the ladder, climb; finished.
pub fn ladder_pulse<H: LadderHost + ?Sized>(h: &mut H, climb: &LadderClimb) -> Result<bool> {
    h.face_location(climb.ladder)?;
    h.climb(climb.animation, climb.destination)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_round_trip() {
        for class in Class::ALL {
            assert_eq!(Class::of_class(class.class()), Some(class));
        }
        assert_eq!(Class::of_class("x"), None);
    }
}
