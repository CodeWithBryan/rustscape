//! `AsyffDialogue` (content/region/misthalin/varrock/dialogue/AsyffDialogue.kt).
//! Asyff (554), Varrock's fancy-dress shop owner: his greeting, four
//! options (his shop, the hunting clothing, leaving, the unusual materials)
//! and the talk about feathers. The shop is `npc.openShop(player)`; the
//! hunting clothing opens FurClothingInterface's interface 477.
//!
//! Checked against fixtures/asyff-dialogue (oracle/asyff-dialogue); docs/asyff-dialogue.md has
//! the scope and the services. Every call outside the dialogue library is
//! a required [`Host`] or [`content::Services`] service with no default.
use crate::world::{
    content::{self, global::tanners},
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Asyff.
pub const ASYFF: i32 = 554;
/// `Component(477)`: FurClothingInterface's interface.
pub const FUR_CLOTHING: i32 = 477;

/// AsyffDialogue's call outside the dialogue library and the shared
/// services.
pub trait Host: content::Services {
    /// `player.interfaceManager.open(Component(id))`, with the component's
    /// plugin's `open` (Component.open) where the interface has one.
    fn open_fur_component(&mut self, player: &NodeHandle, id: i32) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.AsyffDialogue",
    topic: "asyff-dialogue",
    live: true,
};

/// `AsyffDialogue`, the registered prototype (ClassScanner: `AsyffDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AsyffDialogue)
}

/// `npc(expression, lines...)`.
fn npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    e: Option<F>,
    lines: &[&str],
) -> Result<()> {
    let lines = content::java_plugin::lines(lines);
    match e {
        Some(e) => this.npc_expr(host, Some(e), &lines).map(drop),
        // `npc(String...)`: FRIENDLY (the id is below 8591).
        None => this.npc_lines(host, &lines).map(drop),
    }
}

/// `player(expression, lines...)`; `None` is `player(String...)` (a null
/// expression).
fn player<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    e: Option<F>,
    lines: &[&str],
) -> Result<()> {
    let lines = content::java_plugin::lines(lines);
    this.player_expr(host, e, &lines).map(drop)
}

/// `AsyffDialogue`.
pub struct AsyffDialogue;
impl<H: content::Host> PluginBody<H> for AsyffDialogue {
    fn class_name(&self) -> &str {
        "AsyffDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ASYFF])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AsyffDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC` (Kotlin: a null argument throws).
        tanners::npc_arg(this, args)?;
        let l = [
            "Now you look like someone who goes to",
            "a lot of fancy dress parties.",
        ];
        npc(host, this, Some(F::Happy), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // Each `.also { stage... }` runs after its call returns.
        let next = |this: &Plugin<H>| this.set_stage(this.stage().wrapping_add(1));
        match this.stage() {
            0 => {
                player(
                    host,
                    this,
                    Some(F::Asking),
                    &["Err...what are you saying exactly?"],
                )?;
                next(this);
            }
            1 => {
                let l = [
                    "I'm just saying that perhaps you would",
                    "like to peruse my selection of garments.",
                ];
                npc(host, this, Some(F::Laugh), &l)?;
                next(this);
            }
            2 => {
                let l = [
                    "Or, if that doesn't interest you, then maybe you have",
                    "something else to offer? I'm always on the look out",
                    "for interesting or unusual new materials.",
                ];
                npc(host, this, Some(F::Laugh), &l)?;
                next(this);
            }
            3 => {
                let options = [
                    "Okay, let's see what you've got then.",
                    "Can you make clothing suitable for hunting in?",
                    "I think I might just leave the perusing for now thanks.",
                    "What sort of unusual materials did you have in mind?",
                ];
                this.options(host, &content::java_plugin::lines(&options))?;
                next(this);
            }
            4 => {
                let (line, stage) = match button {
                    1 => ("Okay, let's see what you've got then.", 10),
                    2 => ("Can you make clothing suitable for hunting?", 20),
                    3 => (
                        "I think I might just leave the perusing for now, thanks.",
                        30,
                    ),
                    4 => ("What sort of unusual materials did you have in mind?", 40),
                    _ => return Ok(true),
                };
                player(host, this, None, &[line])?;
                this.set_stage(stage);
            }
            10 => {
                // end(), then npc.openShop(player): its answer is not read.
                this.end(host)?;
                let npc = this.npc().ok_or(d::Error::Null)?;
                let player = this.player().ok_or(d::Error::Null)?;
                host.open_shop(&npc, &player)?;
            }
            20 => {
                this.end(host)?;
                let player = this.player().ok_or(d::Error::Null)?;
                host.open_fur_component(&player, FUR_CLOTHING)?;
            }
            30 => this.end(host)?,
            40 => {
                let l = [
                    "Well, some more colourful feathers might be useful.",
                    "For some surreal reason, all I normally seem to get offered",
                    "are large quantities of rather beaten up chicken feathers.",
                ];
                npc(host, this, None, &l)?;
                next(this);
            }
            41 => {
                let l = [
                    "People must have some very strange pastimes around",
                    "these parts, that's all I can say.",
                ];
                npc(host, this, None, &l)?;
                next(this);
            }
            42 => {
                player(host, this, None, &["Ok, let's see what you've got then."])?;
                this.set_stage(10);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
