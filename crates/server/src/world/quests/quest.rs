//! The base bodies of `Quest` (core/game/node/entity/player/link/quest/Quest.java).
//! The [`super::Quest`] trait's defaults call these; a content override that
//! calls `super` calls them too.
use super::{Definition, Error, Host, Player, Quest, Result, RewardClose, repository};
use crate::world::player_tabs::{self, quests as tab};
use std::sync::Arc;

/// `Quest.RED`.
pub const RED: &str = "<col=8A0808>";
/// `Quest.BRIGHT_RED`.
pub const BRIGHT_RED: &str = "<col=FF0000>";
/// `Quest.BLUE`.
pub const BLUE: &str = "<col=08088A>";
/// `Quest.BLACK`.
pub const BLACK: &str = "<col=000000>";
/// `Quest.JOURNAL_COMPONENT`.
pub const JOURNAL_COMPONENT: i32 = 275;
/// `Quest.REWARD_COMPONENT`.
pub const REWARD_COMPONENT: i32 = 277;

/// `start(player)`: stage 10, then the tab.
pub fn start(h: &mut dyn Host, quest: &Definition, player: Player) -> Result<()> {
    repository::set_stage(h, player, quest, 10)?;
    repository::syncronize_tab(h, player)
}

/// `drawJournal(player, stage)`: every journal line emptied, then the title.
pub fn draw_journal(
    h: &mut dyn Host,
    quest: &Definition,
    player: Player,
    _stage: i32,
) -> Result<()> {
    for i in 0..311 {
        h.send_string(player, "", JOURNAL_COMPONENT, i)?;
    }
    h.send_string(
        player,
        &format!("<col=8A0808>{}</col>", quest.name()),
        JOURNAL_COMPONENT,
        2,
    )
}

/// `finish(player)`. `this` is the object the reward component's close event
/// captures. A quest already complete in the registry's sense throws before
/// anything is sent.
pub fn finish(h: &mut dyn Host, this: Arc<dyn Quest>, player: Player) -> Result<()> {
    let quest = this.definition().clone();
    if repository::is_complete(h, player, quest.quest)? {
        return Err(Error::IllegalState(Some(format!(
            "Tried to complete quest {} twice, which is not allowed!",
            quest.name()
        ))));
    }
    for i in 0..18 {
        if i == 9 || i == 3 || i == 6 {
            continue;
        }
        h.send_string(player, "", REWARD_COMPONENT, i)?;
    }
    repository::set_stage(h, player, &quest, 100)?;
    repository::increment_points(h, player, quest.points)?;
    repository::syncronize_tab(h, player)?;
    h.open_component(player, REWARD_COMPONENT, Some(RewardClose { quest: this }))?;
    let points = repository::points(h, player)?;
    h.send_string(player, &points.to_string(), REWARD_COMPONENT, 7)?;
    h.send_string(
        player,
        &format!("You have completed the {} Quest!", quest.name()),
        REWARD_COMPONENT,
        4,
    )?;
    h.packet_message(player, "Congratulations! Quest complete!")?;
    let jingles = [152, 153, 154];
    let draw = h.random(3)?;
    let jingle = *usize::try_from(draw)
        .ok()
        .and_then(|i| jingles.get(i))
        .ok_or_else(|| Error::Index(format!("Index {draw} out of bounds for length 3")))?;
    h.jingle(player, jingle)
}

/// `line(player, message, line)`: a message with `<n>` or `<br><br>` breaks
/// becomes one line each (each passed through the four-argument `line`
/// again, so it gains a second BLUE); otherwise the colour codes are
/// replaced and the line drawn.
pub fn line(h: &mut dyn Host, player: Player, message: &str, mut line: i32) -> Result<()> {
    let send = format!(
        "{BLUE}{}",
        message
            .replace("<n>", "<br><br>")
            .replace("<blue>", BLUE)
            .replace("<red>", RED)
    );
    if send.contains("<br><br>") || send.contains("<n>") {
        let separator = if send.contains("<br><br>") {
            "<br><br>"
        } else {
            "<n>"
        };
        for part in java_split(&send, separator) {
            line_crossed(
                h,
                player,
                &part.replace("<br><br>", "").replace("<n>", ""),
                line,
                false,
            )?;
            line = line.wrapping_add(1);
        }
        Ok(())
    } else {
        let send = send
            .replace("!!", RED)
            .replace("??", BLUE)
            .replace("---", &format!("{BLACK}<str>"))
            .replace("/--", BLUE)
            .replace("%%", BRIGHT_RED)
            .replace("&&", BLUE);
        line_crossed(h, player, &send, line, false)
    }
}

