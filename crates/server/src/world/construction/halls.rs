//! The quest hall's mounted amulet of glory and the skill hall's mounted
//! cockatrice head: MountedGlory ("Edgeville", "Karamja", "Draynor
//! Village" and "Al Kharid", each the zone's teleport check and a SOFT
//! script of the glory's teleport; "Rub", EnchantedJewelleryDialogueFile
//! over a charged glory) and MountedCockatriceHead ("talk-to": the owner's
//! dialogue of three answers, or a guest's two lines naming the owner).
//!
//! Checked by fixtures/construction-house (cases flagged `halls`).
use super::{
    END_DIALOGUE, Error, Result,
    visit::House,
    workshop::{Next, Script, Workshop},
};
use crate::world::doors::{Handle as Scenery, Location};

pub const GLORY_CLASS: &str = "content.global.skill.construction.decoration.questhall.MountedGlory";
pub const COCKATRICE_CLASS: &str =
    "content.global.skill.construction.decoration.skillhall.MountedCockatriceHead";
pub const OWNER_DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.skillhall.MountedCockatriceHeadOwnerDialogue";
pub const GUEST_DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.skillhall.MountedCockatriceHeadGuestDialogue";

/// MountedGlory.MOUNTED_GLORY.
pub const MOUNTED_GLORY: i32 = 13523;
/// Scenery.COCKATRICE_HEAD_13482.
pub const COCKATRICE_HEAD: i32 = 13482;
/// NPCs.COCKATRICE_4227.
pub const COCKATRICE: i32 = 4227;
/// The glory's teleport options, in `on` order (TELEPORTS' indices).
pub const GLORY_OPTIONS: [&str; 4] = ["Edgeville", "Karamja", "Draynor Village", "Al Kharid"];
/// EnchantedJewellery.AMULET_OF_GLORY.locations.
pub const TELEPORTS: [[i32; 3]; 4] = [
    [3087, 3495, 0],
    [2919, 3175, 0],
    [3104, 3249, 0],
    [3292, 3175, 0],
];
/// Items.AMULET_OF_GLORY_1704: the zone's teleport check's node.
pub const AMULET_OF_GLORY: i32 = 1704;
/// Items.AMULET_OF_GLORY4_1712: the item "Rub" opens the file over.
pub const AMULET_OF_GLORY4: i32 = 1712;
/// Animation(714), Graphics(308, 100, 50), Sounds.TELEPORT_ALL_200.
pub const TELEPORT_ANIMATION: i32 = 714;
pub const TELEPORT_GRAPHICS: [i32; 3] = [308, 100, 50];
pub const TELEPORT_SOUND: i32 = 200;

/// The halls' player and world services beyond the workshop's.
pub trait Halls: Workshop {
    /// `player.zoneMonitor.teleport(type, Item(id))`.
    fn zone_teleport(&mut self, player: &Self::P, kind: i32, item: i32) -> Result<bool>;
    /// `openDialogue(player, EnchantedJewelleryDialogueFile(AMULET_OF_GLORY,
    /// Item(AMULET_OF_GLORY4_1712), false, false))`.
    fn rub_glory(&mut self, player: &Self::P) -> Result<()>;
    /// `openDialogue(player, MountedCockatriceHeadOwnerDialogue())`, or the
    /// guest's `MountedCockatriceHeadGuestDialogue(ownerName)`.
    fn open_cockatrice(&mut self, player: &Self::P, owner: Option<String>) -> Result<()>;
    /// `Repository.players.first { it.houseManager == house }.username`.
    fn owner_username(&mut self, house: &House) -> Result<Option<String>>;
}

/// The two listeners' `on` registrations: (class, object, option).
pub fn registrations() -> Vec<(&'static str, i32, &'static str)> {
    let mut out: Vec<_> = GLORY_OPTIONS
        .iter()
        .map(|&o| (GLORY_CLASS, MOUNTED_GLORY, o))
        .collect();
    out.push((GLORY_CLASS, MOUNTED_GLORY, "Rub"));
    out.push((COCKATRICE_CLASS, COCKATRICE_HEAD, "talk-to"));
    out
}

/// MountedGlory's `on` handlers.
pub fn glory<H: Halls>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    option: &str,
) -> Result<bool> {
    match GLORY_OPTIONS.iter().position(|&o| o == option) {
        Some(index) => glory_action(host, player, object, index)?,
        None => host.rub_glory(player)?,
    }
    Ok(true)
}

/// `mountedGloryAction(player, object, int)`.
fn glory_action<H: Halls>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    index: usize,
) -> Result<()> {
    let house = host.own_house(player)?;
    if house.manager.read().building_mode {
        return host.open_remove_decoration(player, object);
    }
    if !host.zone_teleport(player, 1, AMULET_OF_GLORY)? {
        return Ok(());
    }
    host.queue(player, Script::Glory { index })
}

/// The glory's SOFT script: stage 0 locks, shows the teleport and its sound
/// and waits three ticks; then the animator reset and the teleport.
pub(super) fn glory_script<W: Workshop>(
    host: &mut W,
    player: &W::P,
    index: usize,
    stage: i32,
) -> Result<Next> {
    if stage == 0 {
        host.lock(player, 4)?;
        let [id, height, delay] = TELEPORT_GRAPHICS;
        host.visualize(player, TELEPORT_ANIMATION, id, height, delay)?;
        let location = host.location(player)?.ok_or(Error::Null)?;
        host.global_audio(&location, TELEPORT_SOUND)?;
        return Ok(Next::Delay(3));
    }
    host.reset_animator(player)?;
    let [x, y, z] = *TELEPORTS.get(index).ok_or(Error::Index)?;
    host.set_teleport(player, Some(Location::new(x, y, z)))?;
    Ok(Next::Stop)
}

