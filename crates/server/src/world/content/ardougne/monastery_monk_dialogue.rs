//! MonasteryMonkListener (`content/region/kandarin/ardougne/quest/monksfriend/MonasteryMonkNPC.kt`), a listener port
//! (docs/content-porting.md, "The listener kit"): a monastery monk's (281) talk-to opens MonasteryMonkDialogue with
//! `NPC(281)`, one line by Monk's Friend's repository stage (0: "Peace brother.", below 100: "*yawn*", else "Can't
//! wait for the party!").
//!
//! Checked against fixtures/monastery-monk-dialogue (docs/monastery-monk-dialogue.md, docs/monks-friend.md).
use super::monks_friend::{self as mf, MONKS_FRIEND};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        listener::{self as l, Listener, ListenerHost, Node, On},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Result},
};
/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.monksfriend.MonasteryMonkListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "monastery-monk-dialogue",
    live: true,
};

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        MONK,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", handler_1::<H>),
    )?;
    Ok(())
}

/// The `defineListeners$1` lambda:
/// `player.dialogueInterpreter.open(MonasteryMonkDialogue(), NPC(NPCs.MONK_281))`, then true.
fn handler_1<H: ListenerHost>(host: &mut H, player: &NodeHandle, _node: &Node<H>) -> Result<bool> {
    mf::open_file(host, player, MonasteryMonkDialogue, MONK)?;
    Ok(true)
}

/// `NPCs.MONK_281`.
pub const MONK: i32 = 281;

/// `MonasteryMonkDialogue`.
pub struct MonasteryMonkDialogue;

impl<H: content::Host> FileBody<H> for MonasteryMonkDialogue {
    fn class_name(&self) -> &str {
        "MonasteryMonkDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = f::player_of(this)?;
        let quest_stage = quest_value(host, &p, MONKS_FRIEND, QuestCall::RepositoryStage)?;
        let (x, line) = if quest_stage == 0 {
            (F::Neutral, "Peace brother.")
        } else if quest_stage < 100 {
            (F::Friendly, "*yawn*")
        } else {
            (F::Happy, "Can't wait for the party!")
        };
        if this.stage(host)? == 0 {
            f::npcl(host, this, x, line)?;
            f::goto(host, this, END_DIALOGUE)?;
        }
        Ok(())
    }
}
