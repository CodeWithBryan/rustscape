//! Tree Gnome Village's dialogue files (content/region/kandarin/quest/tree): BallistaDialogue,
//! CommanderMontaiDialogue, ElkoyDialogue (with its `travelCutscene`), KhazardWarlordDialogue, KingBolrenDialogue,
//! LieutenantSchepburDialogue, LocalGnomeDialogue, RemsaiDialogue and the three TrackerGnome dialogues. Each is a
//! plain `DialogueFile` that TreeGnomeVillageListeners opens with `openDialogue(player, File(), npc)` (the ballista's
//! "fire" without an NPC); the listener is a live-only binding (world/live/tree_gnome_village.rs).
//!
//! The pulses two files submit (Elkoy's escort through the maze, King Bolren's orb ceremony) are [`Host`] services:
//! the corpus records their submission; their bodies run in the live world only.
//!
//! Checked against fixtures/tree-gnome-village-dialogues (oracle/tree-gnome-village-dialogues: each file opened by the
//! listener kit's `openFile`, content::dialogue_files); docs/tree-gnome-village-dialogues.md has the scope.
use super::tree_gnome_village::{
    GNOME_AMULET, ORB_OF_PROTECTION, ORBS_OF_PROTECTION, TREE_GNOME_VILLAGE,
};
use crate::world::{
    content::{
        self, Attr,
        burthorpe::files::{self as f, player_of},
        everyday::{get_attribute_bool, get_attribute_int},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle, Result,
        START_DIALOGUE, text,
    },
};

/// The package of the files.
pub const PACKAGE: &str = "content.region.kandarin.quest.tree.";
/// `TreeGnomeVillage.mazeVillage` and `mazeEntrance`.
pub const MAZE_VILLAGE: [i32; 3] = [2515, 3159, 0];
pub const MAZE_ENTRANCE: [i32; 3] = [2504, 3192, 0];
/// `NPCs.ELKOY_5179`.
pub const ELKOY: i32 = 5179;
/// `Items.LOGS_1511`.
pub const LOGS: i32 = 1511;
/// The trackers' attributes and the x coordinate's (written with `/save:`, read without by the ballista).
pub const TRACKER: [&str; 3] = [
    "/save:treegnome:tracker1",
    "/save:treegnome:tracker2",
    "/save:treegnome:tracker3",
];
pub const XCOORD_SAVE: &str = "/save:treegnome:xcoord";
pub const XCOORD: &str = "treegnome:xcoord";

/// The services these files call beyond the dialogue library and ContentAPI.
pub trait Host: content::Services {
    /// ContentAPI `teleport(player, loc)` (INSTANT: the teleport location set, true).
    fn tgv_teleport(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<bool>;
    /// `npc.attack(player)` (KhazardWarlordDialogue's last page).
    fn tgv_attack(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `player.location` as [x, y, z] (Elkoy's side of the maze).
    fn tgv_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]>;
    /// `Pulser.submit(Pulse(0))` of ElkoyDialogue.travelCutscene: the fade out, then the teleport to `to` and the
    /// fade in two ticks later.
    fn tgv_submit_travel(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<()>;
    /// King Bolren's ceremony pulse built (its `spiritTree = getScenery(2543, 3168, 0)` field) and submitted
    /// (`Pulser.submit(Pulse(0))`): the walk, the gnomes' chant, the orbs' graphic and the tree's animation.
    fn tgv_submit_ceremony(&mut self, player: &NodeHandle) -> Result<()>;
}

/// The file of a simple or full class name, for content::dialogue_files and the live listener.
pub fn file<H: content::Host>(class: &str) -> Option<File<H>> {
    let name = class.strip_prefix(PACKAGE).unwrap_or(class);
    Some(match name {
        "BallistaDialogue" => File::new(Tgv::Ballista),
        "CommanderMontaiDialogue" => File::new(Tgv::Montai),
        "ElkoyDialogue" => File::new(Tgv::Elkoy),
        "KhazardWarlordDialogue" => File::new(Tgv::Warlord),
        "KingBolrenDialogue" => File::new(Tgv::Bolren),
        "LieutenantSchepburDialogue" => File::new(Tgv::Schepbur),
        "LocalGnomeDialogue" => File::new(Tgv::LocalGnome),
        "RemsaiDialogue" => File::new(Tgv::Remsai),
        "TrackerGnomeOneDialogue" => File::new(Tgv::Tracker1),
        "TrackerGnomeTwoDialogue" => File::new(Tgv::Tracker2),
        "TrackerGnomeThreeDialogue" => File::new(Tgv::Tracker3),
        _ => return None,
    })
}

/// The eleven files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tgv {
    Ballista,
    Montai,
    Elkoy,
    Warlord,
    Bolren,
    Schepbur,
    LocalGnome,
    Remsai,
    Tracker1,
    Tracker2,
    Tracker3,
}

impl Tgv {
    /// The simple class name.
    pub fn class(self) -> &'static str {
        match self {
            Tgv::Ballista => "BallistaDialogue",
            Tgv::Montai => "CommanderMontaiDialogue",
            Tgv::Elkoy => "ElkoyDialogue",
            Tgv::Warlord => "KhazardWarlordDialogue",
            Tgv::Bolren => "KingBolrenDialogue",
            Tgv::Schepbur => "LieutenantSchepburDialogue",
            Tgv::LocalGnome => "LocalGnomeDialogue",
            Tgv::Remsai => "RemsaiDialogue",
            Tgv::Tracker1 => "TrackerGnomeOneDialogue",
            Tgv::Tracker2 => "TrackerGnomeTwoDialogue",
            Tgv::Tracker3 => "TrackerGnomeThreeDialogue",
        }
    }
}

impl<H: content::Host> FileBody<H> for Tgv {
    fn class_name(&self) -> &str {
        self.class()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let mut d = D { this, button };
        match self {
            Tgv::Ballista => ballista(host, &mut d),
            Tgv::Montai => montai(host, &mut d),
            Tgv::Elkoy => elkoy(host, &mut d),
            Tgv::Warlord => warlord(host, &mut d),
            Tgv::Bolren => bolren(host, &mut d),
            Tgv::Schepbur => schepbur(host, &mut d),
            Tgv::LocalGnome => local_gnome(host, &mut d),
            Tgv::Remsai => remsai(host, &mut d),
            Tgv::Tracker1 => tracker_one(host, &mut d),
            Tgv::Tracker2 => tracker_two(host, &mut d),
            Tgv::Tracker3 => tracker_three(host, &mut d),
        }
    }
}

/// One handle call: the file and the button.
struct D<'a, H: content::Host> {
    this: &'a File<H>,
    button: i32,
}

