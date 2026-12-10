//! `content.global.skill.smithing.BarbSpearListener` and its
//! `BarbSpearPulse`: a bar used on the barbarian anvil 25349 makes a spear
//! or a hasta once Otto Godblessed's spear or hasta training has begun
//! (`world::dialogue_dsl::otto` sets the attributes).
//!
//! The listener's `onUseWith` lambda is [`use_with`]; its private
//! `openBarbSmith` is [`open`]; the anonymous SkillDialogueHandler's
//! `create`, `getAll` and `getName` are [`create`], [`get_all`] and
//! [`get_name`]; the pulse is [`SpearPulse`] with `SkillPulse`'s `start`,
//! `pulse` and `stop` (`resetAnimation` true).
use super::{Error, Host, Result, SMITHING};
use crate::world::dialogue_dsl::skill::SkillDialogue;

/// The classes (`scan.contentInterfaces`).
pub const CLASS: &str = "content.global.skill.smithing.BarbSpearListener";
pub const PULSE_CLASS: &str = "content.global.skill.smithing.BarbSpearPulse";
/// `Scenery.BARBARIAN_ANVIL_25349`.
pub const ANVIL: i32 = 25349;
/// `Items.HAMMER_2347`.
pub const HAMMER: i32 = 2347;
/// `BarbarianTraining.attributeSpear` and `attributeHasta`.
pub const ATTRIBUTE_SPEAR: &str = "/save:barbtraining:spear";
pub const ATTRIBUTE_HASTA: &str = "/save:barbtraining:hasta";
/// `SkillcapePerks.BAREFISTED_SMITHING`.
pub const PERK: &str = "BAREFISTED_SMITHING";
/// The pulse's animations: with the perk, and without it.
pub const PERK_ANIMATION: i32 = 2068;
pub const ANIMATION: i32 = 6712;

/// `BarbSpears(barId, logId, spearId, hastaId, level, xp)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spear {
    pub bar: i32,
    pub log: i32,
    pub spear: i32,
    pub hasta: i32,
    pub level: i32,
    pub xp: f64,
}

const fn spear(bar: i32, log: i32, spear: i32, hasta: i32, level: i32, xp: f64) -> Spear {
    Spear {
        bar,
        log,
        spear,
        hasta,
        level,
        xp,
    }
}

/// `SPEARS`, in declaration order.
pub const SPEARS: [Spear; 6] = [
    spear(2349, 1511, 1237, 11367, 5, 25.0),
    spear(2351, 1521, 1239, 11369, 20, 50.0),
    spear(2353, 1519, 1241, 11371, 35, 75.0),
    spear(2359, 1517, 1243, 11373, 55, 100.0),
    spear(2361, 1515, 1245, 11375, 75, 125.0),
    spear(2363, 1513, 1247, 11377, 90, 150.0),
];
/// `BAR_IDS`.
pub const BAR_IDS: [i32; 6] = [2349, 2351, 2353, 2359, 2361, 2363];

/// The skill dialogue `openBarbSmith` opens: the spear row, its type and
/// its items (the spear when the spear stage is begun, the hasta when the
/// hasta stage is).
#[derive(Clone, Debug, PartialEq)]
pub struct Dialogue {
    pub spear: Spear,
    pub kind: SkillDialogue,
    pub items: Vec<i32>,
}

/// The listener's lambda: `SPEARS.find { it.barId == used.id }`, then
/// `openBarbSmith`. Always true.
pub fn use_with(h: &mut (impl Host + ?Sized), used: i32) -> Result<bool> {
    if let Some(spear) = SPEARS.iter().find(|s| s.bar == used) {
        open(h, *spear)?;
    }
    Ok(true)
}

fn hammer_or_perk(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    Ok(h.in_inventory(HAMMER, 1)? || h.perk_active(PERK)?)
}

/// `openBarbSmith(player, spearEntry)`.
pub fn open(h: &mut (impl Host + ?Sized), spear: Spear) -> Result<()> {
    if !hammer_or_perk(h)? {
        return h.api_dialogue("You need a hammer to work the metal with.");
    }
    let spear_stage = h.attribute(ATTRIBUTE_SPEAR, 0)?;
    let hasta_stage = h.attribute(ATTRIBUTE_HASTA, 0)?;
    if spear_stage < 1 && hasta_stage < 1 {
        return h.api_dialogue(
            "You must begin the relevant section of Otto Godblessed's barbarian training.",
        );
    }
    if !h.in_inventory(spear.log, 1)? {
        return h.api_dialogue("You need some wood to make the shaft of this weapon.");
    }
    if h.dyn_level(SMITHING)? < spear.level {
        return h.api_dialogue(&format!(
            "You need a Smithing level of {} to smith this.",
            spear.level
        ));
    }
    let mut items = Vec::new();
    if spear_stage >= 1 {
        items.push(spear.spear);
    }
    if hasta_stage >= 1 {
        items.push(spear.hasta);
    }
    let Some(kind) = SkillDialogue::for_length(items.len() as i32) else {
        return Ok(());
    };
    h.open_spear_dialogue(Dialogue {
        spear,
        kind,
        items: items.clone(),
    })?;
    if kind == SkillDialogue::OneOption {
        let name = h.item_name(items[0])?.ok_or(Error::Null)?;
        let label = format!(
            "{} {}",
            a_or_an(&name)?,
            crate::world::social::names::format_display_name(&name)
        );
        h.send_string(&format!("<br><br><br><br>{label}"), 309, 6)?;
        h.send_string("What would you like to make?", 309, 7)?;
    }
    if let Some(at) = items.iter().position(|&id| id == spear.hasta) {
        h.send_angle(kind.interface_id(), 2 + at as i32, 1300, 500, 900)?;
    }
    Ok(())
}

