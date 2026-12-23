//! ShamusTreeListener (content/region/misthalin/lumbridge/quest/lostcity/ShamusTreeListener.kt),
//! a listener port (docs/content-porting.md, "The listener kit"): Chop on
//! Shamus's tree (2409) in the Lumbridge Swamp shows Shamus the leprechaun
//! (654) and his shout, once the player has a hatchet they can use.
//!
//! The class's static Shamus (`NPC(SHAMUS_654, Location(3138, 3211, 0))`)
//! is made when the class loads; the constructor's init block initialises
//! it, lets it walk and makes it invisible (here at the start of
//! `defineListeners`, which the registration runs right after the
//! constructor). Chop: no hatchet ([`Host::shamus_hatchet`]) is the message;
//! else an invisible Shamus is made visible and sent to his spawn, the shout
//! is sent as an NPC dialogue (FURIOUS) and a `Pulse(100)` is submitted
//! whose body ([`pulse`]) hides him again once nobody is talking to him.
//! Each answers true. Checked against fixtures/shamus-tree-listener
//! (docs/lost-city.md).
use crate::world::{
    content::{
        self,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.lostcity.ShamusTreeListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "shamus-tree-listener",
    live: true,
};

/// `Scenery.TREE_2409`.
pub const TREE: i32 = 2409;
/// `NPCs.SHAMUS_654`.
pub const SHAMUS: i32 = 654;
/// The static Shamus's location (its spawn).
pub const SHAMUS_SPAWN: [i32; 3] = [3138, 3211, 0];
/// The pulse's delay.
pub const PULSE_DELAY: i32 = 100;

/// What the listener reaches on its static Shamus and outside the
/// listener services.
pub trait Host: content::Services {
    /// `SHAMUS.init()`.
    fn shamus_init(&mut self) -> Result<()>;
    /// `SHAMUS.isWalks = walks`.
    fn shamus_set_walks(&mut self, walks: bool) -> Result<()>;
    /// `SHAMUS.isInvisible`.
    fn shamus_invisible(&mut self) -> Result<bool>;
    /// `SHAMUS.isInvisible = invisible`.
    fn shamus_set_invisible(&mut self, invisible: bool) -> Result<()>;
    /// `SHAMUS.properties.teleportLocation = SHAMUS.properties.spawnLocation`:
    /// both properties reads, the spawn read, then the teleport.
    fn shamus_teleport_to_spawn(&mut self) -> Result<()>;
    /// `SHAMUS.dialoguePlayer` is null (the pulse's check).
    fn shamus_dialogue_player_none(&mut self) -> Result<bool>;
    /// `SkillingTool.getHatchet(player) != null`.
    fn shamus_hatchet(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `GameWorld.Pulser.submit(Pulse(delay) { pulse() })`: [`pulse`] every
    /// `delay` ticks until it answers true.
    fn shamus_submit_pulse(&mut self, delay: i32) -> Result<()>;
}

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// The constructor's init block, then `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    Host::shamus_init(host)?;
    Host::shamus_set_walks(host, true)?;
    Host::shamus_set_invisible(host, true)?;
    let chop = On::capturing("defineListeners$1", chop::<H>);
    l::on(host, CLASS, TREE, l::SCENERY, &["chop"], chop)
}

/// `handleShamusTree(player)`.
fn chop<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    if !Host::shamus_hatchet(host, player)? {
        let text = "You do not have an axe which you have the level to use.";
        host.api_message(player, text.encode_utf16().collect())?;
        return Ok(true);
    }
    show_shamus(host, player)?;
    Ok(true)
}

/// `showShamus(player)`.
fn show_shamus<H: ListenerHost>(host: &mut H, player: &NodeHandle) -> Result<()> {
    if Host::shamus_invisible(host)? {
        Host::shamus_set_invisible(host, false)?;
        Host::shamus_teleport_to_spawn(host)?;
    }
    // sendNPCDialogue: player.dialogueInterpreter.sendDialogues(npc, expr,
    // hide, *splitLines(msg)).
    let interpreter = d::Host::interpreter(host, player)?.ok_or(d::Error::Null)?;
    let message = "Hey! Yer big elephant! Don't go choppin' down me house, now!";
    let lines = crate::world::plain_dialogue::split_lines(
        &message.encode_utf16().collect::<Vec<u16>>(),
        54,
    )
    .map_err(|e| d::Error::Binding(format!("splitLines: {e:?}")))?;
    let lines = d::Lines::new(lines.into_iter().map(Some).collect());
    interpreter.send_dialogues(host, SHAMUS, F::Furious.animation_id(), false, &lines)?;
    Host::shamus_submit_pulse(host, PULSE_DELAY)
}

/// The pulse's body: Shamus hidden once nobody is talking to him (true:
/// the pulse stops), else false (it runs again in [`PULSE_DELAY`] ticks).
pub fn pulse<H: Host + ?Sized>(host: &mut H) -> Result<bool> {
    if host.shamus_dialogue_player_none()? {
        host.shamus_set_invisible(true)?;
        return Ok(true);
    }
    Ok(false)
}
