//! The study's content (`decoration/study`): LecternPlugin (studying a
//! lectern opens the tablet interface 400; its TeleTabInterface makes
//! teleport and enchantment tablets from soft clay and runes) and
//! TelescopePlugin (observing a telescope tells when the shooting star
//! lands, give or take the telescope's window).
//!
//! Checked against fixtures/construction-house (the unchanged originals on
//! JDK 11, cases flagged `study`). Every call outside this library is a
//! required [`Study`] service.
use super::{Result, furnish::Furnish};
use crate::world::{doors::Handle as Scenery, spells::runes::MagicStaff};

/// LecternPlugin's ids: the oak to the mahogany demon lectern.
pub const LECTERNS: std::ops::RangeInclusive<i32> = 13642..=13648;
/// TelescopePlugin's ids.
pub const TELESCOPES: [i32; 3] = [13656, 13657, 13658];
/// The tablet interface.
pub const TABLET_INTERFACE: i32 = 400;
/// The telescope's interface.
pub const TELESCOPE_INTERFACE: i32 = 782;
/// The attribute holding the studied lectern.
pub const LECTERN_ATTRIBUTE: &str = "ttb:objectid";
/// Skills.MAGIC.
pub const MAGIC: i32 = 6;
/// The modern spellbook's interface (SpellBook.MODERN).
pub const MODERN: i32 = 192;
/// Items.SOFT_CLAY_1761.
pub const SOFT_CLAY: i32 = 1761;
/// The studying animation, the tablet animation and the telescope's.
pub const STUDY_ANIMATION: i32 = 1894;
pub const TABLET_ANIMATION: i32 = 782;
pub const TELESCOPE_ANIMATION: i32 = 3649;

const OAK: i32 = 13642;
const EAGLE: i32 = 13643;
const DEMON: i32 = 13644;
const TEAK_EAGLE: i32 = 13645;
const TEAK_DEMON: i32 = 13646;
const MAHOGANY_EAGLE: i32 = 13647;
const MAHOGANY_DEMON: i32 = 13648;

/// A TeleTabButton.
#[derive(Debug, PartialEq)]
pub struct TabButton {
    pub name: &'static str,
    pub button: i32,
    pub level: i32,
    pub xp: f64,
    pub tablet: i32,
    /// The required decorations' object ids.
    pub lecterns: &'static [i32],
    /// The soft clay, then the runes.
    pub items: &'static [(i32, i32)],
}

const ALL: &[i32] = &[
    OAK,
    EAGLE,
    TEAK_EAGLE,
    MAHOGANY_EAGLE,
    DEMON,
    TEAK_DEMON,
    MAHOGANY_DEMON,
];
const EAGLES: &[i32] = &[EAGLE, TEAK_EAGLE, MAHOGANY_EAGLE];
const DEMONS: &[i32] = &[DEMON, TEAK_DEMON, MAHOGANY_DEMON];

