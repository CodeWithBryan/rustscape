//! `CookingTutorDialogue` (content/region/misthalin/lumbridge/dialogue/CookingTutorDialogue.java).
//! The Lumbridge cooking tutor (4899): the basics of cooking and a menu of
//! foods (fish and meat, brewing, vegetables, pie), each leading back to
//! its menu. It gives no items.
//!
//! Checked against fixtures/cooking-tutor-dialogue (oracle/cooking-tutor-dialogue);
//! docs/lumbridge-tutors.md has the scope. It calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.COOKING_TUTOR_4899`.
pub const COOKING_TUTOR: i32 = 4899;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.CookingTutorDialogue",
    topic: "cooking-tutor-dialogue",
    live: true,
};

/// `CookingTutorDialogue`, the registered prototype (ClassScanner: `CookingTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CookingTutorDialogue)
}

const MENU: [&str; 3] = [
    "Can you teach me the basics of cooking please?",
    "Tell me about different food I can make.",
    "Goodbye.",
];
const FOODS: [&str; 5] = [
    "Fish and Meat",
    "Brewing",
    "Vegetables",
    "Pie",
    "Go back to teaching",
];

/// `CookingTutorDialogue`.
pub struct CookingTutorDialogue;
impl<H: content::Host> PluginBody<H> for CookingTutorDialogue {
    fn class_name(&self) -> &str {
        "CookingTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![COOKING_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CookingTutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        j::options(host, this, "Select an Option", &MENU)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => match button {
                1 => {
                    let l = j::lines(&["Can you teach me the basics of cooking please?"]);
                    j::player(host, this, g, &l)?;
                    10
                }
                2 => {
                    let l = j::lines(&["Tell me about different food I can make."]);
                    j::player(host, this, g, &l)?;
                    20
                }
                3 => {
                    j::player(host, this, g, &j::lines(&["Goodbye."]))?;
                    30
                }
                _ => return Ok(true),
            },
            10 => {
                let l = j::lines(&["The simplest thing to cook is raw meat or fish."]);
                j::npc(host, this, g, &l)?;
                11
            }
            11 => {
                let l = j::lines(&[
                    "Fish can be caught, speak to the fishing tutor south of",
                    "here in the swamp. Killing cows or chickens will yield",
                    "raw meat to cook too.",
                ]);
                j::npc(host, this, g, &l)?;
                12
            }
            12 => {
                let l = j::lines(&[
                    "You can use your own fire... but it's not as effective",
                    "and you'll burn more. To build a fire use a tinderbox",
                    "on logs.",
                ]);
                j::npc(host, this, g, &l)?;
                13
            }
            13 => {
                let l = j::lines(&[
                    "Once you've found your range, click on your raw",
                    "meat or fish in your inventory, then click on the",
                    "cooking range. This will bring up an interface which",
                    "you can right-click on to select the number to cook.",
                ]);
                j::npc(host, this, g, &l)?;
                14
            }
            14 => {
                j::options(host, this, "Select an Option", &MENU)?;
                0
            }
            20 => {
                j::options(host, this, "Select an Option", &FOODS)?;
                21
            }
            21 => match button {
                1 => {
                    j::double_item(
                        host,
                        this,
                        2132,
                        2142,
                        "Fish and meat of most varieties can be cooked very simply on either a fire or range, experiment which one works for you.",
                    )?;
                    20
                }
                2 => {
                    j::double_item(
                        host,
                        this,
                        1911,
                        1905,
                        "You can brew your own beers using the fermenting vats in either Keldagrim or Port Phasmatys. Use two buckets of water, two handfuls of barley malt, 4 hops of your choice and a pot of ale yeast, then leave to",
                    )?;
                    220
                }
                3 => {
                    j::double_item(
                        host,
                        this,
                        1942,
                        7058,
                        "Baked potatoes are excellent foods and they are healthy too! You'll need to churn some butter and cheese. Look for the churn icon on the mini map. There is a churn in the farm building northwest of Lumbridge.",
                    )?;
                    230
                }
                4 => {
                    j::double_item(
                        host,
                        this,
                        1929,
                        1933,
                        "Use a pot of flour with a bucket of water. You will then get an option to make bread dough, pitta bread dough, pastry dough, or pizza dough. Select pizza or pastry dough.",
                    )?;
                    240
                }
                5 => {
                    j::options(host, this, "Select an Option", &MENU)?;
                    0
                }
                _ => return Ok(true),
            },
            220 => {
                j::double_item(host, this, 1911, 1905, "ferment for a few days!")?;
                221
            }
            221 => {
                j::double_item(
                    host,
                    this,
                    1911,
                    1905,
                    "Simply turn the tap and let the ale flow into the barrel next to the vat, then use empty beer glasses on the barrel.",
                )?;
                20
            }
            230 => {
                j::double_item(
                    host,
                    this,
                    6697,
                    1985,
                    "The nearest dairy cow is noth of the nearby water mill. Take buckets of milk with you to the churn and use the milk on the churn to make butter or cheese.",
                )?;
                20
            }
            240 => {
                j::double_item(
                    host,
                    this,
                    2313,
                    1953,
                    "Use the pastry dough with a pie dish then add your filling such as apple or red berries.",
                )?;
                241
            }
            241 => {
                let l = j::lines(&[
                    "Finally cook your pie by using the unbaked pie on a",
                    "cooking range. Mmmm...pie.",
                ]);
                j::npc(host, this, g, &l)?;
                242
            }
            242 => {
                let l = j::lines(&[
                    "There's pizza too! Find yourself some tomato and",
                    "cheese, use on the Pizza dough. Cook the pizza on a",
                    "range then add any other topping you want, such as",
                    "anchovies.",
                ]);
                j::npc(host, this, g, &l)?;
                20
            }
            30 => {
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
