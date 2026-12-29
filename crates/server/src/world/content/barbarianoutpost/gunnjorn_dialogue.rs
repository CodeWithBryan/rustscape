//! GunnjornDialogue and GunnjornDialogueFile
//! (`content/region/fremennik/barbarianoutpost/dialogue/GunnjornDialogue.kt`): Gunnjorn (607), who runs the
//! Barbarian Outpost's agility course. Talk-to opens a DialogueLabeller conversation: once Horror from the Deep has
//! started and no lighthouse key is held, a fourth option asks for Larrissa's key (given with varbit 38 when a
//! slot is free); the agility course, the advanced wall and the (unported, always 0) lap rewards otherwise.
//!
//! Checked against fixtures/gunnjorn-dialogue (oracle/gunnjorn-dialogue, over the quest kit's overlay with
//! HorrorFromTheDeep registered); docs/gunnjorn-dialogue.md has the scope.
use crate::world::{
    content::{
        self, ApiContainer,
        lighthouse::horror_from_the_deep::HFTD_LIGHTHOUSE_KEY,
        lighthouse::larrissa_dialogue::stage,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{FacialExpression as F, NodeHandle, Result},
    dialogue_dsl::{
        self, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.fremennik.barbarianoutpost.dialogue.GunnjornDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "gunnjorn-dialogue",
    live: true,
};

/// `NPCs.GUNNJORN_607`.
pub const GUNNJORN: i32 = 607;
/// `Items.LIGHTHOUSE_KEY_3848`.
pub const LIGHTHOUSE_KEY: i32 = 3848;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on_ids(
        host,
        CLASS,
        &[GUNNJORN],
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, GunnjornDialogueFile(), node.asNpc())`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(GunnjornDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `DialogueOption(goto, option, skipPlayer = true)`.
fn skip<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).skip_player(true))
}

/// `GunnjornDialogueFile`.
pub struct GunnjornDialogueFile;

impl<H: content::Host> Conversation<H> for GunnjornDialogueFile {
    fn class_name(&self) -> &str {
        "GunnjornDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        let npc = |host: &mut H, x: ChatAnim, l: &[&str]| c.npc_lines(host, x, &texts(l), false);
        let player =
            |host: &mut H, x: ChatAnim, l: &[&str]| c.player_lines(host, x, &texts(l), false);
        c.exec(host, |host, p, _| {
            if stage(host, p)? >= 1 && !host.api_in_inventory(p, LIGHTHOUSE_KEY, 1)? {
                c.load_label(p, "options_horror");
            } else {
                c.load_label(p, "options_standard");
            }
            Ok(())
        })?;

        c.label(&["options_horror"]);
        let options = [
            skip("horror_branch", "Talk about Horror from the Deep."),
            skip("agility_branch", "Talk about the Agility course."),
            skip("wall_branch", "Talk about the wall after the log balance."),
            skip("exit_bye", "Nothing."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["options_standard"]);
        let options = [
            skip("agility_branch", "Talk about the Agility course."),
            skip("wall_branch", "Talk about the wall after the log balance."),
            skip("rewards_branch", "Can I talk about rewards?"),
            skip("exit_bye", "Nothing."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        // Horror from the Deep
        c.label(&["horror_branch"]);
        player(host, F::HalfAsking, &["Hi, are you called Gunnjorn?"])?;
        npc(
            host,
            F::Friendly,
            &[
                "Why, indeed I am. I own this agility course, it can be",
                "very dangerous!",
            ],
        )?;
        player(
            host,
            F::Friendly,
            &[
                "Yeah, that's great. Anyway, I understand you have a",
                "cousin named Larrissa who gave you a key...?",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "Yes, she did! How do you know of this? She said she",
                "probably wouldn't need it, but gave it to me for safe",
                "keeping just in case.",
            ],
        )?;
        player(
            host,
            F::Friendly,
            &[
                "Well, something has happened at the lighthouse, and she",
                "has been locked out. I need you to give me her key.",
            ],
        )?;
        c.exec(host, |host, p, _| {
            if host.api_free_slots(p)? == 0 {
                c.load_label(p, "horror_no_space");
            } else {
                c.load_label(p, "horror_give_key");
            }
            Ok(())
        })?;

        c.label(&["horror_no_space"]);
        npc(
            host,
            F::HalfGuilty,
            &[
                "Well, I would give you the key, but apparently you",
                "don't have any room.",
            ],
        )?;
        c.goto("end");

        c.label(&["horror_give_key"]);
        c.npc(host, &texts(&["Sure. Here you go."]))?;
        c.exec(host, |host, p, _| {
            host.api_add_item(p, LIGHTHOUSE_KEY, 1, ApiContainer::Inventory)?;
            host.set_varbit(p, HFTD_LIGHTHOUSE_KEY, 1, true)
        })?;
        c.goto("end");

        // Agility Course
        c.label(&["agility_branch"]);
        player(host, F::Friendly, &["Hey there. What is this place?"])?;
        npc(
            host,
            F::Friendly,
            &[
                "Haha welcome to my obstacle course. Have fun, but",
                "remember this isn't a child's playground. People have",
                "died here.",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "This course starts at the ropeswings to the east. When you've done the swing, head across the slippery log to the building. When you've traversed the obstacles inside, you'll come out on the other side.",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "From there, head across the low walls to finish. If you've done all the obstacles as I've described, and in order, you'll get a lap bonus.",
            ],
        )?;
        c.goto("end");

        c.label(&["wall_branch"]);
        player(
            host,
            F::Friendly,
            &["What's wrong with the wall after the log balance?"],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "The wall after the log balance? Nothing, really. I just put some tough material on it, giving some people something to grip hold of.",
            ],
        )?;
        player(host, F::Friendly, &["Why would you do that?"])?;
        npc(
            host,
            F::Friendly,
            &[
                "So people like you can have a tougher route round this course. Me and a mate get together and set up a new challenge that only the truly agile will conquer.",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "The extra stuff starts at that wall; so, if you think you're up to it, I suggest you scramble up there after the log balance.",
            ],
        )?;
        player(
            host,
            F::Friendly,
            &["Sounds interesting. Anything else I should know?"],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "Nothing, really. Just make sure you complete the other obstacles before ya do. If you finish a full lap, you'll get an increased bonus for doing the tougher route.",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "If you manage to do 250 laps of this advanced route without a single mistake, I'll let you have a special item.",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &[
                "I'll keep track of your lap tallies, so you can check how you're getting on with me at any time.",
            ],
        )?;
        player(host, F::Friendly, &["That's all I need for now. Bye."])?;
        c.goto("exit_bye");

        c.label(&["rewards_branch"]);
        player(host, F::Friendly, &["Can I talk about rewards?"])?;
        npc(
            host,
            F::Friendly,
            &[
                "There's no reward for you just yet. Your lap count is only 0. It's 250 successful laps or no reward.",
            ],
        )?;
        c.goto("end");

        c.label(&["exit_bye"]);
        npc(
            host,
            F::Friendly,
            &["Bye for now. Come back if you need any help."],
        )?;
        c.goto("end");

        c.label(&["end"]);
        Ok(())
    }
}
