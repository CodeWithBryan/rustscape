//! `GertrudesCatDialogue` (content/region/misthalin/varrock/dialogue/GertrudesCatDialogue.java).
//! Fluffs (2997) in the lumber yard: Talk-with (a miaow, or a line once
//! she is home), and Pick-up and Stroke, which close the chatbox and run a
//! five-tick pulse on the player (bend down, a hiss, an "Ouch!", then a
//! hint that depends on the stage); Stroke also submits a 7-tick pulse that
//! ends the dialogue (but at stage 40).
//!
//! Checked against fixtures/gertrudes-cat-dialogue
//! (oracle/gertrudes-cat-dialogue), which compiles the class under the
//! quest kit's overlay and runs the pulses tick by tick; docs/gertrudes-cat.md
//! has the scope. The two pulse hand-offs are this module's [`Host`]; the
//! pulses' bodies are [`pulse`] and [`end_pulse`].
use super::gc::{self, message, player_of, say, select};
use crate::world::{
    content::{self, Actor, Anim},
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Fluffs in the lumber yard.
pub const FLUFFS: i32 = 2997;
/// `BEND_DOWN`: `Animation.create(827)`.
pub const BEND_DOWN: i32 = 827;

/// The pulse hand-offs: what runs a pulse later.
pub trait Host: content::Services {
    /// `player.getPulseManager().run(pulse)`: [`pulse`] each tick from the
    /// next until it returns true.
    fn cat_pulse_run(&mut self, player: &NodeHandle, pulse: CatPulse<Self>) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(7, player) { end() })`:
    /// [`end_pulse`] once, 7 ticks later.
    fn cat_submit_end(&mut self, player: &NodeHandle, plugin: Plugin<Self>) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.GertrudesCatDialogue",
    topic: "gertrudes-cat-dialogue",
    live: true,
};

/// `GertrudesCatDialogue`, the registered prototype (ClassScanner: `GertrudesCatDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GertrudesCatDialogue)
}

/// One of the two anonymous `Pulse(1, player)` classes: Pick-up's or
/// Stroke's, with its `count` and the dialogue it belongs to.
pub struct CatPulse<H: d::Host> {
    /// Stroke's pulse rather than Pick-up's.
    pub stroke: bool,
    pub count: i32,
    pub plugin: Plugin<H>,
}

/// `pulse()` of a [`CatPulse`]: true when it is done.
pub fn pulse<H: content::Host>(host: &mut H, pulse: &mut CatPulse<H>) -> Result<bool> {
    let this = pulse.plugin.clone();
    let p = player_of(&this)?;
    let count = pulse.count;
    pulse.count += 1;
    match count {
        0 => {
            content::Services::animate(host, Actor::Player(&p), Anim::new(BEND_DOWN))?;
        }
        2 => {
            let npc = this.npc().ok_or(d::Error::Null)?;
            content::Services::send_chat(host, Actor::Npc(&npc), "Hisss!")?;
        }
        3 => {
            content::Services::send_chat(host, Actor::Player(&p), "Ouch!")?;
        }
        4 if pulse.stroke => {
            if gc::stage(host, &p)? == 40 {
                return Ok(true);
            }
            message(host, &this, &["Perhaps the cat want's something?"])?;
            this.set_stage(545);
        }
        4 => {
            let stage = gc::stage(host, &p)?;
            if stage == 40 {
                let l = [
                    "The cat seems afraid to leave.",
                    "In the distance you can hear kittens mewing...",
                ];
                message(host, &this, &l)?;
                this.set_stage(545);
                return Ok(true);
            }
            if gc::stage(host, &p)? == 30 {
                message(host, &this, &["Maybe the cat is hungry?"])?;
                this.set_stage(545);
                return Ok(true);
            }
            if gc::stage(host, &p)? == 50 {
                this.end(host)?;
                return Ok(true);
            }
            this.end(host)?;
            message(host, &this, &["Maybe the cat is thirsty?"])?;
            this.set_stage(545);
        }
        _ => {}
    }
    Ok(pulse.count == 5)
}

/// `pulse()` of Stroke's `Pulse(7, player)`: `end()`, done.
pub fn end_pulse<H: content::Host>(host: &mut H, plugin: &Plugin<H>) -> Result<bool> {
    plugin.end(host)?;
    Ok(true)
}

/// `GertrudesCatDialogue`.
pub struct GertrudesCatDialogue;
impl<H: content::Host> PluginBody<H> for GertrudesCatDialogue {
    fn class_name(&self) -> &str {
        "GertrudesCatDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FLUFFS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GertrudesCatDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        select(host, this, &["Talk-with", "Pick-up", "Stroke"])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        gc::quest_get(host, &p)?;
        match this.stage() {
            545 | 99 => this.end(host)?,
            0 => match button {
                1 => {
                    if gc::stage(host, &p)? < 60 {
                        this.end(host)?;
                        let npc = this.npc().ok_or(d::Error::Null)?;
                        content::Services::send_chat(host, Actor::Npc(&npc), "Miaoww")?;
                    } else {
                        let l = [
                            "Oh, it looks like Fluffs has returned.",
                            "I'd better leave her alone.",
                        ];
                        say(host, this, None, &l)?;
                        this.set_stage(99);
                    }
                }
                2 | 3 => {
                    let stroke = button == 3;
                    this.close(host)?;
                    let pulse = CatPulse {
                        stroke,
                        count: 0,
                        plugin: this.clone(),
                    };
                    host.cat_pulse_run(&p, pulse)?;
                    if stroke {
                        if gc::stage(host, &p)? == 40 {
                            return Ok(true);
                        }
                        host.cat_submit_end(&p, this.clone())?;
                    }
                }
                545 => this.end(host)?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