/// MountedCockatriceHead's "talk-to".
pub fn talk_to<H: Halls>(host: &mut H, player: &H::P) -> Result<bool> {
    let own = host.own_house(player)?;
    let house = host.entry_house(player)?.unwrap_or_else(|| own.clone());
    if house.same(&own) {
        host.open_cockatrice(player, None)?;
    } else {
        // NoSuchElementException when no player owns it.
        let name = host
            .owner_username(&house)?
            .ok_or_else(|| Error::Service("NoSuchElementException".into()))?;
        host.open_cockatrice(player, Some(capitalize(&name)))?;
    }
    Ok(true)
}

/// Kotlin's `String.capitalize()`: the first character title-cased.
fn capitalize(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The open cockatrice dialogue's services: its stage and lines.
pub trait CockatriceFile {
    fn stage(&mut self) -> Result<i32>;
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `npcl(COCKATRICE_4227, expression, message)`.
    fn npcl(&mut self, expression: &str, message: &str) -> Result<()>;
    /// `playerl(expression, message)`.
    fn playerl(&mut self, expression: &str, message: &str) -> Result<()>;
    /// `options(*options)` (the title "Select an Option").
    fn options(&mut self, options: &[&str]) -> Result<()>;
}

enum Line {
    Npc(&'static str, &'static str),
    Player(&'static str, &'static str),
}
use Line::{Npc, Player};

const ANSWERS: [&str; 3] = [
    "A Slayer Master told me to.",
    "So I could mount your head on my wall.",
    "I just wanted to.",
];

/// The owner's dialogue's stages and the stage each goes on to.
fn owner_line(stage: i32) -> Option<(Line, i32)> {
    const NORMAL: &str = "CHILD_NORMAL";
    const SAD: &str = "CHILD_SAD";
    const ANGRY: &str = "CHILD_ANGRY";
    const NEUTRAL: &str = "NEUTRAL";
    let line = match stage {
        0 => Npc(NORMAL, "You deaded me!"),
        1 => Player(NEUTRAL, "Well, yes."),
        2 => Npc(NORMAL, "What did you do that for?"),
        10 => Npc(
            SAD,
            "Why do the Slayer Masters all pick on poor cockatrice?",
        ),
        11 => Player(NEUTRAL, "They pick on lots of other creatures too."),
        12 => Npc(
            SAD,
            "Then mount one of them on your wall and let poor cockatrice rest in peace!",
        ),
        20 => Npc(
            SAD,
            "Another cockatrice falls victim to the dreaded mirror shield!",
        ),
        21 => Player(
            NEUTRAL,
            "Don't take it personally. You look good on my wall.",
        ),
        22 => Npc(SAD, "I don't care! I think I looked better with a body!"),
        30 => Npc(ANGRY, "You dirty rotten swine, you!"),
        31 => Player("AMAZED", "Steady on."),
        32 => Npc(
            ANGRY,
            "I will kill you with my paralyzing-type magic eyes look!",
        ),
        33 => Npc(
            ANGRY,
            "Dots appear in air between eyes and victim. Dot! Dot! Dotty!",
        ),
        34 => Player(NEUTRAL, "Er, nothing's happening..."),
        35 => Npc(
            ANGRY,
            "Concentrates mental power. Eyes narrow beak clenches veins on head stand out.",
        ),
        36 => Npc(ANGRY, "Strain!"),
        37 => Player(
            "ASKING",
            "You're dead, cockatrice. Your eyes are glass beads. It won't work.",
        ),
        38 => Npc(ANGRY, "STRA-A-AIN!"),
        39 => Player("ASKING", "I think I'll leave you to it."),
        _ => return None,
    };
    let next = match stage {
        12 | 22 | 39 => END_DIALOGUE,
        _ => stage + 1,
    };
    Some((line, next))
}

fn say<F: CockatriceFile>(file: &mut F, line: &Line) -> Result<()> {
    match line {
        Npc(expression, message) => file.npcl(expression, message),
        Player(expression, message) => file.playerl(expression, message),
    }
}

/// MountedCockatriceHeadOwnerDialogue.handle.
pub fn owner_handle<F: CockatriceFile>(file: &mut F, button: i32) -> Result<()> {
    let stage = file.stage()?;
    match stage {
        3 => {
            file.options(&ANSWERS)?;
            file.set_stage(4)
        }
        4 => {
            let Some(answer) = usize::try_from(button - 1)
                .ok()
                .and_then(|i| ANSWERS.get(i))
            else {
                return Ok(());
            };
            file.playerl("NEUTRAL", answer)?;
            file.set_stage(button * 10)
        }
        _ => match owner_line(stage) {
            Some((line, next)) => {
                say(file, &line)?;
                file.set_stage(next)
            }
            None => Ok(()),
        },
    }
}

/// MountedCockatriceHeadGuestDialogue(ownerName).handle.
pub fn guest_handle<F: CockatriceFile>(file: &mut F, owner: &str) -> Result<()> {
    match file.stage()? {
        0 => {
            file.playerl("HAPPY", "Hey, a cockatrice!")?;
            file.set_stage(1)
        }
        1 => {
            file.npcl(
                "CHILD_SAD",
                &format!("{owner} deaded me! That wasn't very nice!"),
            )?;
            file.set_stage(END_DIALOGUE)
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalized_as_kotlin() {
        assert_eq!(capitalize("owner"), "Owner");
        assert_eq!(capitalize("Owner"), "Owner");
        assert_eq!(capitalize(""), "");
    }
}
