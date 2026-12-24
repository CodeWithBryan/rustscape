//! `JoeGuardDialogue` (content/region/misthalin/draynor/dialogue/JoeGuardDialogue.java).
//! Joe (916), Lady Keli's door guard: at Prince Ali Rescue's stage 40 three
//! beers make him drunk (the saved "guard-drunk" attribute RopeOnLadyKeli
//! and the journal read), after the escape (60, 100) he is in trouble;
//! otherwise he guards in silence.
//!
//! Checked against fixtures/joe-guard-dialogue (oracle/joe-guard-dialogue),
//! which compiles the class under the quest kit's overlay;
//! docs/prince-ali-rescue.md has the scope.
use crate::world::{
    content::{
        self, Attr, Container,
        alkharid::par::{self, attr_bool, holds, item, message, npc, player_of, say, stage},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Joe.
pub const JOE: i32 = 916;
/// `BEER`.
pub const BEER: i32 = 1917;
/// The attribute three beers set (saved).
pub const GUARD_DRUNK: &str = "guard-drunk";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.JoeGuardDialogue",
    topic: "joe-guard-dialogue",
    live: true,
};

/// `JoeGuardDialogue`, the registered prototype (ClassScanner: `JoeGuardDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(JoeGuardDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

fn beer<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let beer = item(host, BEER, 1)?;
    par::remove(host, p, &beer)
}

/// `JoeGuardDialogue`.
pub struct JoeGuardDialogue;
impl<H: content::Host> PluginBody<H> for JoeGuardDialogue {
    fn class_name(&self) -> &str {
        "JoeGuardDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![JOE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, JoeGuardDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        match stage(host, &p)? {
            40 => {
                if attr_bool(host, &p, GUARD_DRUNK, false)? {
                    npc(host, this, None, &["Halt! Who goes there?"])?;
                    this.set_stage(23);
                    return Ok(true);
                }
                if par::contains(host, &p, BEER, 3)? {
                    say(host, this, None, &["I have some beer here, fancy one?"])?;
                    this.set_stage(10);
                    return Ok(true);
                }
                npc(host, this, HG, &["Hi, I'm Joe, door guard for Lady Keli."])?;
                this.set_stage(0);
            }
            60 | 100 => {
                npc(host, this, None, &["Halt! Who goes there? Friend or foe?"])?;
                this.set_stage(0);
            }
            _ => {
                npc(host, this, HG, &["Hi, I'm Joe, door guard for Lady Keli."])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = player_of(this)?;
        if stage(host, &p)? > 50 {
            match this.stage() {
                0 => {
                    let l = ["Hi friend, I am just checking out things here."];
                    say(host, this, None, &l)?;
                    this.set_stage(1);
                }
                1 => {
                    let l = [
                        "The Prince got away, I am in trouble. I better not talk",
                        "to you, they are not sure I was drunk.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(2);
                }
                2 => this.end(host)?,
                _ => {}
            }
            return Ok(true);
        }
        if this.stage() >= 10 && stage(host, &p)? == 40 {
            match this.stage() {
                10 => {
                    let l = [
                        "Ah, that would be lovely, just one now,",
                        "just to wet my throat.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(11);
                }
                11 => {
                    let l = ["Of course, it must be tough being here without a drink."];
                    say(host, this, None, &l)?;
                    this.set_stage(12);
                }
                12 => {
                    let l = ["You hand a beer to the guard, he drinks it in seconds."];
                    message(host, this, &l)?;
                    this.set_stage(13);
                }
                13 => {
                    if !holds(host, &p, Container::Inventory, BEER, 1)? {
                        this.end(host)?;
                        return Ok(true);
                    }
                    if beer(host, &p)? {
                        let l = ["That was perfect, I can't thank you enough."];
                        npc(host, this, None, &l)?;
                        this.set_stage(14);
                    }
                }
                14 => {
                    say(host, this, None, &["How are you? Still ok? Not too drunk?"])?;
                    this.set_stage(15);
                }
                15 => {
                    say(
                        host,
                        this,
                        None,
                        &["Would you care for another, my friend?"],
                    )?;
                    this.set_stage(16);
                }
                16 => {
                    let l = ["I better not, I don't want to be drunk on duty."];
                    npc(host, this, None, &l)?;
                    this.set_stage(17);
                }
                17 => {
                    let l = [
                        "Here, just keep these for later,",
                        "I hate to see a thirsty guard.",
                    ];
                    say(host, this, None, &l)?;
                    this.set_stage(18);
                }
                18 => {
                    if beer(host, &p)? && beer(host, &p)? {
                        let l = [
                            "You hand two more beers to the guard.",
                            "He takes a sip of one, and then he drinks the both.",
                        ];
                        message(host, this, &l)?;
                        this.set_stage(19);
                        let key = format!("/save:{GUARD_DRUNK}");
                        content::Services::put_attribute(host, &p, &key, Attr::Bool(true))?;
                    }
                }
                19 => {
                    let l = [
                        "Franksh, that wash just what I need to shtay on guard.",
                        "No more beersh, I don't want to get drunk.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(20);
                }
                20 => {
                    message(
                        host,
                        this,
                        &["The guard is drunk, and no longer a problem."],
                    )?;
                    this.set_stage(21);
                }
                21 => this.end(host)?,
                23 => {
                    let l = ["Hello friend, I am just rescuing the prince, is that ok?"];
                    say(host, this, None, &l)?;
                    this.set_stage(24);
                }
                24 => {
                    let l = [
                        "Thatsh a funny joke. You are lucky I am shober. Go",
                        "in peace, friend.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(21);
                }
                _ => {}
            }
            return Ok(true);
        }
        match this.stage() {
            0 => {
                say(host, this, HG, &["Hi, who are you guarding here?"])?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "Can't say, all very secret. You should get out of here.",
                    "I am not suposed to talk while I guard.",
                ];
                npc(host, this, HG, &l)?;
                this.set_stage(2);
            }
            2 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
