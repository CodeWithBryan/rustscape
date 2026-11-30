//! `QuestCommandSet` (core/game/system/command/sets/QuestCommandSet.kt): the
//! bodies of its four commands, by their position in `defineCommands` (the
//! commands registry names them so: `allquest` 1, `quest` 2, `setqueststage`
//! 3, `quests` 4). Dispatch, rights and the catch of `IllegalStateException`
//! are `world::commands`'.
use super::{Error, Host, Level, Player, Result, quest, repository};
use rs09_game_core::java_string::{equals_ignore_case, fold_case_unit, parse_i32};

/// `QuestCommandSet`'s class name (the origin of `allquest`'s log lines).
pub const CLASS: &str = "core.game.system.command.sets.QuestCommandSet";

/// The body of lambda `lambda` for `player` with the command's arguments
/// (`args[0]` is the command's name).
pub fn run(h: &mut dyn Host, lambda: i32, player: Player, args: &[String]) -> Result<()> {
    match lambda {
        1 => allquest(h, player),
        2 => quest(h, player, args),
        3 => setqueststage(h, player, args),
        4 => send_quests(h, player),
        other => Err(Error::Binding(format!(
            "QuestCommandSet has no lambda {other}"
        ))),
    }
}

fn colorize(line: &str) -> String {
    crate::world::commands::colorize(line)
}

/// `CommandSet.reject(player, messages...)`.
fn reject<T>(h: &mut dyn Host, player: Player, messages: &[&str]) -> Result<T> {
    for message in messages {
        h.player_message(player, &colorize(&format!("-->%R{message}")))?;
    }
    Err(Error::IllegalState(None))
}

/// `CommandSet.notify(player, message)`.
fn notify(h: &mut dyn Host, player: Player, message: &str) -> Result<()> {
    h.player_message(player, &colorize(&format!("-->{message}")))
}

/// `allquest`: every registered quest's `finish`; whatever it throws is
/// caught (`catch (e: Exception)`), its message logged when it has one, and
/// the next quest tried. A service failure is caught too (in the original it
/// is a thrown exception), and carries no message.
fn allquest(h: &mut dyn Host, player: Player) -> Result<()> {
    let quests: Vec<_> = h.registry().values().cloned().collect();
    for object in quests {
        if let Err(error) = object.finish(h, player) {
            if let Some(message) = error.message() {
                h.log(CLASS, Level::Warn, &message)?;
            }
        }
    }
    Ok(())
}

/// `quest [-p username] [filter]`.
fn quest(h: &mut dyn Host, player: Player, args: &[String]) -> Result<()> {
    let mut target = player;
    let mut filter: Option<String> = None;
    if args.len() > 1 {
        if equals_ignore_case(&args[1], "-p") {
            if args.len() < 3 {
                return reject(
                    h,
                    player,
                    &["ERROR: Missing player name. Usage: ::quest -p <username> [quest-filter]"],
                );
            }
            let name = &args[2];
            target = match h.player_by_name(name)? {
                Some(found) => found,
                None => {
                    return reject(
                        h,
                        player,
                        &[&format!("ERROR: Username '{name}' not found.")],
                    );
                }
            };
            if args.len() > 3 {
                filter = Some(args[3..].join(" "));
            }
        } else {
            filter = Some(args[1..].join(" "));
        }
    }
    send_quests_debug(h, player, target, filter.as_deref())
}

/// `setqueststage <index> <stage>`: the nonmonotonic setStage, `reset` at
/// stage 0, then `updateVarps` (not `syncronizeTab`).
fn setqueststage(h: &mut dyn Host, player: Player, args: &[String]) -> Result<()> {
    if args.len() < 3 {
        reject::<()>(
            h,
            player,
            &["You must specify the index# of a quest, and a stage number"],
        )?;
    }
    let Some(index) = parse_i32(&args[1]) else {
        return reject(h, player, &["INVALID QUEST"]);
    };
    let Some(stage) = parse_i32(&args[2]) else {
        return reject(h, player, &["INVALID STAGE"]);
    };
    let Some(object) = repository::for_index(h, index) else {
        return reject(
            h,
            player,
            &[&format!(
                "{index} did not match anything in the quest repository"
            )],
        );
    };
    repository::set_stage_nonmonotonic(h, player, object.definition(), stage)?;
    if stage == 0 {
        object.reset(h, player)?;
    }
    object.update_varps(h, player)?;
    notify(
        h,
        player,
        &format!(
            "<col=209dff>Setting {} to stage {stage}</col>",
            object.definition().name()
        ),
    )
}

