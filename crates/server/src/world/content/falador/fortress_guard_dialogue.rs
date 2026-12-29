//! `FortressGuardDialogue` (content/region/asgarnia/falador/quest/blackknightsfortress/FortressGuardDialogue.java).
//! The Black Knights' Fortress guards (609, 4603 to 4606): outside, a
//! player out of uniform (bronze med helm and iron chainbody worn) is sent
//! away; BKFortressPlugin opens it with two arguments at the guarded
//! entrance's door (2338: "high security military installation") and with
//! three at the meeting room's ("I wouldn't go in there"), whose "going in
//! anyway" walks the player through the door at 3020, 3515 and sets the
//! first Black Knight (179) about on them.
//!
//! Checked against fixtures/bk-listen-dialogue (oracle/bk-listen-dialogue),
//! which compiles it with BKListenDialogue, BKFortressPlugin, BKCabbagePlugin
//! and BlackKnightsFortress under the quest kit's overlay;
//! docs/black-knights-fortress.md has the scope. The door's walk is Wydin's
//! service and `RegionManager.getObject` the manor plugin's; the local NPCs
//! and the attack are this module's [`Host`].
use crate::world::{
    content::{
        self, Actor, Container,
        draynor::draynor_manor_plugin::Host as Objects,
        lumbridge::tutors::Host as Tutors,
        portsarim::wydin_dialogue::Host as Wydin,
        varrock::gc::{npc, say, select},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const GUARDS: [i32; 5] = [609, 4603, 4604, 4605, 4606];
/// `UNIFORM`: the bronze med helm and the iron chainbody.
pub const UNIFORM: [i32; 2] = [1139, 1101];
/// The meeting room's door (`RegionManager.getObject(3020, 3515, 0)`).
pub const MEETING_DOOR: [i32; 3] = [3020, 3515, 0];
/// The Black Knight who attacks.
pub const BLACK_KNIGHT: i32 = 179;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.quest.blackknightsfortress.FortressGuardDialogue",
    topic: "fortress-guard-dialogue",
    live: true,
};

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `RegionManager.getLocalNPCs(player.getLocation())` (distance 16), in
    /// the region manager's order.
    fn fg_local_npcs(&mut self, player: &NodeHandle) -> Result<Vec<Self::Npc>>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn fg_npc_attack(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
}

/// `FortressGuardDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FortressGuardDialogue)
}

