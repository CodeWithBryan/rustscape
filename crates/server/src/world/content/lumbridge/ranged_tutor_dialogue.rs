//! `RangedTutorDialogue` (content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java).
//! Nemarti, the Lumbridge ranged tutor (NPC 1861): Talk-to teaches the
//! basics and fletching; Claim (GameInstructorPlugin's `open(id, npc, true)`)
//! gives a training shortbow (9705) and then 25 training arrows (9706) at
//! most every 30 minutes, shared with Mikasi's runes through
//! GlobalData.tutorClaim.
//!
//! Checked against fixtures/ranged-tutor-dialogue (oracle/ranged-tutor-dialogue);
//! docs/ranged-tutor-dialogue.md has the scope and the services. Every call
//! outside the dialogue library is a required [`tutors::Host`] or
//! [`content::Services`] service with no default.
use super::tutors::{self, Container, lines, npc_arg, options, say_npc, say_player};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression, NodeHandle, Plugin, PluginBody, Result},
};
use std::sync::OnceLock;

/// `getIds()`: Nemarti.
pub const NEMARTI: i32 = 1861;
/// `BOW = new Item(9705)`: the training shortbow.
pub const BOW: i32 = 9705;
/// `ARROW = new Item(9706)`: the training arrows.
pub const ARROW: i32 = 9706;
/// The claim's 30 minutes: `System.currentTimeMillis() + 1800000`.
pub const CLAIM_MILLIS: i64 = 1_800_000;

/// RangedTutorDialogue's calls outside the dialogue library are all
/// [`tutors::Host`]'s.
pub trait Host: tutors::Host {}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.RangedTutorDialogue",
    topic: "ranged-tutor-dialogue",
    live: true,
};

/// `RangedTutorDialogue`, the registered prototype (ClassScanner: `RangedTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RangedTutorDialogue::<H>::new())
}

const HALF_GUILTY: Option<FacialExpression> = Some(FacialExpression::HalfGuilty);
const FIRST_OPTIONS: [&str; 3] = [
    "Can you teach me the basics please?",
    "What about fletching?",
    "Goodbye.",
];
const CHEEKY: [&str; 4] = [
    "I work with the Ranged Combat tutor to give out",
    "consumable items that you may need for combat such",
    "as arrows and runes. However we have had some",
    "cheeky people try to take both!",
];

/// `RangedTutorDialogue`, with its two instance fields: `BOW` and `ARROW`
/// are `new Item(...)` field initialisers, run by every constructor after
/// the DialoguePlugin constructor.
pub struct RangedTutorDialogue<H: content::Host> {
    fields: OnceLock<(H::Item, H::Item)>,
}
impl<H: content::Host> RangedTutorDialogue<H> {
    fn new() -> Self {
        Self {
            fields: OnceLock::new(),
        }
    }
    /// The field initialisers. An instance runs them right after
    /// `Plugin::new` (the DialoguePlugin constructor). The prototype is built
    /// without a host, so its two `new Item` run at its first `getIds()`,
    /// which is ClassScanner's `init()`: the next recorded call after the
    /// constructor in the original too.
    fn fields(&self, host: &mut H) -> Result<(H::Item, H::Item)> {
        if let Some(fields) = self.fields.get() {
            return Ok(fields.clone());
        }
        let bow = host.new_item(BOW)?;
        let arrow = host.new_item(ARROW)?;
        Ok(self.fields.get_or_init(|| (bow, arrow)).clone())
    }
}

