//! `ThoraDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/ThoraDialogue.kt). Thora the
//! Barkeep (1300) in the longhall, a link of Sigmund's trade chain in The Fremennik Trials: her legendary
//! cocktail (3707) for Askeladden's promissory note (3709), which starts the way back (`sigmundreturning`);
//! after the quest, her shop.
//!
//! Checked against fixtures/thora-dialogue (oracle/thora-dialogue compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). The constructor's `curNPC = NPC(0, Location(0, 0, 0))` makes an NPC that
//! nothing reads and that is never initialised: natively nothing is made.
use super::trials::{self as t, Say::*, npcl, options, player_of, playerl};
use crate::world::{
    content::{self, Attr},
    dialogue::{Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};
use std::sync::OnceLock;

/// `getIds()`.
pub const THORA: i32 = 1300;
/// The legendary cocktail and the promissory note.
pub const COCKTAIL: i32 = 3707;
pub const NOTE: i32 = 3709;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.ThoraDialogue",
    topic: "thora-dialogue",
    live: true,
};

/// `ThoraDialogue`, the registered prototype (no player: a null name).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    let body = ThoraDialogue::default();
    let _ = body.name.set(None);
    Plugin::prototype(body)
}

/// `ThoraDialogue`: its constructor field `fName`, read once the base constructor has run.
#[derive(Default)]
pub struct ThoraDialogue {
    name: OnceLock<Option<String>>,
}

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        1,
        Nl(
            F::Amazed,
            "How did you hear about that? I didn't think anybody knew about that.",
        ),
        2,
    ),
    (
        2,
        Nl(
            F::Happy,
            "Well, it is true that in my younger years as a barkeep, I wandered the lands trying various alcoholic delicacies.",
        ),
        3,
    ),
    (
        3,
        Nl(
            F::Happy,
            "Do know how many different types of alcohol there are here in Gielinor? Lots!",
        ),
        4,
    ),
    (
        4,
        Nl(
            F::Happy,
            "Well, anyway, I used a fusion of various drinks from all around the world to create the greatest cocktail ever made!",
        ),
        5,
    ),
    (
        5,
        Nl(
            F::Happy,
            "Of course, when my wander lust was gone, and I returned to Rellekka to serve as barkeep here, I gave all that up.",
        ),
        6,
    ),
    (
        6,
        Pl(F::Asking, "But you still remember how to make it, right?"),
        7,
    ),
    (7, Nl(F::Happy, "Of course."), 8),
    (
        8,
        Pl(
            F::Asking,
            "And you have all the ingredients here? I don't need to go chasing round the world for obscure ingredients to make it?",
        ),
        9,
    ),
    (9, Nl(F::Asking, "No, I have them all here. Why?"), 10),
    (
        10,
        Pl(F::Asking, "Can you make me your legendary cocktail then?"),
        11,
    ),
    (
        11,
        Nl(
            F::Sad,
            "I would rather not; it is a reminder of a life I left behind when I came back.",
        ),
        12,
    ),
    (12, Pl(F::Asking, "Any way I could change your mind?"), 13),
    (
        13,
        Nl(
            F::Thinking,
            "You need this to become a Fremennik, right? Well, you seem okay for an outerlander, it would be a shame to see you fail. You know Askeladden?",
        ),
        14,
    ),
    (14, Pl(F::Thinking, "That kid outside? Sure."), 15),
    (
        15,
        Nl(
            F::Angry,
            "He is nothing but a pest. He keeps sneaking in and stealing beer.",
        ),
        16,
    ),
    (
        16,
        Nl(
            F::Angry,
            "I shudder to think what he will be like when he has passed his trial of manhood, and is allowed in here legitimately.",
        ),
        17,
    ),
    (
        17,
        Nl(
            F::Angry,
            "If you can get him to sign a contract promising that he will NEVER EVER EVER darken my doorway here again, you get the drink.",
        ),
        18,
    ),
    (
        18,
        Pl(F::Asking, "Any idea how I can get him to do that?"),
        19,
    ),
    (
        20,
        Nl(
            F::Annoyed,
            "Well, as I say, you should talk to him about that. Knowing the little runt as I do though He'll probably do it for the cash.",
        ),
        21,
    ),
    (
        26,
        Nl(
            F::Happy,
            "Here you go, on the house! You have made my life SO much easier! Knowing that little monster won't be bugging me in here all the time anymore!",
        ),
        27,
    ),
    (
        27,
        Nl(
            F::Happy,
            "That little weasel will have to abide by this written promise that Askeladden can never ever enter the Longhall again! He can't get round this one!",
        ),
        28,
    ),
    (
        28,
        Pl(
            F::Suspicious,
            "Uh... yeah... yeah, you probably won't see someone called Askeladden coming in here...",
        ),
        1000,
    ),
    (
        30,
        Nl(
            F::Neutral,
            "If it's not the note from Askeladden it isn't me, I'm afraid.",
        ),
        1000,
    ),
    (
        35,
        Nl(
            F::Sad,
            "Ah... when I gave up my travels across the world many years back, to return to my expected role as longhall barkeep,",
        ),
        36,
    ),
    (
        36,
        Nl(
            F::Sad,
            "as my mother, and her mother, were before me, I gave up a lot of the freedom I had found in the outside world.",
        ),
        37,
    ),
    (
        37,
        Nl(
            F::Sad,
            "I know it is our custom to shun outerlanders and their ways, but I didn't find them as bad as the stories say.",
        ),
        38,
    ),
    (
        38,
        Nl(
            F::Sad,
            "Sometimes I feel as though we Fremennik live in a prison that we have constructed for ourselves,",
        ),
        39,
    ),
    (
        39,
        Nl(
            F::Sad,
            "and that WE are the outerlanders, out here on the edge of the world...",
        ),
        40,
    ),
    (
        40,
        Nl(
            F::Sad,
            "I'm sorry, I think it is part of the job of Longhall barkeep to get philosophical about things ocassionally.",
        ),
        41,
    ),
    (
        41,
        Nl(
            F::Happy,
            "I wish you all the best of luck with your trials, outerlander.",
        ),
        42,
    ),
    (
        42,
        Nl(
            F::Happy,
            "When you have finished, perhaps you will come back here, and we can share a drink over tales of the outside world?",
        ),
        43,
    ),
    (43, Pl(F::Happy, "Thanks, I'd like that."), 1000),
    (
        50,
        Pl(
            F::Thinking,
            "Scam? Oh... You mean his promise to not come in here anymore?",
        ),
        51,
    ),
    (
        51,
        Nl(
            F::Annoyed,
            "Yes. Yes I do. I should have never trusted him not to come in here, even with that written promise. Anyway, do you want a drink or not?",
        ),
        52,
    ),
    (54, Nl(F::Happy, "Okay then."), 1000),
    (
        60,
        Nl(
            F::Happy,
            "Hello yourself, outerlander. A little out of the way up here, aren't you?",
        ),
        61,
    ),
    (
        61,
        Nl(
            F::Happy,
            "I would love to stop and chat with you, but unfortunately we have a custom that no Fremennik may speak with the outerlanders without the permission of our chieftain. Don't take it personally.",
        ),
        62,
    ),
    (
        62,
        Nl(
            F::Happy,
            "The Chieftain is stood just over there, his name is Brundt. I suggest you go and introduce yourself.",
        ),
        63,
    ),
    (
        63,
        Nl(
            F::Asking,
            "You wouldn't want to go making any enemies because you weren't aware of our customs now, would you?",
        ),
        64,
    ),
    (64, Pl(F::Thinking, "No, I guess not. Thanks anyway."), 65),
    (
        65,
        Nl(
            F::Happy,
            "Not a problem, outerlander. It's always nice to see a new face in the long hall; it happens so rarely.",
        ),
        1000,
    ),
];