impl<H: content::Host> D<'_, H> {
    fn p(&self) -> Result<NodeHandle> {
        player_of(self.this)
    }
    fn stage(&self, host: &mut H) -> Result<i32> {
        self.this.stage(host)
    }
    /// `stage++`.
    fn next(&self, host: &mut H) -> Result<()> {
        f::next(host, self.this)
    }
    /// `stage = to`.
    fn to(&self, host: &mut H, to: i32) -> Result<()> {
        f::goto(host, self.this, to)
    }
    /// `playerl(message)`.
    fn pl(&self, host: &mut H, m: &str) -> Result<()> {
        self.this.playerl_plain(host, Some(&text(m)))?;
        Ok(())
    }
    /// `npcl(expression, message)`.
    fn nl(&self, host: &mut H, x: F, m: &str) -> Result<()> {
        f::npcl(host, self.this, x, m)
    }
    /// `options(a, b)` (the default title).
    fn options(&self, host: &mut H, lines: &[&str]) -> Result<()> {
        self.this
            .options(host, &content::java_plugin::lines(lines), None)
    }
    /// ContentAPI `sendDialogue(player, message)`.
    fn dialogue(&self, host: &mut H, m: &str) -> Result<()> {
        let p = self.p()?;
        f::send_dialogue(host, &p, m)
    }
    /// `getQuestStage(player, Quests.TREE_GNOME_VILLAGE)`.
    fn quest_stage(&self, host: &mut H) -> Result<i32> {
        let p = self.p()?;
        quest_value(host, &p, TREE_GNOME_VILLAGE, QuestCall::ApiStage)
    }
    /// `setQuestStage(player, Quests.TREE_GNOME_VILLAGE, stage)`.
    fn set_quest_stage(&self, host: &mut H, stage: i32) -> Result<()> {
        let p = self.p()?;
        quest_value(host, &p, TREE_GNOME_VILLAGE, QuestCall::ApiSetStage(stage)).map(|_| ())
    }
    /// ContentAPI `inInventory(player, id, amount)`.
    fn held(&self, host: &mut H, id: i32, amount: i32) -> Result<bool> {
        let p = self.p()?;
        f::held(host, &p, id, amount)
    }
    /// ContentAPI `removeItem(player, id)` (the Int overload: the inventory).
    fn remove(&self, host: &mut H, id: i32) -> Result<bool> {
        let p = self.p()?;
        content::Services::api_remove_item(
            host,
            &p,
            content::ItemArg::Id(id),
            content::ApiContainer::Inventory,
        )
    }
    /// The two-option page's buttons: 1 and 2 (anything else does nothing).
    fn pick(&self) -> Option<bool> {
        match self.button {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        }
    }
}

/// `options(first, second).also { stage++ }`, then on the next page `when (buttonID)`: `playerl(first)` to `yes` or
/// `playerl(second)` to `no`.
fn two<H: content::Host>(host: &mut H, d: &D<'_, H>, first: &str, second: &str) -> Result<()> {
    d.options(host, &[first, second])?;
    d.next(host)
}
fn answer<H: content::Host>(
    host: &mut H,
    d: &D<'_, H>,
    (first, yes): (&str, i32),
    (second, no): (&str, i32),
) -> Result<()> {
    match d.pick() {
        Some(true) => {
            d.pl(host, first)?;
            d.to(host, yes)
        }
        Some(false) => {
            d.pl(host, second)?;
            d.to(host, no)
        }
        None => Ok(()),
    }
}

