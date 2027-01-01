//! `TearsOfGuthixListeners` (content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthixListeners.kt): the
//! chasm's rocks (6673 climbed either way, 6672 only up from the west), the bullseye lantern's lens swapped for a
//! sapphire and back (refused while lit), the magic stone carved into the stone bowl, and the lit sapphire lantern
//! used on a light creature to cross the chasm (`crossTheChasm`: the player thrown to the other side; with While
//! Guthix Sleeps' requirements met a menu adds "Into the Chasm"), with the light creature's use destination the
//! player's own tile.
//!
//! Checked against fixtures/tears-of-guthix-listeners (oracle/tears-of-guthix-listeners, built as
//! oracle/tears-of-guthix-files); docs/tears-of-guthix.md has the
//! scope. The forced movements, the light creature's walk and the teleport are world::content::lumbridge::
//! juna_dialogue's [`Host`](super::juna_dialogue::Host).
use super::juna_dialogue::Host as TogHost;
use super::rune_mysteries::{QuestCall, quest_value};
use crate::world::{
    content::{
        self, ApiContainer, ItemArg,
        listener::{self as l, Dest, Listener, ListenerHost, Node, On, Use},
    },
    dialogue::{self as d, File, FileBody, NodeHandle, Result},
    dialogue_dsl::{self as dsl, Dialogue},
};

/// The scanned class name.
pub const CLASS: &str =
    "content.region.misthalin.lumbridge.quest.tearsofguthix.TearsOfGuthixListeners";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "tears-of-guthix-listeners",
    live: true,
};

/// `Scenery.ROCKS_6673` and `Scenery.ROCKS_6672`.
pub const ROCKS_BOTH_WAYS: i32 = 6673;
pub const ROCKS_DOWN_ONLY: i32 = 6672;
/// `Items.BULLSEYE_LANTERN_4548`, `BULLSEYE_LANTERN_4549` (lit), `SAPPHIRE_LANTERN_4701`, `SAPPHIRE_LANTERN_4702`
/// (lit), `SAPPHIRE_1607`, `LANTERN_LENS_4542`, `MAGIC_STONE_4703`, `CHISEL_1755`, `STONE_BOWL_4704`.
pub const BULLSEYE_LANTERN: i32 = 4548;
pub const BULLSEYE_LANTERN_LIT: i32 = 4549;
pub const SAPPHIRE_LANTERN: i32 = 4701;
pub const SAPPHIRE_LANTERN_LIT: i32 = 4702;
pub const SAPPHIRE: i32 = 1607;
pub const LANTERN_LENS: i32 = 4542;
pub const MAGIC_STONE: i32 = 4703;
pub const CHISEL: i32 = 1755;
pub const STONE_BOWL: i32 = 4704;
/// `NPCs.LIGHT_CREATURE_2021`.
pub const LIGHT_CREATURE: i32 = 2021;
/// `Quests.WHILE_GUTHIX_SLEEPS`.
pub const WHILE_GUTHIX_SLEEPS: &str = "WHILE_GUTHIX_SLEEPS";

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: define_destination_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        ROCKS_BOTH_WAYS,
        l::SCENERY,
        &["climb"],
        On::new("defineListeners$1", rocks_both::<H>),
    )?;
    l::on(
        host,
        CLASS,
        ROCKS_DOWN_ONLY,
        l::SCENERY,
        &["climb"],
        On::new("defineListeners$2", rocks_down::<H>),
    )?;
    let item = l::ITEM;
    l::on_use_with(
        host,
        CLASS,
        item,
        BULLSEYE_LANTERN,
        &[SAPPHIRE],
        Use::new("defineListeners$3", to_sapphire::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        item,
        SAPPHIRE_LANTERN,
        &[LANTERN_LENS],
        Use::new("defineListeners$4", to_lens::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        item,
        BULLSEYE_LANTERN_LIT,
        &[SAPPHIRE],
        Use::new("defineListeners$5", too_hot::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        item,
        SAPPHIRE_LANTERN_LIT,
        &[LANTERN_LENS],
        Use::new("defineListeners$6", too_hot::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        item,
        MAGIC_STONE,
        &[CHISEL],
        Use::new("defineListeners$7", carve::<H>),
    )?;
    l::on_use_with(
        host,
        CLASS,
        l::NPC,
        SAPPHIRE_LANTERN_LIT,
        &[LIGHT_CREATURE],
        Use::capturing("defineListeners$8", light_creature::<H>),
    )
}

/// `defineDestinationOverrides()`: `setDest(IntType.NPC, intArrayOf(LIGHT_CREATURE_2021), "use")`, the player's own
/// location.
fn define_destination_overrides<H: ListenerHost>(host: &mut H) -> Result<()> {
    host.listen(
        CLASS,
        l::Registration::DestIds {
            kind: l::NPC,
            ids: vec![LIGHT_CREATURE],
            options: vec!["use".into()],
            handler: Dest::new("defineDestinationOverrides$1", own_tile::<H>),
        },
    )
}

fn location<H: ListenerHost>(host: &mut H, player: &NodeHandle) -> Result<[i32; 3]> {
    host.player_location(player)?.ok_or(d::Error::Null)
}

fn message<H: ListenerHost>(host: &mut H, player: &NodeHandle, m: &str) -> Result<()> {
    content::Services::api_send_message(host, player, m)
}

/// `Location.create(player.location).transform(dx, 0, 0)` after the start's read, then the climb.
fn climb<H: ListenerHost>(host: &mut H, player: &NodeHandle, dx: i32) -> Result<bool> {
    let start = location(host, player)?;
    let [x, y, z] = location(host, player)?;
    TogHost::tog_climb(host, player, start, [x + dx, y, z])?;
    Ok(true)
}

/// Rocks 6673: west (-2) from east of x 3240, otherwise east (+2).
fn rocks_both<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    let dx = if location(host, player)?[0] > 3240 {
        -2
    } else {
        2
    };
    climb(host, player, dx)
}

/// Rocks 6672: too uneven to climb up from east of x 3239, otherwise east (+2).
fn rocks_down<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    if location(host, player)?[0] > 3239 {
        message(
            host,
            player,
            "You could climb down here, but it is too uneven to climb up.",
        )?;
        return Ok(true);
    }
    climb(host, player, 2)
}

/// `removeItem(player, with) && removeItem(player, used)`, then both given (or dropped).
fn swap<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
    gives: [i32; 2],
) -> Result<()> {
    let with = with.as_item()?.clone();
    let inv = ApiContainer::Inventory;
    if !content::Services::api_remove_item(host, player, ItemArg::Item(&with), inv)? {
        return Ok(());
    }
    let used = used.as_item()?.clone();
    if content::Services::api_remove_item(host, player, ItemArg::Item(&used), inv)? {
        for id in gives {
            content::Services::api_add_item_or_drop(host, player, id, 1)?;
        }
    }
    Ok(())
}

