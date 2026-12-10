//! The guild doors: `MiningGuildPlugin`, `FishingGuild`, `ChefGuildDoorPlugin`,
//! `RangingGuildPlugin`, `WizardGuildPlugin`, `WarriorsGuild`,
//! `HeroGuildPlugin` (their scenery option handlers: `handle`, the scenery
//! keys `newInstance` puts on definitions, and RangingGuildPlugin's and
//! ChefGuildDoorPlugin's `getDestination`) and the `ChampionsGuildDoor`
//! listener.
//!
//! Only each class's scenery handlers are this port. Their dialogues, NPC
//! option handlers, interfaces, the archery competition and
//! HeroGuildPlugin's JewelleryRechargePlugin are other content
//! (docs/guild-doors.md).
//!
//! Differential corpus: `fixtures/guild-doors` (oracle/guild-doors),
//! replayed by `tests/guild_doors.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.

/// The classes with scenery handlers, in this module's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guild {
    Mining,
    Fishing,
    Cooking,
    Ranging,
    Wizards,
    Warriors,
    Heroes,
}
impl Guild {
    pub const ALL: [Guild; 7] = [
        Guild::Mining,
        Guild::Fishing,
        Guild::Cooking,
        Guild::Ranging,
        Guild::Wizards,
        Guild::Warriors,
        Guild::Heroes,
    ];
    /// The scanned class name.
    pub fn class(self) -> &'static str {
        match self {
            Guild::Mining => "content.region.asgarnia.falador.handlers.MiningGuildPlugin",
            Guild::Fishing => "content.region.kandarin.guilds.FishingGuild",
            Guild::Cooking => "content.region.misthalin.varrock.handlers.ChefGuildDoorPlugin",
            Guild::Ranging => "content.region.kandarin.seers.handlers.RangingGuildPlugin",
            Guild::Wizards => "content.region.kandarin.guilds.WizardGuildPlugin",
            Guild::Warriors => "content.region.asgarnia.burthorpe.handlers.wguild.WarriorsGuild",
            Guild::Heroes => "content.region.asgarnia.burthorpe.handlers.HeroGuildPlugin",
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Guild::Mining => &[
                (2113, "option:climb-down"),
                (30941, "option:climb-up"),
                (2112, "option:open"),
                (35783, "option:climb-down"),
            ],
            Guild::Fishing => &[(2025, "option:open")],
            Guild::Cooking => &[(2712, "option:open"), (26810, "option:open")],
            Guild::Ranging => &[
                (2514, "option:open"),
                (2511, "option:climb-up"),
                (2512, "option:climb-down"),
                (2513, "option:fire-at"),
            ],
            Guild::Wizards => &[
                (1600, "option:open"),
                (1601, "option:open"),
                (2154, "option:open"),
                (2155, "option:open"),
                (1722, "option:climb-up"),
            ],
            Guild::Warriors => &[(15653, "option:open"), (1530, "option:open")],
            Guild::Heroes => &[(2624, "option:open"), (2625, "option:open")],
        }
    }
    /// The class by its scanned name.
    pub fn of_class(class: &str) -> Option<Guild> {
        Guild::ALL.into_iter().find(|g| g.class() == class)
    }
}

/// `ChampionsGuildDoor`, an InteractionListener.
pub const CHAMPIONS_CLASS: &str = "content.region.misthalin.varrock.handlers.ChampionsGuildDoor";
/// Its one registration: `on(Scenery.DOOR_1805, IntType.SCENERY, "open")`.
pub const CHAMPIONS_DOOR: i32 = 1805;
/// The registration's lambda.
pub const CHAMPIONS_LAMBDA: &str =
    "content.region.misthalin.varrock.handlers.ChampionsGuildDoor$defineListeners$1";

/// `Skills` constants the doors read.
pub const ATTACK: i32 = 0;
pub const STRENGTH: i32 = 2;
pub const RANGE: i32 = 4;
pub const MAGIC: i32 = 6;
pub const COOKING: i32 = 7;
pub const FISHING: i32 = 10;
pub const MINING: i32 = 14;

