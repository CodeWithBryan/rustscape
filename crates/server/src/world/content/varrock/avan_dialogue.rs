//! `AvanDialogue` (content/region/misthalin/varrock/quest/familycrest/AvanDialogue.kt). Avan (663) by the gold
//! rocks north of Al Kharid: busy before stage 13; at 13 the perfect gold asked for (stage 14); the jewellery asked
//! after (14), handed over at 15 for his piece (stage 16); where Johnathon is (16); his piece given again when lost
//! (17 to 19) and, once the quest is complete, the goldsmith gauntlets imbued (`SwapGauntletsHelper`).
//!
//! Checked against fixtures/avan-dialogue (oracle/avan-dialogue), which compiles the class with the original
//! FamilyCrest, SwapGauntletsHelper, Quest and QuestRepository under the quest kit's overlay; docs/family-crest.md
//! has the scope.
use super::fc::{
    self, CREST, CREST_AVAN, FieldItem, GOLDSMITH_GAUNTLETS, contain_items, inc, me, npc, options,
    player, send,
};
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Avan.
pub const AVAN: i32 = 663;
/// The perfect ruby necklace and ring (as `containItems(774, 773)` and `remove(Item(774), Item(773))` name them).
const JEWELLERY: [i32; 2] = [774, 773];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.AvanDialogue",
    topic: "avan-dialogue",
    live: true,
};

/// `AvanDialogue`, the registered prototype (ClassScanner: `AvanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AvanDialogue::<H::Item>::default())
}

const PROGRESS: &str = "So how are you doing getting me my perfect gold jewelry?";
const GREETINGS: &str =
    "Greetings again, adventurer. How are you doing on retrieving the crest pieces?";

/// `AvanDialogue`, with its instance field `CREST_PIECE_AVAN = Item(779)`.
pub struct AvanDialogue<I> {
    crest: FieldItem<I>,
}
impl<I: Clone> Default for AvanDialogue<I> {
    fn default() -> Self {
        Self {
            crest: FieldItem::default(),
        }
    }
}