/// `sendQuests(player)`: the registered quests on the journal component,
/// struck through when complete.
fn send_quests(h: &mut dyn Host, player: Player) -> Result<()> {
    h.open_component(player, 275, None)?;
    for i in 0..=310 {
        h.send_string(player, "", 275, i)?;
    }
    let mut line = 11i32;
    h.send_string(player, "<col=ecf0f1>Available Quests</col>", 275, 2)?;
    let quests: Vec<_> = h.registry().values().cloned().collect();
    for object in quests {
        let struck = if quest::is_completed(h, object.definition(), player)? {
            "<str> "
        } else {
            ""
        };
        h.send_string(
            player,
            &format!("<col=ecf0f1>{struck}{} ", object.definition().name()),
            275,
            line,
        )?;
        line = line.wrapping_add(1);
    }
    Ok(())
}

/// Kotlin's `contains(other, ignoreCase = true)`: some position where every
/// UTF-16 unit matches by equality or case.
fn contains_ignore_case(text: &str, other: &str) -> bool {
    let text: Vec<u16> = text.encode_utf16().collect();
    let other: Vec<u16> = other.encode_utf16().collect();
    if other.is_empty() {
        return true;
    }
    text.windows(other.len()).any(|window| {
        window
            .iter()
            .zip(&other)
            .all(|(a, b)| a == b || fold_case_unit(*a) == fold_case_unit(*b))
    })
}

/// `sendQuestsDebug(admin, lookupUser, questFilter)`.
fn send_quests_debug(
    h: &mut dyn Host,
    admin: Player,
    lookup: Player,
    filter: Option<&str>,
) -> Result<()> {
    h.open_component(admin, 275, None)?;
    for i in 0..=310 {
        h.send_string(admin, "", 275, i)?;
    }
    let mut line = 11i32;
    let username = h.username(lookup)?;
    h.send_string(
        admin,
        &format!("<col=ecf0f1>{username}'s Quest Debug</col>"),
        275,
        2,
    )?;
    let shown: Vec<_> = h
        .registry()
        .values()
        .filter(|q| {
            filter.is_none_or(|f| {
                f.trim().is_empty() || contains_ignore_case(q.definition().name(), f)
            })
        })
        .cloned()
        .collect();
    if shown.is_empty() {
        h.send_string(
            admin,
            &format!(
                "<col=ff0000>No quests found matching: {}</col>",
                filter.unwrap_or("null")
            ),
            275,
            line,
        )?;
        return Ok(());
    }
    for object in shown {
        if line >= 308 {
            h.send_string(
                admin,
                "<col=ff0000>List truncated (too many results).</col>",
                275,
                line,
            )?;
            break;
        }
        let stage = repository::stage(h, lookup, object.definition())?;
        let colour = if stage >= 100 {
            "80ff00"
        } else if (1..=99).contains(&stage) {
            "ff8400"
        } else {
            "ff0000"
        };
        h.send_string(
            admin,
            &format!("<col=ecf0f1>{}</col>", object.definition().name()),
            275,
            line,
        )?;
        line += 1;
        h.send_string(
            admin,
            &format!(
                "<col=ecf0f1>Index: </col><col=ff1f1f><shad=2>{}</shad></col> | <col=ecf0f1>Stage:</col> <col={colour}><shad=2>{stage}</shad></col>",
                object.definition().index
            ),
            275,
            line,
        )?;
        line += 1;
        h.send_string(admin, "<str>          ", 275, line)?;
        line += 1;
    }
    Ok(())
}
