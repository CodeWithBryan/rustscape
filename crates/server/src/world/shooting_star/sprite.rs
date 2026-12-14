//! `StarSpriteDialogue` (NPC 8091): the greeting, the reward for the
//! player's stardust (once a day, `daily-shooting-star`), the StarBonus and
//! the ring of the star sprite's bonus rolls, and the inauthentic ring
//! blueprint stages.
use super::{
    Attr, BLUEPRINT, DAILY_STORE, Expr, Host, RING, Result, STAR_DUST, Stored, colorize,
    get_boolean, lower, roll,
};

const COSMIC_RUNE: i32 = 564;
const ASTRAL_RUNE: i32 = 9075;
const GOLD_ORE: i32 = 445;
const COINS: i32 = 995;
const AMPLIFIER: f64 = 1.0;
const DRAGONSTONE: i32 = 1615;
const RING_MOULD: i32 = 1592;
const SILVER_BAR: i32 = 2355;
/// `core.tools.END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;
const BP_SHOWN: &str = "star-ring:bp-shown";

fn bp_shown<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<bool> {
    match h.attribute(p, BP_SHOWN, Attr::Bool(false))? {
        Attr::Bool(v) => Ok(v),
        Attr::Int(_) => Err(super::Error::Cast(format!("{BP_SHOWN} is not a Boolean"))),
    }
}

/// `open(npc)`: the stage it leaves.
pub fn open<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<i32> {
    if h.in_inventory(p, BLUEPRINT, 1)? && !bp_shown(h, p)? {
        h.npcl(
            p,
            Expr::Neutral,
            "I see you got ahold of a blueprint of those silly old rings we used to make.",
        )?;
        return Ok(1000);
    }
    if h.in_inventory(p, BLUEPRINT, 1)? && bp_shown(h, p)? {
        h.playerl(p, Expr::HalfAsking, "So about those rings...")?;
        return Ok(2000);
    }
    let name = lower(&h.username(p)?);
    if get_boolean(h, DAILY_STORE, &name, false)? || !h.contains(p, STAR_DUST, 1)? {
        h.npc(p, &["Hello, strange creature."])?;
        return Ok(0);
    }
    h.npc(p, &["Thank you for helping me out of here."])?;
    Ok(50)
}

const SPRITE: &str = "What's a star sprite?";
const WITHOUT: &str = "What are you going to do without your star?";
const GAS: &str = "I thought stars were huge balls of burning gas.";
const GLAD: &str = "Well, I'm glad you're okay.";

