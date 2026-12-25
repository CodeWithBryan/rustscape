//! `HaroldDialogue` (content/region/asgarnia/burthorpe/dialogue/HaroldDialogue.kt)
//! and the file it opens, `HaroldDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/HaroldDialogueFile.kt).
//! Harold (1078), the guard who lost the combination, at the Toad and
//! Chicken: from Death Plateau stage 10 he will not talk (stage 11), takes
//! an Asgarnian Ale (stage 12) and, after the IOU, writes another when it
//! is lost.
//!
//! The plugin opens the file without returning (as the original does), so
//! its own talk runs after the file's first line.
//!
//! The drinks run their delayed tasks through [`Host::harold_run_task`]
//! (ContentAPI `runTask(npc, delay)`; the body is a [`Task`], run by
//! [`run_task`]); the wager is an input dialogue; the dice game is
//! interface 99 (DiceGameInterfaceListener,
//! super::dice_game_interface_listener), whose "close" button calls the
//! [`Resume`] stored under "deathplateau:dicegameclose" ([`resume`]).
//!
//! Checked against fixtures/harold-dialogue (oracle/harold-dialogue): the
//! cases run each kept task and the stored callback as the pulse and the
//! dice game's button would.
use super::files::{
    self as f, HAROLD_MONEY, JUMP_STAGE, Line, Line::N, Line::P, give, held, next, player_of, say,
    send_item_dialogue, set_stage_of, stage_of, topic,
};
use crate::world::{
    content::{self, Attr},
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.HAROLD_1078`.
pub const HAROLD: i32 = 1078;
/// `Items.ASGARNIAN_ALE_1905`.
pub const ALE: i32 = 1905;
/// `Items.BLURBERRY_SPECIAL_2064`.
pub const BLURBERRY_SPECIAL: i32 = 2064;
/// `Items.PREMADE_BLURB_SP_2028`.
pub const PREMADE_BLURBERRY: i32 = 2028;
/// `Items.IOU_3103`.
pub const IOU: i32 = 3103;
/// `Items.COMBINATION_3102`.
pub const COMBINATION: i32 = 3102;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.HaroldDialogue",
    topic: "harold-dialogue",
    live: true,
};

/// `HaroldDialogue`, the registered prototype (ClassScanner: `HaroldDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HaroldDialogue)
}

/// `Animations.HUMAN_EATTING_829`.
pub const EATING: i32 = 829;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// The dice game's interface (`Components.DEATH_DICE_99`).
pub const DICE: i32 = 99;
/// The stake (`player.setAttribute("deathplateau:wager", ...)`).
pub const WAGER: &str = "deathplateau:wager";
/// The dice game's close callback, a Kotlin `() -> Unit`.
pub const DICE_CLOSE: &str = "deathplateau:dicegameclose";
/// DiceGameInterfaceListener's `ATTRIBUTE_WIN_STATE`.
pub const WIN_STATE: &str = "deathplateau:winstate";

