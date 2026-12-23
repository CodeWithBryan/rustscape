//! `DenulthDialogue` (content/region/asgarnia/burthorpe/dialogue/DenulthDialogue.kt)
//! and the Death Plateau file it opens, `DenulthDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/DenulthDialogueFile.kt).
//! Denulth (1060), commander of the Imperial Guard in Burthorpe: he starts
//! Death Plateau (stage 5), signs Dunstan's son up (the certificate, stage
//! 23) and takes the secret way map and the combination to finish the
//! quest (stages 24 to 26). Once the quest is complete he tells of
//! Godric's capture and sets Troll Stronghold's stage 1.
//!
//! Troll Stronghold is not ported: its file
//! (`quest.trollstronghold.DenulthDialogueFile`, opened while that quest
//! is at stages 1 to 99) refuses by name, and its `setQuestStage` fails as
//! the original's does for an unregistered quest (`QUESTS[quest]!!`).
//!
//! Checked against fixtures/denulth-dialogue (oracle/denulth-dialogue),
//! which compiles both classes with the original DeathPlateau, Quest and
//! QuestRepository under the quest kit's overlay; docs/death-plateau.md has
//! the scope.
use super::death_plateau::{DEATH_PLATEAU, TROLL_STRONGHOLD};
use super::files::{
    self as f, Line, Line::N, Line::P, asking, give, held, next, player_of, say, say_plugin,
    send_item_dialogue, set_stage_of, stage_of, take, topic,
};
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.DENULTH_1060`.
pub const DENULTH: i32 = 1060;
/// `Items.CERTIFICATE_3114`.
pub const CERTIFICATE: i32 = 3114;
/// `Items.SECRET_WAY_MAP_3104`.
pub const SECRET_WAY_MAP: i32 = 3104;
/// `Items.COMBINATION_3102`.
pub const COMBINATION: i32 = 3102;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.DenulthDialogue",
    topic: "denulth-dialogue",
    live: true,
};

/// `DenulthDialogue`, the registered prototype (ClassScanner: `DenulthDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DenulthDialogue)
}

const WHITE_KNIGHTS: [Line; 5] = [
    N(
        F::Angry,
        "You are right citizen. The White Knights have taken advantage of the old and weak king, they control most of Asgarnia, including Falador. However they do not control Burthorpe!",
    ),
    N(
        F::EvilLaugh,
        "We are the prince's elite troops! We keep Burthorpe secure!",
    ),
    N(
        F::Angry,
        "The White Knights have overlooked us until now! They are pouring money into their war against the Black Knights, They are looking for an excuse to stop our funding and I'm afraid they may have found it!",
    ),
    N(
        F::HalfWorried,
        "If we can not destroy the troll camp on Death Plateau then the Imperial Guard will be disbanded and Burthorpe will come under control of the White Knights. We cannot let this happen!",
    ),
    N(F::Asking, "Is there anything else you'd like to know?"),
];
const SARADOMIN: Line = N(F::Friendly, "Saradomin be with you, friend!");

