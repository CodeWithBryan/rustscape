//! `DukeHoracioDialogue` (content/region/misthalin/lumbridge/dialogue/DukeHoracioDialogue.kt)
//! and the Rune Mysteries file it loads, `DukeHoracioRMDialogue`
//! (content/region/misthalin/lumbridge/quest/runemysteries/DukeHoracioRMDialogue.kt).
//! Duke Horacio (741) upstairs in Lumbridge Castle: `open` offers Dragon
//! Slayer's and The Lost Tribe's files (`addOption`, `sendChoices`) when
//! those quests are under way, else greets; "Have you any quests for me?"
//! loads the Rune Mysteries file while that quest is not complete, which
//! gives the air talisman and starts the quest
//! (`getQuest(RUNE_MYSTERIES).start`).
//!
//! The class is not scanned: DragonSlayer's `newInstance` registers it
//! (`definePlugins(..., DukeHoracioDialogue())`), so [`DEFINED_BY`] names
//! DragonSlayer and the live world registers it when the scan reaches that
//! class. Dragon Slayer's file (`DukeHoracioDSDialogue`, the anti-dragon
//! shield) is ported (docs/dragon-slayer.md). The Lost Tribe's
//! (`DukeHoracioTLTDialogue`) is that quest's content: it is built as the
//! original builds it (its `NPC(2082)` field included) and refuses by name
//! when it would talk.
//!
//! Checked against fixtures/rune-mysteries (oracle/rune-mysteries), which
//! compiles the four classes with the original Quest, QuestRepository and
//! RuneMysteries under the quest kit's overlay; docs/rune-mysteries.md has
//! the scope.
use super::rune_mysteries::{self as rm, QuestCall, RUNE_MYSTERIES, quest_value};
use crate::world::{
    content::{self, Container, java_plugin as j},
    dialogue::{
        self as d, Arg, DIALOGUE_INITIAL_OPTIONS_HANDLE, END_DIALOGUE, Error,
        FacialExpression as F, File, FileBody, NodeHandle, Plugin, PluginBody, Result,
        START_DIALOGUE, text,
    },
    quests::quest::BLUE,
};

