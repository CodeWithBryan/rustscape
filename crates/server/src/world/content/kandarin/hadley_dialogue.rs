//! HadleyDialogue and HadleyDialogueFile (`content/region/kandarin/quest/waterfall/HadleyDialogue.kt`): Hadley (302),
//! the tourist guide south of the Baxtorian Falls. Talk-to opens a DialogueLabeller conversation: with the Book on
//! Baxtorian held a short line, otherwise his tour and a menu of the elf king, places to visit and the treasure. It
//! reads no quest stage; the book comes from the centre's bookcase (docs/waterfall-quest.md).
//!
//! Checked against fixtures/hadley-dialogue (oracle/hadley-dialogue); docs/hadley-dialogue.md has the scope.
use super::waterfall_quest::BOOK_ON_BAXTORIAN;
use crate::world::{
    content::{
        self,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{Error, NodeHandle, Result, Text, text},
    dialogue_dsl::{
        self, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.quest.waterfall.HadleyDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "hadley-dialogue",
    live: true,
};

/// `NPCs.HADLEY_302`.
pub const HADLEY: i32 = 302;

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
        HADLEY,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, HadleyDialogueFile(), node as NPC)`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(HadleyDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `DialogueOption(goto, option, expression = NEUTRAL)`.
fn neutral<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).expression(ChatAnim::Neutral))
}

/// `before + rest + after` as one line.
fn joined(parts: &[&[u16]]) -> Text {
    parts.concat()
}

/// `HadleyDialogueFile`.
pub struct HadleyDialogueFile;

impl<H: content::Host> Conversation<H> for HadleyDialogueFile {
    fn class_name(&self) -> &str {
        "HadleyDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        use crate::world::dialogue::FacialExpression::{HalfGuilty, Neutral, NeutralFast, Sad};
        let npc = |c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]| {
            c.npc_lines(host, x, &texts(l), false)
        };
        let player = |c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]| {
            c.player_lines(host, x, &texts(l), false)
        };
        // `val gender = if (player!!.isMale) "Sir" else "Lady"`.
        let p = c.file().player().ok_or(Error::Null)?;
        let gender = if crate::world::dialogue::Host::is_male(host, &p)? {
            "Sir"
        } else {
            "Lady"
        };

        player(c, host, Neutral, &["Hello there."])?;
        c.exec(host, |host, p, _| {
            let label = if content::Services::api_in_inventory(host, p, BOOK_ON_BAXTORIAN, 1)? {
                "book"
            } else {
                "no_book"
            };
            c.load_label(p, label);
            Ok(())
        })?;

        c.label(&["book"]);
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "I hope you're enjoying your stay, there should be lots",
                "of useful information in that book: places to go, people to",
                "see.",
            ],
        )?;

        c.label(&["no_book"]);
        let server = content::Services::server_name(host)?;
        let lines = vec![
            text("Are you on holiday? If so you've come to the right"),
            text("place. I'm Hadley the tourist guide, anything you need"),
            text("to know just ask me we have some of the most unspoilt"),
            joined(&[&text("wildlife and scenery in "), &server, &text(".")]),
        ];
        c.npc_lines(host, NeutralFast, &lines, false)?;
        npc(
            c,
            host,
            Neutral,
            &[
                "People come from miles around to fish in the clear lakes",
                "or to wander the beautiful hillsides",
            ],
        )?;
        player(c, host, Neutral, &["It is quite pretty."])?;
        let lines = vec![
            text(&format!(
                "Surely pretty is an understatement kind {gender}."
            )),
            text("Beautiful, amazing or possibly life-changing would be"),
            text("more suitable wording. Have you seen the Baxtorian"),
            text("waterfall? Named after the elf king who was buried"),
        ];
        c.npc_lines(host, NeutralFast, &lines, false)?;
        npc(c, host, Neutral, &["beneath."])?;
        let options = [
            neutral("elf_king", "Can you tell me what happened to the elf king?"),
            neutral("visiting", "Where else is worth visiting around here?"),
            neutral("treasure", "Is there treasure under the waterfall?"),
            neutral("bye", "Thanks then, goodbye."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["elf_king"]);
        npc(
            c,
            host,
            NeutralFast,
            &[
                "There are many myths about Baxtorian. One popular",
                "story is that after defending his kingdom against the",
                "invading dark forces from the west, Baxtorian returned",
                "to find his wife Glarial had been captured by the",
            ],
        )?;
        npc(c, host, Neutral, &["enemy!"])?;
        npc(
            c,
            host,
            NeutralFast,
            &[
                "This destroyed Baxtorian, after years of searching he",
                "became a recluse. In the secret home he had made for",
                "Glarial under the waterfall, he never came out and it is",
                "told that only Glarial could enter.",
            ],
        )?;
        player(c, host, Neutral, &["What happened to him?"])?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Oh, I don't know. I believe we have some pages on him",
                "upstairs in our archives. If you wish to look at them",
                "please be careful, they're all pretty delicate.",
            ],
        )?;
        let options = [
            neutral("visiting", "Where else is worth visiting around here?"),
            neutral("treasure", "Is there treasure under the waterfall?"),
            neutral("bye", "Thanks then, goodbye."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["visiting"]);
        npc(
            c,
            host,
            Neutral,
            &[
                "There is a lovely spot for a picnic on the hill to the",
                "north east, there lies a monument to the deceased elven",
                "queen Glarial. It really is quite pretty.",
            ],
        )?;
        player(c, host, Neutral, &["Who was queen Glarial?"])?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Baxtorian's wife, the only person who could also enter",
                "the waterfall. She was queen when this land was",
                "inhabited by elven kind. Glarial was kidnapped while",
            ],
        )?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Baxtorian was away, but they eventually recovered her",
                "body and brought her home to rest.",
            ],
        )?;
        player(c, host, Sad, &["That's sad."])?;
        npc(
            c,
            host,
            Neutral,
            &[
                "True, I believe there's some information about her",
                "upstairs, if you look at them please be careful.",
            ],
        )?;
        let options = [
            neutral("elf_king", "Can you tell me what happened to the elf king?"),
            neutral("treasure", "Is there treasure under the waterfall?"),
            neutral("bye", "Thanks then, goodbye."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["treasure"]);
        npc(
            c,
            host,
            Neutral,
            &[
                "Ha ha... another treasure hunter. Well if there is no",
                "one's been able to get to it. They've been searching that",
                "river for decades, all to no avail.",
            ],
        )?;
        let options = [
            neutral("elf_king", "Can you tell me what happened to the elf king?"),
            neutral("visiting", "Where else is worth visiting around here?"),
            neutral("bye", "Thanks then, goodbye."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["bye"]);
        npc(c, host, Neutral, &["Enjoy your visit."])?;
        Ok(())
    }
}
