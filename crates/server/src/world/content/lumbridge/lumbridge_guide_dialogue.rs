//! `LumbridgeGuideDialogue` (content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt).
//! Phileas, the Lumbridge Guide (2244): where to find a quest (by the Cook's
//! Assistant and Sheep Shearer stages), what to fight (by combat level),
//! money, security (finishing a Lumbridge diary task), the bank, and for
//! staff and ironmen a second menu: the P-Mod room (ModeratorZone.teleport)
//! and de-ironing (refused for a hardcore ironman). It gives no items.
//!
//! Checked against fixtures/lumbridge-guide-dialogue (oracle/lumbridge-guide-dialogue);
//! docs/lumbridge-tutors.md has the scope and the services. Every
//! call outside the dialogue library is a required [`Host`] service with no
//! default.
use crate::{
    player::ironman::Mode,
    world::{
        content::{self, java_plugin::lines},
        dialogue::{
            self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
            Target, Topic, TopicData, text,
        },
        player_managers::diary_data::TYPES,
    },
};

/// `NPCs.LUMBRIDGE_GUIDE_2244`.
pub const LUMBRIDGE_GUIDE: i32 = 2244;
/// `Quests.SHEEP_SHEARER`, as `questRepository.getStage` names it.
pub const SHEEP_SHEARER: &str = "SHEEP_SHEARER";
/// `Quests.COOKS_ASSISTANT`.
pub const COOKS_ASSISTANT: &str = "COOKS_ASSISTANT";
/// `sendGraphics(342, player.location)` before de-ironing.
pub const DEIRON_GRAPHICS: i32 = 342;

/// `DiaryType.LUMBRIDGE`: its index in the diary types.
pub fn lumbridge_diary() -> usize {
    TYPES
        .iter()
        .position(|t| t.constant == "LUMBRIDGE")
        .expect("DiaryType.LUMBRIDGE")
}

/// The calls LumbridgeGuideDialogue.kt makes outside the dialogue library.
/// `player.location` is the dialogue DSL host's `location`.
pub trait Host: content::Services {
    /// `player.questRepository.getStage(quest)`, the call inside
    /// `isQuestComplete(player, quest)` (which compares it with 100); `quest`
    /// is the Quests constant's name. Its own service rather than the DSL
    /// host's `quest_stage`, which the live dialogue host refuses.
    fn guide_quest_stage(&mut self, player: &NodeHandle, quest: &str) -> Result<i32>;
    /// `player.isStaff`: rights other than a regular player's.
    fn is_staff(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.ironmanManager.isIronman`.
    fn is_ironman(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.ironmanManager.mode` (nullable).
    fn ironman_mode(&mut self, player: &NodeHandle) -> Result<Option<Mode>>;
    /// `player.ironmanManager.mode = mode`.
    fn set_ironman_mode(&mut self, player: &NodeHandle, mode: Option<Mode>) -> Result<()>;
    /// `player.properties.currentCombatLevel`.
    fn current_combat_level(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.achievementDiaryManager.finishTask(player, type, level,
    /// index)`: the manager of the plugin's player, called with that same
    /// player; `diary` indexes the diary types.
    fn finish_diary_task(
        &mut self,
        player: &NodeHandle,
        diary: usize,
        level: i32,
        index: i32,
    ) -> Result<()>;
    /// `ModeratorZone.teleport(player)`.
    fn moderator_teleport(&mut self, player: &NodeHandle) -> Result<()>;
    /// `sendGraphics(id, location)`: `Graphics.send(Graphics(id), location)`.
    fn send_graphics(&mut self, id: i32, location: &Self::Location) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeGuideDialogue",
    topic: "lumbridge-guide-dialogue",
    live: true,
};

/// `LumbridgeGuideDialogue`, the registered prototype (ClassScanner: `LumbridgeGuideDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeGuideDialogue)
}

/// `Topic(expr, text, stage, skipPlayer)`, or an `IfTopic` when `show` holds
/// its showCondition. The forms without an expression use ASKING.
fn topic<H: d::Host>(
    expr: F,
    message: &str,
    stage: i32,
    skip_player: bool,
    show: Option<bool>,
) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: show,
    })
}