/// `handle(interfaceId, buttonId)` at `stage`; `stage` is left as the
/// plugin's.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Player,
    stage: &mut i32,
    button: i32,
) -> Result<()> {
    // The player's line and the stage each option leads to.
    let pick = |h: &mut H, stage: &mut i32, choices: &[(&str, i32)]| -> Result<()> {
        if let Some((line, next)) = usize::try_from(button - 1)
            .ok()
            .and_then(|i| choices.get(i))
        {
            h.player_lines(p, &[line])?;
            *stage = *next;
        }
        Ok(())
    };
    match *stage {
        0 => {
            h.npc(
                p,
                &[
                    "I'm a star sprite! I was in my star in the sky, when it",
                    "lost control and crashed into the ground. With half my",
                    "star sticking into the ground, I became stuck.",
                    "Fortunately, I was mined out by the kind creatures of",
                ],
            )?;
            *stage += 1;
        }
        1 => {
            h.npc(p, &["your race."])?;
            *stage += 1;
        }
        2 => {
            h.options(p, &[SPRITE, WITHOUT, GAS, GLAD])?;
            *stage += 1;
        }
        3 => pick(
            h,
            stage,
            &[(SPRITE, 10), (WITHOUT, 20), (GAS, 30), (GLAD, 40)],
        )?,
        10 => {
            h.npc(
                p,
                &[
                    "We're what makes the stars in the sky shine. I made",
                    "this star shine when it was in the sky.",
                ],
            )?;
            *stage += 1;
        }
        11 => {
            h.options(p, &[WITHOUT, GAS, GLAD])?;
            *stage += 1;
        }
        12 => pick(h, stage, &[(WITHOUT, 20), (GAS, 30), (GLAD, 40)])?,
        20 => {
            h.npc(
                p,
                &[
                    "Don't worry about me. I'm sure I'll find some good",
                    "rocks around here and get back up into the sky in no",
                    "time.",
                ],
            )?;
            *stage += 1;
        }
        21 => {
            h.options(p, &[SPRITE, GAS, GLAD])?;
            *stage += 1;
        }
        22 => pick(h, stage, &[(SPRITE, 10), (GAS, 30), (GLAD, 40)])?,
        30 => {
            h.npc(
                p,
                &[
                    "Most of them are, but a lot of shooting stars on this",
                    "plane of the multiverse are rocks with star sprites in",
                    "them.",
                ],
            )?;
            *stage += 1;
        }
        31 => {
            h.options(p, &[SPRITE, WITHOUT, GLAD])?;
            *stage += 1;
        }
        32 => pick(h, stage, &[(SPRITE, 10), (WITHOUT, 20), (GLAD, 40)])?,
        40 => {
            h.npc(p, &["Thank you."])?;
            *stage += 1;
        }
        41 | 52 => h.end(p)?,
        50 => {
            reward(h, p)?;
            *stage = 52;
        }
        1000 => {
            h.playerl(p, Expr::Asking, "Oh, you mean this?")?;
            *stage += 1;
        }
        1001 => {
            h.send_item_message(
                p,
                BLUEPRINT,
                &["You show the blueprint to the Star Sprite."],
            )?;
            *stage += 1;
        }
        1002 => {
            h.npcl(p, Expr::Asking, "Yeah, that's the one, alright!")?;
            *stage += 1;
        }
        1003 => {
            h.npcl(p, Expr::Neutral, "I'll tell you what.. if you can get ahold of the resources needed to make one, I'm sure me or one of my kin would craft it for you.")?;
            *stage += 1;
        }
        1004 => {
            h.playerl(p, Expr::Asking, "You'd just do that for me? For free?")?;
            *stage += 1;
        }
        1005 => {
            h.npcl(p, Expr::Neutral, "I don't see why not. We used to make these for fun and hand them out to adventurers all the time.")?;
            *stage += 1;
        }
        1006 => {
            h.playerl(
                p,
                Expr::Asking,
                "Well, thanks! So.. what do we need to make one?",
            )?;
            *stage += 1;
        }
        1007 => {
            h.npcl(p, Expr::Neutral, "Looking at the blueprint here...")?;
            *stage += 1;
        }
        1008 => {
            h.npcl(p, Expr::Neutral, "Yes, it seems we need a ring mould, a silver bar, a cut dragonstone and 200 stardust. Oh, and make sure to bring this blueprint with you.")?;
            *stage += 1;
        }
        1009 => {
            h.playerl(p, Expr::Friendly, "Thanks, I'll get right on it!")?;
            *stage += 1;
        }
        1010 => {
            h.playerl(p, Expr::Asking, "So just to make sure I've got it right, I need a ring mould, a silver bar, a cut dragonstone and 200 stardust, as well as this blueprint?")?;
            *stage += 1;
        }
        1011 => {
            h.npcl(
                p,
                Expr::Neutral,
                "Yeah, you've got it, human. Any of my kin should be able to do this for you.",
            )?;
            *stage += 1;
            h.set_attribute(p, "/save:star-ring:bp-shown", Attr::Bool(true))?;
        }
        1012 => {
            h.playerl(p, Expr::Friendly, "Thanks!")?;
            *stage = END_DIALOGUE;
        }
        2000 => {
            h.npcl(
                p,
                Expr::Neutral,
                "Yes, did you bring the components to make it, human?",
            )?;
            *stage += 1;
        }
        2001 => {
            if h.in_inventory(p, DRAGONSTONE, 1)?
                && h.in_inventory(p, RING_MOULD, 1)?
                && h.in_inventory(p, STAR_DUST, 200)?
                && h.in_inventory(p, SILVER_BAR, 1)?
            {
                h.playerl(p, Expr::Friendly, "Yes, I have them right here, friend.")?;
                *stage += 1;
            } else {
                h.playerl(
                    p,
                    Expr::HalfGuilty,
                    "I'm afraid not, what did I need again?",
                )?;
                *stage = 2100;
            }
        }
        2002 => {
            h.npcl(p, Expr::Neutral, "Excellent, give me just a moment here...")?;
            *stage += 1;
        }
        2003 => {
            h.send_dialogue(
                p,
                &["You watch as the Star Sprite casts some strange spell."],
            )?;
            *stage += 1;
        }
        2004 => {
            if h.remove_item(p, SILVER_BAR, 1)?
                && h.remove_item(p, DRAGONSTONE, 1)?
                && h.remove_item(p, STAR_DUST, 200)?
            {
                h.add_item(p, RING, 1)?;
                h.send_item_message(p, RING, &["The Star Sprite hands you a strange ring."])?;
                *stage += 1;
            } else {
                h.end(p)?;
            }
        }
        2005 => {
            h.npcl(p, Expr::Neutral, "There you go, I hope you enjoy it!")?;
            *stage += 1;
        }
        2006 => {
            h.playerl(p, Expr::Friendly, "Thank you!")?;
            *stage = END_DIALOGUE;
        }
        2100 => {
            h.npcl(
                p,
                Expr::Neutral,
                "A ring mould, a cut dragonstone, a silver bar and 200 stardust.",
            )?;
            *stage = END_DIALOGUE;
        }
        _ => {}
    }
    Ok(())
}