/// `GrammarHelpers.aOrAn(word)`.
fn a_or_an(word: &str) -> Result<&'static str> {
    crate::world::fletching_logs::a_or_an(word).map_err(|_| Error::Index)
}

/// The handler's `getName(item)`: `aOrAn(item.name) + " " +
/// super.getName(item)`, given the base name.
pub fn get_name(name: Option<&str>, base: &str) -> Result<String> {
    Ok(format!("{} {base}", a_or_an(name.ok_or(Error::Null)?)?))
}

/// The handler's `getAll(index)`: the fewer of the bars and the logs.
pub fn get_all(h: &mut (impl Host + ?Sized), dialogue: &Dialogue) -> Result<i32> {
    let bars = h.amount_in_inventory(dialogue.spear.bar)?;
    let logs = h.amount_in_inventory(dialogue.spear.log)?;
    Ok(bars.min(logs))
}

/// The handler's `create(amount, index)`: `pulseManager.run(BarbSpearPulse)`
/// with the hasta chosen when the indexed item is the hasta.
pub fn create(
    h: &mut (impl Host + ?Sized),
    dialogue: &Dialogue,
    amount: i32,
    index: i32,
) -> Result<()> {
    let item = usize::try_from(index)
        .ok()
        .and_then(|i| dialogue.items.get(i))
        .ok_or(Error::Index)?;
    h.run_spear_pulse(SpearPulse {
        spear: dialogue.spear,
        hasta: *item == dialogue.spear.hasta,
        amount,
        delay: 1,
        running: false,
    })
}

/// `BarbSpearPulse(player, spearEntry, isHasta, amount)` with the base
/// Pulse's `delay` and `running` (SkillPulse's constructor stops it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpearPulse {
    pub spear: Spear,
    pub hasta: bool,
    pub amount: i32,
    pub delay: i32,
    pub running: bool,
}

impl SpearPulse {
    fn product(&self) -> i32 {
        if self.hasta {
            self.spear.hasta
        } else {
            self.spear.spear
        }
    }

    /// `checkRequirements()`.
    pub fn check_requirements(&self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        h.close_interfaces()?;
        let failure = if !hammer_or_perk(h)? {
            "You need a hammer to work the metal with.".to_owned()
        } else if h.dyn_level(SMITHING)? < self.spear.level {
            format!(
                "You need a Smithing level of {} to smith this.",
                self.spear.level
            )
        } else if !h.in_inventory(self.spear.bar, 1)? {
            "You don't have the required bar to make this.".to_owned()
        } else if !h.in_inventory(self.spear.log, 1)? {
            "You need some wood to make the shaft of this weapon.".to_owned()
        } else {
            return Ok(true);
        };
        h.api_dialogue(&failure)?;
        Ok(false)
    }

    /// `SkillPulse.start()`: running when the requirements are met
    /// (`message(0)` does nothing).
    pub fn start(&mut self, h: &mut (impl Host + ?Sized)) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
        }
        Ok(())
    }

    /// `SkillPulse.pulse()`: whether the pulse is done.
    pub fn pulse(&mut self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        if !self.check_requirements(h)? {
            return Ok(true);
        }
        let animation = if h.perk_active(PERK)? {
            PERK_ANIMATION
        } else {
            ANIMATION
        };
        h.animate(animation, false)?;
        self.reward(h)
    }

    /// `reward()`.
    fn reward(&mut self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        if self.delay == 1 {
            self.delay = 4;
            return Ok(false);
        }
        if !h.remove_item(self.spear.bar)? || !h.remove_item(self.spear.log)? {
            return Ok(false);
        }
        let product = self.product();
        h.add_item(product, 1)?;
        h.reward_xp(SMITHING, self.spear.xp)?;
        let name = h.item_name(product)?;
        h.api_message(&format!(
            "You make a {}.",
            name.as_deref().unwrap_or("null")
        ))?;
        let key = if self.hasta {
            ATTRIBUTE_HASTA
        } else {
            ATTRIBUTE_SPEAR
        };
        if h.attribute(key, 0)? == 1 {
            h.set_attribute(key, 2)?;
            h.api_dialogue(
                "You feel you have learned more of barbarian ways. Otto might wish to talk to you more.",
            )?;
        }
        self.amount = self.amount.wrapping_sub(1);
        Ok(self.amount < 1)
    }

    /// `SkillPulse.stop()`: the animation reset (`Animation(-1, HIGH)`),
    /// the flag (`message(1)` does nothing).
    pub fn stop(&mut self, h: &mut (impl Host + ?Sized)) -> Result<()> {
        h.reset_animation()?;
        self.running = false;
        Ok(())
    }
}
