//! `MagicTutorDialogue` (content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java).
//! Mikasi, the Lumbridge magic tutor (NPC 4707): Talk-to teaches the basics
//! and points at Runecrafting; Claim (GameInstructorPlugin's
//! `open(id, npc, true)`) gives 30 mind runes (558) and 30 air runes (556)
//! at most every 30 minutes, shared with Nemarti's bow and arrows through
//! GlobalData.tutorClaim, unless the player dropped such runes nearby or
//! already holds some.
//!
//! Checked against fixtures/magic-tutor-dialogue (oracle/magic-tutor-dialogue);
//! docs/magic-tutor-dialogue.md has the scope and the services. Every call
//! outside the dialogue library is a required [`tutors::Host`] or
//! [`content::Services`] service with no default.
use super::tutors::{self, Container, npc_arg, options, say_npc, say_player};
use crate::world::{
    content,
    dialogue::{self as d, Arg, FacialExpression, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Mikasi.
pub const MIKASI: i32 = 4707;
/// `MIND_RUNE = new Item(558)`.
pub const MIND_RUNE: i32 = 558;
/// `AIR_RUNE = new Item(556)`.
pub const AIR_RUNE: i32 = 556;
/// The claim's 30 minutes: `System.currentTimeMillis() + 1800000`.
pub const CLAIM_MILLIS: i64 = 1_800_000;

/// MagicTutorDialogue's calls outside the dialogue library are all
/// [`tutors::Host`]'s.
pub trait Host: tutors::Host {}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.MagicTutorDialogue",
    topic: "magic-tutor-dialogue",
    live: true,
};

/// `MagicTutorDialogue`, the registered prototype (ClassScanner: `MagicTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MagicTutorDialogue)
}

const HALF_GUILTY: Option<FacialExpression> = Some(FacialExpression::HalfGuilty);
const FIRST_OPTIONS: [&str; 3] = [
    "Can you teach me the basics please?",
    "Teach me about making runes.",
    "Goodbye.",
];
const CHEEKY: [&str; 4] = [
    "I work with the Ranged Combat tutor to give out",
    "consumable items that you may need for combat such",
    "as arrows and runes. However we have had some",
    "cheeky people try to take both!",
];

/// `player.getInventory().containsItem(rune) || player.getBank().containsItem(rune)`.
fn holds<H: content::Host>(host: &mut H, player: &NodeHandle, rune: i32) -> Result<bool> {
    let item = host.constant_item(rune, 1)?;
    Ok(host.contains_item(player, Container::Inventory, &item)?
        || host.contains_item(player, Container::Bank, &item)?)
}

/// `add(mind)`: 30 runes into the inventory; only a successful add sends the
/// message, moves the stage and writes the claim time.
fn add<H: content::Host>(host: &mut H, this: &Plugin<H>, mind: bool) -> Result<()> {
    let p = tutors::player(this)?;
    let (id, message, stage) = if mind {
        (MIND_RUNE, "Mikasi gives you 30 mind runes.", 300)
    } else {
        (AIR_RUNE, "Mikasi gives you 30 air runes.", 301)
    };
    let runes = host.new_item_amount(id, 30)?;
    if host.add_item(&p, Container::Inventory, &runes)? {
        tutors::dispatch_message(host, &p, message)?;
        this.set_stage(stage);
        let until = host.current_time_millis()?.wrapping_add(CLAIM_MILLIS);
        host.set_tutor_claim(&p, until)?;
    }
    Ok(())
}

/// The claim's scan for runes the player dropped: 16 by 16 tiles from the
/// player's location (x outer, y inner), two `GroundItemManager.get` per
/// tile, each with its own `player.getLocation().transform(x, y, 0)`. A mind
/// rune counts through `droppedBy(player)` (which makes the player its
/// dropper), an air rune through `getDropper()`, read twice (`!= null`, then
/// `== player`). Answers the line's rune: "mind" whenever a mind rune is on
/// the tile, even one another player dropped.
fn dropped_runes<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
) -> Result<Option<&'static str>> {
    for x in 0..16 {
        for y in 0..16 {
            let location = host.location(player)?.ok_or(d::Error::Null)?;
            let at = host.transform(&location, x, y, 0);
            let ground = host.ground_item(MIND_RUNE, &at, Some(player))?;
            let location = host.location(player)?.ok_or(d::Error::Null)?;
            let at = host.transform(&location, x, y, 0);
            let second = host.ground_item(AIR_RUNE, &at, Some(player))?;
            let mind = match &ground {
                Some(g) => host.dropped_by(g, player)?,
                None => false,
            };
            let air = !mind
                && match &second {
                    Some(s) => {
                        host.dropper_is(s, player)?.is_some()
                            && host.dropper_is(s, player)? == Some(true)
                    }
                    None => false,
                };
            if mind || air {
                return Ok(Some(if ground.is_none() { "air" } else { "mind" }));
            }
        }
    }
    Ok(None)
}