/// What Harold's talk needs beyond the shared services.
pub trait Host: content::Services {
    /// ContentAPI `runTask(npc, delay)` (one repetition): the NPC's pulse
    /// manager runs `task` ([`run_task`]) after `delay` ticks.
    fn harold_run_task(&mut self, npc: &Self::Npc, delay: i32, task: Task<Self>) -> Result<()>
    where
        Self: Sized;
    /// `npc.isWalks = walks`.
    fn harold_set_walks(&mut self, npc: &Self::Npc, walks: bool) -> Result<()>;
    /// ContentAPI `sendGraphics(Graphics(id, height), npc.location)`.
    fn harold_graphics_at(&mut self, npc: &Self::Npc, id: i32, height: i32) -> Result<()>;
    /// ContentAPI `setAttribute(player, "deathplateau:dicegameclose",
    /// callback)`: the function object stored (a later call replaces it).
    fn harold_set_dice_close(&mut self, player: &NodeHandle, callback: Resume<Self>) -> Result<()>
    where
        Self: Sized;
    /// ContentAPI `openInterface(player, 99)` (its onOpen,
    /// DiceGameInterfaceListener's, runs within).
    fn harold_open_dice(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.name` (unrecorded: the username).
    fn harold_player_name(&mut self, player: &NodeHandle) -> Result<String>;
}

/// The body of a task Harold's talk keeps (`runTask(npc!!, delay) { ... }`):
/// the dialogue it was made in and what it does.
pub enum Task<H: d::Host> {
    /// The plugin's stage 5: `npc(FRIENDLY, "*burp*")`, then END_DIALOGUE.
    Burp(Plugin<H>),
    /// After an ale: `npcl(FRIENDLY, "Arrh. That hit the spot!")`, then
    /// END_DIALOGUE.
    HitTheSpot(File<H>),
    /// The Blurberry Special's first: `npc.sendChat("Wow!")`, then the next
    /// task in 4.
    Wow(File<H>),
    /// Its second: graphics 80 (height 96) where Harold stands, then the next
    /// in 6.
    Glow(File<H>),
    /// Its third: `npc(DRUNK, "Now THAT hit the spot!")`, then the next in 6.
    NowThat(File<H>),
    /// Its last: Harold walks again, `end()`, END_DIALOGUE.
    Sober(File<H>),
}
impl<H: d::Host> Clone for Task<H> {
    fn clone(&self) -> Self {
        match self {
            Self::Burp(p) => Self::Burp(p.clone()),
            Self::HitTheSpot(f) => Self::HitTheSpot(f.clone()),
            Self::Wow(f) => Self::Wow(f.clone()),
            Self::Glow(f) => Self::Glow(f.clone()),
            Self::NowThat(f) => Self::NowThat(f.clone()),
            Self::Sober(f) => Self::Sober(f.clone()),
        }
    }
}

/// The dice game's close callback (`advanceStage`), made by the file that
/// opened the game: sober (stage 13: walks again, the next stage) or drunk
/// (stage 14: a stage 1 to 4 on).
pub struct Resume<H: d::Host> {
    pub file: File<H>,
    pub drunk: bool,
}
impl<H: d::Host> Clone for Resume<H> {
    fn clone(&self) -> Self {
        Self {
            file: self.file.clone(),
            drunk: self.drunk,
        }
    }
}

fn npc_of<H: content::Host>(this: &File<H>) -> Result<H::Npc> {
    this.npc().ok_or(d::Error::Null)
}

/// A kept task's body, as the pulse runs it.
pub fn run_task<H: content::Host>(host: &mut H, task: Task<H>) -> Result<()> {
    match task {
        Task::Burp(this) => {
            let l = content::java_plugin::lines(&["*burp*"]);
            this.npc_expr(host, Some(F::Friendly), &l)?;
            this.set_stage(END_DIALOGUE);
        }
        Task::HitTheSpot(this) => {
            f::npcl(host, &this, F::Friendly, "Arrh. That hit the spot!")?;
            f::goto(host, &this, END_DIALOGUE)?;
        }
        Task::Wow(this) => {
            let npc = npc_of(&this)?;
            content::Services::send_chat(host, content::Actor::Npc(&npc), "Wow!")?;
            let npc = npc_of(&this)?;
            host.harold_run_task(&npc, 4, Task::Glow(this))?;
        }
        Task::Glow(this) => {
            let npc = npc_of(&this)?;
            host.harold_graphics_at(&npc, 80, 96)?;
            let npc = npc_of(&this)?;
            host.harold_run_task(&npc, 6, Task::NowThat(this))?;
        }
        Task::NowThat(this) => {
            f::npc(host, &this, F::Drunk, &["Now THAT hit the spot!"])?;
            let npc = npc_of(&this)?;
            host.harold_run_task(&npc, 6, Task::Sober(this))?;
        }
        Task::Sober(this) => {
            let npc = npc_of(&this)?;
            host.harold_set_walks(&npc, true)?;
            this.end(host)?;
            f::goto(host, &this, END_DIALOGUE)?;
        }
    }
    Ok(())
}

/// The dice game's close callback invoked (`advanceStage()`).
pub fn resume<H: content::Host>(host: &mut H, callback: Resume<H>) -> Result<()> {
    let this = callback.file;
    let p = player_of(&this)?;
    let jump = if callback.drunk {
        // stage + (1..4).random(): Random.Default.nextInt(1, 5).
        let stage = this.stage(host)?;
        stage + content::rellekka::chieftan_brundt::Host::ft_kotlin_random(host, 1, 5)?
    } else {
        let npc = npc_of(&this)?;
        host.harold_set_walks(&npc, true)?;
        this.stage(host)? + 1
    };
    content::Services::api_set_attribute(host, &p, JUMP_STAGE, Attr::Int(jump))?;
    let npc = npc_of(&this)?;
    let file = File::new(HaroldDialogueFile);
    api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(())
}
const GIVE_ALE: &str = "You give Harold an Asgarnian Ale.";
const ALE_PLEASE: Line = N(F::Happy, "Now you're talking! An Asgarnian Ale, please!");
const GET_ONE: &str = "I'll go and get you one.";

/// `HaroldDialogue`.
pub struct HaroldDialogue;
impl<H: content::Host> PluginBody<H> for HaroldDialogue {
    fn class_name(&self) -> &str {
        "HaroldDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HAROLD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HaroldDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if matches!(stage_of(host, &p)?, 10..=29) {
            // No return: the plugin's own talk follows.
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(HaroldDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
        }
        let lines = content::java_plugin::lines;
        let inc = |this: &Plugin<H>| this.set_stage(this.stage().wrapping_add(1));
        match this.stage() {
            START_DIALOGUE => {
                this.player_expr(host, Some(F::Friendly), &lines(&["Hello there."]))?;
                inc(this);
            }
            1 => {
                this.npc_expr(host, Some(F::Friendly), &lines(&["Hi."]))?;
                inc(this);
            }
            2 => {
                let l = lines(&["Can I buy you a drink?"]);
                this.player_expr(host, Some(F::Friendly), &l)?;
                inc(this);
            }
            3 => {
                let l = lines(&["Now you're talking! An Asgarnian Ale, please!"]);
                this.npc_expr(host, Some(F::Happy), &l)?;
                inc(this);
            }
            4 => {
                let p = this.player().ok_or(d::Error::Null)?;
                let removed = content::Services::api_remove_item(
                    host,
                    &p,
                    content::ItemArg::Id(ALE),
                    content::ApiContainer::Inventory,
                )?;
                if removed {
                    content::Services::api_send_message(host, &p, GIVE_ALE)?;
                    send_item_dialogue(host, &p, ALE, GIVE_ALE)?;
                    inc(this);
                } else {
                    this.player_expr(host, Some(F::Friendly), &lines(&[GET_ONE]))?;
                    this.set_stage(END_DIALOGUE);
                }
            }
            5 => {
                this.end(host)?;
                let npc = this.npc().ok_or(d::Error::Null)?;
                let anim = content::Anim::new(EATING);
                content::Services::api_animate(host, content::Actor::Npc(&npc), anim, true)?;
                host.harold_run_task(&npc, 3, Task::Burp(this.clone()))?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const COMBINATION_TALK: [Line; 4] = [
    N(
        F::Friendly,
        "I honestly don't know! I've looked everywhere. I've searched the castle and my room!",
    ),
    P(
        F::Asking,
        "Have you tried looking between here and the castle?",
    ),
    N(F::Friendly, "Yeah, I tried that."),
    N(F::Friendly, "I need another beer."),
];
const IOU_GIVEN: &str = "Harold has given you an IOU scribbled on some paper.";

fn plain<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    player: bool,
    x: F,
    m: &str,
) -> Result<()> {
    if player {
        f::player(host, this, x, &[m])
    } else {
        f::npc(host, this, x, &[m])
    }
}

/// `HaroldDialogueFile`.
pub struct HaroldDialogueFile;
impl HaroldDialogueFile {
    fn three_topics<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        x: F,
        gamble: i32,
        drink: i32,
    ) -> Result<()> {
        f::topics(
            host,
            this,
            &[
                topic(x, "Where were you when you last had the combination?", 10),
                topic(F::Friendly, "Would you like to gamble?", gamble),
                topic(F::Friendly, "Can I buy you a drink?", drink),
            ],
        )
    }
    /// Stages 10 to 12.
    fn early<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match (quest, stage) {
            (10 | 11, START_DIALOGUE) => {
                plain(host, this, true, F::Friendly, "Hello there.")?;
                next(host, this)?;
            }
            (12, START_DIALOGUE) => {
                say(host, this, P(F::Friendly, "Hello there."))?;
                next(host, this)?;
            }
            (10 | 12, 1) => {
                say(host, this, N(F::Friendly, "Hi."))?;
                next(host, this)?;
            }
            (11, 1) => {
                say(host, this, N(F::Annoyed, "What?"))?;
                next(host, this)?;
            }
            (10 | 11, 2) => {
                let m = "You're the guard that was on duty last night?";
                say(host, this, P(F::Friendly, m))?;
                next(host, this)?;
            }
            (10, 3) => {
                say(host, this, N(F::Friendly, "Yeah."))?;
                next(host, this)?;
            }
            (10, 4) => {
                let m = "Denulth said that you lost the combination to the equipment room ?";
                say(host, this, P(F::Happy, m))?;
                next(host, this)?;
            }
            (10, 5) => {
                say(host, this, N(F::Friendly, "I don't want to talk about it!"))?;
                set_stage_of(host, p, 11)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (11, 3) => {
                let m = "I said I didn't want to talk about it!";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (12, 2) => {
                say(host, this, P(F::Friendly, "Can I buy you a drink?"))?;
                next(host, this)?;
            }
            (12, 3) => {
                say(host, this, ALE_PLEASE)?;
                next(host, this)?;
            }
            (12, 4) => {
                if held(host, p, ALE, 1)? {
                    content::Services::api_remove_item(
                        host,
                        p,
                        content::ItemArg::Id(ALE),
                        content::ApiContainer::Inventory,
                    )?;
                    set_stage_of(host, p, 12)?;
                    content::Services::api_send_message(host, p, GIVE_ALE)?;
                    content::Services::api_set_attribute(host, p, HAROLD_MONEY, Attr::Int(200))?;
                    send_item_dialogue(host, p, ALE, GIVE_ALE)?;
                    next(host, this)?;
                } else {
                    say(host, this, P(F::Friendly, GET_ONE))?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            (12, 5) => ale_drunk(host, this, Some(p))?,
            _ => {}
        }
        Ok(())
    }
    /// Stages 13 and 14, up to the wager.
    fn drinks<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match (quest, stage) {
            (_, START_DIALOGUE) => {
                plain(host, this, true, F::Friendly, "Hello there.")?;
                next(host, this)?;
            }
            (13, 1) => {
                plain(host, this, false, F::Friendly, "Hi.")?;
                next(host, this)?;
            }
            (14, 1) => {
                plain(host, this, false, F::Drunk, "'Ello matey!'")?;
                next(host, this)?;
            }
            (13, 2) => self.three_topics(host, this, F::Asking, 30, 20)?,
            (14, 2) => self.three_topics(host, this, F::Thinking, 20, 15)?,
            (13, 10..=13) => {
                say(host, this, COMBINATION_TALK[(stage - 10) as usize])?;
                if stage == 13 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            (13, 20) => {
                let m = "Sounds good! I normally drink Asgarnian Ale but you know what?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 21) => {
                say(host, this, P(F::Asking, "What?"))?;
                next(host, this)?;
            }
            (13, 22) => {
                let m = "I really fancy one of those Blurberry Specials. I never get over to the Gnome Stronghold so I haven't had one for ages!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 23) => {
                let removed = remove_id(host, p, BLURBERRY_SPECIAL)?
                    || remove_id(host, p, PREMADE_BLURBERRY)?;
                if removed {
                    let m = "You give Harold a Blurberry Special.";
                    content::Services::api_send_message(host, p, m)?;
                    send_item_dialogue(host, p, BLURBERRY_SPECIAL, m)?;
                    next(host, this)?;
                } else {
                    plain(host, this, true, F::Friendly, GET_ONE)?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            (13, 24) => {
                this.end(host)?;
                set_stage_of(host, p, 14)?;
                let npc = npc_of(this)?;
                host.harold_set_walks(&npc, false)?;
                let anim = content::Anim::new(EATING);
                content::Services::api_animate(host, content::Actor::Npc(&npc), anim, false)?;
                host.harold_run_task(&npc, 4, Task::Wow(this.clone()))?;
            }
            (13, 30) => {
                let m = "Good. Good. I have some dice. How much do you want to offer?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 31) | (14, 23) => wager(host, this, p, quest == 14)?,
            (13, 32) => {
                let m = "Don't forget that once I start my roll you can't back out of the bet! If you do you lose your stake!";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (13, 33) | (14, 24) => dice(host, this, p, quest == 14)?,
            (13, 34) => {
                let wager = int_attribute(host, p, WAGER, 0)?;
                let harold = int_attribute(host, p, HAROLD_MONEY, 0)?;
                if bool_attribute(host, p, WIN_STATE, false)? {
                    if wager > harold {
                        let m = "Oh dear, I seem to have run out of money!";
                        say(host, this, N(F::Friendly, m))?;
                        next(host, this)?;
                    } else {
                        winnings(host, this, p, wager, harold)?;
                    }
                } else {
                    let money = Attr::Int(harold.wrapping_add(wager));
                    content::Services::api_set_attribute(host, p, HAROLD_MONEY, money)?;
                    send_item_dialogue(host, p, COINS, "You give Harold his winnings.")?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            (13, 35) => {
                say(host, this, N(F::Friendly, "Here's what I have."))?;
                next(host, this)?;
            }
            (13, 36) | (14, 33) => some_winnings(host, this, p)?,
            (13, 37) => {
                say(
                    host,
                    this,
                    N(F::Friendly, "I'll write you out an IOU for the rest."),
                )?;
                next(host, this)?;
            }
            (13, 38) | (14, 35) => {
                give(host, p, IOU, 1)?;
                set_stage_of(host, p, 15)?;
                content::Services::api_send_message(host, p, IOU_GIVEN)?;
                send_item_dialogue(host, p, IOU, IOU_GIVEN)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (14, 25..=28) => {
                let m = [
                    "Shixteen! How am I shupposhed to beat that!",
                    "I didn't know you could ushe four dishe. Oh well.",
                    "*hic*",
                    "I sheemed to have rolled a one.",
                ][(stage - 25) as usize];
                plain(host, this, false, F::Drunk, m)?;
                f::goto(host, this, 30)?;
            }
            (14, 30) => {
                let m = "Harold is so drunk he can hardly see, let alone count!";
                f::send_dialogue(host, p, m)?;
                next(host, this)?;
                let npc = npc_of(this)?;
                host.harold_set_walks(&npc, true)?;
                content::Services::api_send_message(host, p, m)?;
            }
            (14, 31) => {
                let wager = int_attribute(host, p, WAGER, 0)?;
                let harold = int_attribute(host, p, HAROLD_MONEY, 0)?;
                // Always a win.
                if wager > harold {
                    say(host, this, N(F::Drunk, " Um...not enough money."))?;
                    next(host, this)?;
                } else {
                    winnings(host, this, p, wager, harold)?;
                }
            }
            (14, 32) => {
                say(host, this, N(F::Drunk, "Heresh shome of it."))?;
                next(host, this)?;
            }
            (14, 34) => {
                say(host, this, N(F::Drunk, "I owe you the resht!"))?;
                next(host, this)?;
            }
            (14, 10) => {
                plain(host, this, false, F::Drunk, "Hmm...!")?;
                next(host, this)?;
            }
            (14, 11) => {
                plain(host, this, false, F::Drunk, "Er...!")?;
                next(host, this)?;
            }
            (14, 12) => {
                plain(host, this, false, F::Drunk, "What wash the queshtion?")?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (14, 15) => {
                say(host, this, N(F::Drunk, "I fink I've had enough!"))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (14, 20..=22) => {
                let m = ["Shure!", "Place your betsh pleashe!", "*giggle*!"][(stage - 20) as usize];
                plain(host, this, false, F::Drunk, m)?;
                next(host, this)?;
            }
            _ => {}
        }
        Ok(())
    }
    /// Stages 15 to 29: the IOU (or the combination) written again.
    fn later<H: content::Host>(
        &self,
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        quest: i32,
        stage: i32,
    ) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                say(host, this, N(F::Friendly, "Hi."))?;
                let paper = if quest == 15 {
                    held(host, p, IOU, 1)?
                } else {
                    held(host, p, COMBINATION, 1)? || held(host, p, IOU, 1)?
                };
                if paper {
                    f::goto(host, this, 5)?;
                } else {
                    next(host, this)?;
                }
            }
            1 => {
                say(host, this, P(F::Friendly, "I've lost the IOU you gave me."))?;
                next(host, this)?;
            }
            2 => {
                say(host, this, N(F::Friendly, "I'll write you another."))?;
                next(host, this)?;
            }
            3 => {
                if quest == 15 {
                    give(host, p, IOU, 1)?;
                    send_item_dialogue(host, p, IOU, IOU_GIVEN)?;
                } else {
                    give(host, p, COMBINATION, 1)?;
                    let m = "Harold has given you the IOU, which you know is the combination.";
                    send_item_dialogue(host, p, COMBINATION, m)?;
                }
                f::goto(host, this, END_DIALOGUE)?;
            }
            5 => {
                plain(host, this, false, F::Friendly, "Hi.")?;
                next(host, this)?;
            }
            6 => self.three_topics(host, this, F::Asking, 30, 20)?,
            10..=13 => {
                say(host, this, COMBINATION_TALK[(stage - 10) as usize])?;
                if stage == 13 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            20 => {
                say(host, this, N(F::Friendly, "I've run out of money!"))?;
                next(host, this)?;
            }
            21 => {
                say(host, this, N(F::Friendly, "Oh dear. I need beer."))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            30 => {
                say(host, this, ALE_PLEASE)?;
                next(host, this)?;
            }
            31 => {
                if held(host, p, ALE, 1)? {
                    remove_id(host, p, ALE)?;
                    content::Services::api_send_message(host, p, GIVE_ALE)?;
                    send_item_dialogue(host, p, ALE, GIVE_ALE)?;
                    next(host, this)?;
                } else {
                    say(host, this, P(F::Friendly, GET_ONE))?;
                    f::goto(host, this, END_DIALOGUE)?;
                }
            }
            32 => ale_drunk(host, this, None)?,
            _ => {}
        }
        Ok(())
    }
}
/// After an ale (stage 12's line 5, the later stages' 32): `end()`, stage
/// 13 at stage 12, Harold eats and "Arrh. That hit the spot!" 5 ticks on.
fn ale_drunk<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    first: Option<&NodeHandle>,
) -> Result<()> {
    this.end(host)?;
    if let Some(p) = first {
        set_stage_of(host, p, 13)?;
    }
    let npc = npc_of(this)?;
    let anim = content::Anim::new(EATING);
    content::Services::api_animate(host, content::Actor::Npc(&npc), anim, false)?;
    host.harold_run_task(&npc, 5, Task::HitTheSpot(this.clone()))
}

/// The wager asked (stage 13's line 31, drunk at stage 14's 23): the input
/// dialogue, whose callback checks the stake and takes it.
fn wager<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    p: &NodeHandle,
    drunk: bool,
) -> Result<()> {
    let file = this.clone();
    let player = p.clone();
    let callback = crate::world::dialogue_dsl::RunScript::new(move |host: &mut H, value| {
        let crate::world::dialogue_dsl::Response::Int(wager) = value else {
            return Err(d::Error::Cast);
        };
        let (this, p) = (&file, &player);
        if wager <= 0 {
            content::Services::api_send_message(host, p, "You have to offer some money.")?;
            f::goto(host, this, END_DIALOGUE)?;
        } else if wager > 1000 {
            let line = if drunk {
                N(F::Drunk, "Eashy tiger! Max bet ish 1000 coinsh.")
            } else {
                N(
                    F::Friendly,
                    "Woah! Do you think I'm made of money? Max bet is 1000 gold.",
                )
            };
            say(host, this, line)?;
            f::goto(host, this, END_DIALOGUE)?;
        } else if !held(host, p, COINS, 1)?
            || content::Services::api_amount_in_inventory(host, p, COINS)? < wager
        {
            content::Services::api_send_message(host, p, "You do not have that much money!")?;
            f::goto(host, this, END_DIALOGUE)?;
        } else if f::take(host, p, COINS, Some(wager))? {
            d::Host::set_attribute(host, p, WAGER, d::Attribute::Int(wager))?;
            if drunk {
                plain(host, this, false, F::Drunk, "Right...er...here goes...")?;
            } else {
                plain(host, this, false, F::Friendly, "OK. I'll roll first!")?;
            }
            next(host, this)?;
        }
        Ok(())
    });
    let prompt = d::text("Enter amount:");
    api::send_input_dialogue(host, p, true, prompt, callback)
}

/// The dice game opened (stage 13's line 33, stage 14's 24): `end()`,
/// Harold stands, the callback stored, interface 99 with the player's name.
fn dice<H: content::Host>(host: &mut H, this: &File<H>, p: &NodeHandle, drunk: bool) -> Result<()> {
    this.end(host)?;
    let npc = npc_of(this)?;
    host.harold_set_walks(&npc, false)?;
    let callback = Resume {
        file: this.clone(),
        drunk,
    };
    host.harold_set_dice_close(p, callback)?;
    host.harold_open_dice(p)?;
    // setInterfaceText(player, player.name, 99, 6).
    let name = host.harold_player_name(p)?;
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_string(host, dispatch, Some(d::text(&name)), DICE, 6)?;
    Ok(())
}

/// The winnings paid in full: double the stake, Harold's money less it.
fn winnings<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    p: &NodeHandle,
    wager: i32,
    harold: i32,
) -> Result<()> {
    give(host, p, COINS, wager.wrapping_mul(2))?;
    let m = "Harold has given you your winnings!";
    content::Services::api_send_message(host, p, m)?;
    let money = Attr::Int(harold.wrapping_sub(wager));
    content::Services::api_set_attribute(host, p, HAROLD_MONEY, money)?;
    send_item_dialogue(host, p, COINS, m)?;
    f::goto(host, this, END_DIALOGUE)
}

/// What Harold has left, paid (stage 13's line 36, stage 14's 33).
fn some_winnings<H: content::Host>(host: &mut H, this: &File<H>, p: &NodeHandle) -> Result<()> {
    let m = "Harold has given you some of your winnings!";
    send_item_dialogue(host, p, COINS, m)?;
    content::Services::api_send_message(host, p, m)?;
    let harold = int_attribute(host, p, HAROLD_MONEY, 200)?;
    content::Services::api_set_attribute(host, p, HAROLD_MONEY, Attr::Int(0))?;
    give(host, p, COINS, harold)?;
    next(host, this)
}

fn bool_attribute<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: bool,
) -> Result<bool> {
    match content::Services::api_get_attribute(host, p, key, Some(Attr::Bool(default)))? {
        Some(Attr::Bool(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}

/// ContentAPI `removeItem(player, id)`.
fn remove_id<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_remove_item(
        host,
        p,
        content::ItemArg::Id(id),
        content::ApiContainer::Inventory,
    )
}
fn int_attribute<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match content::Services::api_get_attribute(host, p, key, Some(Attr::Int(default)))? {
        Some(Attr::Int(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}
impl<H: content::Host> FileBody<H> for HaroldDialogueFile {
    fn class_name(&self) -> &str {
        "HaroldDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        if int_attribute(host, &p, JUMP_STAGE, 0)? != 0 {
            let jump = int_attribute(host, &p, JUMP_STAGE, 0)?;
            this.set_stage(host, jump)?;
            content::Services::api_set_attribute(host, &p, JUMP_STAGE, Attr::Int(0))?;
        }
        // `println(getAttribute(player!!, ATTRIBUTE_HAROLD_MONEY, -1))`.
        int_attribute(host, &p, HAROLD_MONEY, -1)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 10..=29) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match quest {
            10..=12 => self.early(host, this, &p, quest, stage),
            13 | 14 => self.drinks(host, this, &p, quest, stage),
            _ => self.later(host, this, &p, quest, stage),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
