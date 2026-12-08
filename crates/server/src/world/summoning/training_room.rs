//! `SummoningTrainingRoom` (an `OptionHandler`): Pikkupstix's trapdoor, the
//! cellar ladders, the stairs up to the giant wolpertinger and the dead body
//! in the training room under Taverley, all driven by the Wolf Whistle
//! quest stage.
//!
//! Every `quest.getStage(player)` of the original is a separate
//! [`Host::quest_stage`] call, in the original's order (the `questVal`
//! ternary at the top calls it once at stage 0 and three times otherwise),
//! so a recording host sees the same reads.
//!
//! `FluffyCutscene` and its `FluffyDialogue` are not ported: climbing up at
//! stage 10 or 50 calls [`Host::activity_start`] with "fluffy cutscene",
//! which a host without the activity framework refuses by name.
//! Differential corpus: the `room` cases of `fixtures/summoning`.

/// The handler's class name, for the registrations.
pub const CLASS: &str = "content.global.skill.summoning.SummoningTrainingRoom";
/// The cutscene's activity name.
pub const FLUFFY_CUTSCENE: &str = "fluffy cutscene";
/// Wolf Whistle's quest varp.
pub const VARP: i32 = 1178;
/// `BONES`: two wolf bones.
pub const BONES: (i32, i32) = (2859, 2);
/// `TRAPDOOR_KEY`.
pub const TRAPDOOR_KEY: (i32, i32) = (12528, 1);
/// `HOWL_SCROLL`.
pub const HOWL_SCROLL: (i32, i32) = (12425, 1);
/// `WOLF_POUCH`.
pub const WOLF_POUCH: (i32, i32) = (12047, 1);
/// The trapdoor at 2927, 3444 (28675 closed, 28676 open).
pub const TRAPDOOR_CLOSED: i32 = 28675;
pub const TRAPDOOR_OPEN: i32 = 28676;
/// The cellar ladder down from the wolpertinger's room.
pub const LADDER_DOWN: i32 = 28653;
/// The stairs up to the wolpertinger.
pub const STAIRS_UP: i32 = 28572;
/// The ladder out of the cellar.
pub const CELLAR_LADDER: i32 = 28714;
/// The dead body.
pub const DEAD_BODY: i32 = 28586;

/// `newInstance`: the `SceneryDefinition.forId(id).getHandlers().put(...)`
/// keys, in order (`ActivityManager.register(new FluffyCutscene())` follows,
/// not ported).
pub const OPTIONS: [(i32, &str); 7] = [
    (TRAPDOOR_CLOSED, "option:open"),
    (TRAPDOOR_OPEN, "option:climb-down"),
    (LADDER_DOWN, "option:climb-down"),
    (STAIRS_UP, "option:climb-up"),
    (TRAPDOOR_OPEN, "option:close"),
    (CELLAR_LADDER, "option:climb"),
    (DEAD_BODY, "option:search"),
];

/// What the handler needs from the world.
pub trait Host {
    type Error;
    /// `quest.getStage(player)` for Wolf Whistle.
    fn quest_stage(&mut self) -> Result<i32, Self::Error>;
    /// `setVarp(player, idx, value, save)`.
    fn set_varp(&mut self, idx: i32, value: i32, save: bool) -> Result<(), Self::Error>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<(), Self::Error>;
    /// `player.getAttribute(key, false)`.
    fn attribute(&mut self, key: &str) -> Result<bool, Self::Error>;
    /// `player.setAttribute(key, true)` (`key` keeps a `/save:` prefix).
    fn set_attribute(&mut self, key: &str) -> Result<(), Self::Error>;
    /// `player.getAttribute("in-cutscene", null) != null`.
    fn in_cutscene(&mut self) -> Result<bool, Self::Error>;
    /// The running cutscene's `stop(true)`.
    fn cutscene_stop(&mut self) -> Result<(), Self::Error>;
    /// `inventory.remove(item)`.
    fn remove(&mut self, item: (i32, i32)) -> Result<bool, Self::Error>;
    /// `inventory.containsItem(item)`.
    fn contains(&mut self, item: (i32, i32)) -> Result<bool, Self::Error>;
    /// `inventory.hasSpaceFor(item)`.
    fn has_space_for(&mut self, item: (i32, i32)) -> Result<bool, Self::Error>;
    /// `inventory.add(item)`.
    fn add(&mut self, item: (i32, i32)) -> Result<bool, Self::Error>;
    /// `player.getFamiliarManager().hasFamiliar()`.
    fn has_familiar(&mut self) -> Result<bool, Self::Error>;
    /// `ClimbActionHandler.climbLadder(player, object, option)`.
    fn climb_ladder(&mut self, object: i32, option: &str) -> Result<(), Self::Error>;
    /// `ClimbActionHandler.climb(player, new Animation(animation), destination)`.
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<(), Self::Error>;
    /// `interpreter.sendDialogue(lines...)`.
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<(), Self::Error>;
    /// `interpreter.sendDialogues(player, null, lines...)`.
    fn send_player_dialogue(&mut self, lines: &[&str]) -> Result<(), Self::Error>;
    /// `ActivityManager.start(player, name, false)` (its result is ignored).
    fn activity_start(&mut self, name: &str) -> Result<(), Self::Error>;
}

