//! `DunstanDialogue` (content/region/asgarnia/burthorpe/dialogue/DunstanDialogue.kt)
//! and the Death Plateau file it opens, `DunstanDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/DunstanDialogueFile.kt).
//! Dunstan (1082), the Burthorpe smith: during Death Plateau (stages 21 to
//! 24) he asks for his son's place in the Imperial Guard (stage 22), takes
//! the certificate (stage 24) and spikes Tenzing's boots; once the quest is
//! complete he spikes climbing boots for an iron bar.
//!
//! While Troll Stronghold is at stages 1 to 99 he opens its file
//! (`quest.trollstronghold.DunstanDialogueFile`, ported in
//! [`super::troll_stronghold_files`]); once it is complete, its branch.
//!
//! Checked against fixtures/dunstan-dialogue (oracle/dunstan-dialogue),
//! which compiles both classes with the original DeathPlateau, Quest and
//! QuestRepository under the quest kit's overlay; docs/death-plateau.md has
//! the scope.
use super::death_plateau::{DEATH_PLATEAU, TROLL_STRONGHOLD};
use super::files::{
    self as f, Line, Line::N, Line::P, give, held, next, player_of, say, say_plugin, send_dialogue,
    send_double_item_dialogue, send_item_dialogue, set_stage_of, stage_of, take, topic,
};
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.DUNSTAN_1082`.
pub const DUNSTAN: i32 = 1082;
/// `Items.CLIMBING_BOOTS_3105`.
pub const CLIMBING_BOOTS: i32 = 3105;
/// `Items.SPIKED_BOOTS_3107`.
pub const SPIKED_BOOTS: i32 = 3107;
/// `Items.IRON_BAR_2351`.
pub const IRON_BAR: i32 = 2351;
/// `Items.CERTIFICATE_3114`.
pub const CERTIFICATE: i32 = 3114;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.DunstanDialogue",
    topic: "dunstan-dialogue",
    live: true,
};

/// `DunstanDialogue`, the registered prototype (ClassScanner: `DunstanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DunstanDialogue)
}

const GIVE_BOOTS: &str = "You give Dunstan an Iron bar and the climbing boots.";
const SPIKED: &str = "Dunstan has given you the spiked boots.";
const ANYTHING_ELSE: Line = N(F::Friendly, "Anything else before I get on with my work?");
const ANVIL: [Line; 5] = [
    N(F::Friendly, "So you're a smithy are you?"),
    P(F::Friendly, "I dabble."),
    N(F::Friendly, "A fellow smith is welcome to use my anvil!"),
    P(F::Friendly, "Thanks!"),
    ANYTHING_ELSE,
];
const ICELANDS: [&str; 4] = [
    "Do you realise that you can only use the Climbing",
    "boots right now? The Spiked boots can only be used in",
    "the Icelands but no ones been able to get there for",
    "years!",
];

fn inc<H: content::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}
/// `Topic(expression, text, stage, skipPlayer)`.
fn skipping<H: d::Host>(expr: F, message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: true,
        show_condition: None,
    })
}

