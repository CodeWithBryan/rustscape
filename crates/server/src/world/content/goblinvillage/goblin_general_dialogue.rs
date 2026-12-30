//! `GDiplomacyCutscene.GoblinGeneralDialogue`
//! (content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GDiplomacyCutscene.java).
//! Generals Wartface (4494) and Bentnoze (4493) of the Goblin Village: at
//! The Lost Tribe's stage 43 the legend of the Dorgeshuun, the three answers,
//! the goblin bow and salute shown (`tlt-goblin-emotes`, both emotes
//! unlocked, varbit 532 = 7, stage 44); after Goblin Diplomacy their boredom.
//!
//! Only these branches are ported: Goblin Diplomacy's own (its stages 0 to
//! 30: `parseDialogue`'s random arguments, `handleStart`, `handleDefault`,
//! `defaultOptions`, the cutscene's `setUpCutScene` and `sendGrubFoot`)
//! refuse by name here: they are `world::goblin_diplomacy`'s (corpus
//! `goblin-diplomacy`, docs/goblin-diplomacy.md), and the live world runs
//! them through `world::live::gd_cutscene`, whose dialogue holds this one's
//! fields for the branches ported here ([`GoblinGeneralDialogue::new`]).
//! The class is not scanned: GoblinDiplomacy's `newInstance` defines
//! GDiplomacyCutscene, whose `ActivityManager.register` calls its
//! `register()`, `new GoblinGeneralDialogue().init()` ([`DEFINED_BY`]).
//!
//! Checked against fixtures/goblin-general-dialogue
//! (oracle/goblin-general-dialogue). Quest calls go through Rune Mysteries'
//! quest service; [`Host`] has Repository.findNPC and the emote unlocks.
use crate::world::{
    content::{
        self,
        everyday::Attr,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};
use std::sync::Mutex;

/// `getIds()`: Wartface, Bentnoze.
pub const WARTFACE: i32 = 4494;
pub const BENTNOZE: i32 = 4493;
/// `Quests.GOBLIN_DIPLOMACY`, `THE_LOST_TRIBE`.
pub const GOBLIN_DIPLOMACY: &str = "GOBLIN_DIPLOMACY";
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";
/// `GrubFoot.forConfig`'s varp.
pub const GRUBFOOT_VARP: i32 = 62;
/// `DIALOGUES.length`: `RandomFunction.random`'s bound.
pub const DIALOGUES: i32 = 4;
/// The saved attribute stage 5054 writes.
pub const EMOTES_ATTRIBUTE: &str = "/save:tlt-goblin-emotes";
/// The Lost Tribe's varbit and its value at 5054.
pub const TLT_VARBIT: (i32, i32) = (532, 7);

/// The two emotes stage 5054 unlocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoblinEmote {
    /// `Emotes.GOBLIN_BOW`.
    Bow,
    /// `Emotes.GOBLIN_SALUTE`.
    Salute,
}

/// The calls GoblinGeneralDialogue makes outside the dialogue library and
/// the shared services.
pub trait Host: content::Services {
    /// `Repository.findNPC(id)`: the first NPC of the world's list with the id.
    fn general_find_npc(&mut self, id: i32) -> Result<Option<Self::Npc>>;
    /// `player.getEmoteManager().unlock(emote)`.
    fn general_unlock_emote(&mut self, player: &NodeHandle, emote: GoblinEmote) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
/// Not registered live by the registry: GDiplomacyCutscene's `register()`
/// adds the generals' dialogue once (`world::live::gd_cutscene`, whose
/// dialogue runs this one's branches), and a second registration of 4494
/// would fail as `DialogueInterpreter.add` does.
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene$GoblinGeneralDialogue",
    topic: "goblin-general-dialogue",
    live: false,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class:
/// GoblinDiplomacy's `definePlugins(new GDiplomacyCutscene(), ...)`, whose
/// activity registration runs `register()`.
pub const DEFINED_BY: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacy";

/// `GoblinGeneralDialogue`, the registered prototype (`new GoblinGeneralDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GoblinGeneralDialogue::<H>::new())
}