fn to_sapphire<H: ListenerHost>(
    h: &mut H,
    p: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    message(h, p, "You swap the lantern's lens for a sapphire.")?;
    swap(h, p, used, with, [SAPPHIRE_LANTERN, LANTERN_LENS])?;
    Ok(true)
}

fn to_lens<H: ListenerHost>(
    h: &mut H,
    p: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    message(h, p, "You swap the lantern's sapphire for a lens.")?;
    swap(h, p, used, with, [BULLSEYE_LANTERN, SAPPHIRE])?;
    Ok(true)
}

fn too_hot<H: ListenerHost>(h: &mut H, p: &NodeHandle, _: &Node<H>, _: &Node<H>) -> Result<bool> {
    message(h, p, "The lantern is too hot to do that while it is lit.")?;
    Ok(true)
}

fn carve<H: ListenerHost>(h: &mut H, p: &NodeHandle, used: &Node<H>, _: &Node<H>) -> Result<bool> {
    message(h, p, "You make a stone bowl.")?;
    let used = used.as_item()?.clone();
    if content::Services::api_remove_item(h, p, ItemArg::Item(&used), ApiContainer::Inventory)? {
        content::Services::api_add_item_or_drop(h, p, STONE_BOWL, 1)?;
    }
    Ok(true)
}

/// The companion's `crossTheChasm(player, with)`.
pub fn cross_the_chasm<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
) -> Result<()> {
    message(
        host,
        player,
        "The light-creature is attracted to your beam and comes towards you...",
    )?;
    let at = location(host, player)?;
    TogHost::tog_move_light_creature(host, npc, at)?;
    let y = location(host, player)?[1];
    let start = location(host, player)?;
    let destination = if y > 9516 {
        [3229, 9504, 2]
    } else {
        [3228, 9527, 2]
    };
    TogHost::tog_force_move(host, player, start, destination, 0, 400, 2048)
}

/// The sapphire lantern on a light creature: `hasRequirement(player, Quests.WHILE_GUTHIX_SLEEPS)` (its messages on)
/// opens the menu, otherwise the chasm is crossed.
fn light_creature<H: ListenerHost>(
    h: &mut H,
    p: &NodeHandle,
    _: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    let npc = with.as_npc()?.clone();
    if quest_value(h, p, WHILE_GUTHIX_SLEEPS, QuestCall::ApiHasRequirement)? != 0 {
        let file = File::new(ChasmFile { npc });
        dsl::api::open_dialogue(h, p, &Dialogue::File(file), &[])?;
    } else {
        cross_the_chasm(h, p, &npc)?;
    }
    Ok(true)
}

/// The destination override: `player.location`.
fn own_tile<H: ListenerHost>(h: &mut H, p: &NodeHandle, _: &Node<H>) -> Result<[i32; 3]> {
    location(h, p)
}

/// The anonymous `DialogueFile` of the light creature's menu ("Across the Chasm." or "Into the Chasm.").
pub struct ChasmFile<N> {
    npc: N,
}

impl<H: ListenerHost> FileBody<H> for ChasmFile<H::Npc> {
    fn class_name(&self) -> &str {
        ""
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let p = content::burthorpe::files::player_of(this)?;
        match this.stage(host)? {
            0 => {
                // The file's `interpreter!!` field (no recorded getter).
                let interpreter = this.interpreter().ok_or(d::Error::Null)?;
                let options =
                    content::java_plugin::lines(&["Across the Chasm.", "Into the Chasm."]);
                interpreter.send_options(host, Some(d::text("Select an Option")), &options)?;
                this.set_stage(host, 1)?;
            }
            1 => match button {
                1 => {
                    cross_the_chasm(host, &p, &self.npc)?;
                    this.end(host)?;
                }
                2 => {
                    host.lock_player(&p, 2)?;
                    TogHost::tog_teleport(host, &p, [2538, 5881, 0])?;
                    this.end(host)?;
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}
