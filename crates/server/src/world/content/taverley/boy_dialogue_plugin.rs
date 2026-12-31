//! `BoyDialoguePlugin` (content/region/asgarnia/taverley/quest/witchshouse/BoyDialoguePlugin.java).
//! The boy (895) by the witch's garden north of Taverley: before Witch's House he asks for his ball and starts the
//! quest (`quest.start`, stage 10); during it he asks after the ball, and with the ball held it is handed back and
//! the quest finished; after it he is too busy playing.
//!
//! Checked against fixtures/boy-dialogue-plugin (oracle/boy-dialogue-plugin), which compiles the class under the
//! quest kit's overlay with WitchsHouse registered; docs/witchs-house.md has the scope. The quest calls are Rune
//! Mysteries' shared service (`quest_value`), the debug line the dialogue DSL host's.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::witchs_house::{BALL, WITCHS_HOUSE},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl,
};

/// `getIds()`: the boy.
pub const BOY: i32 = 895;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.taverley.quest.witchshouse.BoyDialoguePlugin",
    topic: "boy-dialogue-plugin",
    live: true,
};

/// `BoyDialoguePlugin`, the registered prototype (ClassScanner: `BoyDialoguePlugin()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BoyDialoguePlugin)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, WITCHS_HOUSE, call)
}
/// `player(expression, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &lines(l))?;
    Ok(())
}
/// `npc(expression, ...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &lines(l))?;
    Ok(())
}
/// `sendDialogue(...)`.
fn message<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `player.getInventory().containsItem(BALL)`.
fn holds_ball<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let ball = host.constant_item(BALL, 1)?;
    content::Services::container_contains_item(host, p, Container::Inventory, &ball)
}

/// `BoyDialoguePlugin`.
pub struct BoyDialoguePlugin;
impl<H: content::Host> PluginBody<H> for BoyDialoguePlugin {
    fn class_name(&self) -> &str {
        "BoyDialoguePlugin"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BOY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BoyDialoguePlugin).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        // `open` never sets the `npc` field: the boy's lines are by id (`getIds()[0]`).
        let p = player_of(this)?;
        // `quest = getQuest(WITCHS_HOUSE)`; `player.debug(quest.isStarted(player) + " " + quest.getStage(player))`.
        quest(host, &p, QuestCall::Get)?;
        let started = quest(host, &p, QuestCall::IsStarted)? != 0;
        let at = quest(host, &p, QuestCall::Stage)?;
        dialogue_dsl::Host::debug(host, &p, d::text(&format!("{started} {at}")))?;
        if quest(host, &p, QuestCall::IsStarted)? == 0 && quest(host, &p, QuestCall::Stage)? < 10 {
            say(host, this, F::Friendly, &["Hello young man."])?;
            this.set_stage(1);
            return Ok(true);
        }
        if quest(host, &p, QuestCall::IsCompleted)? != 0
            || quest(host, &p, QuestCall::Stage)? == 100
        {
            message(
                host,
                this,
                &["The boy is too busy playing with his ball to talk."],
            )?;
            this.finish();
            return Ok(true);
        }
        if !holds_ball(host, &p)? {
            npc(
                host,
                this,
                F::ChildThinking,
                &["Have you gotten my ball back yet?"],
            )?;
        } else {
            say(
                host,
                this,
                F::Neutral,
                &[
                    "Hi, I have got your ball back. It was MUCH harder",
                    "than I thought it would be.",
                ],
            )?;
        }
        this.set_stage(11);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        match this.stage() {
            -1 => this.end(host)?,
            1 => {
                message(host, this, &["The boy sobs."])?;
                this.next();
            }
            2 => {
                this.options(
                    host,
                    &lines(&[
                        "What's the matter?",
                        "Well if you're not going to answer then I'll go.",
                    ]),
                )?;
                this.next();
            }
            3 => match button {
                1 => {
                    say(host, this, F::Thinking, &["What's the matter?"])?;
                    this.set_stage(5);
                }
                2 => {
                    say(
                        host,
                        this,
                        F::Neutral,
                        &["Well if you're not going to answer then I'll go."],
                    )?;
                    this.next();
                }
                _ => {}
            },
            4 => {
                message(host, this, &["The boy sniffs slightly."])?;
                this.finish();
            }
            5 => {
                npc(
                    host,
                    this,
                    F::ChildSad,
                    &[
                        "I've kicked my ball over that hedge, into that garden!",
                        "The old lady who lives there is scary... She's locked the",
                        "ball in her wooden shed! Can you get my ball back for",
                        "me please?",
                    ],
                )?;
                this.next();
            }
            6 => {
                this.options(
                    host,
                    &lines(&["Ok, I'll see what I can do.", "Get it back yourself."]),
                )?;
                this.next();
            }
            7 => match button {
                1 => {
                    say(host, this, F::Neutral, &["Ok, I'll see what I can do."])?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, F::Neutral, &["Get it back yourself."])?;
                    this.next();
                }
                _ => {}
            },
            8 => {
                npc(host, this, F::ChildSad, &["You're a meany."])?;
                this.next();
            }
            9 => {
                message(host, this, &["The boy starts crying again."])?;
                this.finish();
            }
            10 => {
                npc(host, this, F::ChildFriendly, &["Thanks mister!"])?;
                this.finish();
                quest(host, &p, QuestCall::Start)?;
            }
            11 => {
                if !holds_ball(host, &p)? {
                    say(host, this, F::Neutral, &["Not yet."])?;
                    this.next();
                } else {
                    let ball = host.constant_item(BALL, 1)?;
                    if content::Services::container_remove(host, &p, Container::Inventory, &ball)? {
                        message(host, this, &["You give the ball back."])?;
                    }
                    this.set_stage(13);
                }
            }
            12 => {
                npc(
                    host,
                    this,
                    F::ChildAngry,
                    &["Well it's in the shed in that garden."],
                )?;
                this.finish();
            }
            13 => {
                npc(host, this, F::ChildFriendly, &["Thank you so much!"])?;
                this.next();
            }
            14 => {
                quest(host, &p, QuestCall::Finish)?;
                this.finish();
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
