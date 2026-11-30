//! The calls Lumbridge content (the combat tutors HarlanDialogue,
//! RangedTutorDialogue, MagicTutorDialogue and GameInstructorPlugin, the
//! Woodsman tutor, the Candle seller) makes outside the dialogue library,
//! shared by every port: a player's containers, skill levels,
//! Skillcape.purchase, GlobalData's tutorClaim, the clock, the ground items
//! and Location.transform. Every one is a required service with no default;
//! the live world answers them in world/live/ported/tutors.rs, the recording
//! host in oracle/content-kit/hosts.rs (from the kit stand-ins of
//! oracle/content-kit/stand-ins).
use crate::world::{
    content,
    dialogue::{self as d, Arg, Entity, FacialExpression, NodeHandle, Plugin, Result},
};

/// Which of a player's containers: `getInventory()`, `getBank()` (the active
/// bank, as the original's getter picks it) or `getEquipment()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    Inventory,
    Bank,
    Equipment,
}
impl Container {
    /// The recorded name of the container (the kit stand-in's `kind`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Bank => "bank",
            Self::Equipment => "equipment",
        }
    }
}

/// `Skills.DEFENCE`.
pub const DEFENCE: i32 = 1;

pub trait Host: content::Services {
    /// A static `Item` constant of a content class (`new Item(id, amount)` in
    /// a static initialiser): built once by the JVM, before any player, so it
    /// is not a call of the content's code path and is not recorded.
    fn constant_item(&mut self, id: i32, amount: i32) -> Result<Self::Item>;
    /// `container.containsItem(item)`: `contains(item.getId(), item.getAmount())`.
    fn contains_item(
        &mut self,
        player: &NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> Result<bool>;
    /// `container.add(item)`.
    fn add_item(
        &mut self,
        player: &NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> Result<bool>;
    /// `container.freeSlots()`.
    fn free_slots(&mut self, player: &NodeHandle, container: Container) -> Result<i32>;
    /// `player.getSkills().getLevel(skill)`.
    fn skill_level(&mut self, player: &NodeHandle, skill: i32) -> Result<i32>;
    /// `player.getSkills().getMasteredSkills()`.
    fn mastered_skills(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.getInventory().contains(id, amount)`.
    fn inventory_contains(&mut self, player: &NodeHandle, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(item)`.
    fn inventory_remove(&mut self, player: &NodeHandle, item: &Self::Item) -> Result<bool>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, player: &NodeHandle, skill: i32) -> Result<i32>;
    /// `Skillcape.purchase(player, skill)`.
    fn skillcape_purchase(&mut self, player: &NodeHandle, skill: i32) -> Result<bool>;
    /// `player.getSavedData().getGlobalData().getTutorClaim()`.
    fn tutor_claim(&mut self, player: &NodeHandle) -> Result<i64>;
    /// `player.getSavedData().getGlobalData().setTutorClaim(value)`.
    fn set_tutor_claim(&mut self, player: &NodeHandle, value: i64) -> Result<()>;
    /// `System.currentTimeMillis()`.
    fn current_time_millis(&mut self) -> Result<i64>;
    /// `location.transform(dx, dy, dz)`: a new Location, no outside call.
    fn transform(&mut self, location: &Self::Location, dx: i32, dy: i32, dz: i32)
    -> Self::Location;
    /// A ground item `GroundItemManager.get` answers.
    type GroundItem: Clone;
    /// `GroundItemManager.get(itemId, location, player)`.
    fn ground_item(
        &mut self,
        id: i32,
        location: &Self::Location,
        player: Option<&NodeHandle>,
    ) -> Result<Option<Self::GroundItem>>;
    /// `groundItem.droppedBy(player)`, which stores the player as the dropper
    /// when its uid matches.
    fn dropped_by(&mut self, item: &Self::GroundItem, player: &NodeHandle) -> Result<bool>;
    /// `groundItem.getDropper()` compared by reference with `player`: `None`
    /// for a null dropper, `Some(true)` for this very player object,
    /// `Some(false)` for any other.
    fn dropper_is(&mut self, item: &Self::GroundItem, player: &NodeHandle) -> Result<Option<bool>>;
    /// `NPCDefinition.forId(npc).getHandlers().put(key, handler)`: the NPC
    /// option handler of the scanned class name `class` under `key`.
    fn put_npc_option_handler(&mut self, npc: i32, key: &str, class: &'static str) -> Result<()>;
}

/// A `String...` array of literal lines.
pub fn lines(values: &[&str]) -> d::Lines {
    d::Lines::new(values.iter().map(|v| Some(d::text(v))).collect())
}

/// `player.getPacketDispatch().sendMessage(message)`.
pub fn dispatch_message<H: Host>(host: &mut H, player: &NodeHandle, message: &str) -> Result<()> {
    let dispatch = host.dispatch(player)?;
    host.dispatch_message(dispatch, d::text(message))
}

/// The plugin's `interpreter` field.
pub fn interp<H: content::Host>(this: &Plugin<H>) -> Result<d::Interpreter<H>> {
    this.interpreter().ok_or(d::Error::Null)
}
/// The plugin's `player` field.
pub fn player<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}
/// `interpreter.sendDialogues(player, expression, lines...)`.
pub fn say_player<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: Option<FacialExpression>,
    text: &[&str],
) -> Result<()> {
    let entity = this.player().map(Entity::Player);
    let expression = FacialExpression::or_unset(expression);
    interp(this)?.send_dialogues_for(host, entity.as_ref(), expression, &lines(text))?;
    Ok(())
}
/// `interpreter.sendDialogues(npc, expression, lines...)`.
pub fn say_npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: Option<FacialExpression>,
    text: &[&str],
) -> Result<()> {
    let entity = this.npc().map(Entity::Npc);
    let expression = FacialExpression::or_unset(expression);
    interp(this)?.send_dialogues_for(host, entity.as_ref(), expression, &lines(text))?;
    Ok(())
}
/// `interpreter.sendOptions("Select an Option", options...)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, text: &[&str]) -> Result<()> {
    interp(this)?.send_options(host, Some(d::text("Select an Option")), &lines(text))?;
    Ok(())
}
/// `npc = (NPC) args[0]`: an empty array fails the index, another type the
/// cast, a null stays null.
pub fn npc_arg<H: content::Host>(args: &[Arg<H>]) -> Result<Option<H::Npc>> {
    match args.first().ok_or(d::Error::Index)? {
        Arg::Npc(npc) => Ok(Some(npc.clone())),
        Arg::Null => Ok(None),
        _ => Err(d::Error::Cast),
    }
}
