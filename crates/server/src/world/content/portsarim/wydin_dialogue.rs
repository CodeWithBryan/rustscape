//! `WydinDialogue` (content/region/asgarnia/portsarim/dialogue/WydinDialogue.java)
//! and `WydinDoorPlugin` (content/region/asgarnia/portsarim/handlers/WydinDoorPlugin.java).
//! Wydin (557) runs Port Sarim's food store: his shop, the banana
//! recommendation, and the job that makes the player an employee
//! (`globalData.wydinEmployee`) when a white apron (1005) is held, worn or
//! banked. The back room's door (2069) sends a player without the apron worn
//! (standing at x 3011..3018) to his door lines (`open(557, true, true)`);
//! otherwise it is an autowalk door.
//!
//! Checked against fixtures/wydin-dialogue (oracle/wydin-dialogue);
//! docs/pirates-treasure.md has the scope. The GlobalData field is
//! LuthasDialogue's [`Global`] service; the door's walk is this module's
//! [`Host`].
use crate::world::{
    content::{
        self, Container, SceneryRef,
        karamja::luthas_dialogue::{Global, Host as Globals},
        misthalin::priest_in_peril_option_plugin::Host as Options,
        portsarim::port_sarim_plugin::Host as Location,
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Wydin.
pub const WYDIN: i32 = 557;
/// The white apron.
pub const WHITE_APRON: i32 = 1005;
/// The back room's door.
pub const DOOR: i32 = 2069;
/// WydinDoorPlugin's class name (the class scan).
pub const DOOR_CLASS: &str = "content.region.asgarnia.portsarim.handlers.WydinDoorPlugin";
/// `getClass().getSimpleName()`.
pub const DOOR_SIMPLE_NAME: &str = "WydinDoorPlugin";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.portsarim.dialogue.WydinDialogue",
    topic: "wydin-dialogue",
    live: true,
};

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer not read).
    fn wydin_autowalk_door(&mut self, player: &NodeHandle, door: &SceneryRef) -> Result<()>;
}

/// `WydinDialogue`, the registered prototype (ClassScanner: `WydinDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WydinDialogue)
}

fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `interpreter.sendDialogues(557, expression, lines...)`.
fn wydin<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    let lines = content::java_plugin::lines(l);
    interpreter.send_dialogues(host, WYDIN, F::or_unset(Some(e)), false, &lines)?;
    Ok(())
}
/// `interpreter.sendDialogues(player, expression, lines...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, Some(e), &content::java_plugin::lines(l))
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::options(host, this, "Select an Option", l)
}
fn employee<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<bool> {
    Ok(Globals::global_get(host, &me(this)?, Global::WydinEmployee)? != 0)
}
/// `npc.openShop(player)` of the plugin's `npc` field.
fn shop<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let npc = this.npc().ok_or(Error::Null)?;
    content::Services::open_shop(host, &npc, &me(this)?)?;
    Ok(())
}

