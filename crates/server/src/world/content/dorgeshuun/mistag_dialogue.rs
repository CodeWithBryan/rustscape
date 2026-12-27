//! `MistagDialogue` (content/region/misthalin/dorgeshuun/dialogue/MistagDialogue.kt)
//! and the Lost Tribe file it loads, `MistagLTDialogue`
//! (content/region/misthalin/dorgeshuun/quest/thelosttribe/MistagLTDialogue.kt).
//! Mistag (2084), the cave goblin in the Dorgeshuun mine: frightened of a
//! surface dweller until the goblin bow greets him (`open(2084, npc,
//! "greeting")`, from the emote: the greeting file, stage 46); at 45 the
//! same story, at 50 the peace treaty (the cutscene); otherwise the way
//! out (GoblinFollower) or leave to mine.
//!
//! Checked against fixtures/mistag-dialogue (oracle/mistag-dialogue), which
//! compiles both classes with the original LostTribe under the quest kit's
//! overlay; docs/lost-tribe.md has the scope. The cutscene and the
//! follower's fade are [`Host`] services (their bodies are the lost-tribe
//! corpus's, world::content::dorgeshuun::lost_tribe_listeners).
use crate::world::{
    content::{
        self,
        everyday::Attr,
        java_plugin as j,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE, text,
    },
};

/// `NPCs.MISTAG_2084`.
pub const MISTAG: i32 = 2084;
/// `Quests.THE_LOST_TRIBE`.
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";
/// The attribute the greeting saves (`/save:mistag-greeted`, Emotes.GOBLIN_BOW).
pub const GREETED: &str = "mistag-greeted";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.dorgeshuun.dialogue.MistagDialogue",
    topic: "mistag-dialogue",
    live: true,
};

