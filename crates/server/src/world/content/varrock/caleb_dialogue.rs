//! `CalebDialogue` (content/region/misthalin/varrock/quest/familycrest/CalebDialogue.kt). Caleb (666) in
//! Catherby: the crest piece asked for from stage 10 (the five fish asked for: stage 11), the fish exchanged for
//! his piece (stage 12), where Avan is (12 to 15), his piece given again when lost (16 to 19) and, once the quest
//! is complete, the cooking gauntlets imbued (`SwapGauntletsHelper`).
//!
//! Checked against fixtures/caleb-dialogue (oracle/caleb-dialogue), which compiles the class with the original
//! FamilyCrest, SwapGauntletsHelper, Quest and QuestRepository under the quest kit's overlay; docs/family-crest.md
//! has the scope.
use super::fc::{
    self, COOKING_GAUNTLETS, CREST, CREST_CALEB, FieldItem, contain_items, inc, me, npc, options,
    player, send,
};
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Caleb.
pub const CALEB: i32 = 666;
/// The five cooked fish: swordfish, bass, tuna, salmon and shrimps.
const FISH: [i32; 5] = [315, 329, 361, 365, 373];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.CalebDialogue",
    topic: "caleb-dialogue",
    live: true,
};

/// `CalebDialogue`, the registered prototype (ClassScanner: `CalebDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CalebDialogue::<H::Item>::default())
}

const NOTHING: &str = "Nothing I will be on my way.";
const BUSY: [&str; 3] = [
    "I would, but I am very busy. I am trying to increase ",
    "my renown as one of the world's leading chefs ",
    "by preparing a special and unique fish salad.",
];
const WHERE_AVAN: &str = "Where did you say I could find Avan again?";
const HOW: &str = "How are you doing getting the crest pieces?";

/// `CalebDialogue`, with its instance field `CREST_PIECE = Item(780)`.
pub struct CalebDialogue<I> {
    crest: FieldItem<I>,
}
impl<I: Clone> Default for CalebDialogue<I> {
    fn default() -> Self {
        Self {
            crest: FieldItem::default(),
        }
    }
}

