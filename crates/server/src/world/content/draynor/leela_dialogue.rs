//! `LeelaDialogue` (content/region/misthalin/draynor/dialogue/LeelaDialogue.java).
//! Leela (915), the spy near Draynor Village: Prince Ali Rescue's plan
//! (stage 20: the disguise, the key, the guards; each of the items held or
//! not), the duplicated key handed over (30 to 40), a lost key replaced for
//! 15 coins and the guard's weakness (40, 50), and her thanks (60, 100).
//!
//! Checked against fixtures/leela-dialogue (oracle/leela-dialogue), which
//! compiles the class under the quest kit's overlay; docs/prince-ali-rescue.md
//! has the scope. Quest calls are Rune Mysteries' shared service, the
//! dropped key Pikkupstix's (`ground_create_player`).
use crate::world::{
    content::{
        self, Container,
        alkharid::par::{
            self, dispatch_message, holds, item, message, new_item, npc, player_of, say, select,
            stage,
        },
        alkharid::prince_ali_rescue::{PASTE, ROPE, SKIRT, YELLOW_WIG},
        lumbridge::rune_mysteries::QuestCall,
    },
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};
use std::sync::atomic::{AtomicI32, Ordering};

/// `getIds()`: Leela.
pub const LEELA: i32 = 915;
/// `BRONZE_KEY`: the prince's door key.
pub const BRONZE_KEY: i32 = 2418;
/// Coins.
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.LeelaDialogue",
    topic: "leela-dialogue",
    live: true,
};

/// `LeelaDialogue`, the registered prototype (ClassScanner: `LeelaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LeelaDialogue::default())
}

/// `LeelaDialogue`, with its `itemCount` field (the disguise's items found).
#[derive(Default)]
pub struct LeelaDialogue {
    item_count: AtomicI32,
}

fn inv<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    holds(host, p, Container::Inventory, id, 1)
}