/// TeleTabButton's values, in declaration order.
pub const BUTTONS: [TabButton; 15] = [
    TabButton {
        name: "ARDOUGNE",
        button: 2,
        level: 51,
        xp: 61.0,
        tablet: 8011,
        lecterns: &[TEAK_EAGLE, MAHOGANY_EAGLE],
        items: &[(SOFT_CLAY, 1), (563, 2), (555, 2)],
    },
    TabButton {
        name: "BONES_TO_BANANNAS",
        button: 3,
        level: 15,
        xp: 25.0,
        tablet: 8014,
        lecterns: DEMONS,
        items: &[(SOFT_CLAY, 1), (561, 1), (557, 2), (555, 2)],
    },
    TabButton {
        name: "BONES_TO_PEACHES",
        button: 4,
        level: 60,
        xp: 35.5,
        tablet: 8015,
        lecterns: &[MAHOGANY_DEMON],
        items: &[(SOFT_CLAY, 1), (561, 2), (557, 4), (555, 4)],
    },
    TabButton {
        name: "CAMELOT",
        button: 5,
        level: 45,
        xp: 55.5,
        tablet: 8010,
        lecterns: &[TEAK_EAGLE, MAHOGANY_EAGLE],
        items: &[(SOFT_CLAY, 1), (563, 1), (556, 5)],
    },
    TabButton {
        name: "ENCHANT_DIAMOND",
        button: 6,
        level: 57,
        xp: 67.0,
        tablet: 8019,
        lecterns: &[TEAK_DEMON, MAHOGANY_DEMON],
        items: &[(SOFT_CLAY, 1), (564, 1), (557, 10)],
    },
    TabButton {
        name: "ENCHANT_DRAGONSTONE",
        button: 7,
        level: 68,
        xp: 78.0,
        tablet: 8020,
        lecterns: &[MAHOGANY_DEMON],
        items: &[(SOFT_CLAY, 1), (564, 1), (557, 15), (555, 15)],
    },
    TabButton {
        name: "ENCHANT_EMERALD",
        button: 8,
        level: 27,
        xp: 37.0,
        tablet: 8017,
        lecterns: DEMONS,
        items: &[(SOFT_CLAY, 1), (564, 1), (556, 3)],
    },
    TabButton {
        name: "ENCHANT_ONYX",
        button: 9,
        level: 87,
        xp: 97.0,
        tablet: 8021,
        lecterns: &[MAHOGANY_DEMON],
        items: &[(SOFT_CLAY, 1), (564, 1), (557, 20), (554, 20)],
    },
    TabButton {
        name: "ENCHANT_RUBY",
        button: 10,
        level: 49,
        xp: 59.0,
        tablet: 8018,
        lecterns: &[TEAK_DEMON, MAHOGANY_DEMON],
        items: &[(SOFT_CLAY, 1), (564, 1), (554, 5)],
    },
    TabButton {
        name: "ENCHANT_SAPPHIRE",
        button: 11,
        level: 7,
        xp: 17.5,
        tablet: 8016,
        lecterns: ALL,
        items: &[(SOFT_CLAY, 1), (564, 1), (555, 1)],
    },
    TabButton {
        name: "FALADOR",
        button: 12,
        level: 37,
        xp: 48.0,
        tablet: 8009,
        lecterns: EAGLES,
        items: &[(SOFT_CLAY, 1), (563, 1), (555, 1), (556, 3)],
    },
    TabButton {
        name: "LUMBRIDGE",
        button: 13,
        level: 31,
        xp: 41.0,
        tablet: 8008,
        lecterns: EAGLES,
        items: &[(SOFT_CLAY, 1), (563, 1), (557, 1), (556, 3)],
    },
    TabButton {
        name: "HOUSE",
        button: 14,
        level: 40,
        xp: 30.0,
        tablet: 8013,
        lecterns: &[MAHOGANY_EAGLE],
        items: &[(SOFT_CLAY, 1), (563, 1), (557, 1), (556, 1)],
    },
    TabButton {
        name: "VARROCK",
        button: 15,
        level: 25,
        xp: 35.0,
        tablet: 8007,
        lecterns: ALL,
        items: &[(SOFT_CLAY, 1), (563, 1), (554, 1), (556, 3)],
    },
    TabButton {
        name: "WATCHTOWER",
        button: 16,
        level: 58,
        xp: 68.0,
        tablet: 8012,
        lecterns: &[MAHOGANY_EAGLE],
        items: &[(SOFT_CLAY, 1), (563, 2), (557, 2)],
    },
];

/// `TeleTabButton.forId(id)`.
pub fn for_button(id: i32) -> Option<&'static TabButton> {
    BUTTONS.iter().find(|b| b.button == id)
}

/// TeleTabInterface's `decorationVarps`: varps 261 and 262 for a lectern
/// (0, 0 for any other id).
pub fn lectern_varps(id: i32) -> (i32, i32) {
    match id {
        EAGLE => (1, 0),
        DEMON => (0, 1),
        TEAK_EAGLE => (2, 0),
        TEAK_DEMON => (0, 2),
        MAHOGANY_EAGLE => (3, 0),
        MAHOGANY_DEMON => (0, 3),
        _ => (0, 0),
    }
}

