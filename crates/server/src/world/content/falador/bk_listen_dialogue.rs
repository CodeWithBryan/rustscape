//! `BKListenDialogue` (content/region/asgarnia/falador/quest/blackknightsfortress/BKListenDialogue.java).
//! Dialogue 992752973, opened by BKFortressPlugin's "listen-at" of the grill
//! (2342: the Black Knight Captain, the witch and Greldo talk about the
//! invincibility potion; stage 20) and by BKCabbagePlugin's cabbage on the
//! hole (2336, two arguments: the potion ruined, the cabbage taken, stage
//! 30).
//!
//! Checked against fixtures/bk-listen-dialogue (oracle/bk-listen-dialogue);
//! docs/black-knights-fortress.md has the scope. Quest calls are Rune
//! Mysteries' shared service.
use super::black_knights_fortress::BLACK_KNIGHTS_FORTRESS;
use crate::world::{
    content::{
        self, Actor, Anim,
        lumbridge::{
            rune_mysteries::{QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        varrock::gc::{npc_id, remove, say},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const LISTEN: i32 = 992752973;
/// `CABBAGE` (1965) and `ANIMATION` (832).
pub const CABBAGE: i32 = 1965;
pub const ANIMATION: i32 = 832;
/// `captain`, `witch`, `greldo` and `cat`.
pub const CAPTAIN: i32 = 610;
pub const WITCH: i32 = 611;
pub const GRELDO: i32 = 612;
pub const CAT: i32 = 4607;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.quest.blackknightsfortress.BKListenDialogue",
    topic: "bk-listen-dialogue",
    live: true,
};

/// `BKListenDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BKListenDialogue)
}

fn set_stage<H: content::Host>(host: &mut H, this: &Plugin<H>, stage: i32) -> Result<()> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, BLACK_KNIGHTS_FORTRESS, QuestCall::SetStage(stage))?;
    Ok(())
}

/// `BKListenDialogue`.
pub struct BKListenDialogue;
impl<H: content::Host> PluginBody<H> for BKListenDialogue {
    fn class_name(&self) -> &str {
        "BKListenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LISTEN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BKListenDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        if args.len() == 2 {
            let l = ["Where has Greldo got to with that magic cabbage!"];
            npc_id(host, this, WITCH, Some(F::Neutral), &l)?;
            this.set_stage(10);
            let p = this.player().ok_or(Error::Null)?;
            content::Services::animate(host, Actor::Player(&p), Anim::new(ANIMATION))?;
            return Ok(true);
        }
        let l = ["So... how's the secret weapon coming along?"];
        npc_id(host, this, CAPTAIN, Some(F::Asking), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        let n = Some(F::Neutral);
        match this.stage() {
            0 => {
                let l = ["The invincibility potion is almost ready..."];
                npc_id(host, this, WITCH, Some(F::Happy), &l)?;
                to(1);
            }
            1 => {
                let l = ["It's taken me FIVE YEARS, but it's almost ready."];
                npc_id(host, this, WITCH, Some(F::Happy), &l)?;
                to(2);
            }
            2 => {
                let l = [
                    "Greldo the Goblin here is just going to fetch the last",
                    "ingredient for me.",
                ];
                npc_id(host, this, WITCH, n, &l)?;
                to(3);
            }
            3 => {
                let l = [
                    "It's a special grown cabbage grown by my cousin",
                    "Helda who lives in Draynor Manor.",
                ];
                npc_id(host, this, WITCH, n, &l)?;
                to(4);
            }
            4 => {
                let l = [
                    "The soil there is slightly magical and it gives the",
                    "cabbages slight magical properties....",
                ];
                npc_id(host, this, WITCH, n, &l)?;
                to(5);
            }
            5 => {
                npc_id(
                    host,
                    this,
                    WITCH,
                    Some(F::Amazed),
                    &["...not to mention the trees!"],
                )?;
                to(6);
            }
            6 => {
                let l = [
                    "Now remember Greldo, only a Draynor Manor",
                    "cabbage will do! Don't get lazy and bring any old",
                    "cabbage, THAT would ENTIRELY wreck the potion!",
                ];
                npc_id(host, this, WITCH, n, &l)?;
                to(7);
            }
            7 => {
                npc_id(host, this, GRELDO, Some(F::OldNormal), &["Yeth, Mithreth."])?;
                to(8);
            }
            8 => {
                set_stage(host, this, 20)?;
                this.end(host)?;
            }
            10 => {
                npc_id(
                    host,
                    this,
                    CAPTAIN,
                    Some(F::Asking),
                    &["What's that noise?"],
                )?;
                to(11);
            }
            11 => {
                let l = [
                    "Hopefully Greldo with the cabbage... yes, look her it",
                    "co....NOOOOOoooo!",
                ];
                npc_id(host, this, WITCH, n, &l)?;
                to(12);
            }
            12 => {
                npc_id(
                    host,
                    this,
                    WITCH,
                    Some(F::ExtremelyShocked),
                    &["My potion!"],
                )?;
                to(13);
            }
            13 => {
                let l = ["Oh boy, this doesn't look good!"];
                npc_id(host, this, CAPTAIN, Some(F::Worried), &l)?;
                to(14);
            }
            14 => {
                npc_id(host, this, CAT, Some(F::ExtremelyShocked), &["Meow!"])?;
                to(15);
            }
            15 => {
                let p = this.player().ok_or(Error::Null)?;
                let cabbage = Tutors::constant_item(host, CABBAGE, 1)?;
                if remove(host, &p, &cabbage)? {
                    set_stage(host, this, 30)?;
                    let l = [
                        "Looks like my work here is done. Seems like that's",
                        "successfully sabotaged their little secret weapon plan.",
                    ];
                    say(host, this, Some(F::Happy), &l)?;
                    to(16);
                }
            }
            16 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