/// `DukeHoracioDialogue.getIds()`: Duke Horacio.
pub const DUKE_HORACIO: i32 = 741;
/// `DukeHoracioRMDialogue.TALISMAN`: the air talisman.
pub const TALISMAN: i32 = 1438;
/// `DragonSlayer.SHIELD`: the anti-dragon shield.
pub const SHIELD: i32 = 1540;
/// `DukeHoracioTLTDialogue.Sigmund`: `NPC(2082)`.
pub const SIGMUND: i32 = 2082;
/// `Quests.DRAGON_SLAYER`.
pub const DRAGON_SLAYER: &str = "DRAGON_SLAYER";
/// `Quests.THE_LOST_TRIBE`.
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.DukeHoracioDialogue",
    topic: "rune-mysteries",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `DukeHoracioDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DukeHoracioDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `container.containsItem(DragonSlayer.SHIELD)`.
fn holds_shield<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container) -> Result<bool> {
    let shield = content::lumbridge::tutors::Host::constant_item(host, SHIELD, 1)?;
    content::Services::container_contains_item(host, p, c, &shield)
}

/// `DukeHoracioDialogue`.
pub struct DukeHoracioDialogue;

impl DukeHoracioDialogue {
    /// `open`'s first test: Dragon Slayer done without the shield in the
    /// inventory or the bank, or started and not completed.
    fn dragon_slayer<H: content::Host>(&self, host: &mut H, p: &NodeHandle) -> Result<bool> {
        if quest_value(host, p, DRAGON_SLAYER, QuestCall::Stage)? == 100
            && !holds_shield(host, p, Container::Inventory)?
            && !holds_shield(host, p, Container::Bank)?
        {
            return Ok(true);
        }
        Ok(
            quest_value(host, p, DRAGON_SLAYER, QuestCall::IsStarted)? == 1
                && quest_value(host, p, DRAGON_SLAYER, QuestCall::IsCompleted)? == 0,
        )
    }
}

impl<H: content::Host> PluginBody<H> for DukeHoracioDialogue {
    fn class_name(&self) -> &str {
        "DukeHoracioDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DUKE_HORACIO])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DukeHoracioDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = player_of(this)?;
        if self.dragon_slayer(host, &p)? {
            let stage = quest_value(host, &p, DRAGON_SLAYER, QuestCall::RepositoryStage)?;
            let file = File::new(DukeHoracioDSDialogue { quest_stage: stage });
            this.add_option(Some(&text("Dragon Slayer")), Some(file));
        }
        if quest_value(host, &p, THE_LOST_TRIBE, QuestCall::RepositoryIsComplete)? == 0
            && quest_value(host, &p, THE_LOST_TRIBE, QuestCall::IsStarted)? == 1
        {
            let stage = quest_value(host, &p, THE_LOST_TRIBE, QuestCall::RepositoryStage)?;
            // The file's `private val Sigmund = NPC(2082)`.
            let sigmund = crate::world::dialogue_dsl::Host::new_npc(host, SIGMUND)?;
            let file = File::new(DukeHoracioTLTDialogue::<H> {
                quest_stage: stage,
                _sigmund: sigmund,
            });
            this.add_option(Some(&text("Lost Tribe")), Some(file));
        }
        if !this.send_choices(host)? {
            let l = j::lines(&["Greetings. Welcome to my castle."]);
            j::npc(host, this, Some(F::HalfGuilty), &l)?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            DIALOGUE_INITIAL_OPTIONS_HANDLE => {
                this.npc_lines(host, &j::lines(&["Greetings. Welcome to my castle."]))?;
                // `optionFiles[buttonId - 1]`.
                let files = this.option_files();
                let index = usize::try_from(button - 1).map_err(|_| Error::Index)?;
                let file = files.get(index).ok_or(Error::Index)?.clone();
                this.load_file(file.as_ref())?;
            }
            0 => {
                let l = ["Have you any quests for me?", "Where can I find money?"];
                j::options(host, this, "Select an Option", &l)?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    let l = j::lines(&["Have any quests for me?"]);
                    j::player(host, this, Some(F::HalfGuilty), &l)?;
                    this.set_stage(20);
                }
                2 => {
                    let l = j::lines(&[
                        "I hear many of the local people earn money by learning a",
                        "skill. Many people get by in life by becoming accomplished",
                        "smiths, cooks, miners and woodcutters.",
                    ]);
                    j::npc(host, this, Some(F::HalfGuilty), &l)?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            20 => {
                this.npc_lines(host, &j::lines(&["Let me see..."]))?;
                let p = player_of(this)?;
                let complete =
                    quest_value(host, &p, RUNE_MYSTERIES, QuestCall::RepositoryIsComplete)?;
                if complete == 0 {
                    let stage = quest_value(host, &p, RUNE_MYSTERIES, QuestCall::RepositoryStage)?;
                    // The file's `private val TALISMAN = Item(1438)`.
                    let talisman = d::Host::new_item(host, TALISMAN)?;
                    let file = File::new(DukeHoracioRMDialogue::<H> {
                        quest_stage: stage,
                        talisman,
                    });
                    this.load_file(Some(&file))?;
                } else {
                    this.increment();
                }
            }
            21 => {
                let l = j::lines(&[
                    "Nope, I've got everything under control",
                    "in the castle at the moment.",
                ]);
                this.npc_lines(host, &l)?;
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

/// `stage++` on a file (its virtual stage property, read then written).
fn next<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    let stage = this.stage(host)?;
    this.set_stage(host, stage + 1)
}

/// `npc(lines...)` of a DialogueFile.
fn npc<H: content::Host>(host: &mut H, this: &File<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &j::lines(lines))?;
    Ok(())
}

/// `DukeHoracioRMDialogue(questStage)`: the Rune Mysteries file, with its
/// `TALISMAN` field (an Item built with the file).
pub struct DukeHoracioRMDialogue<H: content::Host> {
    pub quest_stage: i32,
    pub talisman: H::Item,
}

impl<H: content::Host> DukeHoracioRMDialogue<H> {
    /// Stage 11: the message, the quest's start, then the talisman (dropped
    /// at the player's feet when the inventory is full).
    fn hand_over(&self, host: &mut H, this: &File<H>) -> Result<()> {
        let message = format!("The Duke hands you an {BLUE}air talisman</col>.");
        let interpreter = this.interpreter().ok_or(Error::Null)?;
        interpreter.send_dialogue(host, Some(&j::lines(&[&message])))?;
        next(host, this)?;
        let p = this.player().ok_or(Error::Null)?;
        quest_value(host, &p, RUNE_MYSTERIES, QuestCall::Start)?;
        if !content::Services::container_add(host, &p, Container::Inventory, &self.talisman)? {
            let location = crate::world::dialogue_dsl::Host::location(host, &p)?;
            let location = location.ok_or(Error::Null)?;
            rm::Host::ground_create(host, &p, &self.talisman, &location)?;
        }
        this.set_stage(host, END_DIALOGUE)
    }
}

impl<H: content::Host> FileBody<H> for DukeHoracioRMDialogue<H> {
    fn class_name(&self) -> &str {
        "DukeHoracioRMDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let stage = this.stage(host)?;
        if self.quest_stage == 0 {
            match stage {
                START_DIALOGUE => {
                    let l = [
                        "Well, it's not really a quest but I recently discovered",
                        "this strange talisman.",
                    ];
                    npc(host, this, &l)?;
                    next(host, this)?;
                }
                1 => {
                    let l = [
                        "It seems to be mystical and I have never seen anything",
                        "like it before. Would you take it to the head wizard at",
                    ];
                    npc(host, this, &l)?;
                    next(host, this)?;
                }
                2 => {
                    let l = [
                        "the Wizards' Tower for me? It's just south-west of here",
                        "and should not take you very long at all. I would be",
                        "awfully grateful.",
                    ];
                    npc(host, this, &l)?;
                    next(host, this)?;
                }
                3 => {
                    let l = j::lines(&["Sure, no problem.", "Not right now."]);
                    this.options(host, &l, None)?;
                    next(host, this)?;
                }
                4 => match button {
                    1 => {
                        this.player_lines(host, &j::lines(&["Sure, no problem."]))?;
                        this.set_stage(host, 10)?;
                    }
                    2 => {
                        this.player_lines(host, &j::lines(&["Not right now."]))?;
                        this.set_stage(host, 20)?;
                    }
                    _ => {}
                },
                10 => {
                    let l = [
                        "Thank you very much, stranger. I am sure the head",
                        "wizard will reward you for such an interesting find.",
                    ];
                    npc(host, this, &l)?;
                    next(host, this)?;
                }
                11 => self.hand_over(host, this)?,
                20 => {
                    let l = [
                        "As you wish, stranger, although I have this strange",
                        "feeling that it is important. Unfortunately, I cannot",
                        "leave my castle unattended.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else if self.quest_stage == 10 {
            match stage {
                START_DIALOGUE => {
                    let l = [
                        "The only task remotely approaching a quest is the",
                        "delivery of the talisman I gave you to the head wizard",
                        "of the Wizards' Tower,",
                    ];
                    npc(host, this, &l)?;
                    next(host, this)?;
                }
                1 => {
                    let l = [
                        "south-west of here. I suggest you deliver it to him as",
                        "soon as possible. I have the oddest feeling that is",
                        "important...",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else if self.quest_stage > 10 {
            if stage == START_DIALOGUE {
                let l = [
                    "Nope, I've got everything under control",
                    "in the castle at the moment.",
                ];
                npc(host, this, &l)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
        } else {
            this.abandon_file(host)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DukeHoracioDSDialogue(questStage)`