impl<H: content::Host> PluginBody<H> for CalebDialogue<H::Item> {
    fn class_name(&self) -> &str {
        "CalebDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // The prototype's field initialiser: ClassScanner's construction, which init() follows directly.
        self.crest.init(host, CREST_CALEB)?;
        Ok(vec![CALEB])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // super(player), then the field initialiser.
        let plugin = Plugin::new(host, player, CalebDialogue::<H::Item>::default())?;
        let mine = plugin
            .body::<CalebDialogue<H::Item>>()
            .ok_or(d::Error::Null)?;
        mine.crest.init(host, CREST_CALEB)?;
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
        match stage {
            0 => {
                npc(host, this, &["Who are you? What are you after?"])?;
                this.set_stage(2);
            }
            10 => {
                npc(host, this, &["Who are you? What are you after?"])?;
                this.set_stage(1);
            }
            11 => {
                npc(host, this, &["How is the fish collecting going?"])?;
                this.set_stage(300);
            }
            12..=15 => {
                player(host, this, &[WHERE_AVAN])?;
                this.set_stage(400);
            }
            16..=19 => {
                player(host, this, &[HOW])?;
                this.set_stage(402);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                options(
                    host,
                    this,
                    &[
                        "Are you Caleb Fitzharmon",
                        NOTHING,
                        "I see you are a chef... could you cook me anything?",
                    ],
                )?;
                to(3);
            }
            2 => {
                options(
                    host,
                    this,
                    &[
                        NOTHING,
                        "I see you are a chef... could you cook me anything?",
                    ],
                )?;
                to(4);
            }
            3 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "Why... yes I am, but I don't believe I know you... ",
                            "how did you know my name?",
                        ],
                    )?;
                    to(5);
                }
                2 => {
                    player(host, this, &[NOTHING])?;
                    to(1000);
                }
                3 => {
                    npc(host, this, &BUSY)?;
                    to(1000);
                }
                _ => {}
            },
            4 => match button {
                1 => {
                    player(host, this, &[NOTHING])?;
                    to(1000);
                }
                2 => {
                    npc(host, this, &BUSY)?;
                    to(1000);
                }
                _ => {}
            },
            5 => {
                player(
                    host,
                    this,
                    &[
                        "I have been sent by your father. ",
                        "He wishes the Fitzharmon Crest to be restored.",
                    ],
                )?;
                inc(this);
            }
            6 => {
                npc(
                    host,
                    this,
                    &[
                        "Ah... well... hmmm... yes... ",
                        "I do have a piece of it anyway...",
                    ],
                )?;
                inc(this);
            }
            7 => {
                options(
                    host,
                    this,
                    &[
                        "Uh... what happened to the rest of it?",
                        "So can I have your bit?",
                    ],
                )?;
                inc(this);
            }
            8 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "Well... my brothers and I ",
                            "had a slight disagreement about it...",
                            " we all wanted to be heir to my fathers' lands, ",
                            "and we each ended up with a piece of the crest.",
                        ],
                    )?;
                    to(100);
                }
                2 => {
                    npc(
                        host,
                        this,
                        &[
                            "Well, I am the oldest son, so by the rules of chivalry, ",
                            "I am most entitled to be the rightful bearer of the crest.",
                        ],
                    )?;
                    to(200);
                }
                _ => {}
            },
            100 => {
                npc(
                    host,
                    this,
                    &[
                        "None of us wanted to give up our rights to our brothers, ",
                        "so we didn't want to give up our pieces of the crest, ",
                        "but none of us wanted to face our father by returning to ",
                        "him with an incomplete crest... ",
                    ],
                )?;
                inc(this);
            }
            101 => {
                npc(
                    host,
                    this,
                    &[
                        "We each went our separate ways many years past, ",
                        "none of us seeing our father or willing ",
                        "to give up our fragments.",
                    ],
                )?;
                to(7);
            }
            200 => {
                player(
                    host,
                    this,
                    &[
                        "It's not really much use without ",
                        "the other fragments is it though?",
                    ],
                )?;
                inc(this);
            }
            201 => {
                npc(
                    host,
                    this,
                    &["Well that is true... perhaps it is time to put my pride aside... "],
                )?;
                inc(this);
            }
            202 => {
                npc(
                    host,
                    this,
                    &[
                        "I'll tell you what: ",
                        "I'm struggling to complete this fish salad of mine, ",
                    ],
                )?;
                inc(this);
            }
            203 => {
                npc(
                    host,
                    this,
                    &[
                        "so if you will assist me in my search for the ingredients, ",
                        "then I will let you take my",
                        "piece as reward for your assistance.",
                    ],
                )?;
                inc(this);
            }
            204 => {
                player(host, this, &["So what ingredients are you missing?"])?;
                inc(this);
            }
            205 => {
                npc(
                    host,
                    this,
                    &[
                        "I require the following cooked fish: ",
                        "Swordfish, Bass, Tuna, Salmon and Shrimp.",
                    ],
                )?;
                inc(this);
            }
            206 => {
                options(
                    host,
                    this,
                    &[
                        "Ok, I will get those.",
                        "Why don't you just give me the crest?",
                    ],
                )?;
                inc(this);
            }
            207 => match button {
                1 => {
                    npc(host, this, &["You will? It would help me a lot!"])?;
                    to(1000);
                    let p = me(this)?;
                    fc::set_stage(host, &p, 11)?;
                }
                2 => {
                    npc(
                        host,
                        this,
                        &[
                            "It's a valuable family heirloom. ",
                            "I think the least you can do is prove you're worthy ",
                            "of it before I hand it over.",
                        ],
                    )?;
                    to(206);
                }
                _ => {}
            },
            300 => {
                let p = me(this)?;
                if contain_items(host, &p, Container::Inventory, &FISH)? {
                    player(host, this, &["Got them all with me."])?;
                    inc(this);
                } else {
                    player(host, this, &["I didn't manage to get them all yet..."])?;
                    to(320);
                }
            }
            301 => {
                send(
                    host,
                    this,
                    &["You exchange the fish for Caleb's piece of the crest."],
                )?;
                inc(this);
                let p = me(this)?;
                fc::remove_items(host, &p, &FISH)?;
                fc::add(host, &p, &self.crest.get()?)?;
                fc::set_stage(host, &p, 12)?;
            }
            302 => {
                options(
                    host,
                    this,
                    &[
                        "Uh... what happened to the rest of it?",
                        "Thank you very much!",
                    ],
                )?;
                inc(this);
            }
            303 => match button {
                1 => {
                    npc(
                        host,
                        this,
                        &[
                            "Well... my brothers and I had a slight disagreement about it... ",
                            "we all wanted to be the heir of my father's lands ",
                            "and we each ended up with a piece of the crest.",
                        ],
                    )?;
                    inc(this);
                }
                2 => {
                    npc(host, this, &["You're welcome."])?;
                    to(1000);
                }
                _ => {}
            },
            304 => {
                npc(
                    host,
                    this,
                    &[
                        "None of us wanted to give up our rights to our brothers,",
                        "so we didn't want to give up our pieces of the crest, ",
                        "but none of us wanted to face our father ",
                        "by returning to him with an incomplete crest.",
                    ],
                )?;
                inc(this);
            }
            305 => {
                npc(
                    host,
                    this,
                    &[
                        "We each went our separate ways many years past,",
                        "none of us seeing our father or willing to",
                        "give up our fragments.",
                    ],
                )?;
                inc(this);
            }
            306 => {
                player(
                    host,
                    this,
                    &["So do you know where I could find any of your brothers?"],
                )?;
                inc(this);
            }
            307 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, we haven't really kept in touch... ",
                        "what with the dispute over the crest and all...",
                        "I did hear from my brother Avan a while ago though..",
                    ],
                )?;
                inc(this);
            }
            308 => {
                npc(
                    host,
                    this,
                    &[
                        "He said he was on some kind of search for treasure,",
                        "or gold, or something out near Al Kharid somewhere. ",
                        "Avan always had expensive tastes, so you might try",
                        "asking the gem trader for his wherebouts.",
                    ],
                )?;
                inc(this);
            }
            309 => {
                npc(
                    host,
                    this,
                    &[
                        "Be warned though. Avan is quite greedy, ",
                        "and you may find he is not prepared to hand over ",
                        "his crest piece to you as easily as I have.",
                    ],
                )?;
                to(1000);
            }
            320 => {
                npc(
                    host,
                    this,
                    &[
                        "Remember, I want the following cooked fish: ",
                        "Swordfish, Bass, Tuna, Salmon and Shrimp.",
                    ],
                )?;
                to(1000);
            }
            400 => {
                npc(
                    host,
                    this,
                    &[
                        "Last I heard he was on some ",
                        "stupid treasure hunt out in the desert somewhere. ",
                        "Your best bet is asking around there.",
                    ],
                )?;
                inc(this);
            }
            401 => {
                npc(host, this, &[HOW])?;
                inc(this);
            }
            402 => {
                player(host, this, &["I am still working on it."])?;
                inc(this);
            }
            403 => {
                let p = me(this)?;
                let pieces = [CREST_CALEB, CREST];
                if contain_items(host, &p, Container::Inventory, &pieces)?
                    || contain_items(host, &p, Container::Bank, &pieces)?
                {
                    npc(host, this, &["Then why are you wasting your time here?"])?;
                    to(1000);
                } else {
                    player(
                        host,
                        this,
                        &["I have lost the fragment that you gave me..."],
                    )?;
                    inc(this);
                }
            }
            404 => {
                npc(
                    host,
                    this,
                    &[
                        "I have some good news for you then. ",
                        "One of my customers found this on their travels ",
                        "and recognised it as mine and returned it to me here.",
                    ],
                )?;
                inc(this);
            }
            405 => {
                send(
                    host,
                    this,
                    &["Caleb hands over his crest piece to you again."],
                )?;
                inc(this);
                let p = me(this)?;
                fc::add(host, &p, &self.crest.get()?)?;
            }
            406 => {
                npc(
                    host,
                    this,
                    &[
                        "I suggest you be less careless in the future. ",
                        "The crest is extremely valuable, and utterly irreplaceable.",
                    ],
                )?;
                to(1000);
            }
            6000..=6002 => fc::gauntlet_stages(host, this, button, COOKING_GAUNTLETS)?,
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
