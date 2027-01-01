//! `JohnathonDialogue` (content/region/misthalin/varrock/quest/familycrest/JohnathonDialogue.kt). Johnathon (668)
//! at the Jolly Boar Inn: too ill to talk before stage 16; poisoned (stage 17); cured by the antipoison used on him
//! (18: stage 19, where Chronozon is); the demon's topics (19) and, once the quest is complete, the chaos gauntlets
//! imbued (`SwapGauntletsHelper`). Its instance field `CREST_PIECE` is built and never used.
//!
//! Checked against fixtures/johnathon-dialogue (oracle/johnathon-dialogue), which compiles the class with the
//! original FamilyCrest, SwapGauntletsHelper, Quest and QuestRepository under the quest kit's overlay;
//! docs/family-crest.md has the scope.
use super::fc::{
    self, CHAOS_GAUNTLETS, CREST_JOHNATHON, FieldItem, inc, me, npc, options, player, send,
};
use crate::world::{
    content,
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Johnathon.
pub const JOHNATHON: i32 = 668;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.JohnathonDialogue",
    topic: "johnathon-dialogue",
    live: true,
};

/// `JohnathonDialogue`, the registered prototype (ClassScanner: `JohnathonDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(JohnathonDialogue::<H::Item>::default())
}

/// `JohnathonDialogue`, with its instance field `CREST_PIECE = Item(781)`.
pub struct JohnathonDialogue<I> {
    crest: FieldItem<I>,
}
impl<I: Clone> Default for JohnathonDialogue<I> {
    fn default() -> Self {
        Self {
            crest: FieldItem::default(),
        }
    }
}

impl<H: content::Host> PluginBody<H> for JohnathonDialogue<H::Item> {
    fn class_name(&self) -> &str {
        "JohnathonDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // The prototype's field initialiser: ClassScanner's construction, which init() follows directly.
        self.crest.init(host, CREST_JOHNATHON)?;
        Ok(vec![JOHNATHON])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player, JohnathonDialogue::<H::Item>::default())?;
        let mine = plugin
            .body::<JohnathonDialogue<H::Item>>()
            .ok_or(d::Error::Null)?;
        mine.crest.init(host, CREST_JOHNATHON)?;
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
        if stage < 16 {
            npc(
                host,
                this,
                &["I don't feel so well... maybe we can talk later"],
            )?;
            this.set_stage(1000);
            return Ok(true);
        }
        match stage {
            16 => {
                player(
                    host,
                    this,
                    &["Greetings. Would you happen to be Johnathon Fitzharmon?"],
                )?;
                this.set_stage(1);
            }
            17 => {
                npc(
                    host,
                    this,
                    &[
                        "What... what did that spider... DO to me? ",
                        "I... I feel so weak... ",
                        "I can hardly... think at all...",
                    ],
                )?;
                this.set_stage(1000);
            }
            18 => {
                send(host, this, &["You use the potion on Johnathon"])?;
                this.set_stage(100);
            }
            19 => {
                player(
                    host,
                    this,
                    &["I'm trying to kill this demon Chronozon that you mentioned..."],
                )?;
                this.set_stage(200);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                npc(host, this, &["That... I am..."])?;
                inc(this);
            }
            2 => {
                player(
                    host,
                    this,
                    &[
                        "I am here to retrieve your fragment ",
                        "of the Fitzharmon family crest.",
                    ],
                )?;
                inc(this);
            }
            3 => {
                npc(
                    host,
                    this,
                    &[
                        "The... poison... it is all... ",
                        "too much... My head... ",
                        "will not... stop spinning...",
                    ],
                )?;
                inc(this);
            }
            4 => {
                send(host, this, &["Sweat is pouring down Jonathons' face."])?;
                to(1000);
                let p = me(this)?;
                fc::set_stage(host, &p, 17)?;
            }
            100 => {
                npc(
                    host,
                    this,
                    &[
                        "Ooooh... thank you... Wow! ",
                        "I'm feeling a lot better now! ",
                        "That potion really seems to have done the trick!",
                    ],
                )?;
                inc(this);
            }
            101 => {
                npc(host, this, &["How can I reward you?"])?;
                inc(this);
            }
            102 => {
                player(
                    host,
                    this,
                    &["I've come here for your piece of the Fitzharmon family crest."],
                )?;
                inc(this);
            }
            103 => {
                npc(
                    host,
                    this,
                    &[
                        "You have? Unfortunately I don't have it any more... ",
                        "in my attempts to slay the fiendish Chronozon, the blood demon, ",
                        "I lost a lot of equipment in our last battle when he ",
                        "bested me and forced me away from his den. He probably still has it now.",
                    ],
                )?;
                to(200);
                let p = me(this)?;
                fc::set_stage(host, &p, 19)?;
            }
            200 => {
                options(
                    host,
                    this,
                    &[
                        "So is this Chronozon hard to defeat?",
                        "Where can I find Chronozon?",
                        "So how did you end up getting poisoned?",
                        "I will be on my way now.",
                    ],
                )?;
                inc(this);
            }
            201 => {
                let said: &[&str] = match button {
                    1 => &[
                        "Well... you will have to be a skilled Mage to defeat him, ",
                        "and my powers are not good enough yet. ",
                        "You will need to hit him once with each of the four ",
                        "elemental spells of death before he will be defeated.",
                    ],
                    2 => &[
                        "The fiend has made his lair in Edgeville Dungeon. ",
                        "When you come in down the ladder in Edgeville, follow",
                        "the corridor north until you reach a room with skeletons. ",
                        "That passageway to the left will lead you to him.",
                    ],
                    3 => &[
                        "Those accursed poison spiders that surround ",
                        "the entrance to Chronozon's lair... ",
                        "I must have taken a nip from one of them ",
                        "as I attempted to make my escape.",
                    ],
                    4 => &["My thanks for the assistance adventure"],
                    _ => &[],
                };
                if !said.is_empty() {
                    npc(host, this, said)?;
                    to(1000);
                }
            }
            6000..=6002 => fc::gauntlet_stages(host, this, button, CHAOS_GAUNTLETS)?,
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