/// `npcl(expression, message)`.
fn npcl<H: d::Host>(host: &mut H, this: &Plugin<H>, expression: F, message: &str) -> Result<()> {
    this.npcl(host, Some(expression), Some(&text(message)))?;
    Ok(())
}

/// `isQuestComplete(player, quest)`: `getStage(quest) == 100`.
fn quest_complete<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    quest: &str,
) -> Result<bool> {
    Ok(host.guide_quest_stage(player, quest)? == 100)
}

/// `stage++`.
fn increment<H: d::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}

/// `LumbridgeGuideDialogue`.
pub struct LumbridgeGuideDialogue;
impl<H: content::Host> PluginBody<H> for LumbridgeGuideDialogue {
    fn class_name(&self) -> &str {
        "LumbridgeGuideDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LUMBRIDGE_GUIDE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeGuideDialogue).map(Some)
    }
    /// Every pass reads the staff flag, the ironman flag and both quests'
    /// stages first, whatever the stage.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let player = this.player().ok_or(d::Error::Null)?;
        let staff = host.is_staff(&player)?;
        let ironman = host.is_ironman(&player)?;
        let sheep_shearer_complete = quest_complete(host, &player, SHEEP_SHEARER)?;
        let cooks_assistant_complete = quest_complete(host, &player, COOKS_ASSISTANT)?;
        let a = F::Asking;

