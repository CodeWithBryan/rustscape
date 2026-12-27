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

/// `DukeHoracioTLTDialogue(questStage)`
/// (content/region/misthalin/dorgeshuun/quest/thelosttribe/DukeHoracioTLTDialogue.kt):
/// The Lost Tribe's file, with its `Sigmund = NPC(2082)` field (Sigmund
/// speaks through `sendNormalDialogue`). At 20 the Cook's story and the
/// permission (30); at 30 with the brooch the librarian (40); at 44 the
/// generals' news (45); at 46 the missing silverware (47); at 49 with the
/// silverware Sigmund dismissed and the peace treaty (50, varbit 532 9);
/// otherwise the file abandons itself.
pub struct DukeHoracioTLTDialogue<H: content::Host> {
    pub quest_stage: i32,
    pub _sigmund: H::Npc,
}

/// `Items.BROOCH_5008`, `Items.SILVERWARE_5011`, `Items.PEACE_TREATY_5012`.
pub const BROOCH: i32 = 5008;
pub const SILVERWARE: i32 = 5011;
pub const PEACE_TREATY: i32 = 5012;

impl<H: content::Host> DukeHoracioTLTDialogue<H> {
    /// `sendNormalDialogue(Sigmund, expression, lines...)`.
    fn sigmund(&self, host: &mut H, this: &File<H>, x: F, lines: &[&str]) -> Result<()> {
        let sigmund = d::Entity::Npc(self._sigmund.clone());
        this.send_normal_dialogue(host, Some(&sigmund), Some(x), &j::lines(lines))
    }
    /// `player!!.questRepository.getQuest(THE_LOST_TRIBE).setStage(player, to)`.
    fn set_stage(host: &mut H, this: &File<H>, to: i32) -> Result<()> {
        let p = this.player().ok_or(Error::Null)?;
        quest_value(host, &p, THE_LOST_TRIBE, QuestCall::SetStage(to))?;
        Ok(())
    }
    /// `player!!.inventory.containsItem(Item(id))`.
    fn holds(host: &mut H, this: &File<H>, id: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let item = d::Host::new_item(host, id)?;
        content::Services::container_contains_item(host, &p, Container::Inventory, &item)
    }
    /// `player!!.inventory.contains(id, 1)`.
    fn has(host: &mut H, this: &File<H>, id: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        content::Services::container_contains(host, &p, Container::Inventory, id, 1)
    }
    /// `player!!.name` (the username, unrecorded).
    fn name(host: &mut H, this: &File<H>) -> Result<String> {
        let p = this.player().ok_or(Error::Null)?;
        content::burthorpe::harold_dialogue::Host::harold_player_name(host, &p)
    }

