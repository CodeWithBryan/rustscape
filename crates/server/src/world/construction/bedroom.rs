//! The bedroom's furniture and the combat room's rings: ClockPlugin ("read"
//! on the three clocks: the minute of the hour as Rune o'clock, in an item
//! message of the clock's item), ShavingStandHandler ("preen": the
//! hairdresser interface by gender), WardrobeHandler ("change-clothes": the
//! clothes interface by gender) and CombatRing ("climb-over", which answers
//! false: "Nothing interesting happens.").
//!
//! Checked by fixtures/construction-house (cases flagged `bedroom`).
use super::{Result, furnish::Furnish};
use crate::world::doors::Handle as Scenery;

pub const CLOCK_CLASS: &str = "content.global.skill.construction.decoration.bedroom.ClockPlugin";
pub const SHAVING_CLASS: &str =
    "content.global.skill.construction.decoration.bedroom.ShavingStandHandler";
pub const WARDROBE_CLASS: &str =
    "content.global.skill.construction.decoration.bedroom.WardrobeHandler";
pub const RING_CLASS: &str = "content.global.skill.construction.decoration.combatroom.CombatRing";

/// The oak, teak and gilded clocks.
pub const CLOCKS: [i32; 3] = [13169, 13170, 13171];
/// The shaving stands and dressers with "preen".
pub const SHAVING_STANDS: [i32; 3] = [13162, 13163, 13168];
/// The wardrobes with "change-clothes".
pub const WARDROBES: [i32; 3] = [13155, 13156, 13161];
/// The boxing, fencing and combat rings.
pub const RINGS: [i32; 3] = [13129, 13133, 13137];

/// The interfaces: hairdresser (male 596, female 592) and clothes (male
/// 591, female 594).
pub const HAIRDRESSER: [i32; 2] = [596, 592];
pub const CLOTHES: [i32; 2] = [591, 594];

/// The services of the bedroom beyond furnishing's.
pub trait Bedroom: Furnish {
    /// `new SimpleDateFormat("mm").format(Calendar.getInstance().getTime())`
    /// as an int: the minute of the hour, in the server's time zone.
    fn minute(&mut self) -> Result<i32>;
    /// `getDialogueInterpreter().sendItemMessage(item, text)`.
    fn item_message(&mut self, player: &Self::P, item: i32, text: &str) -> Result<()>;
    /// `player.getAppearance().isMale()`.
    fn appearance_male(&mut self, player: &Self::P) -> Result<bool>;
}

/// Every (class, object, option) the four plugins register.
pub fn registrations() -> Vec<(&'static str, i32, &'static str)> {
    let mut out = Vec::new();
    for (class, ids, option) in [
        (CLOCK_CLASS, CLOCKS, "read"),
        (SHAVING_CLASS, SHAVING_STANDS, "preen"),
        (WARDROBE_CLASS, WARDROBES, "change-clothes"),
        (RING_CLASS, RINGS, "climb-over"),
    ] {
        out.extend(ids.into_iter().map(|id| (class, id, option)));
    }
    out
}

/// Whether one of the four plugins handles `option` on `id`.
pub fn registered(id: i32, option: &str) -> bool {
    registrations()
        .into_iter()
        .any(|(_, i, o)| i == id && o == option)
}

/// ClockPlugin's text for a minute of the hour.
pub fn clock_text(minute: i32) -> String {
    let mut sb = String::from("It's ");
    if minute == 0 {
        sb.push_str("Rune o'clock.");
    } else if minute == 15 {
        sb.push_str("a quarter past Rune.");
    } else if minute > 0 && minute < 30 {
        sb.push_str(&format!("{minute} past Rune."));
    } else if minute == 45 {
        sb.push_str("a quarter till Rune.");
    } else {
        sb.push_str(&format!("{} till Rune.", 60 - minute));
    }
    sb
}

/// The handle of the four plugins.
pub fn handle<H: Bedroom>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    option: &str,
) -> Result<bool> {
    let id = object.read().id;
    match option {
        "read" => {
            let minute = host.minute()?;
            host.item_message(player, id - 5117, &clock_text(minute))?;
            Ok(true)
        }
        "preen" | "change-clothes" => {
            let ids = if option == "preen" {
                HAIRDRESSER
            } else {
                CLOTHES
            };
            let male = host.appearance_male(player)?;
            host.open_component(player, if male { ids[0] } else { ids[1] })?;
            Ok(true)
        }
        // CombatRing.handle: false.
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_reads_every_kind_of_minute() {
        assert_eq!(clock_text(0), "It's Rune o'clock.");
        assert_eq!(clock_text(15), "It's a quarter past Rune.");
        assert_eq!(clock_text(7), "It's 7 past Rune.");
        assert_eq!(clock_text(30), "It's 30 till Rune.");
        assert_eq!(clock_text(45), "It's a quarter till Rune.");
        assert_eq!(clock_text(59), "It's 1 till Rune.");
    }

    #[test]
    fn twelve_registrations() {
        assert_eq!(registrations().len(), 12);
        assert!(registered(13137, "climb-over"));
        assert!(!registered(13137, "read"));
    }
}