impl<H: content::Host> PluginBody<H> for AvanDialogue<H::Item> {
    fn class_name(&self) -> &str {
        "AvanDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // The prototype's field initialiser: ClassScanner's construction, which init() follows directly.
        self.crest.init(host, CREST_AVAN)?;
        Ok(vec![AVAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player, AvanDialogue::<H::Item>::default())?;
        let mine = plugin
            .body::<AvanDialogue<H::Item>>()
            .ok_or(d::Error::Null)?;
        mine.crest.init(host, CREST_AVAN)?;
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = me(this)?;
        let stage = fc::repository_stage(host, &p)?;
        if stage == 100 {
            options(
                host,
                this,
                &["Can you change my gauntlets for me?", "Nevermind"],
            )?;
            this.set_stage(6000);
            return Ok(true);
        }
        if stage < 13 {
            npc(host, this, &["What? Can't you see I'm busy?"])?;
            this.set_stage(1000);
            return Ok(true);
        }
        match stage {
            13 => {
                options(
                    host,
                    this,
                    &[
                        "Why are you lurking around a scorpion pit?",
                        "I'm looking for a man... his name is Avan Fitzharmon.",
                    ],
                )?;
                this.set_stage(2);
            }
            14 => {
                npc(host, this, &[PROGRESS])?;
                this.set_stage(100);
            }
            15 => {
                npc(host, this, &[PROGRESS])?;
                this.set_stage(200);
            }
            16 => {
                player(
                    host,
                    this,
                    &["Where did you say I could find your brother Johnathon again?"],
                )?;
                this.set_stage(304);
            }
            17..=19 => {
                npc(host, this, &[GREETINGS])?;
                this.set_stage(400);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                player(host, this, &["Well, sooooorry..."])?;
                to(1000);
            }
            2 => match button {
                1 => {
                    npc(host, this, &["It's a good place to find gold..."])?;
                    to(1000);
                }
                2 => {
                    npc(
                        host,
                        this,
                        &["Then you have found him. My name is Avan Fitzharmon."],
                    )?;
                    inc(this);
                }
                _ => {}
            },
            3 => {
                player(
                    host,
                    this,
                    &[
                        "You have a part of your family crest. I am on a quest ",
                        "to retrieve all of the fragmented pieces ",
                        "and restore the crest.",
                    ],
                )?;
                inc(this);
            }
            4 => {
                npc(
                    host,
                    this,
                    &[
                        "Ha! I suppose one of my worthless brothers ",
                        "has sent you on this quest then?",
                    ],
                )?;
                inc(this);
            }
            5 => {
                player(
                    host,
                    this,
                    &["No, it was your father who has asked me to do this for him."],
                )?;
                inc(this);
            }
            6 => {
                npc(
                    host,
                    this,
                    &[
                        "My... my father wishes this? Then that is a different matter. ",
                        "I will let you have my crest shard, adventurer, ",
                        "but you must first do something for me.",
                    ],
                )?;
                inc(this);
            }
            7 => {
                npc(
                    host,
                    this,
                    &[
                        "There is a certain lady I am trying to impress. ",
                        "As a man of noble birth, I can not give her just ",
                        "any gold trinket to show my devotion. ",
                    ],
                )?;
                inc(this);
            }
            8 => {
                npc(
                    host,
                    this,
                    &[
                        "What I intend to give her, is a golden ring, ",
                        "embedded with the finest precious red stone available, ",
                        "and a necklace to match this ring. ",
                    ],
                )?;
                inc(this);
            }
            9 => {
                npc(
                    host,
                    this,
                    &[
                        "The problem however for me, is that ",
                        "not just any old gold will be suitable. ",
                        "I seek only the purest, the most high quality of gold ",
                        "what I seek, if you will, is perfect gold.",
                    ],
                )?;
                inc(this);
            }
            10 => {
                npc(
                    host,
                    this,
                    &[
                        "None of the gold around here is even ",
                        "remotely suitable in terms of quality. ",
                        "I have searched far and wide for the perfect gold I desire, ",
                        "but have had no success so in finding it I am afraid. ",
                    ],
                )?;
                inc(this);
            }
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "If you can find me my perfect gold, ",
                        "make a ring and necklace from it, and add rubies to them, ",
                        "I will gladly hand over my fragment of ",
                        "the family crest to you.",
                    ],
                )?;
                inc(this);
            }
            12 => {
                player(
                    host,
                    this,
                    &["Can you give me any help on finding this 'perfect gold'?"],
                )?;
                inc(this);
            }
            13 => {
                npc(
                    host,
                    this,
                    &[
                        "I thought I had found a solid lead on its whereabouts ",
                        "when I heard of a dwarf who is an expert ",
                        "on gold who goes by the name of 'Boot'. ",
                    ],
                )?;
                inc(this);
            }
            14 => {
                npc(
                    host,
                    this,
                    &[
                        "Unfortunately he has apparently returned to this home,",
                        "somewhere in the mountains, ",
                        "and I have no idea how to find him.",
                    ],
                )?;
                inc(this);
            }
            15 => {
                player(host, this, &["Well, I'll see what I can do."])?;
                to(1000);
                let p = me(this)?;
                fc::set_stage(host, &p, 14)?;
            }
            100 => {
                player(host, this, &["I'm still after that 'perfect gold'."])?;
                inc(this);
            }
            101 => {
                npc(
                    host,
                    this,
                    &[
                        "I know how you feel... for such a long time ",
                        "I have searched and searched for the elusive perfect gold... ",
                        "I thought I had gotten a good lead on finding it ",
                    ],
                )?;
                inc(this);
            }
            102 => {
                npc(
                    host,
                    this,
                    &[
                        "when I heard talk of a dwarven expert on gold named Boot ",
                        "some time back, but unfortunately for me,",
                        " he has returned to his mountain home, which I cannot find.",
                    ],
                )?;
                to(1000);
            }
            200 => {
                let p = me(this)?;
                if !contain_items(host, &p, Container::Inventory, &JEWELLERY)? {
                    npc(
                        host,
                        this,
                        &[
                            "I have spoken to Boot the dwarf about the location ",
                            "of 'perfect gold', ",
                            "but haven't managed to make you your jewelry yet.",
                        ],
                    )?;
                    inc(this);
                } else {
                    player(host, this, &["I have the ring and necklace right here."])?;
                    to(300);
                }
            }
            201 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, I won't entrust you with my piece of the crest ",
                        "until you have brought me a necklace of perfect gold ",
                        "with a red precious stone, and a perfect gold ring to match.",
                    ],
                )?;
                to(1000);
            }
            300 => {
                send(
                    host,
                    this,
                    &["You hand Avan the perfect gold ring and necklace."],
                )?;
                let p = me(this)?;
                fc::set_stage(host, &p, 16)?;
                fc::remove_items(host, &p, &JEWELLERY)?;
                fc::add(host, &p, &self.crest.get()?)?;
                inc(this);
            }
            301 => {
                npc(
                    host,
                    this,
                    &[
                        "These... these are exquisite! E",
                        "XACTLY what I was searching for all of this time! ",
                        "Please, take my crest fragment!",
                    ],
                )?;
                inc(this);
            }
            302 => {
                npc(
                    host,
                    this,
                    &[
                        "Now, I suppose you will be wanting to find my brother ",
                        "Johnathon who is in possession of the ",
                        "final piece of the family's crest?",
                    ],
                )?;
                inc(this);
            }
            303 => {
                player(host, this, &["That's correct."])?;
                inc(this);
            }
            304 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, the last I heard of my brother Johnathon,",
                        " he was studying the magical arts, ",
                        "and trying to hunt some demon or other out in The Wilderness.",
                    ],
                )?;
                inc(this);
            }
            305 => {
                npc(
                    host,
                    this,
                    &[
                        "Unsurprisingly, I do not believe he is doing a particularly good job of things, ",
                        "and spends most of his time recovering from his injuries ",
                        "in some tavern or other near the eastern edge of The Wilderness. ",
                        "You'll probably find him still there.",
                    ],
                )?;
                inc(this);
            }
            306 => {
                player(host, this, &["Thanks Avan."])?;
                to(1000);
            }
            400 => {
                player(host, this, &["I am still working on it."])?;
                inc(this);
            }
            401 => {
                npc(host, this, &["I hope you succeed for my father's sake."])?;
                let p = me(this)?;
                let pieces = [CREST_AVAN, CREST];
                if contain_items(host, &p, Container::Inventory, &pieces)?
                    || contain_items(host, &p, Container::Bank, &pieces)?
                {
                    to(1000);
                } else {
                    inc(this);
                }
            }
            402 => {
                player(host, this, &["I have lost the fragment you gave me..."])?;
                inc(this);
            }
            403 => {
                npc(
                    host,
                    this,
                    &[
                        "I have a confession myself adventurer... ",
                        "I did not fully trust you with the actual part ",
                        "of my family's crest before, and gave you a ",
                        "worthless replica before... ",
                    ],
                )?;
                inc(this);
            }
            404 => {
                npc(
                    host,
                    this,
                    &[
                        "In hindsight, it seems I was right. ",
                        "I will give you the real piece now, ",
                        "but please try not to lose it; ",
                        "it is a priceless family heirloom.",
                    ],
                )?;
                to(1000);
                let p = me(this)?;
                fc::add(host, &p, &self.crest.get()?)?;
            }
            6000..=6002 => fc::gauntlet_stages(host, this, button, GOLDSMITH_GAUNTLETS)?,
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