    fn stage_20(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => say_next(host, this, &["I know what happened in the cellar."])?,
            1 => npc_next(host, this, &["Oh?"])?,
            2 => say_next(
                host,
                this,
                &[
                    "The cook says he saw something in the cellar.",
                    "Like a goblin with big eyes.",
                ],
            )?,
            3 => npc_next(
                host,
                this,
                &[
                    "Yes, he mentioned that to me. But I think he was",
                    "imagining things. Goblins live in natural caves but",
                    "everyone knows they don't have the wit to make their",
                    "own tunnels.",
                ],
            )?,
            4 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &[
                        "Yes your grace, but if there is any possibility that this",
                        "is a goblin incursion then we should take that possibility",
                        "very seriously!",
                    ],
                )?;
                next(host, this)?;
            }
            5 => say_next(host, this, &["I think we should at least investigate."])?,
            6 => {
                let p = this.player().ok_or(Error::Null)?;
                let who = if d::Host::is_male(host, &p)? {
                    "him"
                } else {
                    "her"
                };
                let line = format!("Your grace, I think you should listen to {who}.");
                self.sigmund(host, this, F::Worried, &[&line])?;
                next(host, this)?;
            }
            7 => {
                npc(
                    host,
                    this,
                    &[
                        "Hmm, very well. I give you permission to investigate",
                        "this mystery. If there is a blocked tunnel then perhaps",
                        "you should try to un-block it.",
                    ],
                )?;
                Self::set_stage(host, this, 30)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_30(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => say_next(host, this, &["On the ground I found this brooch."])?,
            1 => npc_next(
                host,
                this,
                &[
                    "I've never seen anything like that before. It doesn't",
                    "come from Lumbridge. What do you think, Sigmund?",
                ],
            )?,
            2 => {
                self.sigmund(
                    host,
                    this,
                    F::Worried,
                    &[
                        "It is unknown to me, your grace. But the fact it is",
                        "there is enough to prove the Cook's story. It must have",
                        "been dropped by a goblin as it fled.",
                    ],
                )?;
                next(host, this)?;
            }
            3 => npc_next(
                host,
                this,
                &[
                    "I've never heard of a goblin wearing something so well-",
                    "crafted.",
                ],
            )?,
            4 => {
                self.sigmund(host, this, F::Angry, &["Then it must have been stolen!"])?;
                next(host, this)?;
            }
            5 => npc_next(
                host,
                this,
                &["But it wasn't stolen from us. Where could it be from?"],
            )?,
            6 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &[
                        "That doesn't matter! You said yourself that goblins",
                        "couldn't have made that, so they must have stolen it",
                        "from somewhere.",
                    ],
                )?;
                next(host, this)?;
            }
            7 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &[
                        "Horrible, thieving goblins have broken into our cellar!",
                        "We must retaliate immediately!",
                    ],
                )?;
                next(host, this)?;
            }
            8 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &[
                        "First we should wipe out the goblins east of the river,",
                        "then we can march on the goblin village to the north-",
                        "west...",
                    ],
                )?;
                next(host, this)?;
            }
            9 => npc_next(
                host,
                this,
                &[
                    "I will not commit troops until I have proof that goblins",
                    "are behind this.",
                ],
            )?,
            10 => {
                let first = format!(
                    "{}, please find out what you can about this",
                    Self::name(host, this)?
                );
                npc(
                    host,
                    this,
                    &[
                        &first,
                        "brooch. The librarian in Varrock might be able to help",
                        "identify the symbol.",
                    ],
                )?;
                Self::set_stage(host, this, 40)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_44(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => say_next(
                host,
                this,
                &[
                    "I spoke to the goblin generals in the goblin village. They",
                    "told me about an ancient goblin tribe that went to live",
                    "underground.",
                ],
            )?,
            1 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &[
                        "What more proof do we need? Nasty, smelly goblins",
                        "have been living under our feet all this time! We must",
                        "crush them at once!",
                    ],
                )?;
                next(host, this)?;
            }
            2 => npc_next(
                host,
                this,
                &[
                    "Hmm, perhaps you are right. I will send word to the",
                    "army to prepare for an underground assault.",
                ],
            )?,
            3 => {
                let first = format!(
                    "{}, I would still like you to find out more",
                    capitalize(&Self::name(host, this)?)
                );
                npc(
                    host,
                    this,
                    &[
                        &first,
                        "about this tribe. It cannot hurt to know one's enemy.",
                    ],
                )?;
                Self::set_stage(host, this, 45)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_46(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => say_next(
                host,
                this,
                &[
                    "I've made contact with the cave goblins. They say they",
                    "were following a seam and broke into the cellar by",
                    "mistake.",
                ],
            )?,
            1 => {
                self.sigmund(
                    host,
                    this,
                    F::Angry,
                    &["And I suppose you believe them, goblin lover?"],
                )?;
                next(host, this)?;
            }
            2 => say_next(
                host,
                this,
                &[
                    "Well, they seemed friendlier than most goblins, and",
                    "nothing was taken from the cellar.",
                ],
            )?,
            3 => npc_next(
                host,
                this,
                &[
                    "Actually, something was taken. Sigmund has informed",
                    "me that some of the castle silverware is missing from",
                    "the cellar.",
                ],
            )?,
            4 => {
                npc(
                    host,
                    this,
                    &[
                        "Unless it is returned, I am afraid I will have no option",
                        "but war.",
                    ],
                )?;
                Self::set_stage(host, this, 47)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_49(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => say_next(
                host,
                this,
                &["I found the missing silverware in the HAM cave!"],
            )?,
            1 => npc_next(host, this, &["Sigmund! Is this your doing?"])?,
            2 => {
                self.sigmund(
                    host,
                    this,
                    F::Worried,
                    &[
                        "Of...of course not! The goblins must have, um, dropped",
                        "the silverware as they ran away.",
                    ],
                )?;
                next(host, this)?;
            }
            3 => npc_next(
                host,
                this,
                &[
                    "Don't lie to me! I knew you were a HAM member but",
                    "I didn't think you would stoop to this. You are",
                    "dismissed from my service.",
                ],
            )?,
            4 => {
                self.sigmund(
                    host,
                    this,
                    F::Thinking,
                    &[
                        "But don't you see it was for the best? For goblins to be",
                        "living under our feet like this... ugh. It doesn't matter",
                        "how civilised they are: all sub-human species must be",
                        "wiped out!",
                    ],
                )?;
                next(host, this)?;
            }
            5 => npc_next(host, this, &["That's enough! Get out of my castle now!"])?,
            6 => npc_next(
                host,
                this,
                &[
                    "I see I was ill-advised. Unless there is an act of",
                    "aggression by the cave goblins there is no need for war.",
                ],
            )?,
            7 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let l = j::lines(&["The Duke writes a document and signs it."]);
                interpreter.send_item_message_id(host, PEACE_TREATY, &l)?;
                next(host, this)?;
            }
            8 => {
                npc(
                    host,
                    this,
                    &[
                        "This peace treaty specifies the border between",
                        "Lumbridge and the Cave Goblin realm. Please take it to",
                        "the cave goblins and tell them I would like to meet with",
                        "their leader to sign it.",
                    ],
                )?;
                let p = this.player().ok_or(Error::Null)?;
                content::Services::api_add_item_or_drop(host, &p, PEACE_TREATY, 1)?;
                Self::set_stage(host, this, 50)?;
                content::Services::set_varbit(host, &p, 532, 9, true)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Kotlin's `String.capitalize()`: the first character title-cased.
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

impl<H: content::Host> FileBody<H> for DukeHoracioTLTDialogue<H> {
    fn class_name(&self) -> &str {
        "DukeHoracioTLTDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let quest = self.quest_stage;
        if quest == 20 {
            let stage = this.stage(host)?;
            self.stage_20(host, this, stage)
        } else if quest == 30 && Self::holds(host, this, BROOCH)? {
            let stage = this.stage(host)?;
            self.stage_30(host, this, stage)
        } else if quest == 44 {
            let stage = this.stage(host)?;
            self.stage_44(host, this, stage)
        } else if quest == 46 {
            let stage = this.stage(host)?;
            self.stage_46(host, this, stage)
        } else if quest == 49 && Self::has(host, this, SILVERWARE)? {
            let stage = this.stage(host)?;
            self.stage_49(host, this, stage)
        } else {
            this.abandon_file(host)
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