impl<H: content::Host> PluginBody<H> for ThoraDialogue {
    fn class_name(&self) -> &str {
        "ThoraDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![THORA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player.clone(), ThoraDialogue::default())?;
        let name = match &player {
            Some(p) => match content::Services::attribute(host, p, "fremennikname")? {
                None => Some("name jeff".to_string()),
                Some(Attr::Text(t)) => Some(t),
                Some(_) => return Err(Error::Cast),
            },
            None => None,
        };
        let body = plugin.body::<ThoraDialogue>().ok_or(Error::Null)?;
        let _ = body.name.set(name);
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `curNPC = args[0] as? NPC` (not read), then `npc = args[0] as NPC`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if t::holds(host, &p, COCKTAIL)? {
            let l = "Thanks for making me this cocktail. Why don't you make them anymore normally?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(35);
        } else if t::holds(host, &p, NOTE)? {
            let l = "Hi! Can I please have one of your legendary cocktails now?";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(25);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            let l = "I'm trying to remember who I was meant to give this trade item to.";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(30);
        } else if t::attr_is(host, &p, "sigmund-steps", 13)? {
            let l = "I don't suppose you have any idea where I could find a written promise from Askeladden to stay out of the Longhall?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(20);
        } else if t::attr_is(host, &p, "sigmund-steps", 12)? {
            let l = "I don't suppose you have any idea where I could find the longhall barkeeps' legendary cocktail, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        } else if t::complete(host, &p)? {
            let body = this.body::<ThoraDialogue>().ok_or(Error::Null)?;
            // A null fName reads "null" in a string template.
            let name = body
                .name
                .get()
                .ok_or(Error::Null)?
                .clone()
                .unwrap_or_else(|| "null".into());
            let l = format!(
                "Hello again, {name}. I suppose you want a drink? Or are you going to try another scam with that terrible Askeladden again?"
            );
            npcl(host, this, F::Happy, &l)?;
            this.set_stage(50);
        } else {
            playerl(host, this, F::Happy, "Hello there.")?;
            this.set_stage(60);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            19 => {
                let l = "Knowing that little horror, he'll probably be willing to in exchange for some cash. You should go ask him yourself though.";
                npcl(host, this, F::Happy, l)?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            25 => {
                let l = "What?!?! I can't believe you... Let me look at that... Askeladden would NEVER... Gosh. It looks legitimate.";
                npcl(host, this, F::Amazed, l)?;
                let p = player_of(this)?;
                t::inv_remove(host, &p, NOTE)?;
                t::inv_add(host, &p, COCKTAIL)?;
                t::set_true(host, &p, "/save:sigmundreturning")?;
                this.set_stage(26);
            }
            52 => {
                options(host, this, &["Yes please", "No thanks"])?;
                this.set_stage(53);
            }
            53 => match button {
                1 => {
                    playerl(host, this, F::Happy, "Yes please")?;
                    let npc = this.npc().ok_or(Error::Null)?;
                    let p = player_of(this)?;
                    host.open_shop(&npc, &p)?;
                    this.set_stage(1000);
                }
                2 => {
                    playerl(host, this, F::Happy, "No thanks.")?;
                    this.set_stage(54);
                }
                _ => {}
            },
            1000 => this.end(host)?,
            _ => {
                t::script(host, this, stage, SCRIPT)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
