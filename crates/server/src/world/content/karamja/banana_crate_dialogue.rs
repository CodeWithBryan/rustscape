//! `BananaCrateDialogue` (content/region/karamja/handlers/BananaCrateDialogue.java):
//! the banana crate in Wydin's back room (PortSarimPlugin's "search" on
//! 2071 opens it by its id, 9682749): "Do you want to take a banana?", Yes
//! adds a banana (1963) with the take animation (832) and a message.
//!
//! Checked against fixtures/banana-crate-dialogue
//! (oracle/banana-crate-dialogue, with PortSarimPlugin);
//! docs/pirates-treasure.md has the scope.
use crate::world::{
    content::{self, Actor, Anim, Container},
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result, text},
    dialogue_dsl as dsl,
};

/// `ID`, the dialogue's key.
pub const ID: i32 = 9682749;
/// `BANANA`.
pub const BANANA: i32 = 1963;
/// `ANIMATION`.
pub const ANIMATION: i32 = 832;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.karamja.handlers.BananaCrateDialogue",
    topic: "banana-crate-dialogue",
    live: true,
};

/// `BananaCrateDialogue`, the registered prototype (ClassScanner: `BananaCrateDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BananaCrateDialogue)
}

/// `BananaCrateDialogue`.
pub struct BananaCrateDialogue;
impl<H: content::Host> PluginBody<H> for BananaCrateDialogue {
    fn class_name(&self) -> &str {
        "BananaCrateDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ID])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BananaCrateDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::options(
            host,
            this,
            "Do you want to take a banana?",
            &["Yes.", "No."],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        if this.stage() == 0 {
            match button {
                1 => {
                    let p = this.player().ok_or(Error::Null)?;
                    let banana = content::lumbridge::tutors::Host::constant_item(host, BANANA, 1)?;
                    if content::Services::container_add(host, &p, Container::Inventory, &banana)? {
                        content::Services::animate(host, Actor::Player(&p), Anim::new(ANIMATION))?;
                        let dispatch = d::Host::dispatch(host, &p)?;
                        dsl::Host::dispatch_message(host, dispatch, text("You take a banana."))?;
                    }
                    this.end(host)?;
                }
                2 => this.end(host)?,
                _ => {}
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