/// (content/region/misthalin/varrock/quest/dragonslayer/DukeHoracioDSDialogue.kt):
/// Dragon Slayer's file, the anti-dragon shield. From stage 20 to 99 without
/// the shield the story then the shield handed over (dropped for the player
/// when the inventory is full); at 20 with it the warning; at 100 without it
/// the shield again; otherwise the file abandons itself. `hasShield` reads
/// the inventory, the bank and the equipment, in that order.
pub struct DukeHoracioDSDialogue {
    pub quest_stage: i32,
}

impl DukeHoracioDSDialogue {
    /// `hasShield(player)`.
    fn has_shield<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
        for c in [Container::Inventory, Container::Bank, Container::Equipment] {
            if holds_shield(host, p, c)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// `if (!player.inventory.add(SHIELD)) GroundItemManager.create(SHIELD, player)`,
    /// then `interpreter.sendItemMessage(SHIELD, message)` and the end.
    fn hand_over<H: content::Host>(
        host: &mut H,
        this: &File<H>,
        p: &NodeHandle,
        message: &str,
    ) -> Result<()> {
        let shield = content::lumbridge::tutors::Host::constant_item(host, SHIELD, 1)?;
        if !content::Services::container_add(host, p, Container::Inventory, &shield)? {
            content::taverley::pikkupstix_dialogue::Host::ground_create_player(host, p, &shield)?;
        }
        let interpreter = this.interpreter().ok_or(Error::Null)?;
        interpreter.send_item_message(host, &shield, &j::lines(&[message]))?;
        this.set_stage(host, END_DIALOGUE)
    }
}

/// `player(lines...)` of a DialogueFile, then `stage++`.
fn say_next<H: content::Host>(host: &mut H, this: &File<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &j::lines(lines))?;
    next(host, this)
}
/// `npc(lines...)` of a DialogueFile, then `stage++`.
fn npc_next<H: content::Host>(host: &mut H, this: &File<H>, lines: &[&str]) -> Result<()> {
    npc(host, this, lines)?;
    next(host, this)
}

