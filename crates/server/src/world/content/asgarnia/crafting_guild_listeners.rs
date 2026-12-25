//! CraftingGuildListeners (`content/region/asgarnia/handlers/CraftingGuildListeners.kt`) and the
//! TheDoorDialogues file it opens (`content/region/asgarnia/dialogue/TheDoorDialogues.kt`): the
//! Crafting Guild's door (2647) and the guild tanner's "trade" (804). Opening the door from the
//! entrance tile (2933, 3289, 0) needs Crafting 40 and a brown apron or a crafting cape worn: the
//! Master Crafter (805) welcomes the player and the door walks them in; without the apron, or
//! below level 40, he says why and the door stays shut. From any other tile the door just walks.
//! The tanner's "trade" opens the tanning interface (`TanningProduct.open`).
//!
//! Checked against fixtures/crafting-guild-listeners (oracle/crafting-guild-listeners);
//! docs/crafting-guild-listeners.md has the scope and the services.
use crate::world::{
    content::{
        self,
        global::tanners,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Result, text,
    },
    dialogue_dsl,
};

/// The scanned class name.
pub const CLASS: &str = "content.region.asgarnia.handlers.CraftingGuildListeners";

/// `Scenery.GUILD_DOOR_2647`, `NPCs.TANNER_804`, `NPCs.MASTER_CRAFTER_805`.
pub const GUILD_DOOR: i32 = 2647;
pub const TANNER: i32 = 804;
pub const MASTER_CRAFTER: i32 = 805;
/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// `Items.BROWN_APRON_1757`, `CRAFTING_CAPE_9780`, `CRAFTING_CAPET_9781`.
pub const GUILD_WEAR: [i32; 3] = [1757, 9780, 9781];
/// `Location.create(2933, 3289, 0)`: the tile outside the door.
pub const ENTRANCE: [i32; 3] = [2933, 3289, 0];

/// What the listener reads that no shared service answers.
pub trait Host: content::Services {
    /// `location == Location.create(x, y, z)` (Location.equals: the same
    /// x, y and z; nothing recorded).
    fn location_equals(&mut self, location: &Self::Location, at: [i32; 3]) -> Result<bool>;
}

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "crafting-guild-listeners",
    live: true,
};

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        GUILD_DOOR,
        l::SCENERY,
        &["open"],
        On::new("defineListeners$1", door::<H>),
    )?;
    l::on(
        host,
        CLASS,
        TANNER,
        l::NPC,
        &["trade"],
        On::new("defineListeners$2", trade::<H>),
    )?;
    Ok(())
}

/// `openDialogue(player, TheDoorDialogues(it))`.
fn door_dialogue<H: ListenerHost>(host: &mut H, player: &NodeHandle, it: i32) -> Result<()> {
    let file = File::new(TheDoorDialogues { it });
    dialogue_dsl::api::open_dialogue(host, player, &dialogue_dsl::Dialogue::File(file), &[])
}

/// The `defineListeners$1` lambda: the guild door's "open".
fn door<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let at_entrance = match dialogue_dsl::Host::location(host, player)? {
        Some(location) => host.location_equals(&location, ENTRANCE)?,
        None => false,
    };
    if !at_entrance {
        let door = node.as_scenery()?.clone();
        host.handle_autowalk_door(player, Some(&door))?;
        return Ok(true);
    }
    // hasLevelStat: `player.skills.getStaticLevel(skill) >= level`.
    if content::lumbridge::tutors::Host::static_level(host, player, CRAFTING)? < 40 {
        door_dialogue(host, player, 2)?;
        return Ok(false);
    }
    // anyInEquipment: `ids.any { inEquipment(player, it) }`.
    let mut worn = false;
    for id in GUILD_WEAR {
        if host.api_in_equipment(player, id, 1)? {
            worn = true;
            break;
        }
    }
    if !worn {
        door_dialogue(host, player, 1)?;
        return Ok(false);
    }
    door_dialogue(host, player, 0)?;
    let door = node.as_scenery()?.clone();
    host.handle_autowalk_door(player, Some(&door))?;
    Ok(true)
}

/// `node.id`, which each kind of node answers itself.
fn node_id<H: ListenerHost>(host: &mut H, node: &Node<H>) -> Result<i32> {
    match node {
        Node::Npc(npc) => d::Host::npc_id(host, npc),
        Node::Scenery(scenery) => host.scenery_id(scenery),
        Node::Item(item) => d::Host::item_id(host, item),
        Node::Player(_) => Err(d::Error::Binding(
            "player.getId from a listener node is not modelled".into(),
        )),
    }
}

/// The `defineListeners$2` lambda: the tanner's "trade",
/// `TanningProduct.open(player, node.id)`.
fn trade<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let id = node_id(host, node)?;
    tanners::Host::tanning_product_open(host, player, id)?;
    Ok(true)
}

/// `TheDoorDialogues(it)`: the Master Crafter's lines at the door.
pub struct TheDoorDialogues {
    pub it: i32,
}

impl<H: content::Host> FileBody<H> for TheDoorDialogues {
    fn class_name(&self) -> &str {
        "TheDoorDialogues"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        // `npc = NPC(NPCs.MASTER_CRAFTER_805)` on every pass.
        let npc = dialogue_dsl::Host::new_npc(host, MASTER_CRAFTER)?;
        this.set_npc(Some(npc));
        let stage = this.stage(host)?;
        match (self.it, stage) {
            (0, 0) => {
                let l = "Welcome to the Guild of Master Craftsmen.";
                this.npcl(host, Some(F::Friendly), Some(&text(l)))?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (1, 0) => {
                let l =
                    "Where's your brown apron? You can't come in here unless you're wearing one.";
                this.npcl(host, Some(F::Asking), Some(&text(l)))?;
                let stage = this.stage(host)?;
                this.set_stage(host, stage + 1)?;
            }
            (1, 1) => {
                let l = content::java_plugin::lines(&["Err... I haven't got one."]);
                this.player_expr(host, Some(F::Sad), &l)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (2, 0) => {
                let l = "Sorry, only experienced crafters are allowed in here. You must be level 40 or above to enter.";
                this.npcl(host, Some(F::Neutral), Some(&text(l)))?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