/// `DenulthDialogue`.
pub struct DenulthDialogue;
impl DenulthDialogue {
    /// The two completed-quest branches: `godric` is Death Plateau's (Troll
    /// Stronghold not yet started), else Troll Stronghold's.
    fn after<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, godric: bool) -> Result<()> {
        let stage = this.stage();
        let inc = |this: &Plugin<H>| this.set_stage(this.stage().wrapping_add(1));
        match stage {
            START_DIALOGUE => {
                say_plugin(host, this, P(F::Friendly, "Hello!"))?;
                inc(this);
            }
            1 => {
                say_plugin(host, this, N(F::Happy, "Welcome back friend!"))?;
                inc(this);
            }
            2 => {
                let t = [
                    asking("How goes your fight with the trolls?", 10),
                    asking("I thought the White Knights controlled Asgarnia?", 20),
                    topic(F::Happy, "See you about Denulth!", 30),
                ];
                this.show_topics(host, &t)?;
            }
            10 if !godric => {
                say_plugin(
                    host,
                    this,
                    N(
                        F::Friendly,
                        "We are busy preparing for an attack by night. Godric knows of a secret entrance to the stronghold. Once we destroy the stronghold Burthorpe will be safe! Friend, we are indebted to you!",
                    ),
                )?;
                inc(this);
            }
            11 if !godric => {
                say_plugin(host, this, P(F::Friendly, "Good luck!"))?;
                this.set_stage(END_DIALOGUE);
            }
            10 if godric => {
                say_plugin(
                    host,
                    this,
                    N(
                        F::HalfWorried,
                        "I'm afraid I have bad news. We made our attack as planned, but we met unexpected resistance.",
                    ),
                )?;
                inc(this);
            }
            11 if godric => {
                say_plugin(host, this, P(F::HalfAsking, "What happened?"))?;
                inc(this);
            }
            12 if godric => {
                say_plugin(
                    host,
                    this,
                    N(
                        F::Worried,
                        "We were ambushed by trolls coming from the north. They captured Dunstan's son, Godric, who we enlisted at your request; we tried to follow but we were repelled at the foot of their stronghold.",
                    ),
                )?;
                inc(this);
            }
            13 if godric => {
                let t = [
                    topic(F::Sad, "I'm sorry to hear that.", END_DIALOGUE),
                    asking("Is there anything I can do to help?", 14),
                ];
                this.show_topics(host, &t)?;
            }
            14 if godric => {
                say_plugin(
                    host,
                    this,
                    N(
                        F::HalfWorried,
                        "The way to the stronghold is treacherous, friend. Even if you manage to climb your way up, there will be many trolls defending the stronghold.",
                    ),
                )?;
                inc(this);
            }
            15 if godric => {
                let t = [
                    asking("I'll get Godric back!", 16),
                    asking("I'm sorry, there's nothing I can do.", END_DIALOGUE),
                ];
                this.show_topics(host, &t)?;
            }
            16 if godric => {
                say_plugin(
                    host,
                    this,
                    N(
                        F::Happy,
                        "God speed friend! I would send some of my men with you, but none of them are brave enough to follow.",
                    ),
                )?;
                this.set_stage(END_DIALOGUE);
                let p = this.player().ok_or(d::Error::Null)?;
                quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::ApiSetStage(1))?;
            }
            20..=24 => {
                say_plugin(host, this, WHITE_KNIGHTS[(stage - 20) as usize])?;
                this.set_stage(if stage == 24 { 2 } else { stage + 1 });
            }
            30 => {
                say_plugin(host, this, SARADOMIN)?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> PluginBody<H> for DenulthDialogue {
    fn class_name(&self) -> &str {
        "DenulthDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DENULTH])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DenulthDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::ApiIsComplete)? == 1 {
            self.after(host, this, false)?;
            return Ok(true);
        }
        let p = this.player().ok_or(d::Error::Null)?;
        if matches!(
            quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::ApiStage)?,
            1..=99
        ) {
            return Err(d::Error::Binding(
                "not ported: Troll Stronghold's DenulthDialogueFile \
                 (content.region.asgarnia.burthorpe.quest.trollstronghold)"
                    .into(),
            ));
        }
        let p = this.player().ok_or(d::Error::Null)?;
        if quest_value(host, &p, DEATH_PLATEAU, QuestCall::ApiIsComplete)? == 1 {
            self.after(host, this, true)?;
            return Ok(true);
        }
        let p = this.player().ok_or(d::Error::Null)?;
        let npc = this.npc().ok_or(d::Error::Null)?;
        let file = File::new(DenulthDialogueFile);
        api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Stages 0 to 4: the quest offered, lines 100 to 104 and 300 to 311.
const OFFER: [Line; 5] = [
    N(F::Friendly, "I don't know if you can help us!"),
    N(
        F::Friendly,
        "The trolls have taken up camp on the Death Plateau! They are using it to launch raids at night on the village. We have tried to attack the camp, but the main path is heavily guarded!",
    ),
    P(
        F::Asking,
        "Perhaps there is a way you can sneak up at night?",
    ),
    N(F::Friendly, "If there is another way, I do not know of it."),
    N(F::Friendly, "Do you know of such a path?"),
];
const BRIEFING: [Line; 11] = [
    N(
        F::Friendly,
        "If you go up to Death Plateau, be very careful as the trolls will attack you on sight!",
    ),
    P(F::Friendly, "I'll be careful."),
    N(F::Friendly, "One other thing."),
    P(F::Friendly, "What's that?"),
    N(
        F::Friendly,
        "All of our equipment is kept in the castle on the hill.",
    ),
    N(
        F::Friendly,
        "The stupid guard that was on duty last night lost the combination to the lock! I told the Prince that the Imperial Guard should've been in charge of security!",
    ),
    P(
        F::Asking,
        "No problem, what does the combination look like?",
    ),
    N(
        F::Friendly,
        "The equipment room is unlocked when the stone balls are placed in the correct order on the stone mechanism outside it. The right order is written on a piece of paper the guard had.",
    ),
    P(F::Friendly, "A stone what...?!"),
    N(
        F::Friendly,
        "Well citizen, the Prince is fond of puzzles. Why we couldn't just have a key is beyond me!",
    ),
    P(F::Suspicious, "I'll get on it right away!"),
];
const WELCOME: Line = N(
    F::Happy,
    "Welcome to the Principality of Burthorpe! We are the Imperial Guard for his Royal Highness Prince Anlaf of Burthorpe. Can I assist you with anything else?",
);
/// Stages 5 to 21: lines 100 to 105.
const REMINDER: [Line; 6] = [
    N(
        F::HalfThinking,
        "You offered to see if you could find another way up Death Plateau. We could then use it to sneak up and attack the trolls by night.",
    ),
    P(
        F::Thinking,
        "Ah yes, and the guard had lost the combination to your equipment rooms in the castle on the hill?",
    ),
    N(
        F::Happy,
        "That's right citizen, you offered to recover the combination and unlock the door.",
    ),
    P(F::Friendly, "I'll get on it right away!"),
    N(F::Friendly, "Good work citizen!"),
    N(F::Asking, "Is there anything else you would like to know?"),
];
/// Stage 22: lines 0 to 9.
const SIGN_UP: [Line; 10] = [
    P(F::Friendly, "Hello!"),
    N(
        F::Friendly,
        "Hello citizen, have you found another way up Death Plateau?",
    ),
    P(F::Friendly, "Yes there is another way up Death Plateau!"),
    N(F::Friendly, "We are saved!"),
    P(F::Friendly, "There's one thing..."),
    N(F::Friendly, "And what is that citizen?"),
    P(
        F::Friendly,
        "There is a Sherpa who will only show me the secret way if I first get some spikes for his climbing boots. The smith will only do this for me if you sign up his son for the Imperial Guard!",
    ),
    N(F::Friendly, "Hmm...this is very irregular."),
    P(F::Friendly, "Will you not do this?"),
    N(
        F::Friendly,
        "I have heard of Dunstan's son, he is a very promising young man. For the sake of your mission we can make an exception!",
    ),
];
const GIVEN: &str = "Denulth has given you a certificate.";
const FOUND_IT: &str = "Hello citizen, have you found the secret way up Death Plateau?";

/// `DenulthDialogueFile` (Death Plateau's).
pub struct DenulthDialogueFile;
impl DenulthDialogueFile {
    fn start<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            0 => {
                say(host, this, P(F::Friendly, "Hello!"))?;
                next(host, this)?;
            }
            1 => {
                say(
                    host,
                    this,
                    N(F::Friendly, "Hello citizen, how can I help you?"),
                )?;
                next(host, this)?;
            }
            2 => f::topics(
                host,
                this,
                &[
                    asking("Do you have any quests for me?", 100),
                    asking("What is this place?", 200),
                    topic(F::Annoyed, "You can't, thanks.", END_DIALOGUE),
                ],
            )?,
            100..=104 => {
                say(host, this, OFFER[(stage - 100) as usize])?;
                next(host, this)?;
            }
            105 => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Thinking,
                        "No, but perhaps I could try and find one?",
                        300,
                    ),
                    topic(F::Annoyed, "No, sorry.", END_DIALOGUE),
                ],
            )?,
            200 => {
                say(host, this, WELCOME)?;
                f::goto(host, this, 2)?;
            }
            300 => {
                f::npc(
                    host,
                    this,
                    F::Friendly,
                    &["Citizen you would be well rewarded!"],
                )?;
                next(host, this)?;
            }
            301..=310 => {
                say(host, this, BRIEFING[(stage - 301) as usize])?;
                next(host, this)?;
            }
            311 => {
                say(host, this, BRIEFING[10])?;
                set_stage_of(host, p, 5)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn reminder<H: content::Host>(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            0 => {
                let l = N(
                    F::Happy,
                    "Hello citizen, is there anything you'd like to know?",
                );
                say(host, this, l)?;
                next(host, this)?;
            }
            1 => f::topics(
                host,
                this,
                &[
                    asking("Can you remind me of the quest I am on?", 100),
                    asking("I thought the White Knights controlled Asgarnia?", 200),
                    asking("What is this place?", 300),
                    topic(F::Happy, "That's all, thanks.", 10),
                ],
            )?,
            10 => {
                say(host, this, N(F::Happy, "God speed citizen."))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            100..=105 => {
                say(host, this, REMINDER[(stage - 100) as usize])?;
                if stage == 105 {
                    f::goto(host, this, 1)?;
                } else {
                    next(host, this)?;
                }
            }
            200..=204 => {
                say(host, this, WHITE_KNIGHTS[(stage - 200) as usize])?;
                if stage == 204 {
                    f::goto(host, this, 1)?;
                } else {
                    next(host, this)?;
                }
            }
            300 => {
                say(host, this, WELCOME)?;
                f::goto(host, this, 1)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn certificate<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match (quest, stage) {
            (22, 0..=9) => {
                say(host, this, SIGN_UP[stage as usize])?;
                next(host, this)?;
            }
            (22, 10) => {
                send_item_dialogue(host, p, CERTIFICATE, GIVEN)?;
                give(host, p, CERTIFICATE, 1)?;
                next(host, this)?;
            }
            (22, 11) => {
                let m = "This certificate proves that we have accepted Dunstan's son for training in the Imperial Guard!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (22, 12) => {
                say(
                    host,
                    this,
                    P(F::Friendly, "Thank you Denulth, I shall be back shortly!"),
                )?;
                set_stage_of(host, p, 23)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (23, 0) => {
                say(host, this, P(F::Friendly, "Hello!"))?;
                next(host, this)?;
            }
            (23, 1) => {
                say(host, this, N(F::Friendly, FOUND_IT))?;
                if !held(host, p, CERTIFICATE, 1)? {
                    f::goto(host, this, 3)?;
                } else {
                    next(host, this)?;
                }
            }
            (23, 2) => {
                let m = "I'm working on it, I just need to give the certificate to Dunstan.";
                say(host, this, P(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (23, 3) => {
                let m = "I'm working on it but I've lost the certificate!";
                say(host, this, P(F::Friendly, m))?;
                next(host, this)?;
            }
            (23, 4) => {
                say(
                    host,
                    this,
                    N(F::Friendly, "No problem, I have a duplicate."),
                )?;
                next(host, this)?;
            }
            (23, 5) => {
                send_item_dialogue(host, p, CERTIFICATE, GIVEN)?;
                give(host, p, CERTIFICATE, 1)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn finish<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        stage: i32,
    ) -> Result<()> {
        match stage {
            0 => {
                say(host, this, P(F::Friendly, "Hello!"))?;
                next(host, this)?;
            }
            1 => {
                say(host, this, N(F::Friendly, FOUND_IT))?;
                next(host, this)?;
            }
            2 => {
                let m = "Yes! There is a path that runs from a Sherpa's hut around the back of Death Plateau. The trolls haven't found it yet. The Sherpa made a map I can give you.";
                say(host, this, P(F::Friendly, m))?;
                let map = held(host, p, SECRET_WAY_MAP, 1)?;
                f::goto(host, this, if map { 4 } else { 3 })?;
            }
            3 => {
                say(host, this, P(F::Friendly, "I don't have the map on me.."))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            4 => {
                let m = "You give Denulth the map of the secret way.";
                send_item_dialogue(host, p, SECRET_WAY_MAP, m)?;
                if take(host, p, SECRET_WAY_MAP, None)? {
                    next(host, this)?;
                } else {
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            5 => {
                let m = "Excellent, this looks perfect. They will never see us coming.";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            6 => {
                let m = "Have you managed to open the equipment room?";
                say(host, this, N(F::Friendly, m))?;
                let combination = held(host, p, COMBINATION, 1)?;
                f::goto(host, this, if combination { 8 } else { 7 })?;
            }
            7 => {
                let m = "I have opened the door but I don't have the combination on me.";
                say(host, this, P(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            8 => {
                let m = "Yes! The door is open and here is the combination.";
                say(host, this, P(F::Friendly, m))?;
                next(host, this)?;
            }
            9 => {
                let m = "You give Denulth the combination to the equipment room.";
                send_item_dialogue(host, p, COMBINATION, m)?;
                if take(host, p, COMBINATION, None)? {
                    next(host, this)?;
                } else {
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            10 => {
                let m = "Well done citizen! We will reward you by training you in attack!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            11 => {
                let m = "I shall present you with some steel fighting claws. In addition I shall show you the knowledge of creating the fighting claws for yourself.";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            12 => {
                let m = "You are now an honourary member of the Imperial Guard!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            13 => {
                f::goto(host, this, END_DIALOGUE)?;
                // `finishQuest(player!!, Quests.DEATH_PLATEAU)`.
                quest_value(host, p, DEATH_PLATEAU, QuestCall::Finish)?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> FileBody<H> for DenulthDialogueFile {
    fn class_name(&self) -> &str {
        "DenulthDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 0..=26) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match quest {
            0..=4 => self.start(host, this, &p, stage),
            5..=21 => self.reminder(host, this, stage),
            22 | 23 => self.certificate(host, this, &p, quest, stage),
            _ => self.finish(host, this, &p, stage),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
