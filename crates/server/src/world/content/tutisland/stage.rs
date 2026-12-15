//! `TutorialStage` (load, hideTabs, the progress bar, the hint icons) and
//! `TutorialDialogs` (`sendStageDialog` and `TutorialDialogPreserver`).
use super::{HINT_ICON, Kept, Receiver, STAGE, Tab, TeleportType, TutorialHost, design, stage_of};
use crate::world::{
    content::{self, Attr},
    dialogue::{self as d, NodeHandle, Result, text},
    dialogue_dsl::{self, CloseHook},
};

/// `TutorialDialogPreserver`'s name (a Kotlin `object` hook).
pub const PRESERVER: &str = "TutorialDialogPreserver";
/// `Components.TUTORIAL_PROGRESS_371`.
pub const PROGRESS: i32 = 371;
/// `HintIconManager.MAXIMUM_SIZE`.
pub const HINT_SLOTS: i32 = 8;
/// The varbit of the flashing tab (`setVarbit(player, 3756, n)`).
pub const FLASH_VARBIT: i32 = 3756;
/// The receivers `load(login = true)` hooks, in order (before the
/// preserver).
pub const RECEIVERS: [Receiver; 6] = [
    Receiver::Button,
    Receiver::Interaction,
    Receiver::Resource,
    Receiver::UseWith,
    Receiver::Fire,
    Receiver::Kill,
];
/// `NPCs.RAW_SHRIMPS_317`.
const RAW_SHRIMPS: i32 = 317;

/// One step of a stage of `TutorialStage.load`, in the original's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// ContentAPI `lock(player, 10)`.
    Lock,
    /// ContentAPI `teleport(player, Location.create(3094, 3107, 0))`.
    Teleport,
    /// `hideTabs(player, login)`.
    Hide,
    /// `CharacterDesign.open(player)`.
    Design,
    /// Stage 0's unclosable "Getting started" message, then
    /// `runTask(player, 10) { sendStageDialog(player, 0) }`.
    GettingStarted,
    /// `interfaceManager.openTab(Component(id))`.
    Tab(i32),
    /// `setVarbit(player, 3756, value)`.
    Flash(i32),
    /// `setVarp(player, 406, value)`.
    Bar(i32),
    /// `removeHintIcon(player)`.
    RemoveHint,
    /// `registerHintIcon(player, Repository.findNPC(id)!!)`.
    HintNpc(i32),
    /// `registerHintIcon(player, Location.create(x, y, z), height)`.
    HintAt(i32, i32, i32, i32),
    /// `sendStageDialog(player, stage)`.
    Dialog,
    /// ContentAPI `stopWalk(player)`.
    StopWalk,
    /// `player.locks.lockMovement(100000)`.
    LockMovement,
    /// `player.locks.unlockMovement()`.
    UnlockMovement,
    /// Stage 32's `Pulse(3)`: stage 33 set and loaded.
    Pulse33,
    /// Stage 45's `runTask(player, 10) { sendStageDialog(player, 45) }`,
    /// then (`.also`) hideTabs, removeHintIcon, the worn items tab, varbit 5
    /// and the unclosable "Worn interface" message.
    Worn,
    /// Stage 49's WeaponInterface extension (made when missing), opened.
    Weapon,
    /// `openTab(Component(player.spellBookManager.spellBook))`.
    SpellBook,
    /// `interfaceManager.restoreTabs()`.
    RestoreTabs,
}

use Step::*;

