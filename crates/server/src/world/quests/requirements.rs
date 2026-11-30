//! `core.game.requirement` (Requirement.kt): `SkillReq`, `QuestReq`, `QPReq`,
//! `QPCumulative` and their `evaluate`, over the `QuestRequirements` table
//! ([`super::table::REQUIREMENTS`]).
use super::{Host, Player, Req, Result, quest, quest_ordinal, repository, table};

/// A requirement object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requirement {
    /// `SkillReq(skillId, level, soft)`: `soft` is stored and never read.
    Skill { skill: i32, level: i32, soft: bool },
    /// `QuestReq(questReq, stageRequired)`: `questReq` by its position in
    /// `QuestRequirements.values()`.
    Quest { requirement: usize, stage: i32 },
    /// `QPReq(amount)`.
    Qp(i32),
    /// `QPCumulative(amount)`.
    QpCumulative(i32),
}

/// `QuestRequirements.values()[i]`: its constant, `Quests` constant and
/// requirements.
pub fn row(requirement: usize) -> &'static (&'static str, &'static str, &'static [Req]) {
    &table::REQUIREMENTS[requirement]
}

/// The position of a `QuestRequirements` constant.
pub fn position(constant: &str) -> Option<usize> {
    table::REQUIREMENTS
        .iter()
        .position(|(c, _, _)| *c == constant)
}

/// `QuestReq(questReq)` with the default stage, 100.
pub fn quest_req(requirement: usize) -> Requirement {
    Requirement::Quest {
        requirement,
        stage: 100,
    }
}

/// The table's requirement as the object the enum constructs.
pub fn object(req: &Req) -> Requirement {
    match *req {
        Req::Skill { skill, level, soft } => Requirement::Skill { skill, level, soft },
        Req::Quest { requirement, stage } => Requirement::Quest {
            requirement: position(requirement).expect("the table names its own constants"),
            stage,
        },
        Req::Qp(amount) => Requirement::Qp(amount),
    }
}

/// `evaluate(player)`: whether it is met, and the requirements left unmet.
pub fn evaluate(
    h: &mut dyn Host,
    player: Player,
    req: &Requirement,
) -> Result<(bool, Vec<Requirement>)> {
    match *req {
        Requirement::Skill { skill, level, .. } => {
            let met = h.stat_level(player, skill)? >= level;
            Ok((met, if met { vec![] } else { vec![*req] }))
        }
        Requirement::Quest { requirement, stage } => {
            let (_, constant, requirements) = row(requirement);
            let ordinal = quest_ordinal(constant).expect("the table names Quests constants");
            let registered = h.registry().get(ordinal).cloned();
            let mut unmet = Vec::new();
            let mut is_met = true;
            match registered {
                None => {
                    for nested in requirements.iter() {
                        let (met, reqs) = evaluate(h, player, &object(nested))?;
                        is_met = is_met && met;
                        unmet.extend(reqs);
                    }
                    unmet.push(Requirement::QpCumulative(5));
                }
                Some(quest) => {
                    is_met = quest::get_stage(h, quest.definition(), player)? >= stage;
                    if !is_met {
                        unmet.push(*req);
                    }
                    unmet.push(Requirement::QpCumulative(quest.definition().points));
                }
            }
            Ok((is_met, unmet))
        }
        Requirement::Qp(amount) => {
            let needed = amount.min(repository::available_points(h));
            let met = repository::points(h, player)? >= needed;
            Ok((met, if met { vec![] } else { vec![*req] }))
        }
        Requirement::QpCumulative(_) => Ok((false, vec![*req])),
    }
}