/// `inUniform(player)`: each UNIFORM item in the equipment
/// (`containsItem`), stopping at the first missing.
pub fn in_uniform<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<bool> {
    for id in UNIFORM {
        let item = Tutors::constant_item(host, id, 1)?;
        if !content::Services::container_contains_item(host, player, Container::Equipment, &item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

const WORK: &str = "Yes, but I work here!";
const SORRY: &str = "Oh, sorry.";
const BELONG: &str = "So who does it belong to?";
const PLEASE: &str = "Oh pleeeaase let me in!";
const UNIFORM_Q: &str = "So what is this uniform?";
const WONT: &str = "Okay, I won't.";
const ANYWAY: &str = "I don't care. I'm going in anyway.";

/// `FortressGuardDialogue`.
pub struct FortressGuardDialogue;
impl<H: content::Host> PluginBody<H> for FortressGuardDialogue {
    fn class_name(&self) -> &str {
        "FortressGuardDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(GUARDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FortressGuardDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        if args.len() == 2 {
            let l = [
                "Hey! You can't come in here! This is a high security",
                "military installation!",
            ];
            npc(host, this, Some(F::Angry), &l)?;
            this.set_stage(40);
            return Ok(true);
        }
        if args.len() == 3 {
            let l = [
                "I wouldn't go in there if I were you. Those Black",
                "Knights are in an important meeting. They said they'd",
                "kill anyone who went in there!",
            ];
            npc(host, this, Some(F::Neutral), &l)?;
            this.set_stage(50);
            return Ok(true);
        }
        let p = this.player().ok_or(Error::Null)?;
        if !in_uniform(host, &p)? {
            npc(
                host,
                this,
                Some(F::Angry),
                &["Get lost. This is private property."],
            )?;
            this.set_stage(0);
        } else {
            npc(host, this, Some(F::Furious), &["Hey! Get back on duty!"])?;
            this.set_stage(30);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        let n = Some(F::Neutral);
        match this.stage() {
            0 => {
                say(host, this, Some(F::HalfGuilty), &[WORK])?;
                to(1);
            }
            1 => {
                let l = [
                    "Well, this is the guards' entrance. I might be new here",
                    "but I can tell you're not a guard.",
                ];
                npc(host, this, n, &l)?;
                to(2);
            }
            2 => {
                say(host, this, Some(F::Asking), &["How can you tell?"])?;
                to(3);
            }
            3 => {
                let l = ["You're not even wearing proper guards uniform!"];
                npc(host, this, Some(F::Angry), &l)?;
                to(4);
            }
            4 => {
                select(host, this, &[PLEASE, UNIFORM_Q])?;
                to(5);
            }
            5 => match button {
                1 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &["Oh pleeeaaase let me in!"],
                    )?;
                    to(10);
                }
                2 => {
                    say(host, this, Some(F::Asking), &[UNIFORM_Q])?;
                    to(20);
                }
                _ => {}
            },
            10 => {
                npc(
                    host,
                    this,
                    Some(F::Annoyed),
                    &["Go away. You're getting annoying."],
                )?;
                to(11);
            }
            11 | 24 | 31 | 43 | 46 | 53 => this.end(host)?,
            20 => {
                let l = [
                    "Well you can see me wearing it. It's an iron chainbody",
                    "and a medium bronze helm.",
                ];
                npc(host, this, n, &l)?;
                to(21);
            }
            21 => {
                let l = [
                    "Hmmm... I wonder if I can make that or get some in",
                    "the local towns...",
                ];
                say(host, this, Some(F::HalfAsking), &l)?;
                to(22);
            }
            22 => {
                npc(
                    host,
                    this,
                    Some(F::HalfAsking),
                    &["What was that you muttered?"],
                )?;
                to(23);
            }
            23 => {
                say(host, this, Some(F::Suspicious), &["Oh, nothing important!"])?;
                to(24);
            }
            30 => {
                say(host, this, Some(F::Suspicious), &["Uh..."])?;
                to(31);
            }
            40 => {
                select(host, this, &[WORK, SORRY, BELONG])?;
                to(41);
            }
            41 => match button {
                1 => {
                    say(host, this, Some(F::HalfGuilty), &[WORK])?;
                    to(1);
                }
                2 => {
                    say(host, this, Some(F::HalfGuilty), &[SORRY])?;
                    to(42);
                }
                3 => {
                    say(host, this, Some(F::Asking), &[BELONG])?;
                    to(44);
                }
                _ => {}
            },
            42 => {
                npc(host, this, n, &["Don't let it happen again."])?;
                to(43);
            }
            44 => {
                let l = [
                    "This fortress belongs to the order of Black Knights",
                    "known as the Kinshra.",
                ];
                npc(host, this, n, &l)?;
                to(45);
            }
            45 => {
                say(host, this, Some(F::Friendly), &["Oh. Okay, thanks."])?;
                to(46);
            }
            50 => {
                select(host, this, &[WONT, ANYWAY])?;
                to(51);
            }
            51 => match button {
                1 => {
                    say(host, this, n, &[WONT])?;
                    to(52);
                }
                2 => {
                    say(host, this, n, &[ANYWAY])?;
                    to(54);
                }
                _ => {}
            },
            52 => {
                npc(host, this, n, &["Wise move."])?;
                to(53);
            }
            54 => {
                this.end(host)?;
                let p = this.player().ok_or(Error::Null)?;
                // handleAutowalkDoor's door is a non-null Kotlin parameter.
                let door = Objects::dm_region_object(host, MEETING_DOOR)?.ok_or(Error::Null)?;
                Wydin::wydin_autowalk_door(host, &p, &door)?;
                for knight in Host::fg_local_npcs(host, &p)? {
                    if d::Host::npc_id(host, &knight)? == BLACK_KNIGHT {
                        Host::fg_npc_attack(host, &knight, &p)?;
                        content::Services::send_chat(host, Actor::Npc(&knight), "Die, intruder!")?;
                        return Ok(true);
                    }
                }
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