/// `TutorialStage.load`'s steps of each stage (none past 71).
fn steps(stage: i32) -> &'static [Step] {
    match stage {
        0 => &[Lock, Teleport, Hide, Design, GettingStarted],
        1 => &[Hide, Tab(261), Flash(12), RemoveHint, Dialog],
        2 => &[Flash(0), Hide, HintNpc(945), Dialog],
        3 => &[Hide, RemoveHint, HintAt(3098, 3107, 0, 125), Dialog],
        4 => &[Hide, RemoveHint, HintNpc(943), Dialog],
        5 => &[Hide, Tab(149), Flash(4), RemoveHint, Dialog],
        6 => &[Hide, Flash(4), Dialog],
        7 => &[Hide, RemoveHint, Dialog],
        8 | 9 => &[Hide, Dialog],
        10 => &[Hide, Tab(320), Flash(2), Dialog],
        11 => &[Hide, Flash(2), HintNpc(943), Dialog],
        12 => &[Hide, Bar(2), RemoveHint, HintNpc(952), Dialog],
        13 => &[Hide, RemoveHint, Dialog],
        14 | 15 => &[Hide, Dialog],
        16 => &[Hide, RemoveHint, HintAt(3089, 3091, 0, 75), Dialog],
        17 => &[Hide, RemoveHint, HintAt(3079, 3084, 0, 125), Dialog],
        18 => &[Hide, RemoveHint, HintNpc(942), Dialog],
        19 => &[Hide, RemoveHint, Dialog],
        20 => &[Hide, HintAt(3076, 3081, 0, 75), Dialog],
        21 => &[Hide, RemoveHint, Tab(187), Flash(14), Dialog],
        22 => &[Hide, Flash(0), HintAt(3073, 3090, 0, 125), Dialog],
        23 => &[
            Hide,
            Flash(13),
            RemoveHint,
            Tab(464),
            StopWalk,
            LockMovement,
            Dialog,
        ],
        24 => &[Hide, Flash(0), LockMovement, Dialog],
        25 => &[Hide, Dialog],
        26 => &[Hide, HintNpc(949), UnlockMovement, Dialog],
        27 => &[Hide, RemoveHint, HintNpc(949), Dialog],
        28 => &[Hide, Flash(0), Dialog],
        29 => &[
            Hide,
            RemoveHint,
            Flash(0),
            HintAt(3088, 3119, 0, 15),
            Dialog,
        ],
        30 => &[Hide, RemoveHint, Flash(0), HintNpc(948), Dialog],
        31 => &[Hide, RemoveHint, HintAt(3076, 9504, 0, 50), Dialog],
        32 => &[Hide, RemoveHint, Dialog, Pulse33],
        33 => &[Hide, RemoveHint, HintAt(3086, 9501, 0, 50), Dialog],
        34 => &[Hide, RemoveHint, HintNpc(948), Dialog],
        35 => &[Hide, RemoveHint, HintAt(3076, 9504, 0, 50), Dialog],
        36 => &[Hide, RemoveHint, Dialog],
        37 => &[Hide, HintAt(3086, 9501, 0, 50), Dialog],
        38 => &[Hide, RemoveHint, HintAt(3079, 9496, 0, 75), Dialog],
        39 => &[Dialog],
        40 => &[Hide, RemoveHint, HintNpc(948), Dialog],
        41 => &[Hide, RemoveHint, HintAt(3083, 9499, 0, 50), Dialog],
        42 => &[Hide, RemoveHint, Dialog],
        43 => &[Hide, HintAt(3095, 9502, 0, 75), Dialog],
        44 => &[Hide, RemoveHint, HintNpc(944), Dialog],
        45 => &[Hide, RemoveHint, Worn],
        46 => &[Hide, Flash(0), Dialog],
        47 => &[Hide, RemoveHint, HintNpc(944), Dialog],
        48 => &[Hide, RemoveHint, Dialog],
        49 => &[Hide, Flash(1), Weapon, Dialog],
        50 => &[Hide, Flash(0), HintAt(3111, 9518, 0, 75), Dialog],
        51 => &[Hide, RemoveHint, HintNpc(86), Dialog],
        52 => &[Hide, Dialog],
        53 => &[Hide, RemoveHint, HintNpc(944), Dialog],
        54 => &[Hide, Dialog],
        55 => &[Hide, RemoveHint, HintAt(3111, 9526, 0, 50), Dialog],
        56 => &[Hide, RemoveHint, HintAt(3122, 3124, 0, 50), Dialog],
        57 => &[Hide, RemoveHint, HintAt(3125, 3124, 0, 75), Dialog],
        58 => &[Hide, RemoveHint, HintNpc(947), Dialog],
        59 => &[Hide, RemoveHint, HintAt(3130, 3124, 0, 75), Dialog],
        60 => &[Hide, RemoveHint, HintNpc(954), Dialog],
        61 => &[Hide, RemoveHint, Tab(271), Flash(6), Dialog],
        62 => &[Hide, RemoveHint, HintNpc(954), Dialog],
        63 => &[Hide, RemoveHint, Tab(550), Flash(9), Dialog],
        64 => &[Hide, Flash(10), Tab(551), Tab(589), Dialog],
        65 => &[Hide, Flash(0), HintNpc(954), Dialog],
        66 => &[Hide, RemoveHint, HintAt(3122, 3102, 0, 75), Dialog],
        67 => &[Hide, RemoveHint, HintNpc(946), Dialog],
        68 => &[Hide, RemoveHint, SpellBook, Flash(7), Dialog],
        69 => &[Hide, RemoveHint, Flash(0), HintNpc(946), Dialog],
        70 => &[Hide, RemoveHint, HintNpc(41), Dialog],
        71 => &[RemoveHint, RestoreTabs, HintNpc(946), Dialog],
        _ => &[],
    }
}

