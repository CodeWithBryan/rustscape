//! `ManorFountainDialogue` (content/region/misthalin/draynor/handlers/ManorFountainDialogue.java).
//! The Draynor Manor fountain's search (dialogue 3954922, opened by
//! DraynorManorPlugin): the piranhas bite while they live; once the
//! poisoned fish food has killed them (`piranhas-killed`) the pressure gauge
//! is taken (`/save:pressure-gauge`); with the gauge taken and held, dead
//! fish.
//!
//! Checked against fixtures/manor-fountain-dialogue
//! (oracle/manor-fountain-dialogue), which compiles it with
//! DraynorManorPlugin, ErnestTheChickenPlugin and FishfoodPlugin under Ernest
//! the Chicken's overlay; docs/ernest-the-chicken.md has the scope. The hit
//! is DraynorManorPlugin's `Host`, the ground drop Pikkupstix's.
use super::{
    draynor_manor_plugin::{FOUNTAIN_DIALOGUE, Host as Manor},
    ernest_the_chicken::PRESSURE_GAUGE,
};
use crate::world::{
    content::{
        self, Actor, Attr, Container, lumbridge::tutors::Host as Tutors,
        taverley::pikkupstix_dialogue::Host as Ground, varrock::gc::say,
    },
    dialogue::{self as d, Error, Plugin, PluginBody, Result, text},
    dialogue_dsl as dsl,
};

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.handlers.ManorFountainDialogue",
    topic: "manor-fountain-dialogue",
    live: true,
};

/// `ManorFountainDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ManorFountainDialogue)
}

/// `ManorFountainDialogue`.
pub struct ManorFountainDialogue;
impl<H: content::Host> PluginBody<H> for ManorFountainDialogue {
    fn class_name(&self) -> &str {
        "ManorFountainDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FOUNTAIN_DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ManorFountainDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        if dsl::Host::attribute_bool(host, &p, "pressure-gauge", false)? {
            let gauge = Tutors::constant_item(host, PRESSURE_GAUGE, 1)?;
            if content::Services::container_contains_item(host, &p, Container::Inventory, &gauge)? {
                say(host, this, None, &["It's full of dead fish!"])?;
                this.set_stage(5);
                return Ok(true);
            }
        }
        say(
            host,
            this,
            None,
            &["There seems to be a pressure gauge in here..."],
        )?;
        let killed = dsl::Host::attribute_bool(host, &p, "piranhas-killed", false)?;
        this.set_stage(if killed { 3 } else { 1 });
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        match this.stage() {
            1 => {
                Manor::dm_manual_hit(host, &p, 1)?;
                content::Services::send_chat(host, Actor::Player(&p), "Ow!")?;
                say(
                    host,
                    this,
                    None,
                    &["... and a lot of piranhas!", "I can't get the guage out."],
                )?;
                this.set_stage(2);
            }
            2 | 5 => this.end(host)?,
            3 => {
                say(host, this, None, &["... and a lot of dead fish."])?;
                this.set_stage(4);
            }
            4 => {
                let gauge = Tutors::constant_item(host, PRESSURE_GAUGE, 1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &gauge)? {
                    Ground::ground_create_player(host, &p, &gauge)?;
                }
                let dispatch = d::Host::dispatch(host, &p)?;
                dsl::Host::dispatch_message(
                    host,
                    dispatch,
                    text("You get the pressure gauge from the fountain."),
                )?;
                content::Services::put_attribute(
                    host,
                    &p,
                    "/save:pressure-gauge",
                    Attr::Bool(true),
                )?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