/// `DunstanDialogue`.
pub struct DunstanDialogue;
impl DunstanDialogue {
    /// Stage 40 of both completed branches: the boots spiked for an iron bar.
    fn spikes<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let p = this.player().ok_or(d::Error::Null)?;
        if held(host, &p, CLIMBING_BOOTS, 1)? && held(host, &p, IRON_BAR, 1)? {
            send_double_item_dialogue(host, &p, IRON_BAR, CLIMBING_BOOTS, GIVE_BOOTS)?;
            content::Services::api_send_message(host, &p, GIVE_BOOTS)?;
            if take(host, &p, CLIMBING_BOOTS, None)? && take(host, &p, IRON_BAR, None)? {
                give(host, &p, SPIKED_BOOTS, 1)?;
                inc(this);
            } else {
                this.set_stage(END_DIALOGUE);
            }
        } else if held(host, &p, CLIMBING_BOOTS, 1)? {
            let m = "Sorry, I'll need an iron bar to make the spikes.";
            say_plugin(host, this, N(F::Neutral, m))?;
            this.set_stage(2);
        } else {
            say_plugin(host, this, P(F::Neutral, "I don't have them on me."))?;
            this.set_stage(2);
        }
        Ok(())
    }
    /// The completed branches: `troll` is Troll Stronghold's.
    fn after<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, troll: bool) -> Result<()> {
        let stage = this.stage();
        // Troll Stronghold's branch says the request itself at 30 first.
        let ask = if troll { 1 } else { 0 };
        match stage {
            START_DIALOGUE => {
                say_plugin(host, this, P(F::Friendly, "Hi!"))?;
                inc(this);
            }
            1 => {
                say_plugin(host, this, N(F::Friendly, "Hi! What can I do for you?"))?;
                inc(this);
            }
            2 => {
                let t = [
                    topic(
                        F::Thinking,
                        "Can you put some spikes on my Climbing boots?",
                        30,
                    ),
                    topic(F::Thinking, "Is it OK if I use your anvil?", 10),
                    topic(F::Friendly, "Nothing, thanks.", END_DIALOGUE),
                    topic(F::Friendly, "How is your son getting on?", 15),
                ];
                this.show_topics(host, &t)?;
            }
            10..=14 => {
                say_plugin(host, this, ANVIL[(stage - 10) as usize])?;
                this.set_stage(if stage == 14 { 2 } else { stage + 1 });
            }
            15..=17 => {
                let line = match (troll, stage) {
                    (true, 15) => N(
                        F::Friendly,
                        "He is getting on fine! He has just been promoted to Sergeant! I'm really proud of him!",
                    ),
                    (true, 16) => P(F::Friendly, "I'm happy for you!"),
                    (true, _) => ANYTHING_ELSE,
                    (false, 15) => N(
                        F::Sad,
                        "He was captured by those cursed trolls! I don't know what to do. Even the imperial guard are too afraid to go rescue him.",
                    ),
                    (false, 16) => P(F::Asking, "What happened?"),
                    (false, _) => N(
                        F::Sad,
                        "Talk to Denulth, he can tell you all about it. Anything else before I get on with my work?",
                    ),
                };
                say_plugin(host, this, line)?;
                this.set_stage(if stage == 17 { 2 } else { stage + 1 });
            }
            30 if troll => {
                let m = "Can you put some spikes on my Climbing boots?";
                say_plugin(host, this, P(F::Friendly, m))?;
                inc(this);
            }
            s if s == 30 + ask => {
                say_plugin(host, this, N(F::Neutral, "For you, no problem."))?;
                inc(this);
            }
            s if s == 31 + ask => {
                let l = content::java_plugin::lines(&ICELANDS);
                this.npc_expr(host, Some(F::Thinking), &l)?;
                inc(this);
            }
            s if s == 32 + ask => {
                let t = [
                    skipping(F::Neutral, "Yes, but I still want them.", 40),
                    topic(F::Neutral, "Oh OK, I'll leave them thanks.", 43),
                ];
                this.show_topics(host, &t)?;
            }
            40 => self.spikes(host, this)?,
            41 => {
                let p = this.player().ok_or(d::Error::Null)?;
                send_item_dialogue(host, &p, SPIKED_BOOTS, SPIKED)?;
                if troll {
                    inc(this);
                } else {
                    this.set_stage(43);
                }
                content::Services::api_send_message(host, &p, SPIKED)?;
            }
            43 => {
                say_plugin(host, this, ANYTHING_ELSE)?;
                this.set_stage(2);
            }
            _ => {}
        }
        Ok(())
    }
    /// The default branch.
    fn default<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let stage = this.stage();
        match stage {
            START_DIALOGUE => {
                say_plugin(host, this, P(F::Friendly, "Hi!"))?;
                inc(this);
            }
            1 => {
                say_plugin(host, this, N(F::Friendly, "Hi! Did you want something?"))?;
                inc(this);
            }
            2 => {
                let t = [
                    topic(F::Thinking, "Is it OK if I use your anvil?", 10),
                    topic(F::Friendly, "Nothing, thanks.", END_DIALOGUE),
                ];
                this.show_topics(host, &t)?;
            }
            10..=14 => {
                say_plugin(host, this, ANVIL[(stage - 10) as usize])?;
                this.set_stage(if stage == 14 { 2 } else { stage + 1 });
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> PluginBody<H> for DunstanDialogue {
    fn class_name(&self) -> &str {
        "DunstanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DUNSTAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DunstanDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::ApiIsComplete)? == 1 {
            self.after(host, this, true)?;
            return Ok(true);
        }
        let p = this.player().ok_or(d::Error::Null)?;
        if matches!(
            quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::ApiStage)?,
            1..=99
        ) {
            let p = this.player().ok_or(d::Error::Null)?;
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(super::troll_stronghold_files::DunstanDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
            return Ok(true);
        }
        let p = this.player().ok_or(d::Error::Null)?;
        if quest_value(host, &p, DEATH_PLATEAU, QuestCall::ApiIsComplete)? == 1 {
            self.after(host, this, false)?;
            return Ok(true);
        }
        let p = this.player().ok_or(d::Error::Null)?;
        if matches!(stage_of(host, &p)?, 21..=24) {
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(DunstanDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
            return Ok(true);
        }
        self.default(host, this)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Stage 21: lines 2 to 11.
const SON: [Line; 10] = [
    P(
        F::Friendly,
        "Tenzing has asked me to bring you his climbing boots, he needs to have spikes put on them.",
    ),
    N(
        F::Friendly,
        "He does, does he? Well I won't do it till he pays for the last set I made for him!",
    ),
    P(F::Friendly, "This is really important!"),
    N(F::Friendly, "How so?"),
    P(
        F::Friendly,
        "Well, I need the Sherpa to show me a secret way up Death Plateau so that the Imperial Guard can destroy the troll camp! He won't help me till I've got the spikes!",
    ),
    N(F::Friendly, "Hmm. That's different!"),
    N(
        F::Friendly,
        "Tell you what, I'll make them for you on one condition.",
    ),
    P(F::Friendly, "*sigh* What's the condition?"),
    N(
        F::Friendly,
        "My son has just turned 16 and I'd very much like him to join the Imperial Guard. The Prince's elite forces are invite only so it's very unlikely he'll get in. If you can arrange that you have a deal!",
    ),
    P(
        F::Friendly,
        "That won't be a problem as I'm helping out the Imperial Guard!",
    ),
];
const SIGNED_UP: &str = "Have you managed to get my son signed up for the Imperial Guard?";

/// `DunstanDialogueFile` (Death Plateau's).
pub struct DunstanDialogueFile;
impl DunstanDialogueFile {
    fn boots<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                say(host, this, P(F::Friendly, "Hi!"))?;
                next(host, this)?;
            }
            1 => {
                say(host, this, N(F::Friendly, "Hi!"))?;
                next(host, this)?;
            }
            2 => {
                let m = "Now to keep my end of the bargain. Give me the boots and an iron bar and I'll put on the spikes.";
                say(host, this, N(F::Friendly, m))?;
                let to = if held(host, p, CLIMBING_BOOTS, 1)? && held(host, p, IRON_BAR, 1)? {
                    7
                } else if held(host, p, CLIMBING_BOOTS, 1)? {
                    3
                } else if held(host, p, IRON_BAR, 1)? {
                    4
                } else {
                    5
                };
                f::goto(host, this, to)?;
            }
            3..=5 => {
                let m = match stage {
                    3 => "I don't have the iron bar.",
                    4 => "I don't have the climbing boots.",
                    _ => "I don't have the iron bar or the climbing boots.",
                };
                say(host, this, P(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            7 => {
                send_double_item_dialogue(host, p, IRON_BAR, CLIMBING_BOOTS, GIVE_BOOTS)?;
                content::Services::api_send_message(host, p, GIVE_BOOTS)?;
                if take(host, p, CLIMBING_BOOTS, None)? && take(host, p, IRON_BAR, None)? {
                    give(host, p, SPIKED_BOOTS, 1)?;
                    next(host, this)?;
                } else {
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            8 => {
                send_item_dialogue(host, p, SPIKED_BOOTS, SPIKED)?;
                next(host, this)?;
                content::Services::api_send_message(host, p, SPIKED)?;
            }
            9 => {
                say(host, this, P(F::Friendly, "Thank you!"))?;
                next(host, this)?;
            }
            10 => {
                say(host, this, N(F::Friendly, "No problem."))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> FileBody<H> for DunstanDialogueFile {
    fn class_name(&self) -> &str {
        "DunstanDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 21..=24) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match (quest, stage) {
            (21, START_DIALOGUE) => {
                say(host, this, P(F::Friendly, "Hi!"))?;
                next(host, this)?;
            }
            (21, 1) => {
                say(host, this, N(F::Friendly, "Hi! How can I help?"))?;
                next(host, this)?;
            }
            (21, 2..=11) => {
                say(host, this, SON[(stage - 2) as usize])?;
                next(host, this)?;
            }
            (21, 12) => {
                let m = "Excellent! You'll need to bring an Iron bar for the spikes!";
                say(host, this, N(F::Friendly, m))?;
                set_stage_of(host, &p, 22)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (22 | 23, START_DIALOGUE) => {
                say(host, this, P(F::Friendly, "Hi!"))?;
                next(host, this)?;
            }
            (22 | 23, 1) => {
                say(host, this, N(F::Friendly, SIGNED_UP))?;
                next(host, this)?;
            }
            (22, 2) => {
                let m = "Not yet! I just need to speak to Denulth!";
                say(host, this, P(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (23, 2) => {
                if !held(host, &p, CERTIFICATE, 1)? {
                    let m = "I have but I don't have the entrance certificate on me.";
                    say(host, this, P(F::Friendly, m))?;
                    next(host, this)?;
                } else {
                    send_dialogue(host, &p, "You give Dunstan the certificate.")?;
                    f::goto(host, this, 5)?;
                }
            }
            (23, 3) => {
                let m = "Good but I need to have the certificate.";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (23, 5) => {
                say(host, this, N(F::Friendly, "Thank you!"))?;
                // On to stage 24's line 2 in the same conversation.
                set_stage_of(host, &p, 24)?;
                f::goto(host, this, 2)?;
            }
            (24, _) => self.boots(host, this, &p, stage)?,
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