/// `(Math.ceil(factor * dust) * AMPLIFIER).toInt()`.
fn share(factor: f64, dust: i32) -> i32 {
    ((factor * f64::from(dust)).ceil() * AMPLIFIER) as i32
}

/// Stage 50: the stardust's reward.
fn reward<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<()> {
    let wearing_ring = h.in_equipment(p, RING, 1)?;
    let dust = if h.amount(p, STAR_DUST)? > 200 {
        200
    } else {
        h.amount(p, STAR_DUST)?
    };
    if h.inventory_remove(p, STAR_DUST, dust)? {
        let cosmic = share(0.76, dust);
        let astral = share(0.26, dust);
        let gold = share(0.1, dust);
        let coins = share(250.0, dust);
        h.inventory_add_or_drop(p, COSMIC_RUNE, cosmic)?;
        h.inventory_add_or_drop(p, ASTRAL_RUNE, astral)?;
        h.inventory_add_or_drop(p, GOLD_ORE, gold)?;
        h.inventory_add_or_drop(p, COINS, coins)?;
        let second = format!("extra ore for the next 15 minutes. Also, have {cosmic}");
        let third = format!("cosmic runes, {astral} astral runes, {gold} gold ore and {coins}");
        h.npc(
            p,
            &[
                "I have rewarded you by making it so you can mine",
                &second,
                &third,
                "coins.",
            ],
        )?;
        let name = lower(&h.username(p)?);
        h.store_put(DAILY_STORE, &name, Stored::Bool(true))?;
        h.bonus_get_or_start(p)?;
        h.set_bonus_ticks(p, 1500)?;
        if wearing_ring {
            let items = [COSMIC_RUNE, ASTRAL_RUNE, GOLD_ORE, COINS];
            let at = h.kotlin_random(items.len() as i32)?;
            let item = *items
                .get(at as usize)
                .ok_or_else(|| super::Error::Binding(format!("item draw {at}")))?;
            let amount = match item {
                COSMIC_RUNE => cosmic,
                ASTRAL_RUNE => astral,
                GOLD_ORE => gold,
                _ => coins,
            };
            roll_for_ring_bonus(h, p, item, amount)?;
        }
    }
    if !h.in_inventory(p, BLUEPRINT, 1)? && !h.in_bank(p, BLUEPRINT, 1)? && roll(h, 500)? {
        h.add_item_or_drop(p, BLUEPRINT, 1)?;
        h.message(
            p,
            &colorize("%RThe Star Sprite dropped what looks like some ancient piece of paper and you pick it up."),
        )?;
        let name = h.username(p)?;
        h.news(&format!(
            "{name} found an Ancient Blueprint while mining a shooting star!"
        ))?;
    }
    Ok(())
}

/// `rollForRingBonus(player, bonusId, bonusBaseAmt)`.
fn roll_for_ring_bonus<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Player,
    id: i32,
    amount: i32,
) -> Result<()> {
    if roll(h, 3)? {
        h.bonus_get_or_start(p)?;
        let ticks = h.bonus_ticks(p)?;
        h.set_bonus_ticks(p, ticks.wrapping_add(500))?;
        h.message(
            p,
            &colorize("%RYour ring shines dimly as if imbued with energy."),
        )?;
    } else if roll(h, 5)? {
        h.add_item(p, id, amount)?;
        h.message(
            p,
            &colorize("%RYour ring shines brightly as if surging with energy and then fades out."),
        )?;
    } else if roll(h, 25)? {
        let name = lower(&h.username(p)?);
        h.store_put(DAILY_STORE, &name, Stored::Bool(false))?;
        h.message(
            p,
            &colorize("%RYour ring vibrates briefly as if surging with power, and then stops."),
        )?;
    }
    Ok(())
}