/// `TutorialStage.load(player, stage, login)`.
pub fn load<H: TutorialHost>(h: &mut H, p: &NodeHandle, stage: i32, login: bool) -> Result<()> {
    if login {
        for receiver in RECEIVERS {
            h.tutorial_hook(p, receiver)?;
        }
        dialogue_dsl::Host::hook_dialogue_closed(h, p, preserver())?;
        h.tutorial_open_overlay(p, PROGRESS)?;
        let dispatch = d::Host::dispatch(h, p)?;
        d::Host::send_interface_config(h, dispatch, PROGRESS, 4, true)?;
    }
    update_progress_bar(h, p)?;
    for &step in steps(stage) {
        match step {
            Lock => h.tutorial_lock(p, 10)?,
            Teleport => h.tutorial_teleport(p, [3094, 3107, 0], TeleportType::Instant)?,
            Hide => hide_tabs(h, p, login)?,
            Design => design::open(h, p)?,
            GettingStarted => {
                let lines = [
                    "",
                    "Getting started",
                    "Please take a moment to design your character.",
                    "",
                ];
                let c = plane(h, p, "", &lines)?;
                unclosable(h, p, c)?;
                h.tutorial_run_task(p, 10, Kept::StageDialog(stage))?;
            }
            Tab(id) => h.tutorial_open_tab(p, super::Tab::Id(id))?,
            Flash(value) => content::Services::set_varbit(h, p, FLASH_VARBIT, value, false)?,
            Bar(value) => content::Services::set_varp(h, p, 406, value, false)?,
            RemoveHint => remove_hint_icon(h, p)?,
            HintNpc(id) => {
                let npc = h.tutorial_find_npc(id)?.ok_or(d::Error::Null)?;
                let slot = h.tutorial_hint_npc(p, &npc)?;
                content::Services::api_set_attribute(h, p, HINT_ICON, Attr::Int(slot))?;
            }
            HintAt(x, y, z, height) => {
                let free = h.tutorial_hint_free_slot(p)?;
                let slot = h.tutorial_hint_at(p, [x, y, z], free, height)?;
                content::Services::api_set_attribute(h, p, HINT_ICON, Attr::Int(slot))?;
            }
            Dialog => send_stage_dialog(h, p, stage)?,
            StopWalk => h.tutorial_stop_walk(p)?,
            LockMovement => h.tutorial_lock_movement(p, 100000)?,
            UnlockMovement => h.tutorial_unlock_movement(p)?,
            Pulse33 => h.tutorial_submit_pulse(p, 3, Kept::Stage33)?,
            Worn => {
                h.tutorial_run_task(p, 10, Kept::StageDialog(stage))?;
                hide_tabs(h, p, login)?;
                remove_hint_icon(h, p)?;
                h.tutorial_open_tab(p, super::Tab::Id(387))?;
                content::Services::set_varbit(h, p, FLASH_VARBIT, 5, false)?;
                let lines = [
                    "You can see what items you are wearing in the worn equipment",
                    "to the left of the screen, with their combined statistics on the",
                    "right. Let's add something. Left click your dagger to 'wield' it.",
                    "",
                ];
                let c = plane(h, p, "Worn interface", &lines)?;
                unclosable(h, p, c)?;
            }
            Weapon => {
                weapon_extension(h, p)?;
                h.tutorial_open_tab(p, super::Tab::Weapon)?;
            }
            SpellBook => h.tutorial_open_tab(p, super::Tab::SpellBook)?,
            RestoreTabs => h.tutorial_restore_tabs(p)?,
        }
    }
    Ok(())
}

/// What a kept pulse or run task does when it runs.
pub fn run_kept<H: TutorialHost>(h: &mut H, p: &NodeHandle, kept: Kept) -> Result<()> {
    match kept {
        Kept::LoginLoad => {
            let stage = stage_of(h, p)?;
            load(h, p, stage, true)
        }
        Kept::Stage33 => {
            content::Services::api_set_attribute(h, p, STAGE, Attr::Int(33))?;
            load(h, p, 33, false)
        }
        Kept::StageDialog(stage) => send_stage_dialog(h, p, stage),
    }
}

/// `getExtension(WeaponInterface)`, made and added when missing.
fn weapon_extension<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    if !h.tutorial_weapon_extension(p)? {
        h.tutorial_new_weapon_extension(p)?;
    }
    Ok(())
}

/// The tabs `hideTabs` opens past each stage, in order (past 46 the
/// WeaponInterface extension is made, not opened; past 68 the spell book).
const TABS: [(i32, i32); 7] = [
    (2, 261),
    (5, 149),
    (10, 320),
    (21, 187),
    (23, 464),
    (28, 274),
    (45, 387),
];

/// `TutorialStage.hideTabs(player, login)`.
pub fn hide_tabs<H: TutorialHost>(h: &mut H, p: &NodeHandle, login: bool) -> Result<()> {
    let stage = stage_of(h, p)?;
    // `interfaceManager.tabs` is an array of 15: never empty.
    if login {
        h.tutorial_tabs(p)?;
        let all: Vec<i32> = (0..=13).collect();
        h.tutorial_remove_tabs(p, &all)?;
    }
    for (past, id) in TABS {
        if stage > past {
            h.tutorial_open_tab(p, Tab::Id(id))?;
        }
    }
    if stage > 46 {
        weapon_extension(h, p)?;
    }
    if stage > 61 {
        h.tutorial_open_tab(p, Tab::Id(271))?;
    }
    if stage > 63 {
        h.tutorial_open_tab(p, Tab::Id(550))?;
    }
    if stage > 64 {
        h.tutorial_open_tab(p, Tab::Id(551))?;
        h.tutorial_open_tab(p, Tab::Id(589))?;
    }
    if stage > 68 {
        h.tutorial_open_tab(p, Tab::SpellBook)?;
    }
    Ok(())
}

/// `updateProgressBar`: the percent (truncated) and the bar's twenty
/// steps (plus one) of the stage out of 71.
pub fn progress(stage: i32) -> (i32, i32) {
    if stage == 0 {
        return (0, 0);
    }
    let percent = ((stage as f64 / 71.0) * 100.0) as i32;
    (percent, ((percent as f64 / 100.0) * 20.0) as i32 + 1)
}

fn update_progress_bar<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    let stage = stage_of(h, p)?;
    let (percent, bar) = progress(stage);
    content::Services::set_varp(h, p, 406, bar, false)?;
    h.tutorial_interface_text(p, &format!("{percent}% Done"), PROGRESS, 1)
}