/// `handle(player, node, option)`: `object` is the scenery's id and
/// location.
pub fn handle<H: Host>(
    h: &mut H,
    object: i32,
    location: [i32; 3],
    option: &str,
) -> Result<bool, H::Error> {
    let quest_val = if h.quest_stage()? == 0 {
        0
    } else if h.quest_stage()? > 0 && h.quest_stage()? < 100 {
        5
    } else {
        28893
    };
    let destination = match option {
        "close" => {
            let value = if quest_val == 28893 {
                32989
            } else {
                (1 << 11) + quest_val
            };
            h.set_varp(VARP, value, false)?;
            return Ok(true);
        }
        "open" => {
            if h.quest_stage()? < 40 {
                h.message("The trapdoor is locked.")?;
                return Ok(true);
            } else if h.quest_stage()? == 40 {
                if h.attribute("has-key")? || h.remove(TRAPDOOR_KEY)? {
                    h.set_attribute("has-key")?;
                    h.set_varp(VARP, (2 << 11) + quest_val, true)?;
                } else {
                    h.message("The trapdoor is locked.")?;
                    return Ok(true);
                }
            }
            let value = if quest_val == 28893 {
                28893
            } else {
                (2 << 11) + quest_val
            };
            h.set_varp(VARP, value, false)?;
            return Ok(true);
        }
        "climb-down" => {
            if object == LADDER_DOWN {
                if h.quest_stage()? == 50 && h.in_cutscene()? {
                    h.cutscene_stop()?;
                } else {
                    h.climb_ladder(object, option)?;
                }
                return Ok(true);
            }
            if location != [2927, 3444, 0] {
                return Ok(false);
            }
            [2209, 5348, 0]
        }
        "climb" => {
            if location != [2209, 5349, 0] {
                return Ok(false);
            }
            [2926, 3444, 0]
        }
        "climb-up" => {
            match h.quest_stage()? {
                10 | 50 => {
                    if h.has_familiar()? {
                        h.message("You can't bring a familiar up there.")?;
                        return Ok(true);
                    }
                    if h.quest_stage()? == 50
                        && (!h.contains(WOLF_POUCH)? || !h.contains(HOWL_SCROLL)?)
                    {
                        h.send_player_dialogue(&[
                            "I should bring my spirit wolf pouch and howl scroll",
                            "with me up there.",
                        ])?;
                        return Ok(true);
                    }
                    h.activity_start(FLUFFY_CUTSCENE)?;
                }
                100 | 60 => h.climb_ladder(object, option)?,
                _ => h.send_dialogue(&[
                    "There is a loud crash from upstairs, followed by the tinkling of",
                    "broken glass.",
                ])?,
            }
            return Ok(true);
        }
        "search" => {
            if h.quest_stage()? == 30 && !h.attribute("searched-body")? {
                if !h.has_space_for(BONES)? {
                    h.message("You search the dead body but find nothing.")?;
                    return Ok(true);
                }
                if !h.contains(BONES)? && h.add(BONES)? {
                    h.set_attribute("/save:searched-body")?;
                    h.message("You search the dead body and find two wolf bones.")?;
                } else {
                    h.message("You search the dead body but find nothing.")?;
                }
            } else {
                h.message("You search the dead body but find nothing.")?;
            }
            return Ok(true);
        }
        _ => return Ok(false),
    };
    h.climb(828, destination)?;
    Ok(true)
}
