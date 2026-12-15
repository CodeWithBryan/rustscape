//! `TutorialMagicTutorDialogue` (Terrova, 946) and its
//! `TutorialMagicTutorDialogueFile`, a DialogueLabeller conversation: the
//! spell list (stages 67 to 70) and, at stage 71, the inauthentic options
//! (with `ServerConstants.XP_RATES` or `IRONMAN`) and the leave: the
//! tutorial complete, the player in Lumbridge with the starter items and
//! the receivers unhooked.
use super::{COMPLETE_SAVE, Kind, Receiver, STAGE, TeleportType, TutorialHost, stage, stage_of};
use crate::{
    player::ironman::Mode,
    world::{
        content::{
            self, Attr,
            listener::{self as l, Listener, Node, On},
        },
        content_api::api_files::java_double_string,
        dialogue::{self as d, Arg, NodeHandle, Result},
        dialogue_dsl::{
            self, ChatAnim, Dialogue,
            labeller::{self, Conversation, DialogueOption, Dsl},
            texts,
        },
    },
};
use std::sync::Arc;

/// The scanned listener class.
pub const CLASS: &str = "content.region.misc.tutisland.dialogue.TutorialMagicTutorDialogue";
/// `NPCs.MAGIC_INSTRUCTOR_946`.
pub const TERROVA: i32 = 946;
const AIR: i32 = 556;
const MIND: i32 = 558;
/// Where the leave sends the player.
pub const LUMBRIDGE: [i32; 3] = [3233, 3230, 0];

/// `STARTER_PACK`.
pub const STARTER_PACK: [(i32, i32); 18] = [
    (1351, 1),
    (590, 1),
    (303, 1),
    (315, 1),
    (1925, 1),
    (1931, 1),
    (2309, 1),
    (1265, 1),
    (1205, 1),
    (1277, 1),
    (1171, 1),
    (841, 1),
    (882, 25),
    (556, 25),
    (558, 15),
    (555, 6),
    (557, 4),
    (559, 2),
];
/// `STARTER_BANK`.
pub const STARTER_BANK: [(i32, i32); 1] = [(995, 25)];

