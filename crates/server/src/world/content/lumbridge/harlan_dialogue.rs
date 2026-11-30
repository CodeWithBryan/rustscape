//! `HarlanDialogue` (content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java).
//! Harlan, the Lumbridge melee tutor (NPC 705): weapon types, skillcapes and
//! the Defence cape at 99, and the training sword (9703) and shield (9704).
//!
//! Checked against fixtures/harlan-dialogue (oracle/harlan-dialogue);
//! docs/harlan-dialogue.md has the scope and the services. Every call outside
//! the dialogue library is a required [`tutors::Host`] or
//! [`content::Services`] service with no default.
use super::tutors::{self, Container, lines, npc_arg, options, say_npc, say_player};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Harlan.
pub const HARLAN: i32 = 705;
/// `SWORD = new Item(9703)`.
pub const SWORD: i32 = 9703;
/// `SHIELD = new Item(9704)`.
pub const SHIELD: i32 = 9704;

/// HarlanDialogue's calls outside the dialogue library are all
/// [`tutors::Host`]'s.
pub trait Host: tutors::Host {}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.HarlanDialogue",
    topic: "harlan-dialogue",
    live: true,
};

/// `HarlanDialogue`, the registered prototype (ClassScanner: `HarlanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HarlanDialogue)
}

const HALF_GUILTY: Option<FacialExpression> = Some(FacialExpression::HalfGuilty);
const FIRST_OPTIONS: [&str; 3] = [
    "Can you tell me about different weapon types I can use?",
    "Please tell me about skillcapes.",
    "Bye.",
];
const CONTAINERS: [Container; 3] = [Container::Inventory, Container::Bank, Container::Equipment];

