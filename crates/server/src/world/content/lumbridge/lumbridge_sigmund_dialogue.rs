//! `SigmundDialogue` (content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java).
//! Sigmund, the Duke's advisor in Lumbridge Castle: who he is, his advice,
//! and the start of The Lost Tribe once Goblin Diplomacy and Rune Mysteries
//! are complete (the cellar's damage, `start`, the `tlt-witness` attribute);
//! while the quest runs he asks what it was.
//!
//! Checked against fixtures/lumbridge-sigmund-dialogue
//! (oracle/lumbridge-sigmund-dialogue), which compiles the class with the
//! original LostTribe under the quest kit's overlay; docs/lost-tribe.md has
//! the scope. Quest calls go through Rune Mysteries' quest service; the rest
//! is the dialogue library's and the shared services.
use crate::world::{
    content::{
        self,
        everyday::Attr,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result,
    },
};

/// `getIds()`: the Sigmunds the class answers for.
pub const IDS: [i32; 15] = [
    2082, 2083, 2090, 3713, 3716, 3717, 3718, 3719, 3720, 4328, 4331, 4332, 4333, 4334, 4335,
];
/// `Quests.THE_LOST_TRIBE`, `GOBLIN_DIPLOMACY`, `RUNE_MYSTERIES`.
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";
pub const GOBLIN_DIPLOMACY: &str = "GOBLIN_DIPLOMACY";
pub const RUNE_MYSTERIES: &str = "RUNE_MYSTERIES";
/// The saved attribute the start writes: `TLTNPCS[0]`, the Cook (278).
pub const WITNESS: &str = "/save:tlt-witness";
pub const COOK: i32 = 278;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.SigmundDialogue",
    topic: "lumbridge-sigmund-dialogue",
    live: true,
};

/// `SigmundDialogue`, the registered prototype (ClassScanner:
/// `SigmundDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SigmundDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `interpreter.sendDialogues(npc, HALF_GUILTY, ...)`.
fn half_npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::npc(host, this, Some(F::HalfGuilty), &lines(l))
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, ...)`.
fn half_player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &lines(l))
}
/// DialoguePlugin's `npc(messages...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn tribe<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, THE_LOST_TRIBE, call)
}

/// `SigmundDialogue`.
pub struct SigmundDialogue;

impl<H: content::Host> PluginBody<H> for SigmundDialogue {
    fn class_name(&self) -> &str {
        "SigmundDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SigmundDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        half_npc(host, this, &["Can I help you?"])?;
        let p = player_of(this)?;
        if tribe(host, &p, QuestCall::Stage)? > 0 && tribe(host, &p, QuestCall::Stage)? < 100 {
            npc(host, this, &["Have you found out what it was?"])?;
            this.set_stage(34);
            return Ok(true);
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let options = ["Do you have any quests for me?", "Who are you?"];
                j::options(host, this, "Select an Option", &options)?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    half_player(host, this, &["Do you have any quests for me?"])?;
                    this.set_stage(10);
                }
                2 => {
                    half_player(host, this, &["Who are you?"])?;
                    this.set_stage(20);
                }
                _ => {}
            },
            20 => {
                half_npc(host, this, &["I'm the Duke's advisor."])?;
                this.set_stage(21);
            }
            21 => {
                half_player(host, this, &["Can you give me any advice then?"])?;
                this.set_stage(22);
            }
            22 => {
                let l = [
                    "I only advise the Duke. But if you want to make",
                    "yourself useful, there are evil goblins to slay on the",
                    "other side of the river.",
                ];
                half_npc(host, this, &l)?;
                this.set_stage(23);
            }
            23 | 12 => this.end(host)?,
            10 => {
                let p = player_of(this)?;
                if tribe(host, &p, QuestCall::RepositoryHasStarted)? == 1
                    && tribe(host, &p, QuestCall::RepositoryIsComplete)? == 0
                {
                    npc(host, this, &["No, not right now."])?;
                    this.set_stage(12);
                    return Ok(true);
                }
                let gd = quest_value(host, &p, GOBLIN_DIPLOMACY, QuestCall::RepositoryIsComplete)?;
                if gd == 1
                    && quest_value(host, &p, RUNE_MYSTERIES, QuestCall::RepositoryIsComplete)? == 1
                    && tribe(host, &p, QuestCall::RepositoryHasStarted)? == 0
                {
                    let l = [
                        "There was recently some damage to the castle cellar.",
                        "Part of the wall has collapsed.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(30);
                    return Ok(true);
                }
                let l = [
                    "I hear the Duke has a task for an adventurer.",
                    "Otherwise, if you want to make yourself useful, there",
                    "are always evil monsters to slay.",
                ];
                half_npc(host, this, &l)?;
                this.set_stage(11);
            }
            11 => {
                half_player(host, this, &["Okay, I might just do that."])?;
                this.set_stage(12);
            }
            30 => {
                let l = [
                    "The Duke insists that it was an earthquake, but I think",
                    "some kind of monsters are to blame.",
                ];
                npc(host, this, &l)?;
                this.set_stage(31);
            }
            31 => {
                let l = [
                    "You should ask other people around the town if they",
                    "saw anything.",
                ];
                npc(host, this, &l)?;
                this.set_stage(END_DIALOGUE);
                let p = player_of(this)?;
                tribe(host, &p, QuestCall::Start)?;
                content::Services::put_attribute(host, &p, WITNESS, Attr::Int(COOK))?;
            }
            34 => {
                this.player_lines(host, &lines(&["No..."]))?;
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
