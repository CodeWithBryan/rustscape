//! `QuestTabUtils` (content/global/handlers/iface/tabs/QuestTabUtils.kt):
//! the requirement page the quest tab shows for a quest without a
//! registered class.
use super::requirements::{self, Requirement};
use super::{Host, Name, Player, Result, quest_name, quest_ordinal, repository, table};
use crate::world::player_tabs::level_up::SKILL_NAME;
use crate::world::repository::hash_map::JavaHashMap;

/// `getNameForButton(button)`: the quest name of a quest-tab button, "" for
/// any other.
pub fn name_for_button(button: i32) -> &'static str {
    match table::BUTTON_NAMES.iter().find(|(b, _)| *b == button) {
        Some((_, Name::Quest(constant))) => {
            quest_name(quest_ordinal(constant).expect("the table names Quests constants"))
        }
        Some((_, Name::Text(text))) => text,
        None => "",
    }
}

/// `colorize(line)` (`core.tools.Globals`).
fn colorize(line: &str) -> String {
    crate::world::commands::colorize(line)
}

/// `showRequirementsInterface(player, button)`.
pub fn show_requirements_interface(h: &mut dyn Host, player: Player, button: i32) -> Result<()> {
    let name = name_for_button(button);
    let Some(row) = table::REQUIREMENTS
        .iter()
        .position(|(_, constant, _)| quest_ordinal(constant).map(quest_name) == Some(name))
    else {
        return Ok(());
    };
    let (mut is_met, unmet) = requirements::evaluate(h, player, &requirements::quest_req(row))?;
    let mut messages: Vec<String> = Vec::new();
    let mut stats: JavaHashMap<i32, i32> = JavaHashMap::new();
    let mut quests: JavaHashMap<Option<String>, ()> = JavaHashMap::new();
    let mut max_qp = 0i32;
    let mut penalty = 0i32;
    h.close_interface(player)?;
    for req in &unmet {
        match *req {
            Requirement::Quest { requirement, .. } => {
                let constant = requirements::row(requirement).1;
                let name = quest_name(quest_ordinal(constant).expect("Quests constant"));
                quests.put(Some(name.to_string()), ());
            }
            Requirement::Skill { skill, level, .. } => {
                if stats.get(&skill).is_none_or(|current| *current < level) {
                    stats.put(skill, level);
                }
            }
            Requirement::Qp(amount) if amount > max_qp => max_qp = amount,
            Requirement::QpCumulative(amount) => penalty = penalty.wrapping_add(amount),
            Requirement::Qp(_) => {}
        }
    }
    messages.push(colorize("%B[Quests Needed]"));
    messages.extend(
        quests
            .iter()
            .map(|(name, _)| format!("Completion of {}", name.as_deref().unwrap_or("null"))),
    );
    messages.push(" ".into());
    messages.push(colorize("%B[Skills Needed]"));
    for (skill, level) in stats.iter() {
        let name = SKILL_NAME.get(*skill as usize).ok_or_else(|| {
            super::Error::Index(format!("Index {skill} out of bounds for length 24"))
        })?;
        messages.push(format!("{level} {name}"));
    }
    messages.push(" ".into());
    messages.push(colorize("%B[Other Reqs]"));
    let total = max_qp.max(penalty).min(repository::available_points(h));
    let (meets_qp, _) = requirements::evaluate(h, player, &Requirement::Qp(total))?;
    is_met = is_met && meets_qp;
    if is_met {
        messages.push(colorize("%GCongratulations! You've earned this one."));
    }
    if !meets_qp {
        messages.push(format!("A total of {total} Quest Points."));
    }
    messages.push(String::new());
    messages.push(colorize(
        "%BDISCLAIMER: If you're seeing this screen, this quest is not",
    ));
    messages.push(colorize(
        "%Bimplemented yet. These are the requirements that you need in order",
    ));
    messages.push(colorize(
        "%Bto access implemented content that would normally require this quest",
    ));
    messages.push(String::new());
    messages.push("If you want to see more quests enter the game, consider".into());
    messages.push("contributing dialogue transcripts!".into());
    h.interface_text(player, name, 275, 2)?;
    let mut line = 11i32;
    for i in 0..=299usize {
        let entry = messages.get(i).map_or("", String::as_str);
        h.interface_text(player, entry, 275, line)?;
        line = line.wrapping_add(1);
    }
    h.open_interface(player, 275)
}