impl LeelaDialogue {
    fn count(&self) {
        self.item_count.fetch_add(1, Ordering::Relaxed);
    }
    fn stage_40<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    None,
                    &["Foolish man!", "A new key will cost 15 coins."],
                )?;
                this.set_stage(1);
            }
            1 => {
                if par::contains(host, p, COINS, 15)? {
                    say(host, this, None, &["Here, I have 15 coins."])?;
                    this.set_stage(2);
                } else {
                    this.end(host)?;
                    dispatch_message(host, p, "You don't have enough coins.")?;
                }
            }
            2 => {
                let remove = new_item(host, COINS, 15)?;
                if !content::Services::container_contains_item(
                    host,
                    p,
                    Container::Inventory,
                    &remove,
                )? {
                    this.end(host)?;
                    return Ok(());
                }
                if !inv(host, p, BRONZE_KEY)? && par::remove(host, p, &remove)? {
                    let key = item(host, BRONZE_KEY, 1)?;
                    par::give(host, p, &key)?;
                    dispatch_message(host, p, "Leela gives you another key.")?;
                }
                this.end(host)?;
                this.set_stage(99);
            }
            99 | 111 | 121 | 131 | 141 => this.end(host)?,
            10 => {
                let l = [
                    "I haven't spoken to him yet.",
                    "I was going to attack him.",
                    "I hoped to get him drunk.",
                    "Maybe I could bribe him to leave.",
                ];
                select(host, this, &l)?;
                this.set_stage(11);
            }
            11 => {
                let (l, next) = match button {
                    1 => ("I haven't spoken to him yet.", 110),
                    2 => ("I was going to attack him.", 120),
                    3 => ("I hoped to get him drunk.", 130),
                    4 => ("Maybe I could bribe him to leave.", 140),
                    _ => return Ok(()),
                };
                say(host, this, None, &[l])?;
                this.set_stage(next);
            }
            110 => {
                let l = [
                    "Well, speaking to him may find a weakness he has. See",
                    "if there's something that could stop him bothering us.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(111);
            }
            120 => {
                let l = [
                    "I don't think you should. If you do the rest of the",
                    "gang and Keli would attack you. The door guard",
                    "should be removed first, to make it easy.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(121);
            }
            130 => {
                let l = [
                    "Well, that's possible. These guards do like a drink. I",
                    "would think it will take at least 3 beers to do it well.",
                    "You would probably have to do it all at the same time",
                    "too. The effects of the local bear off quickly.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(131);
            }
            140 => {
                let l = [
                    "You could try. I don't think the emir will pay anything",
                    "towards it. And we did bribe on of their guards once.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(141);
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_20<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            0 => {
                let l = [
                    "Your employment is known to me. Now, do you know",
                    "all that we need to make the break?",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "I must make a disguise. What do you suggest?",
                    "I need to get the key made.",
                    "What can I do with the guards?",
                    "I will go and get the rest of the escape equipment.",
                ];
                select(host, this, &l)?;
                this.set_stage(2);
            }
            2 => {
                let (l, next) = match button {
                    1 => ("I must a make a disguise. What do you suggest?", 10),
                    2 => ("I need to get the key made.", 20),
                    3 => ("What can I do with the guards?", 30),
                    4 => ("I will go and get the rest of the escape equipment.", 40),
                    _ => return Ok(()),
                };
                say(host, this, None, &[l])?;
                this.set_stage(next);
            }
            10 => {
                let l = [
                    "Only the lady Keli, can wander about outside the jail.",
                    "The guards will shoot to kill if they see the prince out",
                    "so we need a disguise good enough to fool them at a",
                    "distance.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(11);
            }
            11 => {
                if inv(host, p, YELLOW_WIG)? {
                    npc(host, this, None, &["The wig you have got, well done."])?;
                    self.count();
                } else {
                    let l = [
                        "You need a wig, maybe made from wool. If you find",
                        "someone who can work with wool ask them about it.",
                        "There's a witch nearby may be able to help you dye it.",
                    ];
                    npc(host, this, None, &l)?;
                }
                this.set_stage(12);
            }
            12 => {
                if inv(host, p, SKIRT)? {
                    npc(host, this, None, &["You have got the skirt, good."])?;
                    self.count();
                } else {
                    let l = ["You will need to get a pink skirt, same as Keli's."];
                    npc(host, this, None, &l)?;
                }
                this.set_stage(13);
            }
            13 => {
                if inv(host, p, PASTE)? {
                    let l = [
                        "You have the skin paint, well done. I thought you would",
                        "struggle to make that.",
                    ];
                    npc(host, this, None, &l)?;
                    self.count();
                } else {
                    let l = [
                        "We still need something to colour the Prince's skin",
                        "lighter. There's a witch close to here. She knows about",
                        "many things. She may know some way to make the",
                        "skin lighter.",
                    ];
                    npc(host, this, None, &l)?;
                }
                let all = self.item_count.load(Ordering::Relaxed) == 3;
                this.set_stage(if all { 14 } else { 15 });
            }
            14 => {
                npc(
                    host,
                    this,
                    None,
                    &["You do have everything for the disguise."],
                )?;
                this.set_stage(15);
            }
            15 => {
                if inv(host, p, ROPE)? {
                    let l = [
                        "You have the rope I see, to tie up Keli. That will be the",
                        "most dangerous part of the plan.",
                    ];
                    npc(host, this, None, &l)?;
                } else {
                    let l = [
                        "You will still need some rope to tie up Keli, of course. I",
                        "heard that there's a good rope maker around here.",
                    ];
                    npc(host, this, None, &l)?;
                }
                this.set_stage(16);
            }
            16 | 22 | 31 | 41 => this.end(host)?,
            20 => {
                let l = [
                    "Yes, that is most important. There is no way you can",
                    "get the real key. It is on a chain around Keli's neck.",
                    "Almost impossible to steal.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(21);
            }
            21 => {
                let l = [
                    "Get some soft clay and get her to show you the key",
                    "somehow. Then take the print, with bronze, to my",
                    "father.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(22);
            }
            30 => {
                let l = [
                    "most of the guards will be easy. The disguise will get",
                    "past them. The only guards who will be a problem will be",
                    "the one at the door.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(31);
            }
            40 => {
                let l = ["Good, I shall await your return with everything."];
                npc(host, this, None, &l)?;
                this.set_stage(41);
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for LeelaDialogue {
    fn class_name(&self) -> &str {
        "LeelaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LEELA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LeelaDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        match stage(host, &p)? {
            60 | 100 => {
                let l = [
                    "Thank you, Al-Kharid will forever owe you for your",
                    "help. I think that if there is every anything that needs to",
                    "be done, you will be someone they can rely on.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(0);
            }
            50 | 40 => {
                if !inv(host, &p, BRONZE_KEY)? && !holds(host, &p, Container::Bank, BRONZE_KEY, 1)?
                {
                    say(
                        host,
                        this,
                        None,
                        &["I'm afraid I lost that key you gave me."],
                    )?;
                    this.set_stage(0);
                } else {
                    let l = [
                        "Ok now, you have all the basic equipment. What are",
                        "your plans to stop the guard interfering?",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(10);
                }
            }
            30 => {
                let l = [
                    "My father sent this key for you.",
                    "Be careful not to lose it.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(0);
            }
            20 => {
                say(
                    host,
                    this,
                    None,
                    &["I am here to help you free the prince."],
                )?;
                this.set_stage(0);
            }
            _ => {
                say(host, this, None, &["Hi!"])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match stage(host, &p)? {
            60 | 100 => this.end(host)?,
            50 | 40 => self.stage_40(host, this, &p, button)?,
            30 => match this.stage() {
                0 => {
                    let l = ["Leela gives you a copy of the key to the prince's door."];
                    message(host, this, &l)?;
                    this.set_stage(1);
                }
                1 => {
                    let key = item(host, BRONZE_KEY, 1)?;
                    par::give(host, &p, &key)?;
                    par::quest(host, &p, QuestCall::SetStage(40))?;
                    let l = [
                        "Good, you have all the basic equipment. Next to deal",
                        "with the guard on the door. He is talkative, try to find",
                        "a weakness in him.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(2);
                }
                2 => this.end(host)?,
                _ => {}
            },
            20 => self.stage_20(host, this, &p, button)?,
            _ => match this.stage() {
                0 => {
                    let l = [
                        "Please leave me alone adventurer, I am",
                        "a very busy woman.",
                    ];
                    npc(host, this, None, &l)?;
                    this.set_stage(1);
                }
                1 => this.end(host)?,
                _ => {}
            },
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