/// `BallistaDialogue`.
fn ballista<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    if quest_stage > 30 {
        if d.stage(host)? == START_DIALOGUE {
            d.dialogue(host, "The Khazard stronghold has already been breached.")?;
            d.to(host, END_DIALOGUE)?;
        }
    } else if quest_stage != 30 {
        return Ok(());
    }
    let p = d.p()?;
    let t1 = get_attribute_bool(host, &p, TRACKER[0], false)?;
    let t2 = get_attribute_bool(host, &p, TRACKER[1], false)?;
    let t3 = get_attribute_bool(host, &p, TRACKER[2], false)?;
    if t1 && t2 && t3 {
        match d.stage(host)? {
            0 => {
                d.pl(
                    host,
                    "That tracker gnome was a bit vague about the x coordinate! What could it be?",
                )?;
                d.next(host)?;
            }
            1 => {
                let interpreter = d.this.interpreter().ok_or(Error::Null)?;
                interpreter.send_options(
                    host,
                    Some(text("Enter the x-coordinate of the stronghold")),
                    &content::java_plugin::lines(&["0001", "0002", "0003", "0004"]),
                )?;
                d.next(host)?;
            }
            2 => {
                d.dialogue(
                    host,
                    "You entered the height and y coordinates you got from the tracker gnomes.",
                )?;
                let answer = get_attribute_int(host, &p, XCOORD, 1)?;
                if d.button == answer {
                    d.dialogue(
                        host,
                        "The huge spear flies through the air and screams down directly into the Khazard stronghold. A deafening crash echoes over the battlefield as the front entrance is reduced to rubble.",
                    )?;
                    d.set_quest_stage(host, 31)?;
                } else {
                    d.dialogue(
                        host,
                        "The huge spear completely misses the Khazard stronghold!",
                    )?;
                }
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else {
        match d.stage(host)? {
            0 => {
                d.dialogue(host, "You enter some random coordinates.")?;
                d.next(host)?;
            }
            1 => {
                d.dialogue(
                    host,
                    "The huge spear completely misses the Khazard stronghold!",
                )?;
                d.next(host)?;
            }
            2 => {
                d.pl(
                    host,
                    "I've got no hope of hitting the stronghold without knowing any of the coordinates. Maybe I should ask Montai's tracker gnomes for more coordinates.",
                )?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// A walk of lines, each `line.also { stage++ }` and the last `stage = END_DIALOGUE`, by the file's stage.
#[derive(Clone, Copy)]
enum L {
    P(&'static str),
    N(F, &'static str),
    /// `npcl(message)` (no expression).
    Nd(&'static str),
}
fn say<H: content::Host>(host: &mut H, d: &D<'_, H>, line: L) -> Result<()> {
    match line {
        L::P(m) => d.pl(host, m),
        L::N(x, m) => d.nl(host, x, m),
        L::Nd(m) => d.this.npcl_plain(host, Some(&text(m))).map(drop),
    }
}
/// The same walk, each line `stage++` (a walk that leads to an options page).
fn lines_on<H: content::Host>(host: &mut H, d: &D<'_, H>, walk: &[L]) -> Result<()> {
    let stage = d.stage(host)?;
    let Some(&line) = usize::try_from(stage).ok().and_then(|s| walk.get(s)) else {
        return Ok(());
    };
    say(host, d, line)?;
    d.next(host)
}
fn lines<H: content::Host>(host: &mut H, d: &D<'_, H>, walk: &[L]) -> Result<()> {
    let stage = d.stage(host)?;
    let Some(&line) = usize::try_from(stage).ok().and_then(|s| walk.get(s)) else {
        return Ok(());
    };
    say(host, d, line)?;
    if stage as usize + 1 == walk.len() {
        d.to(host, END_DIALOGUE)
    } else {
        d.next(host)
    }
}

use F::{
    OldBowsHeadSad as Bows, OldDistressed as Distressed, OldHappy as Happy, OldLaugh1 as Laugh,
};
use F::{OldNormal as N, OldSad as Sad};

/// `CommanderMontaiDialogue`.
fn montai<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    let stage = d.stage(host)?;
    match quest_stage {
        10 => match stage {
            0..=6 => lines_on(
                host,
                d,
                &[
                    L::P("Hello."),
                    L::N(N, "Hello traveller, are you here to help or just to watch?"),
                    L::P("I've been sent by King Bolren to retrieve the orb of protection."),
                    L::N(N, "Excellent we need all the help we can get."),
                    L::N(
                        N,
                        "I'm Commander Montai. The orb is in the Khazard stronghold to the north, but until we weaken their defences we can't get close.",
                    ),
                    L::P("What can I do?"),
                    L::N(
                        N,
                        "Firstly we need to strengthen our own defences. We desperately need wood to make more battlements, once the battlements are gone it's all over. Six loads of normal logs should do it.",
                    ),
                ],
            )?,
            7 => two(
                host,
                d,
                "Ok, I'll gather some wood.",
                "Sorry, I no longer want to be involved.",
            )?,
            8 => answer(
                host,
                d,
                ("Ok, I'll gather some wood.", 10),
                ("Sorry, I no longer want to be involved.", 9),
            )?,
            9 => {
                d.nl(
                    host,
                    N,
                    "That's a shame, we could have done with your help.",
                )?;
                d.to(host, END_DIALOGUE)?;
            }
            10 => {
                d.nl(
                    host,
                    N,
                    "Please be as quick as you can, I don't know how much longer we can hold out.",
                )?;
                d.set_quest_stage(host, 20)?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        },
        20 => {
            if d.held(host, LOGS, 6)? {
                match stage {
                    0..=2 => lines_on(
                        host,
                        d,
                        &[
                            L::P("Hello."),
                            L::N(N, "Hello again, we're still desperate for wood soldier."),
                            L::P(
                                "I have some here. (You give six loads of logs to the commander.)",
                            ),
                        ],
                    )?,
                    3 => {
                        for _ in 1..=6 {
                            d.remove(host, LOGS)?;
                        }
                        d.set_quest_stage(host, 25)?;
                        d.nl(
                            host,
                            N,
                            "That's excellent, now we can make more defensive battlements. Give me a moment to organize the troops and then come speak to me. I'll inform you of our next phase of attack.",
                        )?;
                        d.to(host, END_DIALOGUE)?;
                    }
                    _ => {}
                }
            } else {
                lines(
                    host,
                    d,
                    &[
                        L::P("Hello."),
                        L::N(
                            N,
                            "Hello again, we're still desperate for wood soldier. We need six loads of normal logs.",
                        ),
                        L::P("I'll see what I can do."),
                        L::N(N, "Thank you."),
                    ],
                )?
            }
        }
        25 => match stage {
            0..=7 => lines_on(
                host,
                d,
                &[
                    L::P("How are you doing Montai?"),
                    L::N(
                        N,
                        "We're hanging in there soldier. For the next phase of our attack we need to breach their stronghold.",
                    ),
                    L::N(
                        N,
                        "The ballista can break through the stronghold wall, and then we can advance and seize back the orb.",
                    ),
                    L::P("So what's the problem?"),
                    L::N(
                        N,
                        "From this distance we can't get an accurate enough shot. We need the correct coordinates of the stronghold for a direct hit. I've sent out three tracker gnomes to gather them.",
                    ),
                    L::P("Have they returned?"),
                    L::N(
                        N,
                        "I'm afraid not, and we're running out of time. I need you to go into the heart of the battlefield, find the trackers, and bring back the coordinates.",
                    ),
                    L::N(N, "Do you think you can do it?"),
                ],
            )?,
            8 => two(
                host,
                d,
                "No, I've had enough of your battle.",
                "I'll try my best.",
            )?,
            9 => answer(
                host,
                d,
                ("No, I've had enough of your battle.", 10),
                ("I'll try my best.", 11),
            )?,
            10 => {
                d.nl(host, N, "I understand, this isn't your fight.")?;
                d.to(host, END_DIALOGUE)?;
            }
            11 => {
                d.nl(host, N, "Thank you, you're braver than most.")?;
                d.next(host)?;
            }
            12 => {
                d.nl(
                    host,
                    N,
                    "I don't know how long I will be able to hold out. Once you have the coordinates come back and fire the ballista right into those monsters.",
                )?;
                d.next(host)?;
            }
            13 => {
                d.nl(
                    host,
                    N,
                    "If you can retrieve the orb and bring safety back to my people, none of the blood spilled on this field will be in vain.",
                )?;
                d.set_quest_stage(host, 30)?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        },
        30 => lines(
            host,
            d,
            &[
                L::P("Hello."),
                L::N(
                    N,
                    "Hello warrior. We need the coordinates for a direct hit from the ballista.",
                ),
                L::N(
                    N,
                    "Once you have a direct hit you will be able to enter the stronghold and retrieve the orb.",
                ),
            ],
        )?,
        31 => {
            if d.held(host, ORB_OF_PROTECTION, 1)? {
                lines(
                    host,
                    d,
                    &[
                        L::P("I have the orb of protection."),
                        L::N(Happy, "Incredible, for a human you really are something."),
                        L::P("Thanks... I think!"),
                        L::N(
                            N,
                            "I'll stay here with my troops and try and hold Khazard's men back. You return the orb to the gnome village. Go as quick as you can, the village is still unprotected.",
                        ),
                    ],
                )?
            } else {
                lines(
                    host,
                    d,
                    &[
                        L::P("I've breached the stronghold."),
                        L::N(
                            N,
                            "I saw, that was a beautiful sight. The Khazard troops didn't know what hit them.",
                        ),
                        L::N(
                            N,
                            "Now is the time to retrieve the orb. It's all in your hands. I'll be praying for you.",
                        ),
                    ],
                )?
            }
        }
        0 => {}
        _ => lines(
            host,
            d,
            &[
                L::P("Hello Montai, how are you?"),
                L::N(
                    N,
                    "I'm ok, this battle is going to take longer to win than I expected. The Khazard troops won't give up even without the orb.",
                ),
                L::P("Hang in there."),
            ],
        )?,
    }
    Ok(())
}

/// `ElkoyDialogue.travelCutscene(player, location)`: "Elkoy escorts you through the maze...", then the pulse.
pub fn travel_cutscene<H: content::Host>(host: &mut H, p: &NodeHandle, to: [i32; 3]) -> Result<()> {
    f::send_dialogue(host, p, "Elkoy escorts you through the maze...")?;
    Host::tgv_submit_travel(host, p, to)
}

/// ContentAPI `sendNPCDialogue(player, npc, msg, expr)` (`hide` false):
/// `dialogueInterpreter.sendDialogues(npc, expr, hide, *splitLines(msg))`.
fn npc_dialogue<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    npc: i32,
    x: F,
    m: &str,
) -> Result<()> {
    let lines = crate::world::dialogue_dsl::split(&text(m))?;
    let interpreter = crate::world::dialogue::Host::interpreter(host, p)?.ok_or(Error::Null)?;
    interpreter.send_dialogues(host, npc, x.animation_id(), false, &lines)?;
    Ok(())
}

/// `ElkoyDialogue`.
fn elkoy<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    let p = d.p()?;
    let loc_y = Host::tgv_location(host, &p)?[1];
    let village = loc_y > 3161;
    let follow = if village { "village" } else { "exit" };
    let show = format!("Would you like me to show you the way to the {follow}?");
    let stage = d.stage(host)?;
    if d.held(host, ORBS_OF_PROTECTION, 1)? && !village {
        match stage {
            0 => {
                d.pl(host, "Hello Elkoy. I have the orb.")?;
                d.next(host)?;
            }
            1 => {
                d.nl(
                    host,
                    Happy,
                    "Take it to King Bolren, I'm sure he'll be pleased to see you.",
                )?;
                d.next(host)?;
            }
            2 => two(
                host,
                d,
                "Alright, I'll do that.",
                "Can you guide me out of the maze now?",
            )?,
            3 => answer(
                host,
                d,
                ("Alright, I'll do that.", END_DIALOGUE),
                ("Can you guide me out of the maze now?", 4),
            )?,
            4 => {
                d.nl(
                    host,
                    N,
                    "If you like, but please take the orb to King Bolren soon.",
                )?;
                d.next(host)?;
            }
            5 => {
                travel_cutscene(host, &p, MAZE_ENTRANCE)?;
                d.next(host)?;
            }
            6 => {
                d.nl(host, N, "Here we are. Please don't lose the orb!")?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if d.held(host, ORB_OF_PROTECTION, 1)? {
        match stage {
            0 => {
                d.pl(host, "Hello Elkoy.")?;
                d.next(host)?;
            }
            1 => {
                d.nl(host, N, "You're back! And the orb?")?;
                d.next(host)?;
            }
            2 => {
                d.pl(host, "I have it here.")?;
                d.next(host)?;
            }
            3 => {
                if village {
                    d.nl(
                        host,
                        N,
                        "You're our saviour. Please return it to the village and we are all saved. Would you like me to show you the way to the village?",
                    )?;
                    d.next(host)?;
                } else {
                    d.nl(
                        host,
                        N,
                        "Take the orb to King Bolren, I'm sure he'll be pleased to see you.",
                    )?;
                    d.to(host, END_DIALOGUE)?;
                }
            }
            4 => two(host, d, "Yes please.", "No thanks Elkoy.")?,
            5 => answer(host, d, ("Yes please.", 7), ("No thanks Elkoy.", 6))?,
            6 => {
                d.nl(host, N, "Ok then, take care.")?;
                d.to(host, END_DIALOGUE)?;
            }
            7 => {
                travel_cutscene(host, &p, MAZE_VILLAGE)?;
                d.next(host)?;
            }
            8 => {
                d.nl(
                    host,
                    N,
                    "Here we are. Take the orb to King Bolren, I'm sure he'll be pleased to see you.",
                )?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if d.held(host, ORBS_OF_PROTECTION, 1)? || quest_stage == 100 {
        match stage {
            0 => {
                d.pl(host, "Hello Elkoy.")?;
                d.next(host)?;
            }
            1 => {
                d.nl(host, Happy, "You truly are a hero.")?;
                d.next(host)?;
            }
            2 => {
                d.pl(host, "Thanks.")?;
                d.next(host)?;
            }
            3 => {
                d.nl(
                    host,
                    N,
                    "You saved us by defeating the warlord. I'm humbled and wish you well.",
                )?;
                d.next(host)?;
            }
            4 => {
                d.nl(host, N, &show)?;
                d.next(host)?;
            }
            5 => two(host, d, "Yes please.", "No thanks Elkoy.")?,
            6 => answer(host, d, ("Yes please.", 8), ("No thanks Elkoy.", 7))?,
            7 => {
                d.nl(host, N, "Ok then, take care.")?;
                d.to(host, END_DIALOGUE)?;
            }
            8 => {
                if village {
                    travel_cutscene(host, &p, MAZE_VILLAGE)?;
                    d.to(host, 10)?;
                } else {
                    travel_cutscene(host, &p, MAZE_ENTRANCE)?;
                    d.next(host)?;
                }
            }
            9 => {
                d.nl(host, N, "Here we are. Have a safe journey.")?;
                d.to(host, END_DIALOGUE)?;
            }
            10 => {
                d.nl(host, N, "Here we are. Feel free to have a look around.")?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if quest_stage == 0 {
        lines(
            host,
            d,
            &[
                L::P("Hello there."),
                L::N(N, "Hello, welcome to our maze. I'm Elkoy the tree gnome."),
                L::P("I haven't heard of your sort."),
                L::N(
                    Sad,
                    "There's not many of us left. Once you could find tree gnomes anywhere in the world, now we hide in small groups to avoid capture.",
                ),
                L::P("Capture from whom?"),
                L::N(
                    N,
                    "Tree gnomes have been hunted for so called 'fun' since as long as I can remember.",
                ),
                L::N(
                    N,
                    "Our main threat nowadays are General Khazard's troops. They know no mercy, but are also very dense. They'll never find their way through our maze.",
                ),
                L::N(N, "Have fun."),
            ],
        )?;
    } else if (1..=39).contains(&quest_stage) {
        match stage {
            0 => {
                d.nl(
                    host,
                    Distressed,
                    "Oh my! The orb, they have the orb. We're doomed.",
                )?;
                d.next(host)?;
            }
            1 => {
                d.pl(host, "Perhaps I'll be able to get it back for you.")?;
                d.next(host)?;
            }
            2 => {
                d.nl(host, N, &show)?;
                d.next(host)?;
            }
            3 => two(host, d, "Yes please.", "No thanks Elkoy.")?,
            4 => answer(host, d, ("Yes please.", 6), ("No thanks Elkoy.", 5))?,
            5 => {
                d.nl(host, N, "Ok then, take care.")?;
                d.to(host, END_DIALOGUE)?;
            }
            6 => {
                travel_cutscene(host, &p, if village { MAZE_VILLAGE } else { MAZE_ENTRANCE })?;
                d.next(host)?;
            }
            7 => {
                d.nl(host, N, "Here we are. I hope you get the orb back soon.")?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if quest_stage == 40 {
        match stage {
            0 => {
                d.pl(host, "Hello Elkoy.")?;
                d.next(host)?;
            }
            1 => {
                d.nl(
                    host,
                    N,
                    "Did you hear? Khazard's men have pillaged the village! They slaughtered many, and took the other orbs in an attempt to lead us out of the maze. When will the misery end?",
                )?;
                d.next(host)?;
            }
            2 => {
                d.nl(host, N, &show)?;
                d.next(host)?;
            }
            3 => two(host, d, "Yes please.", "No thanks Elkoy.")?,
            4 => answer(host, d, ("Yes please.", 6), ("No thanks Elkoy.", 5))?,
            5 => {
                d.nl(host, N, "Ok then, take care.")?;
                d.to(host, END_DIALOGUE)?;
            }
            6 => {
                if village {
                    travel_cutscene(host, &p, MAZE_VILLAGE)?;
                    d.to(host, 8)?;
                } else {
                    travel_cutscene(host, &p, MAZE_ENTRANCE)?;
                    d.next(host)?;
                }
            }
            7 => {
                d.nl(
                    host,
                    N,
                    "Please try to get our orbs back for us, otherwise the village is doomed!",
                )?;
                d.to(host, END_DIALOGUE)?;
            }
            8 => {
                d.nl(
                    host,
                    N,
                    "Here we are. Despite what has happened here, I hope you feel welcome.",
                )?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// `KhazardWarlordDialogue`.
fn warlord<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    if quest_stage == 31 {
        lines(
            host,
            d,
            &[
                L::P("Hello there."),
                L::Nd("You think you're so clever. You know nothing!"),
                L::P("What?"),
                L::Nd("I'll crush you and those pesky little green men!"),
            ],
        )?;
    } else if quest_stage == 40 {
        let stage = d.stage(host)?;
        if stage == 5 {
            d.this.npcl_plain(
                host,
                Some(&text(
                    "Ha, you really think you stand a chance? I'll crush you.",
                )),
            )?;
            let npc = d.this.npc().ok_or(Error::Null)?;
            let p = d.p()?;
            Host::tgv_attack(host, &npc, &p)?;
            d.to(host, END_DIALOGUE)?;
        } else if stage < 5 {
            lines_on(
                host,
                d,
                &[
                    L::P("You there, stop!"),
                    L::Nd("Go back to your pesky little green friends."),
                    L::P("I've come for the orbs."),
                    L::Nd(
                        "You're out of your depth traveller. These orbs are part of a much larger picture.",
                    ),
                    L::P("They're stolen goods, now give them here!"),
                ],
            )?;
        }
    }
    Ok(())
}

/// `KingBolrenDialogue`.
fn bolren<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    let p = d.p()?;
    let stage = d.stage(host)?;
    if quest_stage < 10 {
        match stage {
            0..=4 => lines_on(
                host,
                d,
                &[
                    L::P("Hello."),
                    L::N(
                        N,
                        "Well hello stranger. My name's Bolren, I'm the king of the tree gnomes.",
                    ),
                    L::N(
                        N,
                        "I'm surprised you made it in, maybe I made the maze too easy.",
                    ),
                    L::P("Maybe."),
                    L::N(
                        N,
                        "I'm afraid I have more serious concerns at the moment. Very serious.",
                    ),
                ],
            )?,
            5 => two(host, d, "I'll leave you to it then.", "Can I help at all?")?,
            6 => answer(
                host,
                d,
                ("I'll leave you to it then.", 7),
                ("Can I help at all?", 8),
            )?,
            7 => {
                d.nl(host, N, "Ok, take care.")?;
                d.to(host, END_DIALOGUE)?;
            }
            8..=14 => {
                let walk = [
                    L::N(N, "I'm glad you asked."),
                    L::N(
                        Sad,
                        "The truth is my people are in grave danger. We have always been protected by the Spirit Tree. No creature of dark can harm us while its three orbs are in place.",
                    ),
                    L::N(
                        Sad,
                        "We are not a violent race, but we fight when we must. Many gnomes have fallen battling the dark forces of Khazard to the North.",
                    ),
                    L::N(
                        Sad,
                        "We became desperate, so we took one orb of protection to the battlefield. It was a foolish move.",
                    ),
                    L::N(
                        N,
                        "Khazard troops seized the orb. Now we are completely defenceless.",
                    ),
                    L::P("How can I help?"),
                    L::N(
                        N,
                        "You would be a huge benefit on the battlefield. If you would go there and try to retrieve the orb, my people and I will be forever grateful.",
                    ),
                ];
                say(host, d, walk[(stage - 8) as usize])?;
                d.next(host)?;
            }
            15 => two(
                host,
                d,
                "I would be glad to help.",
                "I'm sorry but I won't be involved.",
            )?,
            16 => answer(
                host,
                d,
                ("I would be glad to help.", 18),
                ("I'm sorry but I won't be involved.", 17),
            )?,
            17 => {
                d.nl(host, N, "Ok then, travel safe.")?;
                d.to(host, END_DIALOGUE)?;
            }
            18 => {
                d.nl(
                    host,
                    N,
                    "Thank you. The battlefield is to the north of the maze. Commander Montai will inform you of their current situation.",
                )?;
                d.next(host)?;
            }
            19 => {
                d.nl(host, N, "That is if he's still alive.")?;
                d.next(host)?;
            }
            20 => {
                d.nl(
                    host,
                    N,
                    "My assistant shall guide you out. Good luck friend, try your best to return the orb.",
                )?;
                d.next(host)?;
            }
            21 => {
                Host::tgv_teleport(host, &p, MAZE_ENTRANCE)?;
                npc_dialogue(
                    host,
                    &p,
                    ELKOY,
                    N,
                    "We're out of the maze now. Please hurry, we must have the orb if we are to survive.",
                )?;
                d.set_quest_stage(host, 10)?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if quest_stage < 31 {
        lines(
            host,
            d,
            &[
                L::P("Hello Bolren."),
                L::N(
                    N,
                    "Hello traveller, we must retrieve the orb. It's being held by Khazard troops north of here.",
                ),
                L::P("Ok, I'll try my best."),
            ],
        )?;
    } else if quest_stage == 31 {
        if d.held(host, ORB_OF_PROTECTION, 1)? {
            match stage {
                0..=11 => lines_on(
                    host,
                    d,
                    &[
                        L::P("I have the orb."),
                        L::N(Distressed, "Oh my... The misery, the horror!"),
                        L::P("King Bolren, are you OK?"),
                        L::N(
                            Distressed,
                            "Thank you traveller, but it's too late. We're all doomed.",
                        ),
                        L::P("What happened?"),
                        L::N(
                            Distressed,
                            "They came in the night. I don't know how many, but enough.",
                        ),
                        L::P("Who?"),
                        L::N(
                            Distressed,
                            "Khazard troops. They slaughtered anyone who got in their way. Women, children, my wife.",
                        ),
                        L::P("I'm sorry."),
                        L::N(Bows, "They took the other orbs, now we are defenceless."),
                        L::P("Where did they take them?"),
                        L::N(
                            N,
                            "They headed north of the stronghold. A warlord carries the orbs.",
                        ),
                    ],
                )?,
                12 => two(
                    host,
                    d,
                    "I will find the warlord and bring back the orbs.",
                    "I'm sorry but I can't help.",
                )?,
                13 => answer(
                    host,
                    d,
                    ("I will find the warlord and bring back the orbs.", 15),
                    ("I'm sorry but I can't help.", 14),
                )?,
                14 => {
                    d.nl(host, N, "I understand, this isn't your battle.")?;
                    d.to(host, END_DIALOGUE)?;
                }
                15 => {
                    d.nl(
                        host,
                        N,
                        "You are brave, but this task will be tough even for you. I wish you the best of luck. Once again you are our only hope.",
                    )?;
                    d.next(host)?;
                }
                16 => {
                    d.nl(
                        host,
                        N,
                        "I will safeguard this orb and pray for your safe return. My assistant will guide you out.",
                    )?;
                    d.next(host)?;
                }
                17 => {
                    if d.remove(host, ORB_OF_PROTECTION)? {
                        Host::tgv_teleport(host, &p, MAZE_ENTRANCE)?;
                        d.set_quest_stage(host, 40)?;
                        npc_dialogue(host, &p, ELKOY, N, "Good luck friend.")?;
                    }
                    d.to(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else {
            lines(
                host,
                d,
                &[
                    L::P("Hello Bolren."),
                    L::N(N, "Do you have the orb?"),
                    L::P("No, I'm afraid not."),
                    L::N(N, "Please, we must have the orb if we are to survive."),
                ],
            )?;
        }
    } else if quest_stage == 40 {
        if d.held(host, ORBS_OF_PROTECTION, 1)? {
            match stage {
                0..=6 => lines_on(
                    host,
                    d,
                    &[
                        L::P("Bolren, I have returned."),
                        L::N(N, "You made it back! Do you have the orbs?"),
                        L::P("I have them here."),
                        L::N(
                            Happy,
                            "Hooray, you're amazing. I didn't think it was possible but you've saved us.",
                        ),
                        L::N(
                            N,
                            "Once the orbs are replaced we will be safe once more. We must begin the ceremony immediately.",
                        ),
                        L::P("What does the ceremony involve?"),
                        L::N(
                            N,
                            "The spirit tree has looked over us for centuries. Now we must pay our respects.",
                        ),
                    ],
                )?,
                7 => {
                    d.dialogue(
                        host,
                        "The gnomes begin to chant. Meanwhile, King Bolren holds the orbs of protection out in front of him.",
                    )?;
                    d.next(host)?;
                }
                8 => {
                    Host::tgv_submit_ceremony(host, &p)?;
                    if d.remove(host, ORBS_OF_PROTECTION)? {
                        d.set_quest_stage(host, 99)?;
                    }
                    d.to(host, 0)?;
                }
                _ => {}
            }
        } else {
            lines(
                host,
                d,
                &[
                    L::P("Bolren, I have returned."),
                    L::N(N, "You made it back! Do you have the orbs?"),
                    L::P("No, I'm afraid not."),
                    L::N(N, "Please, we must have the orb if we are to survive."),
                ],
            )?;
        }
    } else if quest_stage == 99 {
        match stage {
            0..=4 => lines_on(
                host,
                d,
                &[
                    L::N(
                        N,
                        "Now at last my people are safe once more. We can live in peace again.",
                    ),
                    L::P("I'm pleased I could help."),
                    L::N(N, "You are modest brave traveller."),
                    L::N(
                        N,
                        "Please, for your efforts take this amulet. It's made from the same sacred stone as the orbs of protection. It will help keep you safe on your journeys.",
                    ),
                    L::P("Thank you King Bolren."),
                ],
            )?,
            5 => {
                d.nl(
                    host,
                    N,
                    "The tree has many other powers, some of which I cannot reveal. As a friend of the gnome people, I can now allow you to use the tree's magic to teleport to other trees grown from related seeds.",
                )?;
                quest_value(host, &p, TREE_GNOME_VILLAGE, QuestCall::ApiFinish)?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    } else if quest_value(host, &p, TREE_GNOME_VILLAGE, QuestCall::ApiIsComplete)? != 0 {
        match stage {
            0 => {
                d.pl(host, "Hello again Bolren.")?;
                d.next(host)?;
            }
            1 => {
                d.nl(host, N, "Well hello, it's good to see you again.")?;
                let has =
                    content::Services::api_has_an_item(host, &p, &[GNOME_AMULET], false, false)?
                        .is_some();
                d.to(host, if has { END_DIALOGUE } else { 2 })?;
            }
            2 => {
                d.pl(host, "I've lost my amulet.")?;
                d.next(host)?;
            }
            3 => {
                d.nl(
                    host,
                    N,
                    "Oh dear. Here, take another. We are truly indebted to you.",
                )?;
                f::give(host, &p, GNOME_AMULET, 1)?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// `LieutenantSchepburDialogue`.
fn schepbur<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    lines(
        host,
        d,
        &[
            L::N(
                N,
                "Move into position lads! eh? Who are you and what do you want?",
            ),
            L::P("Who are you then?"),
            L::N(
                N,
                "Lieutenant Schepbur, commanding officer of the new Armoured Tortoise Regiment.",
            ),
            L::P("There's only two tortoises here, that's hardly a regiment."),
            L::N(
                N,
                "This is just the beginning! Gnome breeders and trainers are already working to expand the number of units. Soon we'll have hundreds of these beauties, nay thousands! And they will not only carry mages and",
            ),
            L::N(
                N,
                "archers but other fiendish weapons of destruction of gnome devising. An army of giant tortoises will march upon this battlefield and rain the fire of our wrath upon all our enemies! Nothing will be able to stop us!",
            ),
            L::P("Oooookayy...... I'll leave you to it then...."),
        ],
    )
}

/// `LocalGnomeDialogue`.
fn local_gnome<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    lines(
        host,
        d,
        &[
            L::P("Hello little man."),
            L::N(
                Laugh,
                "Little man stronger than big man. Hee hee, lardi dee, lardi da.",
            ),
        ],
    )
}

/// `RemsaiDialogue`.
fn remsai<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    const SAFE: &[L] = &[
        L::P("I've returned."),
        L::N(
            N,
            "You're back, well done brave adventurer. Now the orbs are safe we can perform the ritual for the spirit tree. We can live in peace once again.",
        ),
    ];
    if d.held(host, ORBS_OF_PROTECTION, 1)? {
        lines(host, d, SAFE)
    } else if d.held(host, ORB_OF_PROTECTION, 1)? {
        lines(
            host,
            d,
            &[
                L::P("Hello Remsai."),
                L::N(N, "Hello, did you find the orb?"),
                L::P("I have it here."),
                L::N(Happy, "You're our saviour."),
            ],
        )
    } else if quest_stage < 40 {
        lines(
            host,
            d,
            &[
                L::P("Hello Remsai."),
                L::N(N, "Hello, did you find the orb?"),
                L::P("No, I'm afraid not."),
                L::N(N, "Please, we must have the orb if we are to survive."),
            ],
        )
    } else if quest_stage == 40 {
        lines(
            host,
            d,
            &[
                L::P("Are you ok?"),
                L::N(
                    Distressed,
                    "Khazard's men came. Without the orb we were defenceless. They killed many and then took our last hope, the other orbs. Now surely we're all doomed. Without them the spirit tree is useless.",
                ),
            ],
        )
    } else {
        lines(host, d, SAFE)
    }
}

/// `TrackerGnomeOneDialogue`.
fn tracker_one<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    if quest_stage >= 40 {
        lines(
            host,
            d,
            &[
                L::P("Hello"),
                L::N(
                    Bows,
                    "When will this battle end? I feel like I've been fighting forever.",
                ),
            ],
        )
    } else if quest_stage > 30 {
        orb_or_breach(
            host,
            d,
            "Now we have the orb I'm much better. They won't stand a chance without it.",
        )
    } else if quest_stage == 30 {
        let stage = d.stage(host)?;
        if stage == 2 {
            d.dialogue(host, "The gnome tells you the height coordinate.")?;
            let p = d.p()?;
            content::Services::api_set_attribute(host, &p, TRACKER[0], Attr::Bool(true))?;
            d.next(host)
        } else {
            let walk = [
                L::P("Do you know the coordinates of the Khazard stronghold?"),
                L::N(N, "I managed to get one, although it wasn't easy."),
                L::P(""),
                L::P("Well done."),
                L::N(
                    N,
                    "The other two tracker gnomes should have the other coordinates if they're still alive.",
                ),
                L::P("OK, take care."),
            ];
            lines(host, d, &walk)
        }
    } else {
        Ok(())
    }
}

/// The trackers' pages after the breach: with the orb, `how` (`questStage > 30`).
fn orb_or_breach<H: content::Host>(host: &mut H, d: &D<'_, H>, how: &'static str) -> Result<()> {
    if d.held(host, ORB_OF_PROTECTION, 1)? {
        lines(host, d, &[L::P("How are you tracker?"), L::N(N, how)])
    } else {
        lines(
            host,
            d,
            &[
                L::P("Hello again."),
                L::N(
                    N,
                    "Well done, you've broken down their defences. This battle must be ours.",
                ),
            ],
        )
    }
}

/// `TrackerGnomeTwoDialogue`.
fn tracker_two<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    if quest_stage == 30 {
        let stage = d.stage(host)?;
        if stage == 5 {
            d.dialogue(host, "The gnome tells you the y coordinate.")?;
            let p = d.p()?;
            content::Services::api_set_attribute(host, &p, TRACKER[1], Attr::Bool(true))?;
            d.next(host)
        } else {
            lines(
                host,
                d,
                &[
                    L::P("Are you OK?"),
                    L::N(
                        Distressed,
                        "They caught me spying on the stronghold. They beat and tortured me.",
                    ),
                    L::N(
                        Laugh,
                        "But I didn't crack. I told them nothing. They can't break me!",
                    ),
                    L::P("I'm sorry little man."),
                    L::N(Laugh, "Don't be. I have the position of the stronghold!"),
                    L::P(""),
                    L::P("Well done."),
                    L::N(N, "Now leave before they find you and all is lost."),
                    L::P("Hang in there."),
                    L::N(N, "Go!"),
                ],
            )
        }
    } else if quest_stage >= 40 {
        lines(
            host,
            d,
            &[
                L::P("Hello"),
                L::N(
                    Distressed,
                    "When will this battle end? I feel like I've been locked up my whole life.",
                ),
            ],
        )
    } else if quest_stage > 30 {
        orb_or_breach(
            host,
            d,
            "Now we have the orb I'm much better. Soon my comrades will come and free me.",
        )
    } else {
        Ok(())
    }
}

/// TrackerGnomeThreeDialogue's `xcoordMap`.
fn xcoord_line(answer: i32) -> Option<&'static str> {
    Some(match answer {
        1 => "Less than my hands.",
        2 => "More than my head, less than my fingers.",
        3 => "More than we but less than our feet.",
        4 => "My legs and your legs.",
        _ => return None,
    })
}

/// `TrackerGnomeThreeDialogue`.
fn tracker_three<H: content::Host>(host: &mut H, d: &mut D<'_, H>) -> Result<()> {
    let quest_stage = d.quest_stage(host)?;
    if quest_stage == 30 {
        let stage = d.stage(host)?;
        let p = d.p()?;
        match stage {
            6 => {
                d.dialogue(host, "He's clearly lost the plot.")?;
                d.next(host)?;
            }
            10 => {
                let message = if get_attribute_int(host, &p, XCOORD, 0)? == 0 {
                    let answer =
                        content::rellekka::chieftan_brundt::Host::ft_kotlin_random(host, 1, 5)?;
                    let line = xcoord_line(answer);
                    d.this.npcl(host, Some(N), line.map(text).as_deref())?;
                    content::Services::api_set_attribute(host, &p, XCOORD_SAVE, Attr::Int(answer))?;
                    None
                } else {
                    Some(get_attribute_int(host, &p, XCOORD, 1)?)
                };
                if let Some(answer) = message {
                    d.this
                        .npcl(host, Some(N), xcoord_line(answer).map(text).as_deref())?;
                }
                d.next(host)?;
            }
            13 => {
                d.dialogue(host, "The toll of war has affected his mind.")?;
                d.next(host)?;
            }
            15 => {
                d.nl(host, Laugh, "All day we pray in the hay, hee hee.")?;
                content::Services::api_set_attribute(host, &p, TRACKER[2], Attr::Bool(true))?;
                d.to(host, END_DIALOGUE)?;
            }
            _ => {
                let walk = [
                    L::P("Are you OK?"),
                    L::N(Laugh, "OK? Who's OK? Not me! Hee hee!"),
                    L::P("What's wrong?"),
                    L::N(
                        Laugh,
                        "You can't see me, no one can. Monsters, demons, they're all around me!",
                    ),
                    L::P("What do you mean?"),
                    L::N(Laugh, "They're dancing, all of them, hee hee."),
                    L::P(""),
                    L::P("Do you have the coordinate for the Khazard stronghold?"),
                    L::N(N, "Who holds the stronghold?"),
                    L::P("What?"),
                    L::P(""),
                    L::P("You're mad"),
                    L::N(Laugh, "Dance with me, and Khazard's men are beat."),
                    L::P(""),
                    L::P("I'll pray for you little man."),
                ];
                lines_on(host, d, &walk)?;
            }
        }
        Ok(())
    } else if quest_stage == 31 {
        lines(
            host,
            d,
            &[
                L::P("Hello again."),
                L::N(
                    Bows,
                    "Don't talk to me, you can't see me. No one can, just the demons.",
                ),
            ],
        )
    } else if quest_stage > 31 {
        lines(
            host,
            d,
            &[
                L::P("Hello"),
                L::N(
                    N,
                    "I feel dizzy, where am I? Oh dear, oh dear I need some rest.",
                ),
                L::P("I think you do."),
            ],
        )
    } else {
        Ok(())
    }
}