/// The systems the study reaches outside this library.
pub trait Study: Furnish {
    /// `player.setAttribute("ttb:objectid", id)`.
    fn set_lectern(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `player.getAttribute("ttb:objectid")` (null when never set).
    fn lectern(&mut self, player: &Self::P) -> Result<Option<i32>>;
    /// `player.getSpellBookManager().getSpellBook()`.
    fn spellbook(&mut self, player: &Self::P) -> Result<i32>;
    /// `player.getSavedData().activityData.isBonesToPeaches()`.
    fn bones_to_peaches(&mut self, player: &Self::P) -> Result<bool>;
    /// `getAttribute(player, ARDOUGNE_TELE_ATTRIBUTE, false)`.
    fn ardougne_unlocked(&mut self, player: &Self::P) -> Result<bool>;
    /// `player.getEquipment().containsAtLeastOneItem(ids)`.
    fn equipment_has_any(&mut self, player: &Self::P, ids: &[i32]) -> Result<bool>;
    /// `player.lock()`.
    fn lock_forever(&mut self, player: &Self::P) -> Result<()>;
    /// `GameWorld.Pulser.submit(new Pulse() {...})`: the studying pulse.
    fn submit_study(&mut self, player: &Self::P, pulse: StudyPulse) -> Result<()>;
    /// `player.getPulseManager().run(new Pulse(1) {...})`: making tablets.
    fn run_tablets(&mut self, player: &Self::P, pulse: TabletPulse) -> Result<()>;
    /// `achievementDiaryManager.finishTask(player, DiaryType.VARROCK, 2, 8)`.
    fn varrock_diary(&mut self, player: &Self::P) -> Result<()>;
    /// `ShootingStarPlugin.getStar().getTicks()`.
    fn star_ticks(&mut self) -> Result<i32>;
    /// `RandomFunction.random(min, max)`.
    fn study_random(&mut self, min: i32, max: i32) -> Result<i32>;
    /// `GameWorld.Pulser.submit(new Pulse(2, player) {...})`: the telescope.
    fn submit_telescope(&mut self, player: &Self::P, pulse: TelescopePulse) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(lines)`.
    fn telescope_dialogue(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
}

/// LecternPlugin.handle: the lectern's id kept, the studying pulse
/// submitted.
pub fn study<S: Study>(host: &mut S, player: &S::P, lectern: i32) -> Result<bool> {
    host.set_lectern(player, lectern)?;
    host.submit_study(player, StudyPulse::default())?;
    Ok(true)
}

/// LecternPlugin.handle's `Pulse()`: the animation and lock, then the
/// interface and unlock.
#[derive(Clone, Debug, Default)]
pub struct StudyPulse {
    pub counter: i32,
}
impl StudyPulse {
    pub fn pulse<S: Study>(&mut self, host: &mut S, player: &S::P) -> Result<bool> {
        let at = self.counter;
        self.counter += 1;
        match at {
            0 => {
                host.animate(player, STUDY_ANIMATION)?;
                host.lock_forever(player)?;
            }
            1 => {
                host.open_component(player, TABLET_INTERFACE)?;
                host.unlock(player)?;
                return Ok(true);
            }
            _ => {}
        }
        Ok(false)
    }
}

/// TeleTabInterface's onOpen(400): varps 261 and 262 by the lectern.
pub fn opened<S: Study>(host: &mut S, player: &S::P) -> Result<bool> {
    let id = host.lectern(player)?.unwrap_or(0);
    // Decoration.forObjectId(id), then the map: a lectern's pair, else 0, 0.
    let (a, b) = lectern_varps(id);
    host.set_varp(player, 261, a)?;
    host.set_varp(player, 262, b)?;
    Ok(true)
}

/// `TeleTabButton.canMake(player)`.
pub fn can_make<S: Study>(host: &mut S, player: &S::P, tab: &TabButton) -> Result<bool> {
    // getAttribute<Int>("ttb:objectid"): a missing attribute matches no
    // lectern (the boxed comparison is false).
    let lectern = host.lectern(player)?;
    if host.level(player, MAGIC)? < tab.level && host.spellbook(player)? == MODERN {
        host.message(
            player,
            &format!("You need a magic level of {} to make that!", tab.level),
        )?;
        return Ok(false);
    }
    if tab.name == "BONES_TO_PEACHES" && !host.bones_to_peaches(player)? {
        host.message(
            player,
            "You need the Bones to Peaches ability purchased from MTA before making these.",
        )?;
        host.message(
            player,
            "This requirement doesn't apply to actually using the tabs.",
        )?;
        return Ok(false);
    }
    if tab.name == "ARDOUGNE" && !host.ardougne_unlocked(player)? {
        host.message(
            player,
            "You need to unlock Ardougne teleport before you can make a tablet.",
        )?;
        return Ok(false);
    }
    if !lectern.is_some_and(|id| tab.lecterns.contains(&id)) {
        host.message(
            player,
            "You're unable to make this tab on this specific lectern.",
        )?;
        return Ok(false);
    }
    for &(id, amount) in tab.items {
        if let Some(staff) = MagicStaff::for_id(id)
            && host.equipment_has_any(player, staff.staves())?
        {
            continue;
        }
        if !host.contains(player, id, amount)? {
            host.message(player, "You don't have enough materials.")?;
            return Ok(false);
        }
    }
    Ok(true)
}

/// TeleTabInterface's on(400): a tablet button that can be made closes the
/// interface and runs the making pulse; every button resets the animation.
pub fn button<S: Study>(host: &mut S, player: &S::P, button: i32) -> Result<bool> {
    if let Some(tab) = for_button(button)
        && can_make(host, player, tab)?
    {
        host.close_interface(player)?;
        let mut items = Vec::new();
        for &(id, amount) in tab.items {
            let staffed = match MagicStaff::for_id(id) {
                Some(staff) => host.equipment_has_any(player, staff.staves())?,
                None => false,
            };
            if !staffed {
                items.push((id, amount));
            }
        }
        host.run_tablets(
            player,
            TabletPulse {
                tab: tab.button,
                items,
                counter: 0,
            },
        )?;
    }
    host.animate(player, -1)?;
    Ok(true)
}

/// TeleTabInterface's `Pulse(1)`: a six-tick cycle, canMake and the
/// animation on its first tick, the tablet made on its third.
#[derive(Clone, Debug)]
pub struct TabletPulse {
    /// The button of the TeleTabButton.
    pub tab: i32,
    /// The required items less those a staff provides, fixed at the click.
    pub items: Vec<(i32, i32)>,
    pub counter: i32,
}
impl TabletPulse {
    pub fn pulse<S: Study>(&mut self, host: &mut S, player: &S::P) -> Result<bool> {
        let tab = for_button(self.tab).ok_or(super::Error::Null)?;
        let at = self.counter;
        self.counter += 1;
        match at {
            0 => {
                if !can_make(host, player, tab)? {
                    return Ok(true);
                }
                host.animate(player, TABLET_ANIMATION)?;
            }
            2 => {
                if !host.remove_all_of(player, &self.items)? {
                    return Ok(true);
                }
                host.add_or_drop(player, tab.tablet, 1)?;
                host.add_experience(player, MAGIC, tab.xp)?;
                if tab.name == "VARROCK"
                    && matches!(
                        host.lectern(player)?.unwrap_or(0),
                        MAHOGANY_EAGLE | MAHOGANY_DEMON
                    )
                {
                    host.varrock_diary(player)?;
                }
            }
            _ => {}
        }
        self.counter %= 6;
        Ok(false)
    }
}

/// TelescopePlugin's window around the true time, by telescope.
pub fn telescope_window(id: i32) -> i32 {
    match id {
        13657 => 9,
        13658 => 2,
        _ => 24,
    }
}

/// TelescopePlugin.handle: the guess is drawn now, the dialogue shown two
/// ticks later if the telescope is still there.
pub fn observe<S: Study>(host: &mut S, player: &S::P, telescope: &Scenery) -> Result<bool> {
    let id = telescope.read().id;
    let ticks = host.star_ticks()?;
    let delay: i32 = 25000 + (25000 / 3);
    let left = delay.wrapping_sub(ticks);
    let window = telescope_window(id);
    // TimeUnit.MILLISECONDS.toMinutes(timeLeft * 600L).
    let minutes = (i64::from(left) * 600) / 60_000;
    let guess = i64::from(host.study_random(-window, window + 1)?) + minutes;
    host.lock_forever(player)?;
    host.animate(player, TELESCOPE_ANIMATION)?;
    host.open_component(player, TELESCOPE_INTERFACE)?;
    host.unlock(player)?;
    host.submit_telescope(
        player,
        TelescopePulse {
            telescope: telescope.clone(),
            minutes: guess,
        },
    )?;
    Ok(true)
}

/// TelescopePlugin's `Pulse(2, player)`.
#[derive(Clone)]
pub struct TelescopePulse {
    pub telescope: Scenery,
    pub minutes: i64,
}
impl TelescopePulse {
    pub fn pulse<S: Study>(&self, host: &mut S, player: &S::P) -> Result<bool> {
        if self.telescope.read().active {
            host.telescope_dialogue(
                player,
                &[
                    "You see a shooting star! The star looks like it will land",
                    &format!("in about {} minutes!", self.minutes),
                ],
            )?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_and_varps() {
        assert_eq!(for_button(15).unwrap().name, "VARROCK");
        assert!(for_button(1).is_none());
        assert_eq!(lectern_varps(13648), (0, 3));
        assert_eq!(lectern_varps(1), (0, 0));
        assert_eq!(telescope_window(13656), 24);
    }
}