/// `String.split(literal)`: trailing empty strings removed, and a string
/// without the separator is itself.
fn java_split<'a>(text: &'a str, separator: &str) -> Vec<&'a str> {
    let mut parts: Vec<&str> = text.split(separator).collect();
    if parts.len() == 1 {
        return parts;
    }
    while parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

/// `line(player, message, line, crossed)`.
pub fn line_crossed(
    h: &mut dyn Host,
    player: Player,
    message: &str,
    line: i32,
    crossed: bool,
) -> Result<()> {
    let send = if !crossed {
        let send = format!(
            "{BLUE}{}",
            message
                .replace("<n>", "<br><br>")
                .replace("<blue>", BLUE)
                .replace("<red>", RED)
        );
        send.replace("!!", RED)
            .replace("??", BLUE)
            .replace("%%", BRIGHT_RED)
            .replace("&&", BLUE)
    } else {
        let send = format!(
            "{BLACK}{}",
            message
                .replace("<n>", "<br><br>")
                .replace("<blue>", "")
                .replace("<red>", "RED")
        );
        send.replace("!!", "")
            .replace("??", "")
            .replace("%%", "")
            .replace("&&", "")
    };
    let text = if crossed {
        format!("<str>{send}</str>")
    } else {
        send
    };
    h.send_string(player, &text, JOURNAL_COMPONENT, line)
}

/// `limitScrolling(player, line, startFromTop)`: run script 1207 with the
/// arguments as given (the script reverses them).
pub fn limit_scrolling(
    h: &mut dyn Host,
    player: Player,
    line: i32,
    start_from_top: bool,
) -> Result<()> {
    h.run_script(
        player,
        1207,
        "ii",
        &[i32::from(start_from_top), line.wrapping_sub(9)],
    )
}

/// `drawReward(player, string, line)`.
pub fn draw_reward(h: &mut dyn Host, player: Player, text: &str, line: i32) -> Result<()> {
    h.send_string(player, text, REWARD_COMPONENT, line)
}

/// `setStage(player, stage)`: the repository's (monotonic) setStage.
pub fn set_stage(h: &mut dyn Host, quest: &Definition, player: Player, stage: i32) -> Result<()> {
    repository::set_stage(h, player, quest, stage)
}

/// The base `getConfig(player, stage)` (`player_tabs::quests::base_config`,
/// joined) with the original's exception message for fewer than four values.
pub fn get_config(quest: &Definition, stage: i32) -> Result<Vec<i32>> {
    tab::base_config(&quest.configs, stage).map_err(|error| match error {
        player_tabs::Error::Index => Error::Index(format!(
            "Quest -> {} configs array length was not valid. config length = {}!",
            quest.name(),
            quest.configs.len()
        )),
        other => Error::Binding(format!("{other:?}")),
    })
}

/// `getStage(player)`: the repository's stage of this quest.
pub fn get_stage(h: &mut dyn Host, quest: &Definition, player: Player) -> Result<i32> {
    repository::stage(h, player, quest)
}

/// `isStarted(player)`: the stage read twice (the second only when the
/// first is above 0).
pub fn is_started(h: &mut dyn Host, quest: &Definition, player: Player) -> Result<bool> {
    Ok(get_stage(h, quest, player)? > 0 && get_stage(h, quest, player)? < 100)
}

/// `isCompleted(player)`.
pub fn is_completed(h: &mut dyn Host, quest: &Definition, player: Player) -> Result<bool> {
    Ok(get_stage(h, quest, player)? >= 100)
}

/// `toString()`.
pub fn to_string(quest: &Definition) -> String {
    let configs: Vec<String> = quest.configs.iter().map(i32::to_string).collect();
    format!(
        "Quest [name={}, index={}, buttonId={}, questPoints={}, configs=[{}]]",
        quest.name(),
        quest.index,
        quest.button,
        quest.points,
        configs.join(", ")
    )
}
