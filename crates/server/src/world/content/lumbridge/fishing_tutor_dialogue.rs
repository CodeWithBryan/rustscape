//! `FishingTutorDialogue` (content/region/misthalin/lumbridge/dialogue/FishingTutorDialogue.java).
//! The Lumbridge fishing tutor (4901), in the swamp south of the castle:
//! a menu of four topics (the basics, the fish, where to fish, goodbye)
//! that each lead back to it. It gives no items.
//!
//! Checked against fixtures/fishing-tutor-dialogue (oracle/fishing-tutor-dialogue);
//! docs/lumbridge-tutors.md has the scope. It calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.FISHING_TUTOR_4901`.
pub const FISHING_TUTOR: i32 = 4901;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.FishingTutorDialogue",
    topic: "fishing-tutor-dialogue",
    live: true,
};

/// `FishingTutorDialogue`, the registered prototype (ClassScanner: `FishingTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FishingTutorDialogue)
}

const MENU: [&str; 4] = [
    "Can you teach me the basics of fishing please?",
    "Tell me about different fish.",
    "Where and what should I fish?",
    "Goodbye.",
];

/// `FishingTutorDialogue`.
pub struct FishingTutorDialogue;
impl<H: content::Host> PluginBody<H> for FishingTutorDialogue {
    fn class_name(&self) -> &str {
        "FishingTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FISHING_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FishingTutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        j::options(host, this, "Select an Option", &MENU)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            1 => match button {
                1 => {
                    let l = j::lines(&["Can you teach me the basics of fishing please?"]);
                    j::player(host, this, Some(F::Asking), &l)?;
                    10
                }
                2 => {
                    let l = j::lines(&["Tell me about different fish."]);
                    j::player(host, this, Some(F::HalfAsking), &l)?;
                    20
                }
                3 => {
                    let l = j::lines(&["Where and what should I fish?"]);
                    j::player(host, this, Some(F::Asking), &l)?;
                    30
                }
                4 => {
                    j::player(host, this, Some(F::Friendly), &j::lines(&["Goodbye."]))?;
                    40
                }
                _ => return Ok(true),
            },
            10 => {
                let l = j::lines(&[
                    "Ahoy, to fish, you click on your net in your inventory,",
                    "then on the fishin' spot to put it in. Then you pull the",
                    "net out and see if you got any shrimp.",
                ]);
                j::npc(host, this, Some(F::Happy), &l)?;
                11
            }
            11 => {
                let l = j::lines(&["I see.. is that it?"]);
                j::player(host, this, Some(F::Thinking), &l)?;
                12
            }
            12 => {
                let l = j::lines(&[
                    "There's far more as you progress, not just shrimps,",
                    "you get more equipment, bigger fish and other things",
                    "too...",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                13
            }
            13 => {
                let l = j::lines(&[
                    "When you have a full inventory, you can cook it or",
                    "take it to the bank. You can find a bank on the roof of",
                    "the castle in Lumbridge and a cookin' range in the",
                    "castles kitchen.",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                14
            }
            14 => {
                let l = j::lines(&[
                    "Arrr.. if yer lookin' fer quests you should head to",
                    "the Mountain Dwarf who lies north-west of Taverley",
                    "and have a chat with him, I'm sure he can point you in",
                    "the right direction.",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                15
            }
            15 | 31 => {
                j::options(host, this, "Select an Option", &MENU)?;
                1
            }
            20 => {
                let topics = [
                    "Small Net Fish",
                    "Big Net Fish",
                    "Rod and Fly Fishing",
                    "Tell me about...",
                ];
                j::options(host, this, "Select an Option", &topics)?;
                21
            }
            21 => match button {
                1 => {
                    j::item(
                        host,
                        this,
                        303,
                        "Ahoy, small net fishin' you can do just south of Draynor Village and in these very spots here. Aye.",
                    )?;
                    210
                }
                2 => {
                    j::item(
                        host,
                        this,
                        305,
                        "Aye, you can net yourself some big fish in Catherby, which is a good place to fish for most things, Gar!",
                    )?;
                    220
                }
                3 => {
                    j::item(
                        host,
                        this,
                        307,
                        "Aye, rod fishin' can be practiced here at these spots, as well as south of Draynor Village and in the Lumbridge river, depending upon your experience. You can get bait at any fishin' shop, there be one in Port Sarim.",
                    )?;
                    230
                }
                4 => {
                    j::options(host, this, "Select an Option", &MENU)?;
                    1
                }
                _ => return Ok(true),
            },
            210 => {
                j::item(
                    host,
                    this,
                    315,
                    "Shrimps and anchovies can be caught with your small fishin' net",
                )?;
                20
            }
            220 => {
                j::item(
                    host,
                    this,
                    355,
                    "Mackerel and Cod will form the backbone of your catch when big net fishin'.. except for the added extras...",
                )?;
                221
            }
            221 => {
                let l = j::lines(&[
                    "Some rich rewards for big net fishin', make sure you be",
                    "using a big net fishing spot though...",
                ]);
                j::npc(host, this, None, &l)?;
                20
            }
            230 => {
                j::item(
                    host,
                    this,
                    351,
                    "With a rod you can catch pike, sardines and herring. Good eating on them.",
                )?;
                231
            }
            231 => {
                j::item(
                    host,
                    this,
                    309,
                    "The art of fly fishin' can be done in rivers, so the Lumbridge river here would suffice.",
                )?;
                232
            }
            232 => {
                j::item(
                    host,
                    this,
                    329,
                    "Aye, you can catch yourself a delicious trout or salmon.",
                )?;
                20
            }
            30 => {
                let l = j::lines(&[
                    "Herrin' can be fished from Catherby and some other",
                    "places when you reach level 10.",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                31
            }
            40 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