impl<H: content::Host> FileBody<H> for DukeHoracioDSDialogue {
    fn class_name(&self) -> &str {
        "DukeHoracioDSDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let quest = self.quest_stage;
        if (20..=99).contains(&quest)
            && !Self::has_shield(host, &this.player().ok_or(Error::Null)?)?
        {
            match this.stage(host)? {
                START_DIALOGUE => say_next(
                    host,
                    this,
                    &["I seek a shield that will protect me from dragonbreath."],
                )?,
                1 => npc_next(
                    host,
                    this,
                    &[
                        "A knight going on a dragon quest, hmm? What",
                        "dragon do you intend to slay?",
                    ],
                )?,
                2 => say_next(host, this, &["Elvarg, the dragon of Crandor island!"])?,
                3 => npc_next(host, this, &["Elvarg? Are you sure?"])?,
                4 => say_next(host, this, &["Yes!"])?,
                5 => npc_next(host, this, &["Well, you're a braver man than I!"])?,
                6 => say_next(host, this, &["Why is everyone scared of this dragon?"])?,
                7 => npc_next(
                    host,
                    this,
                    &[
                        "Back in my father's day, Crandor was an important",
                        "city-state. Politically, it was important as Falador or",
                        "Varrock and its ships traded with every port.",
                    ],
                )?,
                8 => npc_next(
                    host,
                    this,
                    &[
                        "But, one day when I was little, all contact was lost. The",
                        "trading ships and diplomatic envoys just stopped",
                        "coming.",
                    ],
                )?,
                9 => npc_next(
                    host,
                    this,
                    &[
                        "I remember my father being very scared. He posted",
                        "lookouts on the roof to warn if the dragon was",
                        "approaching. All the city rulers worried that",
                        "Elvarg would devastate the whole continent.",
                    ],
                )?,
                10 => say_next(
                    host,
                    this,
                    &["So, are you going to give me the shield or not?"],
                )?,
                11 => npc_next(
                    host,
                    this,
                    &[
                        "If you really think you're up to it then perhaps you",
                        "are the one who can kill this dragon.",
                    ],
                )?,
                12 => {
                    let p = this.player().ok_or(Error::Null)?;
                    Self::hand_over(host, this, &p, "The Duke hands you a heavy orange shield.")?;
                }
                _ => {}
            }
        } else if quest == 20 {
            match this.stage(host)? {
                START_DIALOGUE => {
                    npc_next(host, this, &["Take care out there. If you kill it..."])?
                }
                1 => {
                    let l = [
                        "If you kill it, for Saradomin's sake make sure it's really",
                        "dead!",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else if quest == 100 && !Self::has_shield(host, &this.player().ok_or(Error::Null)?)? {
            match this.stage(host)? {
                START_DIALOGUE => say_next(
                    host,
                    this,
                    &["I seek a shield that will protect me from dragonbreath."],
                )?,
                1 => npc_next(
                    host,
                    this,
                    &[
                        "A knight going on a dragon quest, hmm? What",
                        "dragon do you intend to slay?",
                    ],
                )?,
                2 => say_next(
                    host,
                    this,
                    &[
                        "Oh, no dragon in particular. I just feel like killing a",
                        "dragon.",
                    ],
                )?,
                3 => npc_next(
                    host,
                    this,
                    &[
                        "Of course. Now you've slain Elvarg, you've earned",
                        "the right to call the shield your own!",
                    ],
                )?,
                4 => {
                    let p = this.player().ok_or(Error::Null)?;
                    Self::hand_over(host, this, &p, "The Duke hands you the shield.")?;
                }
                _ => {}
            }
        } else {
            this.abandon_file(host)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DukeHoracioTLTDialogue(questStage)`: The Lost Tribe's file, built as
/// the original builds it (its `Sigmund = NPC(2082)` field). Its dialogue
/// is The Lost Tribe's content, not ported: it refuses by name when it
/// talks.
pub struct DukeHoracioTLTDialogue<H: content::Host> {
    pub quest_stage: i32,
    pub _sigmund: H::Npc,
}

impl<H: content::Host> FileBody<H> for DukeHoracioTLTDialogue<H> {
    fn class_name(&self) -> &str {
        "DukeHoracioTLTDialogue"
    }
    fn handle(&self, _: &mut H, _: &File<H>, _: i32, _: i32) -> Result<()> {
        Err(content::refused(
            "DukeHoracioTLTDialogue (The Lost Tribe's dialogue: the quest's content is not ported)",
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
