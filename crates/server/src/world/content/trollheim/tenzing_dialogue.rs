//! `TenzingDialogue` (content/region/asgarnia/trollheim/dialogue/TenzingDialogue.kt)
//! and the file it opens, `TenzingDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/TenzingDialogueFile.kt).
//! Tenzing (1071), the Sherpa west of Burthorpe: his climbing boots for 12
//! coins, and from Death Plateau stage 20 to 29 the quest file (his boots,
//! stage 21; the spiked boots, bread and trout for the secret way map,
//! stage 25).
//!
//! The purchase keeps the original's checks as written: none returns, so
//! each failing check only replaces the chatbox, and a successful
//! `removeItem` of the coins says "I don't have enough coins right now."
//! before the boots are given anyway.
//!
//! Checked against fixtures/tenzing-dialogue (oracle/tenzing-dialogue), which
//! compiles both classes with the original DeathPlateau, Quest and
//! QuestRepository under the quest kit's overlay; docs/death-plateau.md has
//! the scope.
use crate::world::{
    content::{
        self, Container,
        burthorpe::files::{
            self as f, give, held, next, npcl, player_of, playerl, send_dialogue,
            send_double_item_dialogue, send_item_dialogue, set_stage_of, stage_of, take, topic,
        },
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.TENZING_1071`.
pub const TENZING: i32 = 1071;
/// `Items.CLIMBING_BOOTS_3105`.
pub const CLIMBING_BOOTS: i32 = 3105;
/// `Items.SPIKED_BOOTS_3107`.
pub const SPIKED_BOOTS: i32 = 3107;
/// `Items.BREAD_2309`.
pub const BREAD: i32 = 2309;
/// `Items.TROUT_333`.
pub const TROUT: i32 = 333;
/// `Items.SECRET_WAY_MAP_3104`.
pub const SECRET_WAY_MAP: i32 = 3104;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.trollheim.dialogue.TenzingDialogue",
    topic: "tenzing-dialogue",
    live: true,
};

/// `TenzingDialogue`, the registered prototype (ClassScanner: `TenzingDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TenzingDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn pnpcl<H: content::Host>(host: &mut H, this: &Plugin<H>, m: &str) -> Result<()> {
    this.npcl(host, Some(F::Friendly), Some(&text(m)))?;
    Ok(())
}
/// The plugin's `Topic(expression, text, stage)`.
fn ptopic<H: d::Host>(message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Friendly,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: None,
    })
}