        match this.stage() {
            0 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Greetings, adventurer. I am Phileas, the Lumbridge Guide. I am here to give information and directions to new players. Do you require any help?",
                )?;
                increment(this);
            }
            1 => {
                let topics = [
                    topic(a, "Where can I find a quest to go on?", 10, false, None),
                    topic(a, "What monsters should I fight?", 20, false, None),
                    topic(a, "Where can I make money?", 30, false, None),
                    topic(a, "I'd like to know more about security.", 40, false, None),
                    topic(
                        a,
                        "Where can I find a bank?",
                        50,
                        false,
                        Some(!staff && !ironman),
                    ),
                    topic(a, "More Options...", 100, true, Some(staff || ironman)),
                ];
                this.show_topics(host, &topics)?;
            }
            100 => {
                let topics = [
                    topic(a, "Where can I find a bank?", 50, false, None),
                    topic(
                        a,
                        "I would like to access the P-Mod room.",
                        200,
                        false,
                        Some(staff),
                    ),
                    topic(a, "I would like to de-iron.", 300, false, Some(ironman)),
                    topic(a, "Go back...", 1, true, None),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => {
                if !cooks_assistant_complete {
                    npcl(
                        host,
                        this,
                        F::HalfThinking,
                        "You can try talking to the Cook in the Lumbridge Castle. I hear he is always looking for some help.",
                    )?;
                } else if !sheep_shearer_complete {
                    npcl(
                        host,
                        this,
                        F::HalfThinking,
                        "You can try talking to Fred the Farmer north-west of here. I hear he is always looking for some help.",
                    )?;
                } else {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "You are such an accomplished adventurer already; you should be telling me some good quests to go on.",
                    )?;
                }
                this.set_stage(END_DIALOGUE);
            }
            20 => {
                if host.current_combat_level(&player)? >= 30 {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "You're strong enough to work out what monsters to fight for yourself now, but the tutors might help you with any questions you have about the skills; they're just south of the general store.",
                    )?;
                    this.set_stage(END_DIALOGUE);
                } else {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "There are things to kill all over the place! At your level, you might like to try wandering westwards to the Wizards' Tower or north-west to the Barbarian Village.",
                    )?;
                    increment(this);
                }
            }
            21 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Non-player characters usually appear as yellow dots on your mini-map, although there are some that you won't be able to fight, such as myself. Watch out for monsters which are tougher",
                )?;
                increment(this);
            }
            22 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "than you. A monster's combat level is shown next to their 'Attack' option. If that level is coloured green it means the monster is weaker than you. If it is red, it means the monster is tougher than you.",
                )?;
                increment(this);
            }
            23 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Remember, you will do better if you have better armour and weapons and it's always worth carrying a bit of food to heal yourself.",
                )?;
                this.set_stage(1);
            }
            30 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "There are many ways to make money in the game. I would suggest either killing monsters or doing a trade skill such as Smithing or Fishing.",
                )?;
                increment(this);
            }
            31 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Please don't try to get money by begging off other players. It will make you unpopular. Nobody likes a beggar. It is very irritating to have other players asking for your hard-earned cash.",
                )?;
                this.set_stage(1);
            }
            40 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "I can tell you about password security, avoiding item scamming and in-game moderation. I can also tell you about a place called the Stronghold of Security, where you can learn more about account security and have a",
                )?;
                increment(this);
            }
            41 => {
                host.finish_diary_task(&player, lumbridge_diary(), 0, 17)?;
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "bit of an adventure at the same time. In fact, why don't you just head there instead? It's a lot more fun, I promise. You can find it down the hole in the middle of Barbarian Village to the north-west.",
                )?;
                this.set_stage(1);
            }
            50 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "You'll find a bank upstairs in Lumbridge Castle - go right to the top!",
                )?;
                this.set_stage(1);
            }
            200 => {
                npcl(host, this, F::Friendly, "Yes, of course.")?;
                increment(this);
            }
            201 => {
                this.end(host)?;
                // `player.isStaff` is read again here.
                let player = this.player().ok_or(d::Error::Null)?;
                if host.is_staff(&player)? {
                    host.moderator_teleport(&player)?;
                }
            }
            300 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Of course, but first let me give you a word of warning.",
                )?;
                increment(this);
            }
            301 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Should you choose to step away from the path of the ironman now, you will not have the option to return.",
                )?;
                increment(this);
            }
            302 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Now I ask you to make sure, are you sure you want to <b>permanently</b> remove ironman mode?",
                )?;
                increment(this);
            }
            303 => {
                let f = F::Friendly;
                let topics = [
                    topic(f, "Yes, I'm sure.", 310, false, None),
                    topic(f, "No, I've changed my mind.", END_DIALOGUE, false, None),
                ];
                this.show_topics(host, &topics)?;
            }
            310 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Very well, let me just check one thing...",
                )?;
                increment(this);
            }
            311 => {
                if host.ironman_mode(&player)? == Some(Mode::Hardcore) {
                    npcl(
                        host,
                        this,
                        F::Worried,
                        "Oh, dear, it's just as I feared. You're a hardcore ironman! My apologies, but there's nothing I can do to help.",
                    )?;
                    this.set_stage(END_DIALOGUE);
                } else {
                    npcl(
                        host,
                        this,
                        F::Friendly,
                        "Oh, wonderful. It appears everything is in order. Sit still for a moment...",
                    )?;
                    increment(this);
                }
            }
            312 => {
                // `player.location` is passed to a non-null Kotlin parameter.
                let location = host.location(&player)?.ok_or(d::Error::Null)?;
                host.send_graphics(DEIRON_GRAPHICS, &location)?;
                let spell = lines(&[
                    "------------------",
                    "The wise old wizard casts a strange spell.",
                    "------------------",
                ]);
                this.send_dialogue(host, Some(&spell))?;
                increment(this);
            }
            313 => {
                host.set_ironman_mode(&player, Some(Mode::None))?;
                npcl(
                    host,
                    this,
                    F::HalfAsking,
                    "There, I believe it is done. You should no longer be restricted from the wider world.",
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
