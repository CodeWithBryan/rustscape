//! WizardKorvakDialogue and WizardKorvakDialogueFile
//! (`content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt`): Wizard Korvak
//! (8029) in the Runecrafting Guild. Talk-to opens a DialogueLabeller conversation: he repairs a
//! degraded large or giant essence pouch for 9,000 or 12,000 coins, sells a large or giant pouch
//! (25,000 or 50,000 coins, one of each per player, owned anywhere: `hasAnItem` over the
//! inventory, the equipment and both banks), replaces a lost medium pouch for free once one was
//! obtained, and attaches an omni-talisman to a tiara or a runecrafting staff.
//!
//! Checked against fixtures/wizard-korvak-dialogue (oracle/wizard-korvak-dialogue);
//! docs/wizard-korvak-dialogue.md has the scope and the services.
use crate::world::{
    content::{
        self, ApiContainer, ItemArg, everyday,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{self as d, NodeHandle, Result},
    dialogue_dsl::{
        self, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.wiztower.handlers.rcguild.WizardKorvakDialogue";

pub const KORVAK: i32 = 8029;
pub const COINS: i32 = 995;
pub const OMNI_TALISMAN: i32 = 13649;
pub const TIARA: i32 = 5525;
pub const RUNECRAFTING_STAFF: i32 = 13629;
pub const OMNI_TIARA: i32 = 13655;
pub const OMNI_TALISMAN_STAFF: i32 = 13642;
pub const MEDIUM_POUCH: i32 = 5510;
pub const MEDIUM_POUCH_DEGRADED: i32 = 5511;
pub const LARGE_POUCH: i32 = 5512;
pub const LARGE_POUCH_DEGRADED: i32 = 5513;
pub const GIANT_POUCH: i32 = 5514;
pub const GIANT_POUCH_DEGRADED: i32 = 5515;
/// `WizardKorvakDialogue.medPouchObtainedAttr`.
pub const MED_POUCH_OBTAINED: &str = "/save:med-pouch-obtained";

/// The call only this class makes.
pub trait Host: content::Services {
    /// `player.pouchManager.repair(targetPouchId)`: whether that pouch
    /// needed repair.
    fn player_pouch_manager_repair_pouch(&mut self, player: &NodeHandle, id: i32) -> Result<bool>;
}

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "wizard-korvak-dialogue",
    live: true,
};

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
        &[KORVAK],
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, WizardKorvakDialogueFile(), node as NPC)`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(WizardKorvakDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

fn opt<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option))
}

fn opt_said<H: dialogue_dsl::Host>(goto: &str, option: &str, said: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).spoken(said))
}

fn coins<H: content::Host>(host: &mut H, amount: i32) -> Result<H::Item> {
    dialogue_dsl::Host::new_item_amount(host, COINS, amount)
}

/// `!hasAnItem(player, a, true).exists() && !hasAnItem(player, b, true).exists()`.
fn owns_neither<H: content::Host>(host: &mut H, p: &NodeHandle, a: i32, b: i32) -> Result<bool> {
    Ok(host.api_has_an_item(p, &[a], true, false)?.is_none()
        && host.api_has_an_item(p, &[b], true, false)?.is_none())
}

fn send<H: content::Host>(host: &mut H, p: &NodeHandle, message: &str) -> Result<()> {
    host.api_send_message(p, message)
}

/// The "large pouch" and "giant pouch" exec: one pouch per size, then the
/// sale (the exact price with no free slot is a swap of the coins).
fn buy<H: content::Host>(
    host: &mut H,
    c: &Dsl<'_, H>,
    p: &NodeHandle,
    (pouch, degraded): (i32, i32),
    price: i32,
    (coins_text, only_one): (&str, &str),
) -> Result<()> {
    if owns_neither(host, p, pouch, degraded)? {
        if host.api_amount_in_inventory(p, COINS)? == price && host.api_free_slots(p)? == 0 {
            let item = coins(host, price)?;
            if host.api_remove_item(p, ItemArg::Item(&item), ApiContainer::Inventory)? {
                host.api_add_item(p, pouch, 1, ApiContainer::Inventory)?;
            }
        } else if host.api_in_inventory(p, COINS, price)? {
            let wanted = dialogue_dsl::Host::new_item_amount(host, pouch, 1)?;
            let room = host.api_has_space_for(p, &wanted)?;
            let paid = room && {
                let item = coins(host, price)?;
                host.api_remove_item(p, ItemArg::Item(&item), ApiContainer::Inventory)?
            };
            if paid {
                host.api_add_item(p, pouch, 1, ApiContainer::Inventory)?;
            } else {
                send(host, p, "You need at least one free inventory space.")?;
            }
        } else {
            send(host, p, coins_text)?;
        }
    } else {
        c.load_label(p, only_one);
    }
    Ok(())
}

/// The "repair large"/"repair giant" check: the pouch and the price held.
fn can_repair<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    pouch: i32,
    price: i32,
) -> Result<bool> {
    Ok(host.api_in_inventory(p, pouch, 1)? && host.api_in_inventory(p, COINS, price)?)
}

/// The repair exec: the coins taken, then `pouchManager.repair(pouch)`.
fn repair<H: content::Host>(host: &mut H, p: &NodeHandle, pouch: i32, price: i32) -> Result<()> {
    let item = coins(host, price)?;
    if host.api_remove_item(p, ItemArg::Item(&item), ApiContainer::Inventory)? {
        host.player_pouch_manager_repair_pouch(p, pouch)?;
    }
    Ok(())
}

/// The omni make exec: both removed (by id), then the product added.
fn make<H: content::Host>(host: &mut H, p: &NodeHandle, other: i32, product: i32) -> Result<()> {
    if host.api_remove_item(p, ItemArg::Id(OMNI_TALISMAN), ApiContainer::Inventory)?
        && host.api_remove_item(p, ItemArg::Id(other), ApiContainer::Inventory)?
    {
        host.api_add_item(p, product, 1, ApiContainer::Inventory)?;
    }
    Ok(())
}

/// `WizardKorvakDialogueFile`.
pub struct WizardKorvakDialogueFile;
impl<H: content::Host> Conversation<H> for WizardKorvakDialogueFile {
    fn class_name(&self) -> &str {
        "WizardKorvakDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        c.npc_lines(host, ChatAnim::Scared, &texts(&["AAAAAAAAAAH!"]), false)?;
        c.npc(host, &texts(&["Don't sneak up on me like that."]))?;
        c.player(host, &texts(&["Uh, sorry."]))?;
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, OMNI_TALISMAN, 1)? {
                c.load_label(p, "omni options");
            } else {
                c.load_label(p, "no omni options");
            }
            Ok(())
        })?;

        let pouch = "Can you restore my essence pouches for me?";
        let jumpy = "Why are you so jumpy?";
        c.label(&["omni options"]);
        let options = [
            opt("pouch", pouch),
            opt(
                "omni",
                "I have an omni-talisman that I would like to attach to a tiara or staff.",
            ),
            opt("jumpy", jumpy),
            opt("nvm", "Never mind."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["no omni options"]);
        let options = [
            opt("pouch", pouch),
            opt("jumpy", jumpy),
            opt("nvm", "Never mind."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["pouch"]);
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, LARGE_POUCH_DEGRADED, 1)?
                || host.api_in_inventory(p, GIANT_POUCH_DEGRADED, 1)?
            {
                c.load_label(p, "repair");
            } else {
                c.load_label(p, "sell 1");
            }
            Ok(())
        })?;

        c.label(&["sell 1"]);
        c.npc(
            host,
            &texts(&[
                "You don't have any pouches that need repair...I could sell you a pouch, but only if you don't tell!",
            ]),
        )?;
        let options = [
            opt("sell", "I'd like to buy a pouch."),
            opt("nvm", "Never mind."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["repair"]);
        c.npc(
            host,
            &texts(&["I can restore them for a price - for a price, indeed. Muahahahahaahaha!"]),
        )?;
        c.player_lines(
            host,
            ChatAnim::Asking,
            &texts(&["Uh, what kind of a price?"]),
            false,
        )?;
        c.npc(
            host,
            &texts(&[
                "Whatever the voices tell me to ask for. Currently, they require 9,000 gp for a large pouch and 12,000 gp for a giant pouch.",
            ]),
        )?;
        c.npc(
            host,
            &texts(&[
                "Shhhh, don't tell any one else: I have a connection on the inside and I can sell you pouches too.",
            ]),
        )?;
        c.npc(
            host,
            &texts(&[
                "For a mere 25,000 gp, you can have a large pouch. A reasonable 50,000 gp will get you a giant pouch.",
            ]),
        )?;
        let options = [
            opt("really repair", "I'd like to have a pouch repaired."),
            opt("sell", "I'd like to buy a pouch."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["really repair"]);
        c.npc(host, &texts(&["Very well. Let's have a look at it."]))?;
        let options = [
            opt_said(
                "repair large",
                "Repair large pouch for 9,000 gp.",
                "I'd like to repair my large pouch.",
            ),
            opt_said(
                "repair giant",
                "Repair giant pouch for 12,000 gp.",
                "I'd like to repair my giant pouch.",
            ),
            opt("nvm", "Never mind."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["repair large"]);
        c.exec(host, |host, p, _| {
            if can_repair(host, p, LARGE_POUCH_DEGRADED, 9000)? {
                c.load_label(p, "happy large repair");
            } else {
                c.load_label(p, "no repair for you");
            }
            Ok(())
        })?;

        c.label(&["repair giant"]);
        c.exec(host, |host, p, _| {
            if can_repair(host, p, GIANT_POUCH_DEGRADED, 12000)? {
                c.load_label(p, "happy giant repair");
            } else {
                c.load_label(p, "no repair for you");
            }
            Ok(())
        })?;

        c.label(&["happy large repair"]);
        c.npc(
            host,
            &texts(&[
                "Magic makes me happy, magic makes me glad, magic makes the voices quiet, and nothing rhymes with purple.",
            ]),
        )?;
        c.exec(host, |host, p, _| {
            repair(host, p, LARGE_POUCH_DEGRADED, 9000)
        })?;
        c.goto("nowhere");

        c.label(&["happy giant repair"]);
        c.npc(
            host,
            &texts(&[
                "Ahhh, the simple act of a transformation spell. So soothing. It makes the voices quiet. Your pouch is repaired.",
            ]),
        )?;
        c.exec(host, |host, p, _| {
            repair(host, p, GIANT_POUCH_DEGRADED, 12000)
        })?;
        c.goto("nowhere");

        c.label(&["no repair for you"]);
        c.npc(
            host,
            &texts(&["The voices are angry at you! You have nothing to repair. Leave us be."]),
        )?;
        c.goto("nowhere");

        c.label(&["sell"]);
        c.exec(host, |host, p, _| {
            if owns_neither(host, p, MEDIUM_POUCH, MEDIUM_POUCH_DEGRADED)?
                && everyday::get_attribute_bool(host, p, MED_POUCH_OBTAINED, false)?
            {
                c.load_label(p, "med pouch");
            } else {
                c.load_label(p, "really buy");
            }
            Ok(())
        })?;

        c.label(&["med pouch"]);
        c.player(
            host,
            &texts(&["I've lost my medium-sized pouch. Could you replace it?"]),
        )?;
        c.exec(host, |host, p, _| {
            let pouch = dialogue_dsl::Host::new_item_amount(host, MEDIUM_POUCH, 1)?;
            if host.api_has_space_for(p, &pouch)? {
                host.api_add_item(p, MEDIUM_POUCH, 1, ApiContainer::Inventory)?;
            } else {
                send(host, p, "You need at least one free inventory space.")?;
            }
            Ok(())
        })?;
        c.npc(
            host,
            &texts(&[
                "Lost it, did you? Or did they take it back? CLAIM IT BACK! Quick, better have another before the spoons come.",
            ]),
        )?;
        c.goto("nowhere");

        c.label(&["really buy"]);
        c.npc(host, &texts(&["Ah, coins to fund my rock collection."]))?;
        let options = [
            opt_said(
                "large pouch",
                "Buy a large pouch for 25,000 gp.",
                "I'd like to buy a large pouch.",
            ),
            opt_said(
                "giant pouch",
                "Buy a giant pouch for 50,000 gp.",
                "I'd like to buy a giant pouch.",
            ),
        ];
        c.options(host, &options, "Which pouch would you like to buy?", false)?;

        c.label(&["large pouch"]);
        c.exec(host, |host, p, _| {
            buy(
                host,
                c,
                p,
                (LARGE_POUCH, LARGE_POUCH_DEGRADED),
                25000,
                ("You need at least 25,000 coins.", "only 1 large"),
            )
        })?;
        c.goto("nowhere");

        c.label(&["giant pouch"]);
        c.exec(host, |host, p, _| {
            buy(
                host,
                c,
                p,
                (GIANT_POUCH, GIANT_POUCH_DEGRADED),
                50000,
                ("You need at least 50,000 coins.", "only 1 giant"),
            )
        })?;
        c.goto("nowhere");

        c.label(&["only 1 large"]);
        c.npc(
            host,
            &texts(&[
                "You already own a large pouch! Don't you know you'll unbalance the world by having two? Dogs will hate cats, mice will dance, and they will all come for me. No, no pouch for you.",
            ]),
        )?;
        c.goto("nowhere");

        c.label(&["only 1 giant"]);
        c.npc(
            host,
            &texts(&[
                "No, no, no. They told me when I was there. Only one precious pouch, per size, per person. No more. I cannot sell you this pouch, or they might make me return there for punishments.",
            ]),
        )?;
        c.goto("nowhere");

        c.label(&["omni"]);
        let options = [
            opt_said(
                "tiara",
                "Omni-tiara.",
                "I'd like to attach my omni-talisman to a tiara. Do you know how to do that?",
            ),
            opt_said(
                "staff",
                "Omni-staff.",
                "I'd like to attach my omni-talisman to a staff. Do you know how to do that?",
            ),
        ];
        c.options(host, &options, "Which would you like to make?", false)?;

        c.label(&["tiara"]);
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, OMNI_TALISMAN, 1)? && host.api_in_inventory(p, TIARA, 1)? {
                c.load_label(p, "make tiara");
            } else {
                c.load_label(p, "no tiara");
            }
            Ok(())
        })?;

        c.label(&["make tiara"]);
        c.npc(
            host,
            &texts(&["Perhaps...transform...carry the three and divide by the alteration factor - chickens."]),
        )?;
        c.npc(host, &texts(&["There! A pretty tiara for a pretty lady."]))?;
        c.exec(host, |host, p, _| make(host, p, TIARA, OMNI_TIARA))?;
        // `player!!.isMale`, read on every pass for both lines.
        let player = c.file().player().ok_or(d::Error::Null)?;
        let male = d::Host::is_male(host, &player)?;
        c.player(
            host,
            &texts(&[if male { "Oi, I'm a bloke!" } else { "Thanks!" }]),
        )?;
        let player = c.file().player().ok_or(d::Error::Null)?;
        let male = d::Host::is_male(host, &player)?;
        c.npc(
            host,
            &texts(&[if male { "So?" } else { "You're welcome." }]),
        )?;
        c.goto("nowhere");

        c.label(&["no tiara"]);
        c.line(
            host,
            &texts(&["You need a silver tiara and an omni-talisman to make this."]),
            false,
        )?;
        c.goto("nowhere");

        c.label(&["staff"]);
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, OMNI_TALISMAN, 1)?
                && host.api_in_inventory(p, RUNECRAFTING_STAFF, 1)?
            {
                c.load_label(p, "make staff");
            } else {
                c.load_label(p, "no staff");
            }
            Ok(())
        })?;

        c.label(&["make staff"]);
        c.npc(
            host,
            &texts(&["A little twist here, a little adhesive spell here. Kapow!"]),
        )?;
        c.npc(host, &texts(&["A staff for all your runecrafting needs."]))?;
        c.exec(host, |host, p, _| {
            make(host, p, RUNECRAFTING_STAFF, OMNI_TALISMAN_STAFF)
        })?;
        c.goto("nowhere");

        c.label(&["no staff"]);
        c.line(
            host,
            &texts(&["You need a runecrafting staff and an omni-talisman to make this."]),
            false,
        )?;
        c.goto("nowhere");

        c.label(&["jumpy"]);
        c.npc(
            host,
            &texts(&["I am not jumpy! I am insane. There is a difference."]),
        )?;
        c.player_lines(
            host,
            ChatAnim::Asking,
            &texts(&[
                "If you are insane, wouldn't you think you were sane and be so insensible to the insanity that is you?",
            ]),
            false,
        )?;
        c.npc(host, &texts(&["Yebno."]))?;
        c.player_lines(host, ChatAnim::Asking, &texts(&["Beg your pardon?"]), false)?;
        c.npc(
            host,
            &texts(&[
                "Yebno. It's a fast way of saying Yes Maybe No. Since I didn't know the answer to your question I gave you all of the answers.",
            ]),
        )?;
        c.player_lines(
            host,
            ChatAnim::Asking,
            &texts(&["How did you end up in your rather peculiar mindset?"]),
            false,
        )?;
        c.npc(
            host,
            &texts(&[
                "They sent me to the place. They knew the dark wizards were there and someone had betrayed them. Us. So they sent me to spy. To the place.",
            ]),
        )?;
        c.npc(
            host,
            &texts(&["They sent me and would not let me come back."]),
        )?;
        c.player_lines(
            host,
            ChatAnim::Suspicious,
            &texts(&["Who sent you? What betrayal?"]),
            false,
        )?;
        c.npc(
            host,
            &texts(&[
                "He sits there with the spinning light, always thinking. One of us led them to the place where the pickaxe hammers and so the betrayal happened.",
            ]),
        )?;
        c.npc(host, &texts(&["Please don't make me talk about it."]))?;
        c.player_lines(
            host,
            ChatAnim::Guilty,
            &texts(&["Okay, we don't have to talk about it."]),
            false,
        )?;
        c.goto("nowhere");

        c.label(&["nvm"]);
        c.goto("nowhere");
        Ok(())
    }
}