fn not_ported() -> Error {
    content::refused(
        "GoblinGeneralDialogue's Goblin Diplomacy branches (parseDialogue, handleStart, handleDefault, the cutscene): world::goblin_diplomacy's, run by the live Goblin Diplomacy binding",
    )
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// The overridden `npc(messages...)`: `npc(OLD_NORMAL, messages)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(F::OldNormal), &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(messages...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn tribe<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    let p = player_of(this)?;
    quest_value(host, &p, THE_LOST_TRIBE, call)
}

/// `GoblinGeneralDialogue`: `other` is its field (the rest of its fields
/// serve Goblin Diplomacy's branches).
pub struct GoblinGeneralDialogue<H: content::Host> {
    other: Mutex<Option<H::Npc>>,
}
impl<H: content::Host> Default for GoblinGeneralDialogue<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H: content::Host> GoblinGeneralDialogue<H> {
    /// `new GoblinGeneralDialogue()`'s fields (the live Goblin Diplomacy
    /// binding holds one for these branches, `world::live::gd_cutscene`).
    pub fn new() -> Self {
        GoblinGeneralDialogue {
            other: Mutex::new(None),
        }
    }
    /// `other = ...`: the other general `open` found.
    pub fn set_other(&self, other: Option<H::Npc>) -> Result<()> {
        *self.other.lock().map_err(|_| Error::Null)? = other;
        Ok(())
    }
    /// `open`'s Lost Tribe branch (The Lost Tribe at 43), after the common start.
    pub fn open_tribe(&self, host: &mut H, this: &Plugin<H>) -> Result<bool> {
        say(host, this, &["Have you heard of the Dorgeshuun?"])?;
        this.set_stage(5000);
        Ok(true)
    }
    /// `open`'s branch of Goblin Diplomacy complete, after the common start.
    pub fn open_complete(&self, host: &mut H, this: &Plugin<H>) -> Result<bool> {
        let l = [
            "Now you've solved out argument we gotta think of",
            "something else to do.",
        ];
        npc(host, this, &l)?;
        this.set_stage(0);
        this.set_stage(0);
        Ok(true)
    }
    fn other(&self) -> Option<H::Npc> {
        self.other.lock().ok()?.clone()
    }
    /// `sendNormalDialogue(other, OLD_NORMAL, messages...)`.
    fn other_says(&self, host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
        let other = self.other().map(d::Entity::Npc);
        this.send_normal_dialogue(host, other.as_ref(), Some(F::OldNormal), &lines(l))?;
        Ok(())
    }