/// `hasBoth()`: one count per container holding the sword and one per
/// container holding the shield, at least two.
fn has_both<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<bool> {
    let (sword, shield) = (
        host.constant_item(SWORD, 1)?,
        host.constant_item(SHIELD, 1)?,
    );
    let mut count = 0;
    for c in CONTAINERS {
        if host.contains_item(player, c, &sword)? {
            count += 1;
        }
        if host.contains_item(player, c, &shield)? {
            count += 1;
        }
    }
    Ok(count >= 2)
}
/// `hasItem(item)`: the first container holding it.
fn has_item<H: content::Host>(host: &mut H, player: &NodeHandle, item: &H::Item) -> Result<bool> {
    for c in CONTAINERS {
        if host.contains_item(player, c, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `HarlanDialogue`.
pub struct HarlanDialogue;
impl<H: content::Host> PluginBody<H> for HarlanDialogue {
    fn class_name(&self) -> &str {
        "HarlanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HARLAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HarlanDialogue).map(Some)
    }
    /// `npc = (NPC) args[0]`, the first options, stage 0.
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        this.set_npc(npc_arg(args)?);
        options(host, this, &FIRST_OPTIONS)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let h = HALF_GUILTY;
        match this.stage() {
            0 => match button {
                1 => {
                    say_player(
                        host,
                        this,
                        h,
                        &["Can you tell me about different weapon types I can", "use?"],
                    )?;
                    this.set_stage(10);
                }
                2 => {
                    say_player(host, this, h, &["Please tell me about skillcapes."])?;
                    this.set_stage(20);
                }
                3 => {
                    say_player(host, this, h, &["Bye."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            10 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Well let me see now...There are stabbing type weapons",
                        "such as daggers, then you have swords which are",
                        "slashing, maces that have great crushing abilities, battle",
                        "axes which are powerful and spears which can be good",
                    ],
                )?;
                this.set_stage(11);
            }
            11 => {
                say_npc(host, this, h, &["for Defence and many forms of Attack."])?;
                this.set_stage(12);
            }
            12 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "It depends a lot on how you want to fight. Experiment",
                        "and find out what is best for you. Never be scared to",
                        "try out a new weapon; you never know, you might like",
                        "it! Why, I tried all of them for a while and settled on",
                    ],
                )?;
                this.set_stage(13);
            }
            13 => {
                say_npc(host, this, h, &["this rather good sword!"])?;
                this.set_stage(14);
            }
            14 => {
                options(
                    host,
                    this,
                    &["I'd like a training sword and shield.", "Bye"],
                )?;
                this.set_stage(15);
            }
            15 => match button {
                1 => {
                    say_player(host, this, h, &["I'd like a training sword and shield."])?;
                    this.set_stage(16);
                }
                2 => {
                    say_player(host, this, h, &["Bye."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            16 => {
                let p = tutors::player(this)?;
                if has_both(host, &p)? {
                    say_npc(
                        host,
                        this,
                        None,
                        &[
                            "You already have them! If they're not in your",
                            "inventory, perhaps you should check your bank.",
                        ],
                    )?;
                    this.set_stage(99);
                    return Ok(true);
                }
                let shield = host.constant_item(SHIELD, 1)?;
                if has_item(host, &p, &shield)? {
                    // Stage 16 again: every Continue repeats this line.
                    say_npc(
                        host,
                        this,
                        None,
                        &["You already have a shield but I can give you a sword."],
                    )?;
                    this.set_stage(16);
                    return Ok(true);
                }
                let sword = host.constant_item(SWORD, 1)?;
                if has_item(host, &p, &sword)? {
                    say_npc(
                        host,
                        this,
                        None,
                        &["You already have a sword but I can give you a shield."],
                    )?;
                    this.set_stage(17);
                    return Ok(true);
                }
                if host.add_item(&p, Container::Inventory, &sword)? {
                    let message = lines(&["Harlan gives you a training sword."]);
                    tutors::interp(this)?.send_item_message(host, &sword, &message)?;
                } else {
                    this.end(host)?;
                }
                this.set_stage(17);
            }
            17 => {
                let p = tutors::player(this)?;
                let shield = host.constant_item(SHIELD, 1)?;
                if host.add_item(&p, Container::Inventory, &shield)? {
                    let message = lines(&["Harlan gives you a training shield."]);
                    tutors::interp(this)?.send_item_message(host, &shield, &message)?;
                } else {
                    this.end(host)?;
                }
                this.set_stage(18);
            }
            18 | 26 | 30 | 99 => this.end(host)?,
            20 => {
                say_npc(
                    host,
                    this,
                    None,
                    &[
                        "Of course. Skillcapes are a symbol of achievement. Only",
                        "people who have mastered a skill and reached level 99",
                        "can get their hands on them and gain the benefits they",
                        "carry. Is there something else I can help you with,",
                    ],
                )?;
                this.set_stage(21);
            }
            21 => {
                say_npc(host, this, None, &["perhaps?"])?;
                this.set_stage(22);
            }
            22 => {
                let p = tutors::player(this)?;
                if host.static_level(&p, tutors::DEFENCE)? >= 99 {
                    options(
                        host,
                        this,
                        &[
                            "Can you tell me about different weapon types I can use?",
                            "Can I purchase a defence cape?",
                            "Bye.",
                        ],
                    )?;
                    this.set_stage(23);
                    return Ok(true);
                }
                options(host, this, &FIRST_OPTIONS)?;
                this.set_stage(0);
            }
            // Any button: every option of stage 22's purchase menu leads here.
            23 => {
                say_npc(
                    host,
                    this,
                    None,
                    &["You will have to pay a fee of 99,000 gp."],
                )?;
                this.set_stage(24);
            }
            24 => {
                options(host, this, &["Okay.", "No, thanks."])?;
                this.set_stage(25);
            }
            25 => match button {
                1 => {
                    say_player(host, this, None, &["Okay."])?;
                    this.set_stage(27);
                }
                2 => {
                    say_player(host, this, None, &["No, thanks."])?;
                    this.set_stage(26);
                }
                _ => {}
            },
            27 => {
                let p = tutors::player(this)?;
                if host.skillcape_purchase(&p, tutors::DEFENCE)? {
                    this.npc_lines(host, &lines(&["There you go! Enjoy."]))?;
                }
                this.set_stage(26);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