/// The calls the Dorgeshuun dialogues (Mistag's and Kazgar's) make outside
/// the dialogue library: the quest's follower and cutscene.
pub trait Host: content::Services {
    /// `GoblinFollower.sendToMines(player)`: the fade, then the teleport to
    /// the mine's side of the tunnels.
    fn goblin_follower_to_mines(&mut self, player: &NodeHandle) -> Result<()>;
    /// `GoblinFollower.sendToLumbridge(player)`: the fade, then the
    /// teleport to the Lumbridge side.
    fn goblin_follower_to_lumbridge(&mut self, player: &NodeHandle) -> Result<()>;
    /// `LostTribeCutscene(player).start()`.
    fn lost_tribe_cutscene_start(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `MistagDialogue`, the registered prototype (ClassScanner:
/// `MistagDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MistagDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// MistagDialogue's `npc(messages...)`: `npc(OLD_NORMAL, *messages)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(F::OldNormal), &j::lines(l))?;
    Ok(())
}

/// `MistagDialogue`.
pub struct MistagDialogue;

impl<H: content::Host> PluginBody<H> for MistagDialogue {
    fn class_name(&self) -> &str {
        "MistagDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MISTAG])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MistagDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = player_of(this)?;
        let lt_stage = quest_value(host, &p, THE_LOST_TRIBE, QuestCall::RepositoryStage)?;
        if args.len() > 1 && matches!(&args[1], Arg::Text(t) if *t == text("greeting")) {
            npc(host, this, &["A human knows ancient greeting?"])?;
            let file = File::new(MistagLTDialogue {
                is_greeting: true,
                quest_stage: lt_stage,
            });
            this.load_file(Some(&file))?;
            return Ok(true);
        }
        let greeted = match content::Services::attribute(host, &p, GREETED)? {
            None => false,
            Some(Attr::Bool(b)) => b,
            Some(_) => return Err(Error::Cast),
        };
        if !greeted {
            npc(host, this, &["Who...who are you? How did you get in here?"])?;
            this.set_stage(-100);
            return Ok(true);
        }
        if lt_stage == 45 || lt_stage == 50 {
            let first = if lt_stage == 45 {
                "Greetings, friend. I am sorry I panicked when I saw you."
            } else {
                "Hello, friend?"
            };
            npc(host, this, &[first])?;
            let file = File::new(MistagLTDialogue {
                is_greeting: false,
                quest_stage: lt_stage,
            });
            this.load_file(Some(&file))?;
            return Ok(true);
        }
        npc(host, this, &["Hello friend!"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            -100 => {
                let l = [
                    "Help! A surface dweller this deep in our mines? We will",
                    "all be destroyed!",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            -99 => this.end(host)?,
            START_DIALOGUE => {
                let l = ["May I mine the rocks here?", "Can you show me the way out?"];
                this.options(host, &j::lines(&l))?;
                this.increment();
            }
            1 => match button {
                1 => {
                    this.player_lines(host, &j::lines(&["May I mine the rocks here?"]))?;
                    this.set_stage(10);
                }
                2 => {
                    let l = ["Can you show me the way out of the mine?"];
                    this.player_lines(host, &j::lines(&l))?;
                    this.set_stage(20);
                }
                _ => {}
            },
            10 => {
                npc(host, this, &["Certainly, friend!"])?;
                this.set_stage(END_DIALOGUE);
            }
            20 => {
                npc(host, this, &["Certainly!"])?;
                let p = player_of(this)?;
                Host::goblin_follower_to_lumbridge(host, &p)?;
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

/// `MistagLTDialogue(isGreeting, questStage)`: the greeting's story (stage
/// 46), the same story at 45 without the greeting, and the peace treaty at
/// 50 (`end()`, then the cutscene).
pub struct MistagLTDialogue {
    pub is_greeting: bool,
    pub quest_stage: i32,
}

/// MistagLTDialogue's `npc(messages...)`: `npc(OLD_NORMAL, *messages)`.
fn file_npc<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(F::OldNormal), &j::lines(l))?;
    Ok(())
}

/// `stage++` on a file.
fn next<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    let stage = this.stage(host)?;
    this.set_stage(host, stage + 1)
}

/// The story both the greeting and stage 45 tell, from its `from`th page;
/// `at` is the file's stage less the pages before it.
fn story<H: content::Host>(host: &mut H, this: &File<H>, at: i32) -> Result<()> {
    match at {
        0 => {
            let l = [
                "Our legends tell of the surface as a place of horror and",
                "violence, where the gods forced us to fight in terrible",
                "battles.",
            ];
            file_npc(host, this, &l)?;
            next(host, this)?;
        }
        1 => {
            let l = [
                "When I saw a surface-dweller appear I was afraid it",
                "was a return to the old days!",
            ];
            file_npc(host, this, &l)?;
            next(host, this)?;
        }
        2 => {
            let l = j::lines(&["Did you break in to the castle cellar?"]);
            this.player_lines(host, &l)?;
            next(host, this)?;
        }
        3 => {
            let l = [
                "It was an accident. We were following a seam of iron",
                "and suddenly we found ourselves in a room!",
            ];
            file_npc(host, this, &l)?;
            next(host, this)?;
        }
        4 => {
            let l = [
                "We blocked up our tunnel behind us and ran back",
                "here. Then we did what cave goblins always do when",
                "there is a problem: we hid and hoped it would go away.",
            ];
            file_npc(host, this, &l)?;
            next(host, this)?;
        }
        5 => {
            let l = [
                "We meant no harm! Please tell the ruler of the above",
                "people that we want to make peace.",
            ];
            file_npc(host, this, &l)?;
            this.set_stage(host, END_DIALOGUE)?;
            let p = this.player().ok_or(Error::Null)?;
            quest_value(host, &p, THE_LOST_TRIBE, QuestCall::SetStage(46))?;
        }
        _ => {}
    }
    Ok(())
}

impl<H: content::Host> FileBody<H> for MistagLTDialogue {
    fn class_name(&self) -> &str {
        "MistagLTDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        if self.is_greeting {
            match this.stage(host)? {
                START_DIALOGUE => {
                    let l = ["Perhaps you are a friend after all!"];
                    file_npc(host, this, &l)?;
                    next(host, this)?;
                }
                1 => {
                    let l = ["Greetings, friend. I am sorry I panicked when I saw you."];
                    file_npc(host, this, &l)?;
                    next(host, this)?;
                }
                stage @ 2..=7 => story(host, this, stage - 2)?,
                _ => {}
            }
            return Ok(());
        }
        if self.quest_stage == 45 {
            let stage = this.stage(host)?;
            if (0..=5).contains(&stage) {
                story(host, this, stage)?;
            }
        }
        if self.quest_stage == 50 {
            match this.stage(host)? {
                START_DIALOGUE => {
                    let l = j::lines(&["I have a peace treaty from the Duke of Lumbridge."]);
                    this.player_lines(host, &l)?;
                    next(host, this)?;
                }
                1 => {
                    file_npc(host, this, &["A peace treaty? Then you will not invade?"])?;
                    next(host, this)?;
                }
                2 => {
                    let l = j::lines(&[
                        "No. As long as you stick to the terms of this treaty",
                        "there will be no conflict. The Duke of Lumbridge wants",
                        "to meet your ruler to sign it.",
                    ]);
                    this.player_lines(host, &l)?;
                    next(host, this)?;
                }
                3 => {
                    file_npc(host, this, &["I will summon Ur-tag, our headman, at once."])?;
                    next(host, this)?;
                }
                4 => {
                    this.end(host)?;
                    let p = this.player().ok_or(Error::Null)?;
                    Host::lost_tribe_cutscene_start(host, &p)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