impl<H: content::Host> PluginBody<H> for RangedTutorDialogue<H> {
    fn class_name(&self) -> &str {
        "RangedTutorDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        self.fields(host)?;
        Ok(vec![NEMARTI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player, RangedTutorDialogue::<H>::new())?;
        if let Some(body) = plugin.body::<RangedTutorDialogue<H>>() {
            body.fields(host)?;
        }
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        this.set_npc(npc_arg(args)?);
        if args.len() == 2 {
            // Claim.
            let p = tutors::player(this)?;
            if host.tutor_claim(&p)? > host.current_time_millis()? {
                say_npc(host, this, None, &CHEEKY)?;
                this.set_stage(200);
                return Ok(true);
            }
            this.set_stage(99);
            let (bow, arrow) = self.fields(host)?;
            let refusals = [
                (
                    Container::Inventory,
                    &bow,
                    "You have a training bow in your inventory.",
                ),
                (
                    Container::Bank,
                    &bow,
                    "You have a training bow in your bank.",
                ),
                (
                    Container::Equipment,
                    &bow,
                    "You're wielding your training bow.",
                ),
                (
                    Container::Inventory,
                    &arrow,
                    "You have a training arrows in your inventory.",
                ),
                (
                    Container::Bank,
                    &arrow,
                    "You have a training arrows in your bank.",
                ),
                (
                    Container::Equipment,
                    &arrow,
                    "You're wielding training arrows.",
                ),
            ];
            for (container, item, line) in refusals {
                if host.contains_item(&p, container, item)? {
                    say_npc(host, this, None, &[line])?;
                    return Ok(true);
                }
            }
            if host.free_slots(&p, Container::Inventory)? < 2 {
                this.end(host)?;
                tutors::dispatch_message(host, &p, "Not enough inventory space.")?;
                return Ok(true);
            }
            if host.add_item(&p, Container::Inventory, &bow)? {
                let message = lines(&[
                    "Nemarti gives you a Training Shortbow. It can only be used with Training Arrows.",
                ]);
                tutors::interp(this)?.send_item_message(host, &bow, &message)?;
                this.set_stage(230);
                let until = host.current_time_millis()?.wrapping_add(CLAIM_MILLIS);
                host.set_tutor_claim(&p, until)?;
                return Ok(true);
            }
            return Ok(true);
        }
        options(host, this, &FIRST_OPTIONS)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let h = HALF_GUILTY;
        match this.stage() {
            230 => {
                // `new Item(ARROW.getId(), 25)`; a refused add stays at 230.
                let (_, arrow) = self.fields(host)?;
                let id = host.item_id(&arrow)?;
                let arrows = host.new_item_amount(id, 25)?;
                let p = tutors::player(this)?;
                if host.add_item(&p, Container::Inventory, &arrows)? {
                    let message = lines(&[
                        "Nemarti gives you 25 training arrows. They can only be used with the Training Shortbow.",
                    ]);
                    tutors::interp(this)?.send_item_message(host, &arrows, &message)?;
                    this.set_stage(231);
                    let until = host.current_time_millis()?.wrapping_add(CLAIM_MILLIS);
                    host.set_tutor_claim(&p, until)?;
                    return Ok(true);
                }
            }
            17 | 30 | 99 | 201 | 231 => this.end(host)?,
            1 => match button {
                1 => {
                    say_player(host, this, h, &["Can you teach me the basics please?"])?;
                    this.set_stage(10);
                }
                2 => {
                    say_player(host, this, h, &["What about fletching?"])?;
                    this.set_stage(20);
                }
                3 => {
                    say_player(host, this, h, &["Goodbye."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            10 => {
                say_npc(
                    host,
                    this,
                    h,
                    &["To start with you'll need a bow and arrows."],
                )?;
                this.set_stage(11);
            }
            11 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Mikasi, the Magic Combat tutor and I both give you",
                        "items every 30 minutes, however you must choose",
                        "wether you want runes or ranged equipment. To",
                        "claim ranged equipment, right-click on me and choose",
                    ],
                )?;
                this.set_stage(12);
            }
            12 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Claim, to claim runes right-click on the Magic Combat",
                        "tutor and select Claim.",
                    ],
                )?;
                this.set_stage(13);
            }
            13 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "When you have both bow and arrows, wield them by",
                        "right-clicking on them in your inventory and selecting",
                        "wield.",
                    ],
                )?;
                this.set_stage(14);
            }
            14 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "To set the way you shoot, click on the crossed swords",
                        "above your inventory. This will open the combat",
                        "interface where you can pick how you shoot your bow.",
                        "Accurate means that you will shoot less often but be",
                    ],
                )?;
                this.set_stage(15);
            }
            15 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "more likely to hit, rapid means you shoot more often",
                        "but might not hit so often and long range means just",
                        "that, it increases your range. I prefer rapid personally,",
                        "experiment and try it out!",
                    ],
                )?;
                this.set_stage(16);
            }
            16 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "The Training Shortbow and Training Arrows can only",
                        "be used together. Remember to pick up your arrows,",
                        "re-use them and come back when you need more.",
                    ],
                )?;
                this.set_stage(17);
            }
            20 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Ahh the art of making your own bow and arrows. It's",
                        "quite simple really. You'll need an axe to cut some logs",
                        "from trees and a knife. Knives can be found in and",
                        "arround the Lumbridge castle and in the Varrock",
                    ],
                )?;
                this.set_stage(21);
            }
            21 => {
                say_npc(host, this, h, &["General store upstairs."])?;
                this.set_stage(22);
            }
            22 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Use your knife on the logs, this will bring up a list of",
                        "items you can make. Right-click on the item of your",
                        "choice and choose the amount to fletch.",
                    ],
                )?;
                this.set_stage(23);
            }
            23 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "For arrows you will need to smith some arrow heads",
                        "and kill some chickens for feathers. Add the feathers",
                        "and heads to the shafts to make arrows you can use.",
                    ],
                )?;
                this.set_stage(24);
            }
            24 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "You'll need to find a flax field, there's one south of",
                        "Seer's Village. Gather flax, then spin it on a spinning",
                        "wheel, there's one in Seers' Village too. This makes bow",
                        "strings which you can then use on the unstrung bows",
                    ],
                )?;
                this.set_stage(25);
            }
            25 => {
                say_npc(host, this, h, &["to make a working bow!"])?;
                this.set_stage(26);
            }
            26 => {
                say_player(
                    host,
                    this,
                    h,
                    &[
                        "Brilliant. If I forget anything I'll come talk to you",
                        "again.",
                    ],
                )?;
                this.set_stage(27);
            }
            27 => {
                options(host, this, &FIRST_OPTIONS)?;
                this.set_stage(1);
            }
            200 => {
                say_npc(
                    host,
                    this,
                    None,
                    &[
                        "So, every half an hour, you may come back and claim",
                        "either arrows OR runes, but not both. Come back in a",
                        "while for runes, or simply make your own.",
                    ],
                )?;
                this.set_stage(201);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