/// `TutorialStage.removeHintIcon(player)`: the slot in `tutorial:hinticon`
/// (`player.getAttribute(key, -1)`), removed when it is a slot.
pub fn remove_hint_icon<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    let slot = match content::Services::attribute(h, p, HINT_ICON)? {
        None => -1,
        Some(Attr::Int(slot)) => slot,
        Some(_) => return Err(d::Error::Cast),
    };
    if !(0..HINT_SLOTS).contains(&slot) {
        return Ok(());
    }
    content::Services::remove_attribute_key(h, p, HINT_ICON)?;
    h.tutorial_hint_remove(p, slot)
}

/// `Component.setUnclosable(player, c)`: `close_c_` set, then the close
/// event (a null component fails there).
pub fn unclosable<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    c: Option<H::Component>,
) -> Result<()> {
    match c {
        Some(c) => dialogue_dsl::api::set_unclosable(h, Some(p), &c),
        None => {
            dialogue_dsl::Host::set_value(h, p, "close_c_", dialogue_dsl::Value::Bool(true))?;
            Err(d::Error::Null)
        }
    }
}

fn plane<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    title: &str,
    lines: &[&str],
) -> Result<Option<H::Component>> {
    let interpreter = d::Host::interpreter(h, p)?.ok_or(d::Error::Null)?;
    let lines = content::java_plugin::lines(lines);
    interpreter.send_plane_message_with_blue_title(h, Some(text(title)), &lines)
}

/// `TutorialDialogPreserver`: on every DialogueCloseEvent of its player,
/// `sendStageDialog(entity)`; it stays hooked.
pub fn preserver<H: TutorialHost>() -> CloseHook<H> {
    CloseHook::object(PRESERVER, preserve::<H>)
}

/// `TutorialDialogPreserver.process`: `sendStageDialog(entity)`, the stage
/// read from `tutorial:stage`.
pub fn preserve<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    let stage = stage_of(h, p)?;
    send_stage_dialog(h, p, stage)
}

// ------------------------------------------------------------ the messages

/// Which of the interpreter's two senders a stage's message uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `sendPlaneMessageWithBlueTitle` (372).
    Plane,
    /// `sendScrollMessageWithBlueTitle` (421).
    Scroll,
}

/// One piece of a line built at the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S {
    Text(&'static str),
    /// `settings!!.name` (`GameWorld.settings`).
    ServerName,
    /// `if (player.appearance.isMale) "he" else "she"`.
    HeShe,
}

/// A title or line of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum L {
    Text(&'static str),
    Parts(&'static [S]),
}

/// One stage's message (`sendStageDialog`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    pub kind: Kind,
    pub title: L,
    pub lines: &'static [L],
}

fn render<H: TutorialHost>(h: &mut H, p: &NodeHandle, line: &L) -> Result<String> {
    match line {
        L::Text(t) => Ok((*t).to_owned()),
        L::Parts(parts) => {
            let mut out = String::new();
            for part in *parts {
                match part {
                    S::Text(t) => out.push_str(t),
                    S::ServerName => {
                        let name = content::Services::settings_name(h)?.ok_or(d::Error::Null)?;
                        out.push_str(&String::from_utf16_lossy(&name));
                    }
                    S::HeShe => {
                        let male = h.tutorial_appearance_male(p)?;
                        out.push_str(if male { "he" } else { "she" });
                    }
                }
            }
            Ok(out)
        }
    }
}

/// `sendStageDialog(player, stage)`: the stage's message (nothing past
/// 71), made unclosable; at stage 14, without raw shrimps, the second
/// message is shown (and made unclosable) before the first is.
pub fn send_stage_dialog<H: TutorialHost>(h: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    let Some(message) = message(stage) else {
        return Ok(());
    };
    let c = send(h, p, &message)?;
    if stage == 14 && !content::Services::api_in_inventory(h, p, RAW_SHRIMPS, 1)? {
        let second = Message {
            kind: Kind::Plane,
            title: L::Text("Cooking your shrimp"),
            lines: &[
                L::Text("Now right click on the shrimp and select the use option. Next,"),
                L::Text("left click on the fire you just lit. If while doing this you look in"),
                L::Text("the top left of the screen, you will see the instruction that"),
                L::Text("you're giving your character."),
            ],
        };
        let c2 = send(h, p, &second)?;
        unclosable(h, p, c2)?;
    }
    match c {
        Some(c) => dialogue_dsl::api::set_unclosable(h, Some(p), &c),
        None => Ok(()),
    }
}

