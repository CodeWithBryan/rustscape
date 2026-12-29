//! `ProfessorOddensteinPlugin` (content/region/misthalin/draynor/dialogue/ProfessorOddensteinPlugin.java).
//! Professor Oddenstein (286), at the top of Draynor Manor: at stage 10 he
//! says Ernest is the chicken his machine made and sends the player after
//! the parts (stage 20); with the oil can, the pressure gauge and the rubber
//! tube he starts the machine (a pulse: the parts taken, Ernest made where
//! the chicken is and his dialogue opened); otherwise the machine and the
//! house.
//!
//! Checked against fixtures/professor-oddenstein-dialogue
//! (oracle/professor-oddenstein-dialogue), which compiles the class with
//! ErnestTheChicken and ErnestDialogue under Ernest the Chicken's overlay;
//! docs/ernest-the-chicken.md has the scope. Quest calls are Rune Mysteries'
//! shared service; `Repository.findNPC` is the goblin generals', `NPC.create`
//! and `init` The Restless Ghost's, `remove(Item...)` Mathias's; the rest is
//! this module's [`Host`].
use super::ernest_the_chicken::{ERNEST_THE_CHICKEN, OIL_CAN, PRESSURE_GAUGE, RUBBER_TUBE};
use crate::world::{
    content::{
        self, Actor, Anim, Attr, Container, Gfx,
        goblinvillage::goblin_general_dialogue::Host as Find,
        lumbridge::{
            restless_ghost_plugin::Host as Npcs,
            rune_mysteries::{QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        pisc::mathias_flaconry_dialogue::Host as Removal,
        varrock::gc::{npc, say, select},
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, text,
    },
    dialogue_dsl as dsl,
};

/// `getIds()`: Professor Oddenstein.
pub const ODDENSTEIN: i32 = 286;
/// The chicken (`Repository.findNPC(288)`) and the Ernest the pulse makes.
pub const CHICKEN: i32 = 288;
pub const ERNEST: i32 = 287;
/// `ANIMATION`.
pub const ANIMATION: i32 = 832;
/// `FACE_LOCATION`.
pub const FACE_LOCATION: [i32; 3] = [3112, 3367, 2];
/// `WEAKEN_START`, `WEAKEN_END` (graphics, height 96) and the projectile.
pub const WEAKEN_START: i32 = 105;
pub const WEAKEN_END: i32 = 107;
pub const GFX_HEIGHT: i32 = 96;
/// `Projectile.create(npc, chicken, 106, 40, 36, 52, 75, 15, 11)`'s values
/// after the two entities.
pub const PROJECTILE: [i32; 7] = [106, 40, 36, 52, 75, 15, 11];
/// The attribute the pulse sets (ErnestChickenNPC.isHidden reads it).
pub const ERNEST_HIDE: &str = "ernest-hide";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.ProfessorOddensteinPlugin",
    topic: "professor-oddenstein-dialogue",
    live: true,
};

/// `ProfessorOddensteinPlugin`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ProfessorOddensteinPlugin)
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `npc.faceLocation(Location.create(at))`.
    fn od_npc_face_location(&mut self, npc: &Self::Npc, at: [i32; 3]) -> Result<()>;
    /// `Projectile.create(npc, victim, values...)`: made, never sent.
    fn od_projectile_create(
        &mut self,
        npc: &Self::Npc,
        victim: Option<&Self::Npc>,
        values: [i32; 7],
    ) -> Result<()>;
    /// `npc.getLocation()`'s coordinates.
    fn od_npc_location(&mut self, npc: &Self::Npc) -> Result<[i32; 3]>;
    /// `npc.setAttribute("target", player)`.
    fn od_npc_set_target(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `player.lock()` (no ticks: until `unlock()`).
    fn od_lock_forever(&mut self, player: &NodeHandle) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) { ... })`:
    /// [`pulse`] every tick (counter from 0) until it answers true; the
    /// pulse stops when the player leaves.
    fn od_submit_pulse(
        &mut self,
        player: &NodeHandle,
        npc: &Self::Npc,
        chicken: Option<Self::Npc>,
    ) -> Result<()>;
}

const HG: Option<F> = Some(F::HalfGuilty);

fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, ERNEST_THE_CHICKEN, call)
}
fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn holds<H: content::Host>(host: &mut H, player: &NodeHandle, id: i32) -> Result<bool> {
    let item = Tutors::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, player, Container::Inventory, &item)
}

const MACHINE: &str = "What does this machine do?";
const HOUSE: &str = "Is this your house?";

/// `ProfessorOddensteinPlugin`.
pub struct ProfessorOddensteinPlugin;
impl<H: content::Host> PluginBody<H> for ProfessorOddensteinPlugin {
    fn class_name(&self) -> &str {
        "ProfessorOddensteinPlugin"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ODDENSTEIN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ProfessorOddensteinPlugin).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        quest(host, this, QuestCall::Get)?;
        match quest(host, this, QuestCall::Stage)? {
            0 | 10 => {
                let l = ["Be careful in here, there's lots of dangerous equipment."];
                npc(host, this, HG, &l)?;
                this.set_stage(0);
            }
            20 => {
                npc(host, this, None, &["Have you found everything yet?"])?;
                this.set_stage(0);
            }
            100 => {
                select(host, this, &[MACHINE, HOUSE])?;
                this.set_stage(1);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        quest(host, this, QuestCall::Get)?;
        match quest(host, this, QuestCall::Stage)? {
            0 | 100 => match this.stage() {
                0 => {
                    select(host, this, &[MACHINE, HOUSE])?;
                    to(1);
                }
                1 => match button {
                    1 => {
                        say(host, this, HG, &[MACHINE])?;
                        to(11);
                    }
                    2 => {
                        say(host, this, HG, &[HOUSE])?;
                        to(20);
                    }
                    _ => {}
                },
                11 => {
                    let l = [
                        "Nothing at the moment... It's broken. It's meant to be",
                        "a transmutation machine.",
                    ];
                    npc(host, this, HG, &l)?;
                    to(12);
                }
                12 => {
                    let l = [
                        "It as also spent time as a time travel machine, and a",
                        "dramatic light generator, and a thing for generating",
                        "monsters.",
                    ];
                    npc(host, this, HG, &l)?;
                    to(13);
                }
                13 | 21 => this.end(host)?,
                20 => {
                    let l = [
                        "No, I'm just one of the tenants. It belongs to the count",
                        "who lives in the basement.",
                    ];
                    npc(host, this, HG, &l)?;
                    to(21);
                }
                _ => {}
            },
            10 => self.stage_10(host, this, button)?,
            20 => self.stage_20(host, this)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl ProfessorOddensteinPlugin {
    fn stage_10<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        button: i32,
    ) -> Result<()> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let l = ["I'm looking for a guy called Ernest.", MACHINE, HOUSE];
                select(host, this, &l)?;
                to(1);
            }
            1 => match button {
                1 => {
                    say(host, this, None, &["I'm looking for a guy called Ernest."])?;
                    to(2);
                }
                2 => {
                    say(host, this, HG, &[MACHINE])?;
                    to(11);
                }
                3 => {
                    say(host, this, HG, &[HOUSE])?;
                    to(20);
                }
                _ => {}
            },
            2 => {
                let l = [
                    "Ah Ernest, top notch bloke. He's helping me with my",
                    "experiments.",
                ];
                npc(host, this, None, &l)?;
                to(3);
            }
            3 => {
                say(host, this, None, &["So you know where he is then?"])?;
                to(4);
            }
            4 => {
                npc(host, this, None, &["He's that chicken over there."])?;
                to(5);
            }
            5 => {
                say(
                    host,
                    this,
                    None,
                    &["Ernest is a chicken..? Are you sure..?"],
                )?;
                to(6);
            }
            6 => {
                let l = [
                    "Oh, he isn't normally a chicken, or at least he wasn't",
                    "until he helped me test my pouletmorph machine.",
                ];
                npc(host, this, None, &l)?;
                to(7);
            }
            7 => {
                let l = [
                    "It was originally going to be called a transmutation",
                    "machine. But after testing pouletmorph seems more",
                    "appropriate.",
                ];
                npc(host, this, None, &l)?;
                to(8);
            }
            8 => {
                let l = [
                    "I'm glad Veronica didn't actually get engaged to a",
                    "chicken.",
                ];
                say(host, this, None, &l)?;
                to(9);
            }
            9 => {
                npc(host, this, None, &["Who's Veronica?"])?;
                to(10);
            }
            10 => {
                let l = [
                    "Ernest's fiancee. She probably doesn't want to marry a",
                    "chicken.",
                ];
                say(host, this, None, &l)?;
                to(11);
            }
            11 => {
                let l = ["Ooh I dunno. She could have free eggs for breakfast."];
                npc(host, this, None, &l)?;
                to(12);
            }
            12 => {
                say(host, this, None, &["I think you'd better change him back."])?;
                to(13);
            }
            13 => {
                npc(host, this, None, &["Umm... It's not so easy..."])?;
                to(14);
            }
            14 => {
                let l = [
                    "My machine is broken, and the house gremlins have",
                    "run off with some vital bits.",
                ];
                npc(host, this, None, &l)?;
                to(15);
            }
            15 => {
                say(host, this, None, &["Well I can look for them."])?;
                to(16);
            }
            16 => {
                let l = [
                    "That would be a help. They'll be somewhere in the",
                    "manor house or its grounds, the gremlins never get",
                    "further than the entrance gate.",
                ];
                npc(host, this, None, &l)?;
                to(17);
            }
            17 => {
                let l = [
                    "I'm missing the pressure guage and a rubber tube.",
                    "They've also taken my oil can, which I'm going to need",
                    "to get this thing started again.",
                ];
                npc(host, this, None, &l)?;
                to(18);
            }
            18 => {
                quest(host, this, QuestCall::SetStage(20))?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_20<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let to = |stage: i32| this.set_stage(stage);
        let p = this.player().ok_or(Error::Null)?;
        match this.stage() {
            0 => {
                if holds(host, &p, OIL_CAN)?
                    && holds(host, &p, PRESSURE_GAUGE)?
                    && holds(host, &p, RUBBER_TUBE)?
                {
                    say(host, this, None, &["I have everything!"])?;
                    to(3);
                } else {
                    say(
                        host,
                        this,
                        None,
                        &["I'm afraid I'm still looking for them!"],
                    )?;
                    to(1);
                }
            }
            1 => {
                let l = [
                    "I need a rubber tube, a pressure gauge and a can of",
                    "oil. Then your friend can stop being a chicken.",
                ];
                npc(host, this, None, &l)?;
                to(2);
            }
            2 => this.end(host)?,
            3 => {
                npc(host, this, None, &["Give 'em here then."])?;
                to(4);
            }
            4 => {
                this.end(host)?;
                Host::od_lock_forever(host, &p)?;
                message(host, &p, "You give a rubber tube, a pressure gauge,")?;
                message(host, &p, "and a can of oil to the professor.")?;
                message(host, &p, "Oddenstein starts up the machine.")?;
                let chicken = Find::general_find_npc(host, CHICKEN)?;
                let n = this.npc().ok_or(Error::Null)?;
                Host::od_submit_pulse(host, &p, &n, chicken)?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// The machine's `Pulse(1, player)`: `pulse()` with its `counter` (read,
/// then incremented). True when done.
pub fn pulse<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    chicken: Option<&H::Npc>,
    counter: &mut i32,
) -> Result<bool> {
    let at = *counter;
    *counter += 1;
    match at {
        1 => {
            content::Services::animate(host, Actor::Npc(npc), Anim::new(ANIMATION))?;
            Host::od_npc_face_location(host, npc, FACE_LOCATION)?;
        }
        2 => {
            message(host, player, "The machine hums and shakes.")?;
            let g = Gfx {
                id: WEAKEN_START,
                height: GFX_HEIGHT,
                delay: 0,
            };
            content::Services::graphics(host, Actor::Npc(npc), g)?;
            Host::od_projectile_create(host, npc, chicken, PROJECTILE)?;
        }
        4 => {
            let chicken = chicken.ok_or(Error::Null)?;
            let at = Host::od_npc_location(host, chicken)?;
            let ernest = Npcs::rg_npc_create(host, ERNEST, at)?;
            Host::od_npc_set_target(host, &ernest, player)?;
            Npcs::rg_npc_init(host, &ernest)?;
            content::Services::put_attribute(host, player, ERNEST_HIDE, Attr::Bool(true))?;
            let items = [OIL_CAN, PRESSURE_GAUGE, RUBBER_TUBE];
            let mut removed = true;
            for id in items {
                let item = Tutors::constant_item(host, id, 1)?;
                if !Removal::container_remove_fire(
                    host,
                    player,
                    Container::Inventory,
                    &item,
                    false,
                )? {
                    removed = false;
                }
            }
            Removal::container_update(host, player, Container::Inventory)?;
            if removed {
                let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
                interpreter.open(host, ERNEST, &[Arg::Npc(ernest)])?;
            }
        }
        5 => {
            let g = Gfx {
                id: WEAKEN_END,
                height: GFX_HEIGHT,
                delay: 0,
            };
            content::Services::graphics(host, Actor::Npc(npc), g)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