    /// The Lost Tribe's branch (stages 5000 to 5059).
    fn dorgeshuun(&self, host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        let next = |this: &Plugin<H>| this.increment();
        match this.stage() {
            5000 => {
                npc(
                    host,
                    this,
                    &["Dorgeshuun? That old goblin legend. Lost tribe."],
                )?;
                next(this);
            }
            5001 => {
                let l = [
                    "In time of much war there many tribes. Big High War",
                    "God send Dorgesh-tribe to fight beardy short-people",
                    "in mountains.",
                ];
                self.other_says(host, this, &l)?;
                next(this);
            }
            5002 => {
                let l = [
                    "No no, he send them to fight tall people with biting",
                    "blades, that what I hear.",
                ];
                npc(host, this, &l)?;
                next(this);
            }
            5003 => {
                self.other_says(
                    host,
                    this,
                    &["It was beardy short-people, that how legend go."],
                )?;
                next(this);
            }
            5004 => {
                let l = [
                    "Make up your minds!",
                    "Do you want me to decide for you again?",
                    "It doesn't really matter.",
                ];
                this.options(host, &lines(&l))?;
                next(this);
            }
            5005 => match button {
                1 => {
                    say(host, this, &["Make up your minds!"])?;
                    this.set_stage(5010);
                }
                2 => {
                    say(host, this, &["Do you want me to decide for you again?"])?;
                    this.set_stage(5020);
                }
                3 => {
                    say(
                        host,
                        this,
                        &["It doesn't really matter. So what happened to them?"],
                    )?;
                    this.set_stage(5030);
                }
                _ => {}
            },
            5010 => {
                npc(
                    host,
                    this,
                    &["It was tall people! That what old storyteller say!"],
                )?;
                next(this);
            }
            5011 => {
                let l = [
                    "No, beardy-short-people. That how legend always go,",
                    "stupid.",
                ];
                self.other_says(host, this, &l)?;
                next(this);
            }
            5012 => {
                npc(host, this, &["You stupid!"])?;
                this.set_stage(5004);
            }
            5020 => {
                let l = [
                    "That most stupid idea yet! If it happen it either happen",
                    "one way or the other. You can't just decide whice.",
                ];
                npc(host, this, &l)?;
                next(this);
            }
            5021 => {
                self.other_says(host, this, &["Yeah even goblins know that."])?;
                this.set_stage(5004);
            }
            5030 => {
                let l = [
                    "Well, they say, 'We not want to fight,' so god punish",
                    "them.",
                ];
                self.other_says(host, this, &l)?;
                next(this);
            }
            5031 => {
                npc(host, this, &["That silly. No goblin ever say that."])?;
                next(this);
            }
            5032 => {
                self.other_says(host, this, &["What happen then?"])?;
                next(this);
            }
            5033 => {
                npc(host, this, &["They lose battle, that why god punish them."])?;
                next(this);
            }
            5034 => {
                self.other_says(
                    host,
                    this,
                    &["Ha ha! If they lost battle they all be dead!"],
                )?;
                next(this);
            }
            5035 => {
                let l = [
                    "No no, they losing so they run away, and Big High",
                    "War God punish them for running away.",
                ];
                npc(host, this, &l)?;
                next(this);
            }
            5036 => {
                say(host, this, &["Well, either way they refused to fight."])?;
                next(this);
            }
            5037 => {
                npc(host, this, &["Yeah I suppose so."])?;
                next(this);
            }
            5038 => {
                let l = [
                    "Anyway, then Big High War God punish them. He turn",
                    "their insides to stone.",
                ];
                npc(host, this, &l)?;
                next(this);
            }
            5039 => {
                self.other_says(host, this, &["Ha ha ha! That silly!"])?;
                next(this);
            }
            5040 => {
                npc(
                    host,
                    this,
                    &["Not as silly as green armour! What happen then?"],
                )?;
                next(this);
            }
            5041 => {
                let l = [
                    "He put them inside stone! Big hole open in ground and",
                    "they all go into cave.",
                ];
                self.other_says(host, this, &l)?;
                next(this);
            }
            5042 => {
                npc(host, this, &["That not punishment! Caves nice and cool."])?;
                next(this);
            }
            5043 => {
                let l = [
                    "But then he close cave so they not get out!",
                    "You not want to stay in cave all the time.",
                ];
                self.other_says(host, this, &l)?;
                next(this);
            }
            5044 => {
                let l = [
                    "Well I found a brooch underground, and I looked up",
                    "the symbol and it was the symbol of the Dorgeshuun.",
                ];
                say(host, this, &l)?;
                next(this);
            }
            5045 => {
                npc(host, this, &["That not look like goblin brooch."])?;
                next(this);
            }
            5046 => {
                self.other_says(host, this, &["Goblins not wear jewellery."])?;
                next(this);
            }
            5047 => {
                let l = [
                    "Well if it is Dorgeshuun tribe they not know who won big",
                    "wars. You should greet them with goblin victory dance!",
                ];
                npc(host, this, &l)?;
                next(this);
            }
            5048 => {
                self.other_says(
                    host,
                    this,
                    &["No no, you greet them with goblin tribal bow."],
                )?;
                next(this);
            }
            5049 => {
                npc(host, this, &["Doing bow make you look like a wimp."])?;
                next(this);
            }
            5050 => {
                self.other_says(host, this, &["It how tribes greet each other in old days."])?;
                next(this);
            }
            5051 => {
                npc(
                    host,
                    this,
                    &["Only if they wimpy tribes! Goblin salute strong!"],
                )?;
                next(this);
            }
            5052 => {
                say(host, this, &["Well, why not show me both greetings?"])?;
                next(this);
            }
            5053 => {
                self.other_says(host, this, &["That good idea. Watch."])?;
                next(this);
            }
            5054 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let l = lines(&[
                    "The generals show you the goblin bow and",
                    "goblin salute emotes.",
                ]);
                interpreter.send_dialogue(host, Some(&l))?;
                let p = player_of(this)?;
                content::Services::put_attribute(host, &p, EMOTES_ATTRIBUTE, Attr::Bool(true))?;
                Host::general_unlock_emote(host, &p, GoblinEmote::Bow)?;
                Host::general_unlock_emote(host, &p, GoblinEmote::Salute)?;
                content::Services::set_varbit(host, &p, TLT_VARBIT.0, TLT_VARBIT.1, true)?;
                tribe(host, this, QuestCall::SetStage(44))?;
                next(this);
            }
            5055 => {
                say(host, this, &["Thanks."])?;
                next(this);
            }
            5056 => {
                npc(host, this, &["Bye then."])?;
                next(this);
            }
            5057 => {
                self.other_says(host, this, &["Bye."])?;
                next(this);
            }
            5058 => {
                say(host, this, &["Bye."])?;
                next(this);
            }
            5059 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for GoblinGeneralDialogue<H> {
    fn class_name(&self) -> &str {
        "GoblinGeneralDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WARTFACE, BENTNOZE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GoblinGeneralDialogue::<H>::new()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let p = player_of(this)?;
        // `type = GrubFoot.forConfig(player)`: getVarp(player, 62), the rest
        // a table walk.
        content::Services::get_varp(host, &p, GRUBFOOT_VARP)?;
        // `dialIndex = RandomFunction.random(DIALOGUES.length)`.
        content::Services::random_next_int(host, DIALOGUES)?;
        let general = this.npc().ok_or(Error::Null)?;
        let id = d::Host::npc_id(host, &general)?;
        let other = Host::general_find_npc(host, if id == WARTFACE { BENTNOZE } else { WARTFACE })?;
        *self.other.lock().map_err(|_| Error::Null)? = other;
        // `quest = getQuest(GOBLIN_DIPLOMACY)`: null when unregistered.
        content::lumbridge::rune_mysteries::Host::rune_quest(
            host,
            &p,
            GOBLIN_DIPLOMACY,
            QuestCall::Get,
        )?;
        if tribe(host, this, QuestCall::Stage)? == 43 {
            return self.open_tribe(host, this);
        }
        match quest_value(host, &p, GOBLIN_DIPLOMACY, QuestCall::Stage)? {
            100 => self.open_complete(host, this),
            _ => Err(not_ported()),
        }
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        if this.stage() >= 5000 {
            self.dorgeshuun(host, this, button)?;
            return Ok(true);
        }
        let p = player_of(this)?;
        match quest_value(host, &p, GOBLIN_DIPLOMACY, QuestCall::Stage)? {
            0 | 10 | 20 | 30 => return Err(not_ported()),
            100 => match this.stage() {
                0 => {
                    let interpreter = this.interpreter().ok_or(Error::Null)?;
                    let other = self.other().map(d::Entity::Npc);
                    let expression = d::FacialExpression::or_unset(None);
                    interpreter.send_dialogues_for(
                        host,
                        other.as_ref(),
                        expression,
                        &lines(&["Yep we bored now."]),
                    )?;
                    this.set_stage(1);
                }
                1 => this.end(host)?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