/// The message sent: the interpreter read, then the title and each line
/// built in order.
fn send<H: TutorialHost>(h: &mut H, p: &NodeHandle, m: &Message) -> Result<Option<H::Component>> {
    let interpreter = d::Host::interpreter(h, p)?.ok_or(d::Error::Null)?;
    let title = render(h, p, &m.title)?;
    let mut lines = Vec::new();
    for line in m.lines {
        lines.push(render(h, p, line)?);
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let lines = content::java_plugin::lines(&refs);
    match m.kind {
        Kind::Plane => {
            interpreter.send_plane_message_with_blue_title(h, Some(text(&title)), &lines)
        }
        Kind::Scroll => {
            interpreter.send_scroll_message_with_blue_title(h, Some(text(&title)), &lines)
        }
    }
}

/// `sendStageDialog`'s message of each stage (`None` past 71).
pub fn message(stage: i32) -> Option<Message> {
    match stage {
        0 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Getting started"),
            lines: &[
                L::Text("To start the tutorial use your left mouse button to click on the"),
                L::Parts(&[
                    S::Text(""),
                    S::ServerName,
                    S::Text(" Guide in this room. He is indicated by a flashing"),
                ]),
                L::Text("yellow arrow above his head. If you can't see him, use your"),
                L::Text("keyboard's arrow keys to rotate the view."),
            ],
        }),
        1 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text(""),
                L::Text("Game options"),
                L::Text("Please click on the flashing spanner icon found at the bottom"),
                L::Text("right of your screen. This will display your game options."),
            ],
        }),
        2 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Game Options"),
            lines: &[
                L::Text("In the interface, you can now see a variety of options such as"),
                L::Text("screen brightness, sound and music volume and whether you"),
                L::Text("want to accept aid from other player's or not. Don't worry"),
                L::Text("about these too much for now; they will become easier as you"),
                L::Parts(&[
                    S::Text("explore the game. Talk to the "),
                    S::ServerName,
                    S::Text(" Guide to continue."),
                ]),
            ],
        }),
        3 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Interacting with scenery"),
            lines: &[
                L::Text("You can interact with many items of scenery by simply clicking"),
                L::Text("on them. Right clicking will also give more options. Feel free to"),
                L::Text("try it with the things in this room, then click on the door"),
                L::Text("indicated with the yellow arrow to go though to the next"),
                L::Text("instructor."),
            ],
        }),
        4 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Moving around"),
            lines: &[
                L::Text("Follow the path to find the next instructor. Clicking on the"),
                L::Text("ground will walk you to that point. You can also navigate by"),
                L::Text("clicking on the minimap in the top-right corner of your screen."),
                L::Text("Talk to Survival Expert by the pond to continue the tutorial."),
            ],
        }),
        5 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Viewing the items that you were given."),
            lines: &[
                L::Text("Click on the flashing backpack icon to the right-hand side of"),
                L::Text("the main window to view your inventory. Your inventory is a list"),
                L::Text("of everything you have in your backpack."),
                L::Text(""),
            ],
        }),
        6 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Cut down a tree"),
            lines: &[
                L::Text("You can click on the backpack icon at any time to view the"),
                L::Text("items that you currently have in your inventory. You will see"),
                L::Text("that you now have an axe in your inventory. Use this to get"),
                L::Text("some logs by clicking on one of the trees in the area."),
            ],
        }),
        7 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Please wait."),
            lines: &[
                L::Text(""),
                L::Text("Your character is now attempting to cut down the tree. Sit back"),
                L::Parts(&[
                    S::Text("for a moment while "),
                    S::HeShe,
                    S::Text(" does all the hard work."),
                ]),
                L::Text(""),
            ],
        }),
        8 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Making a fire"),
            lines: &[
                L::Text("Well done! You managed to cut some logs from the tree! Next,"),
                L::Text("use the tinderbox in your inventory to light the logs."),
                L::Text("First click on the tinderbox to 'use' it."),
                L::Text("Then click on the logs in your inventory to light them."),
            ],
        }),
        9 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Please wait."),
            lines: &[
                L::Text(""),
                L::Text("Your character is now attempting to light the fire."),
                L::Text("This should only take a few seconds."),
                L::Text(""),
            ],
        }),
        10 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("You gained some experience."),
            lines: &[
                L::Text(""),
                L::Text("Click on the flashing bar graph icon near the inventory button"),
                L::Text("to see your skill state."),
                L::Text(""),
            ],
        }),
        11 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Your skill stats"),
            lines: &[
                L::Text("Here you will see how good your skills are. As you move your"),
                L::Text("mouse over any of the icons in this tab, the small yellow popup"),
                L::Text("box will show you the exact amount of experience you have"),
                L::Text(
                    "and how much is needed to get to the next level. Speak to the survival guide.",
                ),
            ],
        }),
        12 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Catch some shrimp"),
            lines: &[
                L::Text("Click on the bubbling fishing spot, indicated by the flashing"),
                L::Text("arrow. Remember, you can check your inventory by clicking the"),
                L::Text("backpack icon."),
                L::Text(""),
            ],
        }),
        13 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Please wait."),
            lines: &[
                L::Text(""),
                L::Text("This should only take a few seconds."),
                L::Text("As you gain Fishing experience you'll find that there are many"),
                L::Text("types of fish and many ways to catch them."),
            ],
        }),
        14 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Cooking your shrimp"),
            lines: &[
                L::Text("Now you have caught some shrimp, let's cook it. First light a"),
                L::Text("fire: chop down a tree and then use the tinderbox on the logs."),
                L::Text("If you've lost your axe or tinderbox Brynna will give you"),
                L::Text("another."),
            ],
        }),
        15 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Burning your shrimp"),
            lines: &[
                L::Text("You have just burnt your first shrimp. This is normal. As you"),
                L::Text("get more experience in Cooking you will burn stuff less often."),
                L::Text("Let's try cooking without burning it this time. First catch some"),
                L::Text("more shrimp, then use them on a fire."),
            ],
        }),
        16 => Some(Message {
            kind: Kind::Plane,
            title: L::Parts(&[
                S::Text("Well done, you've just cooked your first "),
                S::ServerName,
                S::Text(" meal."),
            ]),
            lines: &[
                L::Text("If you'd like a recap on anything you've learnt so far, speak to"),
                L::Text("the Survival Expert. You can now move on to the next"),
                L::Text("instructor. Click on the gate shown and follow the path."),
                L::Text("Remember, you can move the camera with the arrow keys."),
            ],
        }),
        17 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Find your next instructor"),
            lines: &[
                L::Text("Follow the path until you get to the door with the yellow arrow"),
                L::Text("above it. Click on the door to open it. Notice the mini map in the"),
                L::Text("top right; this shows a top down view of the area around you."),
                L::Text("This can also be used for navigation."),
            ],
        }),
        18 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Find your next instructor"),
            lines: &[
                L::Text("Talk to the chef indicated. He will teach you the more advanced"),
                L::Text("aspects of Cooking such as combining ingredients. He will also"),
                L::Text("teach you about your Music Player."),
                L::Text(""),
            ],
        }),
        19 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Making dough"),
            lines: &[
                L::Text("This is the base for many of the meals. To make dough we must"),
                L::Text("mix flour and water. First, right click the bucket of water and"),
                L::Text("select use, then left click on the pot of flour."),
                L::Text(""),
            ],
        }),
        20 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Cooking dough"),
            lines: &[
                L::Text("Now you have made dough, you can cook it. To cook the dough,"),
                L::Text("use it with the range shown by the arrow. If you lose your"),
                L::Text("dough, talk to Lev - he will give you more ingredients."),
                L::Text(""),
            ],
        }),
        21 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Cooking dough"),
            lines: &[
                L::Text("Well done! Your first loaf of bread. As you gain experience in"),
                L::Text("Cooking, you will be able to make other things like pies, cakes"),
                L::Text("and even kebabs. Now you've got the hang of cooking, let's"),
                L::Text("move on. Click on the flashing icon in the bottom right to see"),
                L::Text("the flashing icon in the bottom right to see the Music Player."),
            ],
        }),
        22 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("The Music Player"),
            lines: &[
                L::Text("From this interface you can control the music that is played."),
                L::Text("As you explore the world and complete quests, more of the"),
                L::Text("tunes will become unlocked. Once you've examined this menu,"),
                L::Text("use the next door to continue. If you need a recap on anything"),
                L::Text("you've learnt so far, speak to the Master Chef."),
            ],
        }),
        23 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Emotes"),
            lines: &[
                L::Text(""),
                L::Text("Now how about showing some feelings? You will see a flashing"),
                L::Text("icon in the shape of a person. Click on that to access your"),
                L::Text("emotes."),
            ],
        }),
        24 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Emotes"),
            lines: &[
                L::Text("For those situations where words don't quite describe how you feel try"),
                L::Text("an emote. Go ahead try one out! You might notice that some of the"),
                L::Text("emotes are grey and cannot be used now. Don't worry! As you"),
                L::Text(
                    "progress further into the game you'll gain access to all sorts of things.",
                ),
            ],
        }),
        25 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Running"),
            lines: &[
                L::Text(""),
                L::Text("It's only a short distance to the next guide."),
                L::Text("Why not try running there? To do this, click on the run icon"),
                L::Text("next to the minimap."),
            ],
        }),
        26 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Run to the next guide"),
            lines: &[
                L::Text("Now that you have the run button turned on, follow the path"),
                L::Text("until you come to the end. You may notice that the number on"),
                L::Text("the button goes down. This is your run energy. If your run"),
                L::Text("energy reaches zero, you'll stop running. Click on the door to"),
                L::Text("pass through it."),
            ],
        }),
        27 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Talk with the Quest Guide."),
            lines: &[
                L::Text(""),
                L::Text("He will tell you all about quests."),
                L::Text(""),
                L::Text(""),
            ],
        }),
        28 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Your Quest Journal"),
            lines: &[
                L::Text(""),
                L::Text("This is your Quest Journal, a list of all the quests in the game."),
                L::Text("Talk to the Quest Guide again for an explanation."),
                L::Text(""),
            ],
        }),
        29 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text("Moving on"),
                L::Text("It's time to enter some caves. Click on the ladder to go down to"),
                L::Text("the next area."),
                L::Text(""),
            ],
        }),
        30 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Mining and Smithing"),
            lines: &[
                L::Text(""),
                L::Text("Next let's get you a weapon, or more to the point, you can"),
                L::Text("make your first weapon yourself. Don't panic, the Mining"),
                L::Text("Instructor will help you. Talk to him and he'll tell you all about it."),
            ],
        }),
        31 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Prospecting"),
            lines: &[
                L::Text("To prospect a mineable rock, just right click it and select the"),
                L::Text("'prospect rock' option. This will tell you the type of ore you can"),
                L::Text("mine from it. Try it now on one of the rocks indicated."),
                L::Text(""),
            ],
        }),
        32 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Please wait."),
            lines: &[
                L::Text(""),
                L::Text("Your character is now attempting to prospect the rock. This"),
                L::Text("should only take a few seconds."),
                L::Text(""),
            ],
        }),
        33 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("It's tin."),
            lines: &[
                L::Text(""),
                L::Text("So now you know there's tin in the grey rocks, try prospecting the"),
                L::Text("brown ones next."),
                L::Text(""),
            ],
        }),
        34 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("It's copper."),
            lines: &[
                L::Text(""),
                L::Text("Talk to the Mining Instructor to find out about these types of"),
                L::Text("ore and how you can mine them."),
                L::Text("He'll even give you the required tools."),
            ],
        }),
        35 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Mining"),
            lines: &[
                L::Text(""),
                L::Text("It's quite simple really. All you need to do is right click on the"),
                L::Text("rock and select 'mine' You can only mine when you have a"),
                L::Text("pickaxe. So give it a try: first mine one tin ore."),
            ],
        }),
        36 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Please wait."),
            lines: &[
                L::Text(""),
                L::Text("Your character is now attempting to mine the rock."),
                L::Text("This should only take a few seconds."),
                L::Text(""),
            ],
        }),
        37 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Mining"),
            lines: &[
                L::Text(""),
                L::Text("Now you have some tin ore you just need some copper ore,"),
                L::Text("then you'll have all you need to create a bronze bar. As you"),
                L::Text("did before right click on the copper rock and select 'mine'."),
            ],
        }),
        38 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Smelting"),
            lines: &[
                L::Text("You should now have both some copper and tin ore. So let's"),
                L::Text("smelt them to make a bronze bar. To do this, right click on"),
                L::Text("either tin or copper ore and select use then left click on the"),
                L::Text("furnace. Try it now."),
            ],
        }),
        39 | 40 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("You've made a bronze bar!"),
            lines: &[
                L::Text(""),
                L::Text("Speak to the Mining Instructor and he'll show you how to make"),
                L::Text("it into a weapon."),
                L::Text(""),
            ],
        }),
        41 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Smithing a dagger"),
            lines: &[
                L::Text("To smith you'll need a hammer - like the one you were given by"),
                L::Text("Dezzick - access to an anvil like the one with the arrow over it"),
                L::Text("and enough metal bars to make what you are trying to smith."),
                L::Text("To start the process, use the bar on one of the anvils."),
            ],
        }),
        42 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Smithing a dagger."),
            lines: &[
                L::Text("Now you have the Smithing menu open, you will see a list of all"),
                L::Text("the things you can make. Only the dagger can be made at your"),
                L::Text("skill level; this is shown by the white text under it. You'll need"),
                L::Text("to select the dagger to continue."),
            ],
        }),
        43 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("You've finished in this area."),
            lines: &[
                L::Text(""),
                L::Text("So let's move on. Go through the gates shown by the arrow."),
                L::Text("Remember, you may need to move the camera to see your"),
                L::Text("surroundings. Speak to the guide for a recap at any time."),
            ],
        }),
        44 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Combat"),
            lines: &[
                L::Text(""),
                L::Text("In this area you will find out about combat with swords and"),
                L::Text("bows. Speak to the guide and he will tell you all about it."),
                L::Text(""),
            ],
        }),
        45 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Wielding weapons"),
            lines: &[
                L::Text(""),
                L::Text("You now have access to a new interface. Click on the flashing"),
                L::Text("icon of a man, the one to the right of your backpack icon."),
                L::Text(""),
            ],
        }),
        46 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("This is your worn inventory."),
            lines: &[
                L::Text("From here you can see what items you have equipped. Let's"),
                L::Text("get one of those slots filled, go back to your inventory and"),
                L::Text("right click your dagger, select wield from the menu."),
                L::Text(""),
            ],
        }),
        47 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("You're now holding your dagger."),
            lines: &[
                L::Text("Clothes, armour, weapons and many other items are equipped"),
                L::Text("like this. You can unequip items by clicking on the item in the"),
                L::Text("worn equipment. You can close this window by clicking on the"),
                L::Text("small 'x' in the top-right hand corner. Speak to the Combat"),
                L::Text("Instructor."),
            ],
        }),
        48 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Unequipping items."),
            lines: &[
                L::Text("In your worn inventory panel, right click on the dagger and"),
                L::Text("select the remove option from the drop down list. After you've"),
                L::Text("unequipped the dagger, wield the sword and shield. As you"),
                L::Text("pass the mouse over an item you will see its name appear at"),
                L::Text("the top left of the screen."),
            ],
        }),
        49 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Combat interface."),
            lines: &[
                L::Text(""),
                L::Text("Click on the flashing crossed swords icon to see the combat"),
                L::Text("interface."),
                L::Text(""),
            ],
        }),
        50 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("This is your combat interface."),
            lines: &[
                L::Text("From this interface you can select the type of attack your"),
                L::Text("character will use. Different monsters have different"),
                L::Text("weaknesses. If you hover your mouse over the buttons, you"),
                L::Text("will see the type of XP you will receive when using each type of"),
                L::Text("attack. Now you have the tools needed for battle why not slay"),
                L::Text("some rats. Click on the gates indicated to continue."),
            ],
        }),
        51 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Attacking"),
            lines: &[
                L::Text("To attack the rat, click it and select the attack option. You"),
                L::Text("will then walk over to it and start hitting it."),
                L::Text(""),
                L::Text(""),
            ],
        }),
        52 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Sit back and watch."),
            lines: &[
                L::Text("While you are fighting you will see a bar over your head. The"),
                L::Text("bar shows how much health you have left. Your opponent will"),
                L::Text("have one too. You will continue to attack the rat until it's dead"),
                L::Text("or you do something else."),
            ],
        }),
        53 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Well done, you've made your first kill!"),
            lines: &[
                L::Text(""),
                L::Text("Pass through the gate and talk to the Combat Instructor; he"),
                L::Text("will give you your next task."),
                L::Text(""),
            ],
        }),
        54 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Rat ranging"),
            lines: &[
                L::Text("Now you have a bow and some arrows. Before you can use"),
                L::Text("them you'll need to equip them. Once equipped with the"),
                L::Text("ranging gear try killing another rat. Remember: to attack, right"),
                L::Text("click on the monster and select attack."),
            ],
        }),
        55 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Moving on."),
            lines: &[
                L::Text("You have completed the tasks here. To move on, click on the"),
                L::Text("ladder shown. If you need to go over any of what you learnt"),
                L::Text("here, just talk to the Combat Instructor and he'll tell you what"),
                L::Text("he can."),
            ],
        }),
        56 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Banking."),
            lines: &[
                L::Text("Follow the path and you will come to the front of a building."),
                L::Parts(&[
                    S::Text("This is the 'Bank of "),
                    S::ServerName,
                    S::Text("' where you can store all your"),
                ]),
                L::Text("most valued items. To open your bank box just right click on an"),
                L::Text("open booth indicated and select 'use'."),
            ],
        }),
        57 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("This is your bank box."),
            lines: &[
                L::Text("You can store stuff here for safekeeping. If you die, anything"),
                L::Text("in your bank will be saved. To deposit something, right click it"),
                L::Text("and select 'Deposit-1'. Once you've had a good look, close the"),
                L::Text("window and move on through the door indicated."),
            ],
        }),
        58 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Financial advice"),
            lines: &[
                L::Text(""),
                L::Text("The guide here will tell you all about making cash. Just click on"),
                L::Text("him to hear what he's got to say."),
                L::Text(""),
            ],
        }),
        59 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text(""),
                L::Text("Continue through the next door."),
                L::Text(""),
                L::Text(""),
            ],
        }),
        60 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Prayer"),
            lines: &[
                L::Text("Follow the path to the chapel and enter it."),
                L::Text("Once inside talk to the monk. He'll tell you all about the Prayer"),
                L::Text("skill."),
                L::Text(""),
            ],
        }),
        61 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Your Prayer List"),
            lines: &[
                L::Text(""),
                L::Text("Click on the flashing icon to open the Prayer List."),
                L::Text(""),
                L::Text(""),
            ],
        }),
        62 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text("Your Prayer List"),
                L::Text(""),
                L::Text("Talk with Brother Brace and he'll tell you all about prayers."),
                L::Text(""),
            ],
        }),
        63 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text("Friends list"),
                L::Text("You should now see another new icon. Click on the flashing"),
                L::Text("smiling face to open your Friend List."),
                L::Text(""),
            ],
        }),
        64 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("This is your Friends List."),
            lines: &[
                L::Text(""),
                L::Text("This will be explained by Brother Brace shortly, but first click"),
                L::Text("on the other flashing face in the interface."),
                L::Text(""),
            ],
        }),
        65 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("This is your Ignore List."),
            lines: &[
                L::Text("The two lists, Friends and Ignore - can be very helpful for"),
                L::Text("keeping track of when your friends are online or for blocking"),
                L::Text("messages from people you simply don't like. Speak with"),
                L::Text("Brother Brace and he will tell you more."),
            ],
        }),
        66 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text("Your final instructor!"),
                L::Text("You're almost finished on tutorial island. Pass through the"),
                L::Text("door to find the path leading to your final instructor."),
                L::Text(""),
            ],
        }),
        67 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Your final instructor!"),
            lines: &[
                L::Text("Just follow the path to the Wizard's house, where you will be"),
                L::Text("shown how to cast spells. Just talk with the mage indicated to"),
                L::Text("find out more."),
                L::Text(""),
            ],
        }),
        68 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("Open up your final tab."),
            lines: &[
                L::Text(""),
                L::Text("Open up the Magic Spellbook tab by clicking on the flashing"),
                L::Text("icon next to the Prayer List tab you just learned about."),
                L::Text(""),
            ],
        }),
        69 => Some(Message {
            kind: Kind::Plane,
            title: L::Text(""),
            lines: &[
                L::Text("This is your spell list."),
                L::Text(""),
                L::Text("Ask the mage about it."),
                L::Text(""),
            ],
        }),
        70 => Some(Message {
            kind: Kind::Scroll,
            title: L::Text("Cast Wind Strike at a chicken."),
            lines: &[
                L::Text("Now you have the runes you should see the Wind Strike icon at the"),
                L::Text("top-left of your spellbook, second in from the left. Walk over"),
                L::Text("to the caged chickens, click the Wind Strike icon and then"),
                L::Text("select one of the chickens to cast it on. It may take several"),
                L::Text("tries."),
            ],
        }),
        71 => Some(Message {
            kind: Kind::Plane,
            title: L::Text("You have almost completed the tutorial!"),
            lines: &[
                L::Text(""),
                L::Text("All you need to do now is teleport to the mainland. Just speak"),
                L::Text("with Terrova and he'll tell you how to do that."),
                L::Text(""),
            ],
        }),
        _ => None,
    }
}