/// ChefGuildDoorPlugin's `ENTRANCE_ITEMS`: the chef's hat, the cooking
/// cape and its trimmed form, Varrock armour 3.
pub const ENTRANCE_ITEMS: [i32; 4] = [1949, 9801, 9802, 11758];
/// `VARROCK_ARMOUR_3`.
pub const VARROCK_ARMOUR_3: i32 = 11758;
/// `EquipmentContainer.SLOT_WEAPON`.
pub const SLOT_WEAPON: i32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scenery of the option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
}

/// A dialogue key: `open(int, ...)` or `open(String, ...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Id(i32),
    Name(&'static str),
}

/// An argument of `DialogueInterpreter.open`.
#[derive(Debug, Clone)]
pub enum Arg<N> {
    /// An NPC `NPC.create` made.
    Npc(N),
    /// The scenery of the option.
    Scenery(Node),
    Int(i32),
    Bool(bool),
    Text(&'static str),
}

/// What the doors ask of the world, for the player of the option.
pub trait Host {
    /// An NPC `NPC.create` makes.
    type Npc: Clone;
    /// `player.getLocation()`.
    fn location(&mut self) -> Result<[i32; 3]>;
    /// ContentAPI `getDynLevel(player, skill)`.
    fn dyn_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().getLevel(skill)`.
    fn level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().getDynamicLevels()[skill]`.
    fn dynamic_levels(&mut self, skill: i32) -> Result<i32>;
    /// `player.getEquipment().containsAtLeastOneItem(items...)`.
    fn contains_at_least_one(&mut self, ids: &[i32]) -> Result<bool>;
    /// `player.getEquipment().containsItem(new Item(id))`.
    fn equipment_contains(&mut self, id: i32) -> Result<bool>;
    /// `player.getEquipment().get(slot)`: the item's id, if any.
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `item.getDefinition().getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `interpreter.sendDialogues(npcId, (FacialExpression) null, lines...)`.
    fn send_dialogues(&mut self, npc: i32, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogue(lines...)`.
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, location: [i32; 3]) -> Result<Self::Npc>;
    /// `interpreter.open(key, args...)`; its answer is not read.
    fn open_dialogue(&mut self, key: Key, args: &[Arg<Self::Npc>]) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)`; its answer is not read.
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `DoorActionHandler.handleAutowalkDoorWithLocation(player, door, end)`.
    fn autowalk_with(&mut self, door: &Node, end: [i32; 3]) -> Result<()>;
    /// ContentAPI `handleDoor(player, door)`.
    fn handle_door(&mut self, door: &Node) -> Result<()>;
    /// `DoorActionHandler.getDestination(player, door)`.
    fn door_destination(&mut self, door: &Node) -> Result<[i32; 3]>;
    /// `door.getDefinition().hasAction(action)`.
    fn has_action(&mut self, door: &Node, action: &str) -> Result<bool>;
    /// `ClimbActionHandler.climb(player, animation, destination)` (no
    /// messages); `None` is a null animation.
    fn climb(&mut self, animation: Option<i32>, destination: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climbLadder(player, ladder, option)`; its answer
    /// is not read.
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()>;
    /// `player.getMusicPlayer().unlock(id)`.
    fn music_unlock(&mut self, id: i32) -> Result<()>;
    /// `player.getQuestRepository().getPoints()`.
    fn quest_points(&mut self) -> Result<i32>;
    /// `player.getQuestRepository().isComplete(quest)`, by the `Quests`
    /// constant's name.
    fn is_quest_complete(&mut self, quest: &str) -> Result<bool>;
    /// ContentAPI `hasRequirement(player, quest)` (its message on).
    fn has_requirement(&mut self, quest: &str) -> Result<bool>;
    /// `player.sendMessage(text)` and
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.getArcheryTargets()`.
    fn archery_targets(&mut self) -> Result<i32>;
    /// `player.getPulseManager().run(new ArcheryCompetitionPulse(player, target))`.
    fn run_archery_pulse(&mut self, target: &Node) -> Result<()>;
    /// `player.setAttribute("ladder", node)`.
    fn set_ladder_attribute(&mut self, ladder: &Node) -> Result<()>;
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
}

/// `Location.withinDistance(other, dist)`: the same plane and a Euclidean
/// distance of at most `dist`.
pub fn within_distance(at: [i32; 3], other: [i32; 3], dist: i32) -> bool {
    if other[2] != at[2] {
        return false;
    }
    let dx = at[0].wrapping_sub(other[0]);
    let dy = at[1].wrapping_sub(other[1]);
    let squared = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
    f64::from(squared).sqrt() <= f64::from(dist)
}

/// `MapDistance.RENDERING.distance`, withinDistance's default.
const RENDERING: i32 = 15;

/// The class's `handle(player, node, option)`.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    guild: Guild,
    node: &Node,
    option: &str,
) -> Result<bool> {
    match guild {
        Guild::Mining => mining(h, node, option),
        Guild::Fishing => fishing(h, node, option),
        Guild::Cooking => cooking(h, node),
        Guild::Ranging => ranging(h, node, option),
        Guild::Wizards => wizards(h, node, option),
        Guild::Warriors => warriors(h, node, option),
        Guild::Heroes => heroes(h, node, option),
    }
}

/// The class's `getDestination(player, node)`: OptionHandler's null for the
/// classes without an override.
pub fn destination<H: Host + ?Sized>(
    h: &mut H,
    guild: Guild,
    node: &Node,
) -> Result<Option<[i32; 3]>> {
    match guild {
        Guild::Cooking => h.door_destination(node).map(Some),
        Guild::Ranging => {
            if h.has_action(node, "open")? {
                if node.id == 2514 {
                    return Ok(Some(if h.location()?[1] >= 3438 {
                        [2657, 3439, 0]
                    } else {
                        [2659, 3437, 0]
                    }));
                }
                return h.door_destination(node).map(Some);
            }
            if node.id == 2513 {
                return Ok(Some([2673, 3420, 0]));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// The dwarf's refusal: `open(382, NPC.create(382, Location.create(0, 0, 0)), 1)`.
fn dwarf<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let npc = h.npc_create(382, [0, 0, 0])?;
    h.open_dialogue(Key::Id(382), &[Arg::Npc(npc), Arg::Int(1)])
}

/// `MiningGuildPlugin.handle`.
fn mining<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    if option == "climb-down" {
        if within_distance(h.location()?, [3021, 3343, 1], 2) {
            h.climb(Some(0), [3017, 3343, 0])?;
            return Ok(true);
        }
        if within_distance(h.location()?, [3019, 3339, 0], 4) {
            if h.dyn_level(MINING)? < 60 {
                dwarf(h)?;
                return Ok(true);
            }
            h.climb(Some(828), [3021, 9739, 0])?;
            return Ok(true);
        }
        h.climb_ladder(node, option)?;
        return Ok(true);
    }
    if option == "open" {
        if h.dyn_level(MINING)? < 60 {
            dwarf(h)?;
            return Ok(true);
        }
        h.autowalk(node)?;
    }
    if option == "climb-up" {
        if within_distance(h.location()?, [3019, 9739, 0], RENDERING) {
            h.climb(Some(828), [3017, 3339, 0])?;
        } else {
            h.climb_ladder(node, "climb-up")?;
        }
    }
    Ok(true)
}

/// `FishingGuild.handle`.
fn fishing<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    if option == "open" && node.id == 2025 {
        if h.dynamic_levels(FISHING)? < 68
            && within_distance(h.location()?, [2611, 3394, 0], RENDERING)
        {
            h.send_dialogues(
                308,
                &[
                    "Hello, I'm afraid only the top fishers are allowed to use",
                    "our premier fishing facilities.",
                ],
            )?;
            return Ok(true);
        }
        h.autowalk(node)?;
    }
    Ok(true)
}

/// `ChefGuildDoorPlugin.handle`.
fn cooking<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    const CHEF_NPC: i32 = 847;
    match node.id {
        2712 => {
            if h.level(COOKING)? < 32 {
                if !h.contains_at_least_one(&ENTRANCE_ITEMS)? {
                    h.send_dialogues(
                        CHEF_NPC,
                        &[
                            "Sorry. Only the finest chefs are allowed in here.",
                            "Get your cooking level up to 32 and come back",
                            "wearing a chef's hat.",
                        ],
                    )?;
                } else {
                    h.send_dialogues(
                        CHEF_NPC,
                        &[
                            "Sorry. Only the finest chefs are allowed in here.",
                            "Get your cooking level up to 32.",
                        ],
                    )?;
                }
                return Ok(true);
            } else if !h.contains_at_least_one(&ENTRANCE_ITEMS)? && h.location()?[1] <= 3443 {
                h.send_dialogues(
                    CHEF_NPC,
                    &[
                        "You can't come in here unless you're wearing a chef's",
                        "hat or something like that.",
                    ],
                )?;
                return Ok(true);
            } else {
                if h.contains_at_least_one(&[VARROCK_ARMOUR_3])? {
                    h.send_dialogues(
                        847,
                        &["My word! A master explorer of Varrock! Come in, come in! You are more than welcome in here, my friend!"],
                    )?;
                }
                h.autowalk(node)?;
            }
        }
        26810 => {
            if !h.contains_at_least_one(&[VARROCK_ARMOUR_3])? && h.location()?[0] <= 3143 {
                h.send_dialogues(
                    CHEF_NPC,
                    &["The bank's closed. You just can't get the staff these days."],
                )?;
            } else {
                h.autowalk(node)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `RangingGuildPlugin.handle`.
fn ranging<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    let id = node.id;
    match option {
        "fire-at" => {
            if h.archery_targets()? <= 0 {
                h.send_dialogues(
                    693,
                    &[
                        "Sorry, you may only use the targets for the",
                        "competition, not for practicing.",
                    ],
                )?;
                return Ok(true);
            }
            let refused = !h.equipment_contains(882)? || {
                match h.equipment_get(SLOT_WEAPON)? {
                    None => true,
                    Some(_) => {
                        let weapon = h.equipment_get(SLOT_WEAPON)?.ok_or(Error::Null)?;
                        let name = h.item_name(weapon)?.to_lowercase();
                        !name.contains("shortbow") && {
                            let weapon = h.equipment_get(SLOT_WEAPON)?.ok_or(Error::Null)?;
                            !h.item_name(weapon)?.to_lowercase().contains("longbow")
                        }
                    }
                }
            };
            if refused {
                h.message("You must have bronze arrows and a bow equipped.")?;
                return Ok(true);
            }
            h.run_archery_pulse(node)?;
        }
        "open" => {
            if id == 2514 {
                if h.location()?[1] >= 3438 && h.static_level(RANGE)? < 40 {
                    h.send_dialogue(&["You need a Ranging level of 40 to enter here."])?;
                    return Ok(true);
                }
                let end = if h.location()?[1] >= 3438 {
                    [2659, 3437, 0]
                } else {
                    [2657, 3439, 0]
                };
                h.autowalk_with(node, end)?;
            }
        }
        "climb-up" => {
            if id == 2511 {
                h.set_ladder_attribute(node)?;
                h.open_interface(564)?;
            }
        }
        "climb-down" if id == 2512 => {
            h.climb(None, [2668, 3427, 0])?;
        }
        _ => {}
    }
    Ok(true)
}

/// `WizardGuildPlugin.handle` for a scenery node.
fn wizards<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    let id = node.id;
    match option {
        "climb-up" => {
            if id == 1722 {
                if node.location == [2590, 3089, 0] {
                    h.climb(None, [2591, 3092, 1])?;
                } else {
                    h.climb_ladder(node, option)?;
                }
            }
        }
        "open" => match id {
            1600 | 1601 => {
                if h.dyn_level(MAGIC)? < 66 {
                    h.send_dialogue(&["You need a Magic level of at least 66 to enter."])?;
                    return Ok(true);
                }
                h.autowalk(node)?;
            }
            2155 | 2154 => {
                h.send_dialogues(
                    460,
                    &[
                        "You can't attack the Zombies in the room, my Zombies",
                        "are for magic target practice only and should be",
                        "attacked from the other side of the fence.",
                    ],
                )?;
            }
            _ => {}
        },
        "teleport" => {
            if !h.is_quest_complete("RUNE_MYSTERIES")? {
                h.message(
                    "You need to have completed the Rune Mysteries Quest to use this feature.",
                )?;
                return Ok(true);
            }
            // EssenceTeleport.teleport(((NPC) node), player): a scenery is
            // not an NPC.
            return Err(Error::Cast);
        }
        _ => {}
    }
    Ok(true)
}

/// `WarriorsGuild.canEnter(player)`.
fn can_enter<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    Ok(h.static_level(ATTACK)?
        .wrapping_add(h.static_level(STRENGTH)?)
        >= 130
        || h.static_level(ATTACK)? == 99
        || h.static_level(STRENGTH)? == 99)
}

/// `WarriorsGuild.handle` for a scenery node.
fn warriors<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    match node.id {
        15653 | 1530 => {
            if node.id == 1530 && node.location != [2837, 3549, 0] {
                h.handle_door(node)?;
                return Ok(true);
            }
            if can_enter(h)? {
                h.music_unlock(634)?;
                h.autowalk(node)?;
            } else {
                h.send_dialogues(4285, &["You not pass. You too weedy."])?;
            }
        }
        _ => match option {
            "claim-shield" => {
                h.open_dialogue(Key::Id(4287), &[Arg::Scenery(*node), Arg::Bool(true)])?;
            }
            "claim-tokens" => {
                h.open_dialogue(Key::Name("wg:claim-tokens"), &[Arg::Int(node.id)])?;
            }
            _ => {}
        },
    }
    Ok(true)
}

/// `HeroGuildPlugin.handle`.
fn heroes<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    if option == "open" && matches!(node.id, 2624 | 2625) {
        if !h.has_requirement("HEROES_QUEST")? {
            return Ok(true);
        }
        h.autowalk(node)?;
    }
    Ok(true)
}

/// `ChampionsGuildDoor`'s "open" handler.
pub fn champions<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    if h.location()?[1] > 3362 && h.quest_points()? < 32 {
        h.open_dialogue(
            Key::Id(70099),
            &[Arg::Text(
                "You have not proved yourself worthy to enter here yet.",
            )],
        )?;
        h.message("The door won't open - you need at least 32 Quest Points.")?;
    } else {
        if h.location()?[0] == 3191 && h.location()?[1] == 3363 {
            h.send_dialogues(
                198,
                &[
                    "Greetings bold adventurer. Welcome to the guild of",
                    "Champions.",
                ],
            )?;
        }
        h.autowalk(node)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_distance_is_euclidean_on_one_plane() {
        assert!(within_distance([3021, 3343, 1], [3021, 3345, 1], 2));
        assert!(!within_distance([3022, 3345, 1], [3021, 3343, 1], 2));
        assert!(!within_distance([3021, 3343, 0], [3021, 3343, 1], 2));
        assert!(within_distance([3019, 9754, 0], [3019, 9739, 0], RENDERING));
    }

    #[test]
    fn every_key_names_its_class() {
        for guild in Guild::ALL {
            assert_eq!(Guild::of_class(guild.class()), Some(guild));
            assert!(!guild.keys().is_empty());
        }
    }
}