/// `MagicTutorDialogue`.
pub struct MagicTutorDialogue;
impl<H: content::Host> PluginBody<H> for MagicTutorDialogue {
    fn class_name(&self) -> &str {
        "MagicTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MIKASI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MagicTutorDialogue).map(Some)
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
            if let Some(rune) = dropped_runes(host, &p)? {
                let first = format!("Someone seems to have dropped some {rune} runes on");
                let lines = [
                    first.as_str(),
                    "the floor, perhaps you should pick them up to use them.",
                ];
                say_npc(host, this, None, &lines)?;
                return Ok(true);
            }
            if host.free_slots(&p, Container::Inventory)? < 2 {
                this.end(host)?;
                tutors::dispatch_message(host, &p, "Not enough inventory space.")?;
                return Ok(true);
            }
            if holds(host, &p, MIND_RUNE)? {
                say_npc(host, this, None, &["You have some mind runes already!"])?;
                this.set_stage(69);
                return Ok(true);
            }
            if holds(host, &p, AIR_RUNE)? {
                say_npc(host, this, None, &["You have some air runes already!"])?;
                this.set_stage(70);
                return Ok(true);
            }
            add(host, this, true)?;
            add(host, this, false)?;
            this.set_stage(99);
            return Ok(true);
        }
        options(host, this, &FIRST_OPTIONS)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let h = HALF_GUILTY;
        match this.stage() {
            69 => {
                let p = tutors::player(this)?;
                if holds(host, &p, AIR_RUNE)? {
                    say_npc(host, this, None, &["You have some air runes already!"])?;
                    this.set_stage(99);
                    return Ok(true);
                }
                add(host, this, false)?;
                this.set_stage(99);
                this.end(host)?;
            }
            70 => {
                let p = tutors::player(this)?;
                if holds(host, &p, MIND_RUNE)? {
                    say_npc(host, this, None, &["You have some mind runes already!"])?;
                    this.set_stage(99);
                    return Ok(true);
                }
                add(host, this, true)?;
                this.set_stage(99);
                this.end(host)?;
            }
            30 | 99 | 201 | 301 => this.end(host)?,
            300 => add(host, this, false)?,
            1 => match button {
                1 => {
                    say_player(host, this, h, &["Can you teach me the basics please?"])?;
                    this.set_stage(10);
                }
                2 => {
                    say_player(host, this, h, &["Teach me about making runes."])?;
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
                    &[
                        "You can cast different spells according to what runes",
                        "you have in your inventory. To start off with you'll",
                        "need mind runes and air runes. These will allow you to",
                        "cast Wind Strike like you did in the tutorial.",
                    ],
                )?;
                this.set_stage(11);
            }
            11 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "Use the spell book icon in the top right of the control",
                        "panel to see what spells you can cast. If you have the",
                        "correct runes, the spell will light up.",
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
                        "Nemarti, the Ranged Combat tutor and I both give out",
                        "items every 30 minutes, however you must choose",
                        "whether you want runes or ranged equipment. To",
                        "claim runes, right-click on me and choose Claim, to claim",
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
                        "ranged equipment right-click on the Ranged Combat",
                        "tutor and select Claim.",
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
                        "When you have the spell available, click on it once, then",
                        "click on your target. A good target would be a monster",
                        "that is below your combat level.",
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
                        "Try rats in the castle or if you're feeling brave, the",
                        "goblins to the west of here have been causing a",
                        "nuisance of themselves.",
                    ],
                )?;
                this.set_stage(16);
            }
            16 | 21 => {
                options(host, this, &FIRST_OPTIONS)?;
                this.set_stage(1);
            }
            20 => {
                say_npc(
                    host,
                    this,
                    h,
                    &[
                        "I'd talk to the Duke of Lumbridge if I were you. I",
                        "hear he has an interesting artifact that might just have",
                        "something to do with Runecrafting. I expect there wil",
                        "be a quest involved too!",
                    ],
                )?;
                this.set_stage(21);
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
