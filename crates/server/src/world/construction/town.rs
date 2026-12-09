//! The town portals: PortalOptionPlugin's `handle` (the house's own exit
//! portal's "enter", the "lock" option, and a town portal's "enter"
//! opening the "con:portal" dialogue) and its PortalDialogue's answers:
//! "Go to your house" with or without building mode, and "Go to a friend's
//! house", whose name input enters the friend's loaded, unlocked house
//! outside building mode.
//!
//! Checked by fixtures/construction-house (cases flagged `town`).
use super::{
    Result, tables,
    visit::{self, Visit},
};

/// PortalOptionPlugin's class and its dialogue's key name.
pub const PORTAL_CLASS: &str = "content.global.skill.construction.PortalOptionPlugin";
pub const PORTAL_DIALOGUE: &str = "con:portal";
/// The house's own exit portal (the PORTAL decoration).
pub const HOUSE_PORTAL: i32 = 13405;
/// PortalDialogue's options, in `open` order.
pub const OPTIONS: [&str; 4] = [
    "Go to your house",
    "Go to your house (building mode)",
    "Go to a friend's house",
    "Never mind",
];
/// The friend's name prompt (`sendInputDialogue(player, false, ...)`).
pub const FRIEND_PROMPT: &str = "Enter friend's name:";

/// `newInstance`'s registrations: each house location's portal under
/// "option:enter" (NOWHERE's -1 too), then the exit portal's "lock" and
/// "enter".
pub fn registrations() -> Vec<(i32, &'static str)> {
    let mut out: Vec<(i32, &'static str)> = tables::HOUSE_LOCATIONS
        .iter()
        .map(|l| (l.portal_id, "enter"))
        .collect();
    out.push((HOUSE_PORTAL, "lock"));
    out.push((HOUSE_PORTAL, "enter"));
    out
}

/// The systems the town portals reach outside the house library.
pub trait Town: Visit {
    /// `player.setAttribute("con:portal", id)`.
    fn set_portal(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `player.getAttribute("con:portal", -1)`.
    fn portal(&mut self, player: &Self::P) -> Result<i32>;
    /// `player.getDialogueInterpreter().open("con:portal")`.
    fn open_portal_dialogue(&mut self, player: &Self::P) -> Result<()>;
    /// PortalDialogue's `end()`.
    fn end_portal_dialogue(&mut self, player: &Self::P) -> Result<()>;
    /// `player.getIronmanManager().isIronman()`.
    fn is_ironman(&mut self, player: &Self::P) -> Result<bool>;
    /// `sendInputDialogue(player, false, prompt, handler)`: the handler is
    /// [`friend`].
    fn open_friend_input(&mut self, player: &Self::P, prompt: &str) -> Result<()>;
    /// `Repository.getPlayerByName(name)`, when it `isActive()`.
    fn active_player(&mut self, name: &str) -> Result<Option<Self::P>>;
    /// `player.getUsername()`.
    fn username(&mut self, player: &Self::P) -> Result<String>;
    /// `friend.setAttribute("poh_owner", name)`.
    fn set_owner_name(&mut self, friend: &Self::P, name: &str) -> Result<()>;
    /// The player's manager changed (the live save view's write-back).
    fn house_changed(&mut self, _player: &Self::P) -> Result<()> {
        Ok(())
    }
}

/// `PortalOptionPlugin.handle(player, node, option)`: always true.
pub fn handle<H: Town>(host: &mut H, player: &H::P, id: i32, option: &str) -> Result<bool> {
    if id == HOUSE_PORTAL && option == "enter" {
        visit::leave(host, player)?;
        return Ok(true);
    }
    if option == "lock" {
        let house = host.own_house(player)?;
        if visit::is_in_house(host, &house, player)? {
            let locked = {
                let mut manager = house.manager.write();
                manager.locked = !manager.locked;
                manager.locked
            };
            host.house_changed(player)?;
            let text = format!(
                "Your house is now {}",
                if locked { "locked." } else { "unlocked." }
            );
            host.message(player, &text)?;
            return Ok(true);
        }
        host.message(player, "This is not your house.")?;
        return Ok(true);
    }
    host.set_portal(player, id)?;
    host.open_portal_dialogue(player)?;
    Ok(true)
}

/// PortalDialogue's `handle` after its first `end()`: stage 1's answer.
pub fn choice<H: Town>(host: &mut H, player: &H::P, stage: i32, button: i32) -> Result<()> {
    if stage != 1 {
        return Ok(());
    }
    match button {
        1 | 2 => {
            let house = host.own_house(player)?;
            if !house.manager.read().has_house() {
                return host.message(
                    player,
                    "<col=FF0000>You don't have a house, talk to an estate agent to purchase a house.",
                );
            }
            let location = house.manager.read().location;
            let here = &tables::HOUSE_LOCATIONS[location];
            if here.portal_id != host.portal(player)? {
                host.message(
                    player,
                    &format!("<col=FF0000>Your house is in {}.", here.display_name),
                )?;
                return host.message(
                    player,
                    "<col=FF0000>Speak with an estate agent to change your house location.",
                );
            }
            visit::enter(host, &house, player, button == 2)?;
            host.house_changed(player)
        }
        3 => {
            if host.is_ironman(player)? {
                host.end_portal_dialogue(player)?;
                return host.message(player, "You can't do that as an ironman.");
            }
            host.open_friend_input(player, FRIEND_PROMPT)
        }
        _ => Ok(()),
    }
}

/// The friend's name input's handler: the friend online, not the player,
/// at home, not building and unlocked, their "poh_owner" set to the name
/// and the player entered into their house outside building mode.
pub fn friend<H: Town>(host: &mut H, player: &H::P, value: &str) -> Result<()> {
    let Some(friend) = host.active_player(value)? else {
        return host.message(player, "This player is not online.");
    };
    if host.username(&friend)? == host.username(player)? {
        return host.message(player, "You aren't a friend of yourself!");
    }
    let house = host.own_house(&friend)?;
    if !visit::is_loaded(host, &house)? {
        return host.message(player, "This player is not at home right now.");
    }
    if house.manager.read().building_mode {
        return host.message(player, "This player is in building mode.");
    }
    if house.manager.read().locked {
        return host.message(player, "The other player has locked their house.");
    }
    host.set_owner_name(&friend, value)?;
    visit::enter(host, &house, player, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrations_follow_new_instance() {
        let r = registrations();
        assert_eq!(r.len(), tables::HOUSE_LOCATIONS.len() + 2);
        assert_eq!(r[0], (-1, "enter"));
        assert_eq!(r[1], (15478, "enter"));
        assert_eq!(
            &r[r.len() - 2..],
            &[(HOUSE_PORTAL, "lock"), (HOUSE_PORTAL, "enter")]
        );
    }
}