/// The listener.
pub fn listener<H: TutorialHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`: `on(946, NPC, "talk-to")`.
pub fn define_listeners<H: TutorialHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        TERROVA,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )
}

/// The talk: nothing at stage 70 with both runes held (the player should
/// be casting); otherwise the file opened with a new NPC(946).
fn talk<H: TutorialHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    let stage = stage_of(host, player)?;
    if stage == 70
        && content::Services::api_in_inventory(host, player, AIR, 1)?
        && content::Services::api_in_inventory(host, player, MIND, 1)?
    {
        return Ok(true);
    }
    let npc = dialogue_dsl::Host::new_npc(host, TERROVA)?;
    let file = labeller::file(TutorialMagicTutorDialogueFile);
    dialogue_dsl::api::open_dialogue(host, player, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(true)
}

/// `TutorialMagicTutorDialogueFile`.
pub struct TutorialMagicTutorDialogueFile;

fn opt<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).skip_player(true))
}

/// `"${player?.skills?.experienceMultiplier}"`.
fn rate_text<H: TutorialHost>(h: &mut H, c: &Dsl<'_, H>) -> Result<String> {
    match c.file().player() {
        None => Ok("null".into()),
        Some(p) => Ok(java_double_string(h.tutorial_experience_multiplier(&p)?)),
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::None => "NONE",
        Mode::Standard => "STANDARD",
        Mode::Hardcore => "HARDCORE",
        Mode::Ultimate => "ULTIMATE",
    }
}

/// `"${player?.ironmanManager?.mode?.name?.toLowerCase()}"`.
fn mode_text<H: TutorialHost>(h: &mut H, c: &Dsl<'_, H>) -> Result<String> {
    let Some(p) = c.file().player() else {
        return Ok("null".into());
    };
    Ok(match h.ironman_mode(&p)? {
        None => "null".into(),
        Some(mode) => mode_name(mode).to_lowercase(),
    })
}

/// `player.dialogueInterpreter.sendDialogue(lines...)`.
fn say<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    lines: &d::Lines,
) -> Result<Option<H::Component>> {
    let interpreter = d::Host::interpreter(h, p)?.ok_or(d::Error::Null)?;
    interpreter.send_dialogue(h, Some(lines))
}

fn new_item<H: TutorialHost>(h: &mut H, id: i32, amount: i32) -> Result<H::Item> {
    dialogue_dsl::Host::new_item_amount(h, id, amount)
}

impl<H: TutorialHost> Conversation<H> for TutorialMagicTutorDialogueFile {
    fn class_name(&self) -> &str {
        "TutorialMagicTutorDialogueFile"
    }
    fn add_conversation(&self, h: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        // STARTER_PACK and STARTER_BANK, made on every pass.
        for (id, amount) in STARTER_PACK.iter().chain(&STARTER_BANK) {
            new_item(h, *id, *amount)?;
        }
        c.exec(h, |h, p, _| {
            match stage_of(h, p)? {
                67 => c.load_label(p, "hello"),
                69 => c.load_label(p, "spelllist"),
                70 => {
                    if !content::Services::api_in_inventory(h, p, AIR, 1)?
                        || !content::Services::api_in_inventory(h, p, MIND, 1)?
                    {
                        c.load_label(p, "givemorerunes");
                    } else {
                        c.goto("nowhere");
                    }
                }
                71 => c.load_label(p, "finishedtutorial"),
                _ => c.goto("nowhere"),
            }
            Ok(())
        })?;

        c.label(&["hello"]);
        c.player_lines(h, ChatAnim::Friendly, &texts(&["Hello."]), true)?;
        c.npc_lines(
            h,
            ChatAnim::Friendly,
            &texts(&[
                "Good day, newcomer. My name is Terrova. I'm here to tell you about Magic. Let's start by opening your spell list.",
            ]),
            true,
        )?;
        c.exec(h, |h, p, _| {
            content::Services::api_set_attribute(h, p, STAGE, Attr::Int(68))?;
            stage::load(h, p, 68, false)
        })?;

        c.label(&["spelllist"]);
        c.npc_lines(
            h,
            ChatAnim::Friendly,
            &texts(&[
                "Good. This is a list of your spells. Currently you can only cast one offensive spell called Wind Strike. Let's try it out on one of those chickens.",
            ]),
            true,
        )?;
        c.exec(h, |h, p, _| {
            content::Services::api_set_attribute(h, p, STAGE, Attr::Int(70))?;
            content::Services::api_add_item_or_drop(h, p, AIR, 15)?;
            content::Services::api_add_item_or_drop(h, p, MIND, 15)
        })?;
        let (air, mind) = (new_item(h, AIR, 1)?, new_item(h, MIND, 1)?);
        let gives = texts(&["Terrova gives you 15 air runes and 15 mind runes!"]);
        c.item2(h, &air, &mind, &gives, &[], true)?;
        c.exec(h, |h, p, _| stage::load(h, p, 70, false))?;

        c.label(&["givemorerunes"]);
        c.exec(h, |h, p, _| {
            content::Services::api_add_item_or_drop(h, p, AIR, 5)?;
            content::Services::api_add_item_or_drop(h, p, MIND, 5)
        })?;
        let (air, mind) = (new_item(h, AIR, 1)?, new_item(h, MIND, 1)?);
        let spare = texts(&["You receive some spare runes."]);
        c.item2(h, &air, &mind, &spare, &[], true)?;
        c.exec(h, |h, p, _| stage::load(h, p, 70, false))?;

        c.label(&["finishedtutorial"]);
        c.exec(h, |h, p, _| {
            if h.tutorial_xp_rates()? || h.tutorial_ironman_option()? {
                c.load_label(p, "talk about inauthentic");
            } else {
                c.load_label(p, "leave");
            }
            Ok(())
        })?;

        c.label(&["talk about inauthentic"]);
        let name = String::from_utf16_lossy(&content::Services::server_name(h)?);
        let line =
            format!("Alright, last thing. Are you interested in our inauthentic {name} features?");
        c.npc_lines(h, ChatAnim::Friendly, &texts(&[&line]), true)?;
        c.goto("inauthentic");

        c.label(&["inauthentic"]);
        let rate = rate_text(h, c)?;
        let xprate = Arc::new(
            DialogueOption::new("xprate", &format!("Change XP rate (current: {rate}x)"))
                .skip_player(true)
                .only_if(|h: &mut H, _, _| h.tutorial_xp_rates()),
        );
        let mode = mode_text(h, c)?;
        let ironman = Arc::new(
            DialogueOption::new("ironman", &format!("Set ironman mode (current: {mode})"))
                .skip_player(true)
                .only_if(|h: &mut H, _, _| h.tutorial_ironman_option()),
        );
        let ready = Arc::new(DialogueOption::new("leave", "I'm ready now."));
        c.options(h, &[xprate, ironman, ready], "Select an Option", true)?;

        c.label(&["xprate"]);
        let options = [
            opt("1.0x", "1.0x (default)"),
            opt("2.5x", "2.5x"),
            opt("5.0x", "5.0x"),
        ];
        let rate = rate_text(h, c)?;
        c.options(
            h,
            &options,
            &format!("Change XP rate (current: {rate}x)"),
            true,
        )?;
        for rate in [1.0, 2.5, 5.0] {
            let rate_text = java_double_string(rate);
            c.label(&[&format!("{rate_text}x")]);
            c.exec(h, |h, p, _| h.tutorial_set_experience_multiplier(p, rate))?;
            c.manual(h, true, |h, p, _| {
                let line = format!("You set your XP rate to: {rate_text}x.");
                say(h, p, &content::java_plugin::lines(&[&line]))
            })?;
            c.goto("inauthentic");
        }

        c.label(&["ironman"]);
        let options = [
            opt("NONE", "None (default)"),
            opt("STANDARD", "Standard"),
            opt("ULTIMATE", "Ultimate (no bank)"),
        ];
        let mode = mode_text(h, c)?;
        c.options(
            h,
            &options,
            &format!("Change ironman mode (current: {mode}x)"),
            false,
        )?;
        for mode in [Mode::None, Mode::Standard, Mode::Ultimate] {
            c.label(&[mode_name(mode)]);
            c.exec(h, |h, p, _| h.set_ironman_mode(p, Some(mode)))?;
            c.manual(h, true, |h, p, _| {
                let line = format!(
                    "You set your ironman mode to: {}.",
                    mode_name(mode).to_lowercase()
                );
                say(h, p, &content::java_plugin::lines(&[&line]))
            })?;
            c.exec(h, |h, p, _| {
                let none = h.ironman_mode(p)? == Some(Mode::None);
                c.load_label(p, if none { "inauthentic" } else { "ironwarning" });
                Ok(())
            })?;
        }

        c.label(&["ironwarning"]);
        c.manual(h, true, |h, p, _| {
            let warning = dialogue_dsl::text(
                "WARNING: You have selected an ironman mode. This is an uncompromising mode that WILL completely restrict your ability to trade. This MAY leave you unable to complete certain content, including quests.",
            );
            let lines = dialogue_dsl::split(&warning)?;
            say(h, p, &lines)
        })?;
        c.goto("inauthentic");

        c.label(&["leave"]);
        c.npc_lines(
            h,
            ChatAnim::Friendly,
            &texts(&[
                "Well, you're all finished here now. I'll give you a reasonable number of starting items when you leave.",
            ]),
            true,
        )?;
        let options = [
            Arc::new(
                DialogueOption::new("leave:yes", "Yes, I'm ready.")
                    .spoken("I'm ready to go now, thank you.")
                    .expression(ChatAnim::Friendly),
            ),
            Arc::new(
                DialogueOption::new("nowhere", "No, not yet.")
                    .spoken("I'm not quite ready to go yet, thank you.")
                    .expression(ChatAnim::Friendly),
            ),
        ];
        c.options(h, &options, "Leave Tutorial Island?", true)?;

        c.label(&["leave:yes"]);
        c.manual(h, false, |h, p, _| {
            leave(h, p)?;
            Ok(None)
        })?;

        c.label(&["nowhere"]);
        c.exec(h, |h, p, _| stage::preserve(h, p))?;
        Ok(())
    }
}

/// The "leave:yes" stage: `tutorial:complete` saved, the player sent to
/// Lumbridge with the starter items (everything else cleared), the
/// receivers unhooked, the default clan joined (with
/// `enable_default_clan`), the welcome shown and, with
/// `RULES_AND_INFO_ENABLED`, the rules opened and the player relocked.
pub fn leave<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    content::Services::api_set_attribute(h, p, COMPLETE_SAVE, Attr::Bool(true))?;
    content::Services::set_varbit(h, p, stage::FLASH_VARBIT, 0, false)?;
    content::Services::set_varp(h, p, 281, 1000, true)?;
    h.tutorial_teleport(p, LUMBRIDGE, TeleportType::Normal)?;
    h.tutorial_close_overlay(p)?;
    h.tutorial_clear(p, Kind::Inventory)?;
    h.tutorial_clear(p, Kind::Bank)?;
    h.tutorial_clear(p, Kind::Equipment)?;
    h.tutorial_restore_tabs(p)?;
    h.tutorial_set_viewed_tab(p, 3)?;
    h.tutorial_add_all(p, Kind::Inventory, &STARTER_PACK)?;
    h.tutorial_add_all(p, Kind::Bank, &STARTER_BANK)?;
    stage::remove_hint_icon(h, p)?;
    for receiver in [
        Receiver::Kill,
        Receiver::Fire,
        Receiver::Resource,
        Receiver::UseWith,
        Receiver::Interaction,
        Receiver::Button,
    ] {
        h.tutorial_unhook(p, receiver)?;
    }
    dialogue_dsl::Host::unhook(h, p, &stage::preserver())?;
    if h.tutorial_default_clan()?.ok_or(d::Error::Null)? {
        let clan = String::from_utf16_lossy(&content::Services::server_name(h)?).to_lowercase();
        h.tutorial_set_current_clan(p, &clan)?;
        let username = h.tutorial_player_name(p)?;
        h.tutorial_publish_join_clan(&clan, &username)?;
    }
    say(
        h,
        p,
        &content::java_plugin::lines(&[
            "Welcome to Lumbridge! To get more help, simply click on the",
            "Lumbridge Guide or one of the Tutors - these can be found by looking",
            "for the question mark icon on your mini-map. If you find you are lost",
            "at any time, look for a signpost or use the Lumbridge Home Port Spell.",
        ]),
    )?;
    if h.tutorial_rules_enabled()? {
        h.tutorial_rules_and_info(p)?;
        h.tutorial_queue_relock(p)?;
    }
    Ok(())
}