/// `WydinDialogue`.
pub struct WydinDialogue;
impl<H: content::Host> PluginBody<H> for WydinDialogue {
    fn class_name(&self) -> &str {
        "WydinDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WYDIN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WydinDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        // `if (args.length == 2) door = (boolean) args[1]`.
        let door = if args.len() == 2 {
            content::java_plugin::bool_arg(args, 1)?
        } else {
            false
        };
        if door {
            if employee(host, this)? {
                let l = [
                    "Can you put your white apron on before going in there",
                    "please.",
                ];
                wydin(host, this, F::HalfGuilty, &l)?;
            } else {
                let l = [
                    "Hey, you can't go in there. Only employees of the",
                    "grocery store can go in.",
                ];
                wydin(host, this, F::Angry, &l)?;
            }
            this.set_stage(100);
            return Ok(true);
        }
        content::java_plugin::npc_arg(this, args)?;
        if employee(host, this)? {
            wydin(
                host,
                this,
                F::Asking,
                &["Is it nice and tidy round the back now?"],
            )?;
        } else {
            let l = [
                "Welcome to my food store! Would you like to buy",
                "anything?",
            ];
            wydin(host, this, F::Happy, &l)?;
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        if employee(host, this)? {
            match this.stage() {
                0 => {
                    let l = [
                        "Yes, can I work out front now?",
                        "Yes, are you going to pay me yet?",
                        "No, it's a complete mess.",
                        "Can I buy something please?",
                    ];
                    options(host, this, &l)?;
                    to(1);
                }
                1 => match button {
                    1 => {
                        player(host, this, F::Asking, &["Yes, can I work out front now?"])?;
                        to(10);
                    }
                    2 => {
                        player(
                            host,
                            this,
                            F::Asking,
                            &["Yes, are you going to pay me yet?"],
                        )?;
                        to(20);
                    }
                    3 => {
                        player(host, this, F::HalfGuilty, &["No, it's a complete mess."])?;
                        to(30);
                    }
                    4 => {
                        player(host, this, F::HalfGuilty, &["Can I buy something please?"])?;
                        to(40);
                    }
                    _ => {}
                },
                10 => {
                    wydin(host, this, F::Neutral, &["No, I'm the one who works here."])?;
                    to(11);
                }
                11 | 21 | 32 | 100 => this.end(host)?,
                20 => {
                    wydin(host, this, F::Thinking, &["Umm... No, not yet."])?;
                    to(21);
                }
                30 => {
                    player(host, this, F::HalfGuilty, &["No, it's a complete mess."])?;
                    to(31);
                }
                31 => {
                    let l = ["Ah well, it'll give you something to do, won't it."];
                    wydin(host, this, F::Thinking, &l)?;
                    to(32);
                }
                40 => {
                    wydin(host, this, F::Happy, &["Yes, ofcourse."])?;
                    to(41);
                }
                41 => {
                    this.end(host)?;
                    shop(host, this)?;
                }
                _ => {}
            }
            return Ok(true);
        }
        match this.stage() {
            0 => {
                let l = [
                    "Yes please.",
                    "No, thank you.",
                    "What can you recommend?",
                    "Can I get a job here?",
                ];
                options(host, this, &l)?;
                to(1);
            }
            1 => match button {
                1 => {
                    player(host, this, F::Happy, &["Yes please."])?;
                    to(10);
                }
                2 => {
                    player(host, this, F::HalfGuilty, &["No, thank you."])?;
                    to(20);
                }
                3 => {
                    player(host, this, F::Asking, &["What can you recommend?"])?;
                    to(30);
                }
                4 => {
                    player(host, this, F::Asking, &["Can I get a job here?"])?;
                    to(40);
                }
                _ => {}
            },
            10 => {
                this.end(host)?;
                shop(host, this)?;
            }
            20 | 46 | 100 => this.end(host)?,
            30 => {
                let l = [
                    "We have this really exotic fruit all the way from",
                    "Karamja. It's called a banana.",
                ];
                wydin(host, this, F::Happy, &l)?;
                to(31);
            }
            31 => {
                let l = [
                    "Hmm, I think I'll try one.",
                    "I don't like the sound of that.",
                ];
                options(host, this, &l)?;
                to(32);
            }
            32 => match button {
                1 => {
                    player(host, this, F::Friendly, &["Hmm, I think I'll try one."])?;
                    to(10);
                }
                2 => {
                    player(
                        host,
                        this,
                        F::HalfGuilty,
                        &["I don't like the sound of that."],
                    )?;
                    to(100);
                }
                _ => {}
            },
            40 => {
                let l = [
                    "Well, you're keen, I'll give you that. Okay, I'll give you",
                    "a go. Have you got your own white apron?",
                ];
                wydin(host, this, F::Happy, &l)?;
                to(41);
            }
            41 => {
                let p = me(this)?;
                let has = |host: &mut H, c: Container| {
                    content::Services::container_contains(host, &p, c, WHITE_APRON, 1)
                };
                if !has(host, Container::Inventory)?
                    && !has(host, Container::Equipment)?
                    && !has(host, Container::Bank)?
                {
                    player(host, this, F::Sad, &["No, I haven't."])?;
                    to(42);
                } else {
                    player(host, this, F::Happy, &["Yes, I have one."])?;
                    to(50);
                }
            }
            42 => {
                let l = [
                    "Well, you can't work here unless you have a white",
                    "apron. Health and safety regulations, you understand.",
                ];
                wydin(host, this, F::Friendly, &l)?;
                to(43);
            }
            43 => {
                player(host, this, F::Asking, &["Where can I get one of those?"])?;
                to(44);
            }
            44 => {
                let l = [
                    "Well, I get all of mine over at the clothing shop in",
                    "Varrock. They sell them cheap there.",
                ];
                wydin(host, this, F::Friendly, &l)?;
                to(45);
            }
            45 => {
                let l = [
                    "Oh, and I'm sure that I've seen a spare one over in",
                    "Gerrant's fish store somewhere. It's the little place just",
                    "north of here.",
                ];
                wydin(host, this, F::Friendly, &l)?;
                to(46);
            }
            50 => {
                Globals::global_set(host, &me(this)?, Global::WydinEmployee, 1)?;
                let l = [
                    "Wow - you are well prepared! You're hired. Go through",
                    "to the back and tidy up for me, please.",
                ];
                wydin(host, this, F::Happy, &l)?;
                to(100);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// WydinDoorPlugin's `newInstance(arg)`: the door's "option:open" put (it
/// returns null, which the class scan ignores).
pub fn door_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Options::put_scenery_option_handler(host, DOOR, "option:open", DOOR_CLASS)
}

/// WydinDoorPlugin's `handle(player, node, option)` on an NPC: it puts the
/// handler into no NPC definition; the original's `(Scenery) node` cast is
/// reached only past the apron check, so this is never called.
pub fn door_handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}

/// WydinDoorPlugin's `handle(player, node, option)`: without the apron
/// worn, at x 3011..3018, Wydin's door lines (`open(557, true, true)`);
/// otherwise the autowalk door.
pub fn door_handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    door: &SceneryRef,
    _: &str,
) -> Result<bool> {
    if !content::Services::container_contains(host, player, Container::Equipment, WHITE_APRON, 1)? {
        // `getLocation().getX()` read once for each bound.
        let x = |host: &mut H| Ok::<_, Error>(Location::psp_player_location(host, player)?[0]);
        if x(host)? >= 3011 && x(host)? <= 3018 {
            let args = [d::Arg::Bool(true), d::Arg::Bool(true)];
            let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
            interpreter.open(host, WYDIN, &args)?;
            return Ok(true);
        }
    }
    Host::wydin_autowalk_door(host, player, door)?;
    Ok(true)
}
