//! JossikLighthouseDialogue and JossikLighthouseDialogueFile
//! (`content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt`): the injured Jossik (1335) in
//! the cavern below the lighthouse. Talk-to opens a DialogueLabeller conversation: refused while the player fights
//! (`inCombat()` or the `dagFight` attribute); at stage 5 his story and the baby Dagannoth's cutscene
//! (`DagannothCutscene`), once the baby is dead the mother's (`DagannothBossCutscene`); after the quest the way out.
//! The mother's death opens the same file (world/live/horror_from_the_deep.rs).
//!
//! Checked against fixtures/jossik-lighthouse-dialogue (oracle/jossik-lighthouse-dialogue, over the quest kit's
//! overlay with HorrorFromTheDeep registered; the cutscenes are recording stand-ins);
//! docs/jossik-lighthouse-dialogue.md has the scope.
use super::horror_from_the_deep::{HFTD_BABY_DEAD, HFTD_COMBAT};
use super::larrissa_dialogue::stage;
use crate::world::{
    content::{
        self, everyday,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{FacialExpression as F, NodeHandle, Result},
    dialogue_dsl::{
        ChatAnim, Dialogue,
        labeller::{self, Conversation, Dsl},
        texts,
    },
};

/// The scanned class name.
pub const CLASS: &str = "content.region.fremennik.lighthouse.quest.horror.JossikLighthouseDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "jossik-lighthouse-dialogue",
    live: true,
};

/// `NPCs.JOSSIK_1335`.
pub const JOSSIK_CAVERN: i32 = 1335;

/// The calls only this class makes.
pub trait Host: content::Services {
    /// `player.inCombat()`.
    fn jossik_in_combat(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `DagannothCutscene(player).start()` (`boss` false) or `DagannothBossCutscene(player).start()` (true).
    fn dagannoth_cutscene(&mut self, player: &NodeHandle, boss: bool) -> Result<()>;
}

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
        &[JOSSIK_CAVERN],
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, JossikLighthouseDialogueFile(), node.asNpc())`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(JossikLighthouseDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `JossikLighthouseDialogueFile`.
pub struct JossikLighthouseDialogueFile;

impl<H: content::Host> Conversation<H> for JossikLighthouseDialogueFile {
    fn class_name(&self) -> &str {
        "JossikLighthouseDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        let npc = |host: &mut H, x: ChatAnim, l: &[&str]| c.npc_lines(host, x, &texts(l), false);
        let player =
            |host: &mut H, x: ChatAnim, l: &[&str]| c.player_lines(host, x, &texts(l), false);
        c.exec(host, |host, p, _| {
            let quest_stage = stage(host, p)?;
            let in_boss_fight = everyday::get_attribute_bool(host, p, HFTD_COMBAT, false)?;
            let baby_killer = everyday::get_attribute_bool(host, p, HFTD_BABY_DEAD, false)?;
            if host.jossik_in_combat(p)? || in_boss_fight {
                host.api_send_message(p, "You are too busy to talk to Jossik.")?;
                c.load_label(p, "end");
            } else {
                let label = match quest_stage {
                    5 if !baby_killer => "s5",
                    5 => "s5_mom",
                    100 => "s100",
                    _ => "end",
                };
                c.load_label(p, label);
            }
            Ok(())
        })?;

        // start of dag fight
        c.label(&["s5"]);
        npc(
            host,
            F::Scared,
            &[
                "*cough*",
                "Please... please help me...",
                "I think my leg is broken, and those creatures will be",
                "back any minute now!",
            ],
        )?;
        player(
            host,
            F::Struggle,
            &[
                "I guess you're Jossik then...",
                "What creatures are you talking about?",
            ],
        )?;
        npc(
            host,
            F::Scared,
            &[
                "I... I do not know.",
                "I have never seen their like before!",
            ],
        )?;
        npc(
            host,
            F::Scared,
            &[
                "I was searching for information about my uncle Silas,",
                "who vanished mysteriously from this lighthouse many",
                "months ago. I found the secret of that strange wall, and",
                "discovered that I could use it as a door, but when I",
            ],
        )?;
        npc(host, F::Scared, &["came down here I was attacked by..."])?;
        npc(
            host,
            F::Scared,
            &[
                "Well, I do not know what they are, but they are very",
                "strong! They hurt me badly enough to trap me here,",
                "and I have been fearing for my life ever since!",
            ],
        )?;
        player(
            host,
            F::Friendly,
            &[
                "Don't worry, I'm here now.",
                "Larrissa was worried about you and asked for my help.",
            ],
        )?;
        player(
            host,
            F::Friendly,
            &[
                "I'll go back upstairs and let her know that I've found",
                "you and that you're still alive, and then we can work",
                "out some way of getting you out of here, okay?",
            ],
        )?;
        npc(
            host,
            F::Scared,
            &[
                "NO! No, you can't leave me now!",
                "Look! They're coming again! Do something!",
            ],
        )?;
        c.exec(host, |host, p, _| host.dagannoth_cutscene(p, false))?;
        c.goto("end");

        // killed dag, now fight dag mother
        c.label(&["s5_mom"]);
        player(
            host,
            F::Friendly,
            &[
                "Okay, now that the creature's dead we can get you out",
                "of here.",
            ],
        )?;
        npc(host, F::Scared, &["No... you do not understand..."])?;
        npc(
            host,
            F::Scared,
            &["That was not the creature that attacked me..."],
        )?;
        npc(host, F::Scared, &["That was one of its babies..."])?;
        c.exec(host, |host, p, _| host.dagannoth_cutscene(p, true))?;
        c.goto("end");

        // quest complete
        c.label(&["s100"]);
        player(
            host,
            F::Friendly,
            &["Okay, it's dead! Let's get out of here!"],
        )?;
        npc(
            host,
            F::Friendly,
            &["Yes, quickly, the mother might be dead, but its children are not!"],
        )?;
        npc(
            host,
            F::Friendly,
            &["Follow me upstairs, I might be able to help you with that casket you found."],
        )?;
        npc(
            host,
            F::Friendly,
            &["Bring it to my library, it looks familiar somehow..."],
        )?;
        c.goto("end");
        Ok(())
    }
}
