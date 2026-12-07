//! `ToolLeprechaunDialogue` (content/global/skill/farming/ToolLeprechaunDialogue.kt).
//! The tool leprechaun (3021) at every allotment: the tool store
//! (`openInterface(player, 125)`), what it stores and where, and the trip to
//! Winkin's Farm (`Vinesweeper.VinesweeperTeleport.teleport`). The same
//! file's Goth leprechaun (8000) says the same lines with other expressions
//! ([`Kind::Goth`], registered by `tool_leprechaun_goth_dialogue`).
//!
//! Checked against fixtures/tool-leprechaun-dialogue
//! (oracle/tool-leprechaun-dialogue); docs/farming.md has the scope. Its one
//! call outside the dialogue library and the shared services is [`Host`]'s.
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        Target, Topic, TopicData, text,
    },
};

/// `NPCs.TOOL_LEPRECHAUN_3021`.
pub const TOOL_LEPRECHAUN: i32 = 3021;
/// `NPCs.GOTH_LEPRECHAUN_8000`.
pub const GOTH_LEPRECHAUN: i32 = 8000;
/// `Components.FARMING_TOOLS_125`.
pub const FARMING_TOOLS: i32 = 125;

/// The call ToolLeprechaunDialogue.kt makes outside the dialogue library.
pub trait Host: content::Services {
    /// `Vinesweeper.VinesweeperTeleport.teleport(npc, player)`.
    fn vinesweeper_teleport(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.farming.ToolLeprechaunDialogue",
    topic: "tool-leprechaun-dialogue",
    live: true,
};

/// `ToolLeprechaunDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(Leprechaun(Kind::Tool))
}

/// The two classes of the file that say the same lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `ToolLeprechaunDialogue` (3021): OLD_HAPPY, and OLD_NORMAL at the end.
    Tool,
    /// `ToolLeprechaunGothDialogue` (8000): HAPPY, and NEUTRAL at the end.
    Goth,
}
impl Kind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Tool => "ToolLeprechaunDialogue",
            Self::Goth => "ToolLeprechaunGothDialogue",
        }
    }
    fn id(self) -> i32 {
        match self {
            Self::Tool => TOOL_LEPRECHAUN,
            Self::Goth => GOTH_LEPRECHAUN,
        }
    }
    fn happy(self) -> F {
        match self {
            Self::Tool => F::OldHappy,
            Self::Goth => F::Happy,
        }
    }
    fn normal(self) -> F {
        match self {
            Self::Tool => F::OldNormal,
            Self::Goth => F::Neutral,
        }
    }
}

/// `Topic(expr, text, stage, skipPlayer)`; the forms without an expression
/// use ASKING.
pub fn topic<H: d::Host>(expr: F, message: &str, stage: i32, skip_player: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: None,
    })
}

/// `npcl(expression, message)`.
pub fn npcl<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: F,
    message: &str,
) -> Result<()> {
    this.npcl(host, Some(expression), Some(&text(message)))?;
    Ok(())
}

/// `playerl(expression, message)`.
pub fn playerl<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: F,
    message: &str,
) -> Result<()> {
    this.playerl(host, Some(expression), Some(&text(message)))?;
    Ok(())
}

/// `npc(expression, lines...)`.
pub fn npc<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    expression: F,
    lines: &[&str],
) -> Result<()> {
    this.npc_expr(host, Some(expression), &content::java_plugin::lines(lines))?;
    Ok(())
}

/// `stage++`.
pub fn increment<H: d::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}

/// `end()` then `openInterface(player, FARMING_TOOLS_125)`.
pub fn open_store<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    this.end(host)?;
    let player = this.player().ok_or(d::Error::Null)?;
    host.api_open_interface(&player, FARMING_TOOLS)
}

/// `ToolLeprechaunDialogue` and `ToolLeprechaunGothDialogue`.
pub struct Leprechaun(pub Kind);
impl<H: content::Host> PluginBody<H> for Leprechaun {
    fn class_name(&self) -> &str {
        self.0.class_name()
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![self.0.id()])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, Leprechaun(self.0)).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let (happy, a, n) = (self.0.happy(), F::Asking, F::Neutral);
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    happy,
                    &[
                        "Ah, 'tis a foine day to be sure! Can I help ye with tool",
                        "storage, or a trip to Winkin's Farm, or what?",
                    ],
                )?;
                increment(this);
            }
            1 => {
                let topics = [
                    topic(n, "Yes, please.", 10, false),
                    topic(a, "What tools can you store?", 2, true),
                    topic(n, "No thanks, I'll keep hold of my stuff.", 20, false),
                    topic(a, "Can you take me to Winkin's Farm?", 30, false),
                ];
                this.show_topics(host, &topics)?;
            }
            2 => {
                playerl(host, this, F::Thinking, "What can you store?")?;
                increment(this);
            }
            3 => {
                npcl(
                    host,
                    this,
                    happy,
                    "We'll hold onto yer rake, yer seed dibber, yer spade, yer secateurs, yer waterin' can and yer trowel - but mind it's not one of them fancy trowels only archaeologists use!",
                )?;
                increment(this);
            }
            4 => {
                npcl(
                    host,
                    this,
                    happy,
                    "We'll take a few buckets off yer hands too, and even yer compost and supercompost! There's room in our shed for plenty of compost, so bring it on.",
                )?;
                increment(this);
            }
            5 => {
                npcl(
                    host,
                    this,
                    happy,
                    "Also if ye hands us yer farming produce, we might be able to change it into banknotes.",
                )?;
                increment(this);
            }
            6 => {
                npcl(host, this, happy, "So... do ye want to be using the store?")?;
                increment(this);
            }
            7 => {
                let topics = [
                    topic(n, "Yes, please.", 10, false),
                    topic(a, "What do you do with the tools you're storing?", 11, true),
                    topic(n, "No thanks, I'll keep hold of my stuff.", 20, false),
                    topic(a, "Can you take me to Winkin's Farm?", 30, false),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => open_store(host, this)?,
            11 => {
                playerl(
                    host,
                    this,
                    F::Thinking,
                    "What do you do with the tools you're storing? They can't possibly all fit in your pockets!",
                )?;
                increment(this);
            }
            12 => {
                npcl(
                    host,
                    this,
                    happy,
                    "We leprechauns have a shed where we keep 'em. It's a magic shed, so ye can get yer items back from any of us leprechauns whenever ye want. Saves ye havin' to carry loads of stuff around the country!",
                )?;
                increment(this);
            }
            13 => {
                npcl(host, this, happy, "So... do ye want to be using the store?")?;
                this.set_stage(1);
            }
            20 => {
                npcl(
                    host,
                    this,
                    self.0.normal(),
                    "Ye must be dafter than ye look if ye likes luggin' yer tools everywhere ye goes!",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            30 => {
                this.end(host)?;
                let npc = this.npc().ok_or(d::Error::Null)?;
                let player = this.player().ok_or(d::Error::Null)?;
                host.vinesweeper_teleport(&npc, &player)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
