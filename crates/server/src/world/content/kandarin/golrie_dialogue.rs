//! GolrieDialogue and GolrieDialogueFile (`content/region/kandarin/quest/waterfall/GolrieDialogue.kt`): Golrie (306),
//! locked in his room in the cave under the Tree Gnome Village, with Glarial's pebble among his grandad's junk.
//! Talk-to opens the file at "init"; WaterfallListeners' locked gate opens it at "door_on_quest" or
//! "door_no_business_here", and the file's own scripts open it again at "got_pebble" and "thanks". The first
//! `afterClose` queues the junk search, the second gives the pebble, takes the key and queues the thanks.
//!
//! Checked against fixtures/golrie-dialogue (oracle/golrie-dialogue, over the quest kit's overlay with WaterfallQuest
//! registered); the queued scripts' bodies (recorded there, never run) are the live binding's
//! (world/live/waterfall_quest.rs). docs/golrie-dialogue.md has the scope.
use super::waterfall_quest::{A_KEY, GLARIALS_PEBBLE};
use crate::world::{
    content::{
        self,
        everyday::{ApiContainer, ItemArg},
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{NodeHandle, Result},
    dialogue_dsl::{
        ChatAnim, Dialogue,
        labeller::{self, Conversation, Dsl},
        texts,
    },
};

/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.quest.waterfall.GolrieDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "golrie-dialogue",
    live: true,
};

/// `NPCs.GOLRIE_306`.
pub const GOLRIE: i32 = 306;

/// The two scripts the file's `afterClose` callbacks queue (`QueueStrength.NORMAL`, not persisted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GolrieScript {
    /// `queueScript(player, 0, NORMAL)`: the search of the junk (lock 4, "You look amongst the junk on the floor",
    /// the pebble found or "You find nothing of interest.", then the file at "got_pebble").
    Search,
    /// `queueScript(player, 2, NORMAL)`: the file at "thanks".
    Thanks,
}

impl GolrieScript {
    /// The script's delay.
    pub fn delay(self) -> i32 {
        match self {
            Self::Search => 0,
            Self::Thanks => 2,
        }
    }
}

/// The calls only this class makes.
pub trait Host: content::Services {
    /// ContentAPI `queueScript(player, delay, QueueStrength.NORMAL) { ... }` with one of the file's two scripts.
    fn golrie_queue_script(&mut self, player: &NodeHandle, script: GolrieScript) -> Result<()>;
}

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
        GOLRIE,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, GolrieDialogueFile(null), node as NPC)`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let npc = node.as_npc()?.clone();
    open(host, player, None, &npc)?;
    Ok(true)
}

/// `DialogueLabeller.open(player, GolrieDialogueFile(start), npc)`.
pub fn open<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    start: Option<String>,
    npc: &H::Npc,
) -> Result<()> {
    let file = labeller::file(GolrieDialogueFile { start });
    labeller::open(host, player, &Dialogue::File(file), npc)
}

/// `GolrieDialogueFile(startLabel)`.
pub struct GolrieDialogueFile {
    pub start: Option<String>,
}

impl<H: content::Host> Conversation<H> for GolrieDialogueFile {
    fn class_name(&self) -> &str {
        "GolrieDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        use crate::world::dialogue::FacialExpression::{
            Neutral, OldCalmTalk1, OldCalmTalk2, OldHappy,
        };
        let npc = |c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]| {
            c.npc_lines(host, x, &texts(l), false)
        };
        let player = |c: &Dsl<'_, H>, host: &mut H, l: &[&str]| {
            c.player_lines(host, Neutral, &texts(l), false)
        };
        let start = self.start.clone().unwrap_or_else(|| "init".to_string());
        c.exec(host, move |_, p, _| {
            c.load_label(p, &start);
            Ok(())
        })?;

        c.label(&["init"]);
        player(c, host, &["Hello, is your name Golrie?"])?;
        npc(
            c,
            host,
            OldCalmTalk2,
            &[
                "That's me. I've been stuck in here for weeks, those",
                "goblins are trying to steal my family's heirlooms. My",
                "grandad gave me all sorts of old junk.",
            ],
        )?;
        player(c, host, &["Do you mind if I have a look?"])?;
        c.after_close(host, |host, p| {
            <H as Host>::golrie_queue_script(host, p, GolrieScript::Search)
        })?;
        npc(c, host, OldHappy, &["No, of course not."])?;

        c.label(&["got_pebble"]);
        player(c, host, &["Could I take this old pebble?"])?;
        c.after_close(host, |host, p| {
            content::Services::api_add_item_or_drop(host, p, GLARIALS_PEBBLE, 1)?;
            if content::Services::api_remove_item(
                host,
                p,
                ItemArg::Id(A_KEY),
                ApiContainer::Inventory,
            )? {
                content::Services::api_send_message(host, p, "You give Golrie the key.")?;
                <H as Host>::golrie_queue_script(host, p, GolrieScript::Thanks)?;
            }
            Ok(())
        })?;
        npc(
            c,
            host,
            OldCalmTalk1,
            &[
                "Oh that, yes have it, it's just some old elven junk I",
                "believe.",
            ],
        )?;

        c.label(&["thanks"]);
        npc(
            c,
            host,
            OldCalmTalk1,
            &[
                "Thanks a lot for the key traveller. I think I'll wait in",
                "here until those goblins get bored and leave.",
            ],
        )?;
        player(c, host, &["OK... Take care Golrie."])?;

        c.label(&["door_no_business_here"]);
        npc(
            c,
            host,
            OldCalmTalk1,
            &[
                "What are you doing down here?",
                "Leave before you get yourself into trouble.",
            ],
        )?;

        c.label(&["door_on_quest"]);
        player(c, host, &["Hello, are you ok?"])?;
        npc(
            c,
            host,
            OldCalmTalk1,
            &[
                "It's just those blasted hobgoblins. I locked myself in here for protection. But I've left the key somewhere and now I'm stuck.",
            ],
        )?;
        c.exec(host, |host, p, _| {
            let label = if content::Services::api_in_inventory(host, p, A_KEY, 1)? {
                "door_yes_key"
            } else {
                "door_no_key"
            };
            c.load_label(p, label);
            Ok(())
        })?;

        c.label(&["door_no_key"]);
        player(c, host, &["OK... I'll have a look for a key."])?;

        c.label(&["door_yes_key"]);
        player(c, host, &["I found a key."])?;
        npc(
            c,
            host,
            OldCalmTalk2,
            &["Well don't wait all day, give it a try!"],
        )?;
        player(c, host, &["OK..."])?;
        Ok(())
    }
}