/// `TenzingDialogue`.
pub struct TenzingDialogue;
impl TenzingDialogue {
    /// Stage 12: the boots bought.
    fn buy<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let p = this.player().ok_or(d::Error::Null)?;
        let boots = f::new_item(host, CLIMBING_BOOTS, None)?;
        if !content::Services::container_has_space_for(host, &p, Container::Inventory, &boots)? {
            let l = ["I don't have enough space in my backpack right this second."];
            this.player_lines(host, &lines(&l))?;
            this.set_stage(END_DIALOGUE);
        }
        if !held(host, &p, COINS, 1)? {
            this.player_lines(host, &lines(&["I don't have enough coins right now."]))?;
            this.set_stage(END_DIALOGUE);
        }
        if take(host, &p, COINS, Some(12))? {
            this.player_lines(host, &lines(&["I don't have enough coins right now."]))?;
            this.set_stage(END_DIALOGUE);
        }
        give(host, &p, CLIMBING_BOOTS, 1)?;
        let m = "Tenzing has given you some Climbing boots.";
        send_item_dialogue(host, &p, CLIMBING_BOOTS, m)?;
        this.set_stage(END_DIALOGUE);
        content::Services::api_send_message(host, &p, m)
    }
}
impl<H: content::Host> PluginBody<H> for TenzingDialogue {
    fn class_name(&self) -> &str {
        "TenzingDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TENZING])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TenzingDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        // `isQuestInProgress(player!!, Quests.DEATH_PLATEAU, 20, 29)`.
        if matches!(stage_of(host, &p)?, 20..=29) {
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(TenzingDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
            return Ok(true);
        }
        match this.stage() {
            0 => {
                this.player_expr(host, Some(F::Friendly), &lines(&["Hello Tenzing!"]))?;
                this.set_stage(1);
            }
            1 => {
                let l = ["Hello traveler. What can I do for you?"];
                this.npc_expr(host, Some(F::Friendly), &lines(&l))?;
                this.set_stage(2);
            }
            2 => {
                let t = [
                    ptopic("Can I buy some Climbing boots?", 10),
                    ptopic("What does a Sherpa do?", 20),
                    ptopic("How did you find out about the secret way?", 30),
                    ptopic("Nice place you have here.", 40),
                    ptopic("Nothing, thanks!", END_DIALOGUE),
                ];
                this.show_topics(host, &t)?;
            }
            10 => {
                let l = ["Sure, I'll sell you some in your size for 12 gold."];
                this.npc_lines(host, &lines(&l))?;
                this.set_stage(11);
            }
            11 => {
                let t = [
                    ptopic("OK, sounds good.", 12),
                    ptopic("No, thanks.", END_DIALOGUE),
                ];
                this.show_topics(host, &t)?;
            }
            12 => self.buy(host, this)?,
            20 => {
                pnpcl(
                    host,
                    this,
                    "We are expert guides that take adventurers such as yourself, on mountaineering expeditions.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            30 => {
                pnpcl(
                    host,
                    this,
                    "I used to take adventurers up Death Plateau and further north before the trolls came. I know these mountains well.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            40 => {
                pnpcl(
                    host,
                    this,
                    "Thanks, I built it myself! I'm usually self sufficient but I can't earn any money with the trolls camped on Death Plateau,",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Stage 20's lines 3 to 11, each followed by `stage++` (true: the player's).
const SECRET_WAY: [(bool, &str); 9] = [
    (false, "Ah...Saba is still alive and kicking?"),
    (true, "Yeh, he seemed very bitter."),
    (false, "That's Saba alright!"),
    (
        false,
        "I do know of a secret way up to Death Plateau, the Imperial Guard would be able to use it at night and not be seen until it was too late!",
    ),
    (
        false,
        "I'd be happy to show you it if you do something for me first.",
    ),
    (true, "Name it."),
    (
        false,
        "I don't get into town much and I'm getting low on supplies. I need ten loaves of bread and ten cooked trout, that should see me through the winter.",
    ),
    (true, "Anything else?"),
    (
        false,
        "Yes. My climbing boots need to have new spikes, so can you take them to Dunstan in Burthorpe? He always puts my spikes on for me.",
    ),
];
const MAP_GIVEN: &str = "Tenzing has given you a map of the secret way!";
const HIS_BOOTS: &str = "Tenzing has given you his Climbing boots.";

fn say<H: content::Host>(host: &mut H, this: &File<H>, player: bool, m: &str) -> Result<()> {
    if player {
        playerl(host, this, F::Friendly, m)
    } else {
        npcl(host, this, F::Friendly, m)
    }
}

/// `TenzingDialogueFile`.
pub struct TenzingDialogueFile;
impl TenzingDialogueFile {
    fn stage_20<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                playerl(host, this, F::Friendly, "Hello!")?;
                next(host, this)?;
            }
            1 => {
                npcl(host, this, F::Friendly, "Hello. How can I help?")?;
                next(host, this)?;
            }
            2 => {
                let m = "I'm helping the Imperial Guard. They need to find a way to sneak up Death Plateau to destroy the troll camp! Saba seemed to think you'd be able to help.";
                playerl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            3..=11 => {
                let (player, m) = SECRET_WAY[(stage - 3) as usize];
                say(host, this, player, m)?;
                next(host, this)?;
            }
            12 => f::topics(
                host,
                this,
                &[
                    topic(F::Friendly, "OK, I'll get those for you.", 20),
                    topic(F::Friendly, "I'll find the secret way for myself.", 30),
                ],
            )?,
            20 => {
                npcl(host, this, F::Friendly, "Thank you traveller!")?;
                next(host, this)?;
            }
            21 => {
                send_item_dialogue(host, p, CLIMBING_BOOTS, HIS_BOOTS)?;
                give(host, p, CLIMBING_BOOTS, 1)?;
                set_stage_of(host, p, 21)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            30 => {
                npcl(host, this, F::Annoyed, "Hmph.")?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn stage_21<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                playerl(host, this, F::Friendly, "Hello!")?;
                let boots = held(host, p, CLIMBING_BOOTS, 1)? || held(host, p, SPIKED_BOOTS, 1)?;
                this.set_stage(host, if boots { 1 } else { 5 })?;
            }
            1 => {
                let m = "Has Dunstan added spikes to my climbing boots yet?";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            2 => {
                playerl(host, this, F::Friendly, "No, not yet.")?;
                next(host, this)?;
            }
            3 => {
                let m = "Well, when he has, bring the boots to me with ten loaves of bread and ten cooked trout. I have to prepare for the winter, after all.";
                npcl(host, this, F::Friendly, m)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            5 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Have you brought me the items I asked for?",
                )?;
                next(host, this)?;
            }
            6 => {
                playerl(host, this, F::Friendly, "I've lost the climbing boots.")?;
                next(host, this)?;
            }
            7 => {
                let m = "These are expensive, do not lose another pair!";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            8 => {
                send_item_dialogue(host, p, CLIMBING_BOOTS, HIS_BOOTS)?;
                give(host, p, CLIMBING_BOOTS, 1)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn stage_24<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                playerl(host, this, F::Friendly, "Hello!")?;
                next(host, this)?;
            }
            1 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Have you brought me the items I asked for?",
                )?;
                let all = held(host, p, SPIKED_BOOTS, 1)?
                    && held(host, p, BREAD, 10)?
                    && held(host, p, TROUT, 10)?;
                this.set_stage(host, if all { 3 } else { 2 })?;
            }
            2 => {
                let mut m = String::from("I don't have the:");
                if !held(host, p, SPIKED_BOOTS, 1)? {
                    m.push_str(" Spiked boots.");
                }
                if !held(host, p, BREAD, 10)? {
                    m.push_str(" Ten loaves of bread.");
                }
                if !held(host, p, TROUT, 10)? {
                    m.push_str(" Ten cooked trout.");
                }
                playerl(host, this, F::Friendly, &m)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            3 => {
                send_item_dialogue(host, p, SPIKED_BOOTS, "You give Tenzing the Spiked boots.")?;
                if take(host, p, SPIKED_BOOTS, None)? {
                    next(host, this)?;
                } else {
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            4 => {
                let m = "You give Tenzing the loaves of bread and the cooked trout.";
                send_double_item_dialogue(host, p, BREAD, TROUT, m)?;
                if take(host, p, BREAD, Some(10))? && take(host, p, TROUT, Some(10))? {
                    next(host, this)?;
                } else {
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            5 => {
                let m = "Thank you very much traveller. I'm now ready for the winter!";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            6 => {
                let m = "You said you would show me the secret way to Death Plateau?";
                playerl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            7 => {
                let m = "Yes, of course! I drew up a map in case I ever needed to use it again.";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            8 => {
                send_dialogue(host, p, MAP_GIVEN)?;
                give(host, p, SECRET_WAY_MAP, 1)?;
                next(host, this)?;
            }
            9 => {
                let m = "I don't think the Trolls have found the secret way yet, if they had I would've been attacked by now.";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            10 => {
                let m = "OK thanks but I think I'd better check the path. I don't want to send the Imperial Guards to their death!";
                playerl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            11 => {
                npcl(host, this, F::Friendly, "You are wise for one so young.")?;
                set_stage_of(host, p, 25)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn stage_25<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                playerl(host, this, F::Friendly, "Hello Tenzing!")?;
                next(host, this)?;
            }
            1 => {
                let m = "Hello again traveller. What can I do for you?";
                npcl(host, this, F::Friendly, m)?;
                let map = held(host, p, SECRET_WAY_MAP, 1)?;
                this.set_stage(host, if map { 10 } else { 2 })?;
            }
            2 => {
                playerl(host, this, F::Friendly, "I've lost the secret way map.")?;
                next(host, this)?;
            }
            3 => {
                let m = "Never mind. I'll quickly draw you another one.";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            4 => {
                send_dialogue(host, p, MAP_GIVEN)?;
                give(host, p, SECRET_WAY_MAP, 1)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            10 => f::topics(
                host,
                this,
                &[
                    topic(F::Friendly, "I'm lost!", 20),
                    topic(F::Friendly, "Nothing, thanks.", 30),
                ],
            )?,
            20 => {
                let m = "To get back to Burthorpe follow the path going east.";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            21 => {
                let m = "I thought you were going to investigate the secret way to Death Plateau? Use the back door to my hut, hop over the stile and follow that path.";
                npcl(host, this, F::Friendly, m)?;
                next(host, this)?;
            }
            22 => {
                playerl(host, this, F::Friendly, "Oh yes, of course! Thanks!")?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            30 => {
                npcl(host, this, F::Friendly, "Go in peace traveller.")?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> FileBody<H> for TenzingDialogueFile {
    fn class_name(&self) -> &str {
        "TenzingDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 20..=29) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match quest {
            20 => self.stage_20(host, this, &p, stage),
            21..=23 => self.stage_21(host, this, &p, stage),
            24 => self.stage_24(host, this, &p, stage),
            _ => self.stage_25(host, this, &p, stage),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
