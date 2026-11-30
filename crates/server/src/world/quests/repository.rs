//! `QuestRepository` over a host: each member is the persisted repository's
//! (`player::persisted::quests`) or the quest tab's (`world::player_tabs::
//! quests`), joined; what this module adds is the player and the world's
//! registry they run against, the log through the host, and the virtual
//! `getConfig`/`updateVarps` calls `syncronizeTab` makes on the quest objects.
use super::{Definition, Error, Host, Level, Player, Quest, Result};
use crate::player::persisted::quests as persisted;
use crate::world::player_tabs::{self, quests as tab};
use std::sync::Arc;

/// `QuestRepository.class.getName()`, the origin of its log lines.
pub const ORIGIN: &str = "core.game.node.entity.player.link.quest.QuestRepository";

/// `getStage(Quest)`: an index the map lacks fails unboxing.
pub fn stage(h: &mut dyn Host, owner: Player, quest: &Definition) -> Result<i32> {
    Ok(h.repository(owner)?.stage(&quest.persisted())?)
}

/// `getStage(Quests)`: 0 for an unregistered quest.
pub fn stage_of(h: &mut dyn Host, owner: Player, ordinal: i32) -> Result<i32> {
    let registry = h.registry();
    Ok(h.repository(owner)?
        .stage_of(registry.persisted(), ordinal)?)
}

/// `setStage(quest, stage)`: only an increase is stored; anything else logs
/// a warning naming the repository's player.
pub fn set_stage(h: &mut dyn Host, owner: Player, quest: &Definition, stage: i32) -> Result<()> {
    let name = h.name(owner)?;
    let mut warnings = Vec::new();
    h.repository(owner)?
        .set_stage(&quest.persisted(), stage, &name, &mut |level, text| {
            warnings.push((level, text.to_string()))
        })?;
    flush(h, warnings)
}

/// `setStageNonmonotonic(quest, stage)`.
pub fn set_stage_nonmonotonic(
    h: &mut dyn Host,
    owner: Player,
    quest: &Definition,
    stage: i32,
) -> Result<()> {
    h.repository(owner)?
        .set_stage_nonmonotonic(&quest.persisted(), stage);
    Ok(())
}

/// `incrementPoints(value)`.
pub fn increment_points(h: &mut dyn Host, owner: Player, value: i32) -> Result<()> {
    h.repository(owner)?.increment_points(value);
    Ok(())
}

/// `dockPoints(value)`.
pub fn dock_points(h: &mut dyn Host, owner: Player, value: i32) -> Result<()> {
    h.repository(owner)?.dock_points(value);
    Ok(())
}

/// `getPoints()`.
pub fn points(h: &mut dyn Host, owner: Player) -> Result<i32> {
    Ok(h.repository(owner)?.points)
}

/// `syncPoints()`.
pub fn sync_points(h: &mut dyn Host, owner: Player) -> Result<()> {
    let registry = h.registry();
    Ok(h.repository(owner)?.sync_points(registry.persisted())?)
}

/// `getAvailablePoints()`.
pub fn available_points(h: &mut dyn Host) -> i32 {
    h.registry().persisted().available_points()
}

/// `hasCompletedAll()`.
pub fn has_completed_all(h: &mut dyn Host, owner: Player) -> Result<bool> {
    let registry = h.registry();
    Ok(h.repository(owner)?.has_completed_all(registry.persisted()))
}

/// `isComplete(Quests)`: an unregistered quest logs an error and is not
/// complete.
pub fn is_complete(h: &mut dyn Host, owner: Player, ordinal: i32) -> Result<bool> {
    let registry = h.registry();
    let mut errors = Vec::new();
    let complete = h.repository(owner)?.is_complete(
        registry.persisted(),
        ordinal,
        super::quest_name(ordinal),
        &mut |level, text| errors.push((level, text.to_string())),
    )?;
    flush(h, errors)?;
    Ok(complete)
}

/// `hasStarted(Quests)`: checks the argument, not the lookup, so an
/// unregistered quest fails on the null quest.
pub fn has_started(h: &mut dyn Host, owner: Player, ordinal: i32) -> Result<bool> {
    let registry = h.registry();
    Ok(h.repository(owner)?
        .has_started(registry.persisted(), ordinal)?)
}

/// `getQuest(Quests)`.
pub fn get_quest(h: &mut dyn Host, ordinal: i32) -> Option<Arc<dyn Quest>> {
    h.registry().get(ordinal).cloned()
}

/// `forButtonId(buttonId)`: the first registered quest in the registry's order.
pub fn for_button(h: &mut dyn Host, button: i32) -> Option<Arc<dyn Quest>> {
    let registry = h.registry();
    let quest = tab::for_button(registry.persisted(), button)?;
    registry.object(quest).cloned()
}

/// `forIndex(index)`: the first registered quest in the registry's order.
pub fn for_index(h: &mut dyn Host, index: i32) -> Option<Arc<dyn Quest>> {
    let registry = h.registry();
    let quest = tab::for_index(registry.persisted(), index)?;
    registry.object(quest).cloned()
}

fn flush(h: &mut dyn Host, lines: Vec<(crate::player::save::Level, String)>) -> Result<()> {
    for (level, text) in lines {
        let level = match level {
            crate::player::save::Level::Warn => Level::Warn,
            _ => Level::Err,
        };
        h.log(ORIGIN, level, &text)?;
    }
    Ok(())
}

/// `syncronizeTab(player)` (`player_tabs::quests::syncronize_tab`, joined)
/// over the player's repository, with each quest's `getConfig` and
/// `updateVarps` dispatched to its registered object.
pub fn syncronize_tab(h: &mut dyn Host, player: Player) -> Result<()> {
    let registry = h.registry();
    let repository = h.repository(player)?.clone();
    let mut tab = Tab {
        h,
        player,
        registry: registry.clone(),
        failure: None,
        last_config: 0,
    };
    let result = tab::syncronize_tab(&mut tab, &repository, registry.persisted());
    let (failure, last) = (tab.failure.take(), tab.last_config);
    match result {
        Ok(()) => Ok(()),
        Err(_) if failure.is_some() => Err(failure.unwrap()),
        // `config[0]`/`config[1]` of a two-value config shorter than two.
        Err(player_tabs::Error::Index) => Err(Error::Index(format!(
            "Index {last} out of bounds for length {last}"
        ))),
        Err(player_tabs::Error::Null) => Err(Error::Null),
        Err(player_tabs::Error::Cast) => Err(Error::Cast),
        Err(other) => Err(Error::Binding(format!("{other:?}"))),
    }
}

/// `syncronizeTab`'s calls, answered by the framework's host and quest
/// objects. A failure of either is kept and returned as itself.
struct Tab<'a> {
    h: &'a mut dyn Host,
    player: Player,
    registry: Arc<super::Registry>,
    failure: Option<Error>,
    /// The length of the last config that is not three values long.
    last_config: usize,
}

impl Tab<'_> {
    fn keep(&mut self, error: Error) -> player_tabs::Error {
        self.failure = Some(error);
        player_tabs::Error::Binding("quests".into())
    }
    fn object(&mut self, quest: &persisted::Quest) -> player_tabs::Result<Arc<dyn Quest>> {
        match self.registry.object(quest).cloned() {
            Some(object) => Ok(object),
            None => Err(self.keep(Error::Binding(format!(
                "{} has no registered object",
                quest.name
            )))),
        }
    }
}

impl tab::Host for Tab<'_> {
    fn varp(&mut self, id: i32, value: i32, save: bool) -> player_tabs::Result<()> {
        let result = self.h.varp(self.player, id, value, save);
        result.map_err(|e| self.keep(e))
    }
    fn varbit(&mut self, id: i32, value: i32, save: bool) -> player_tabs::Result<()> {
        let result = self.h.varbit(self.player, id, value, save);
        result.map_err(|e| self.keep(e))
    }
    fn quest_config(
        &mut self,
        quest: &persisted::Quest,
        stage: i32,
    ) -> player_tabs::Result<Option<Vec<i32>>> {
        let object = self.object(quest)?;
        let result = object.get_config(&mut *self.h, self.player, stage);
        match result {
            Ok(config) => {
                if let Some(config) = &config {
                    if config.len() != 3 {
                        self.last_config = config.len();
                    }
                }
                Ok(config)
            }
            Err(e) => Err(self.keep(e)),
        }
    }
    fn update_varps(&mut self, quest: &persisted::Quest) -> player_tabs::Result<()> {
        let object = self.object(quest)?;
        let result = object.update_varps(&mut *self.h, self.player);
        result.map_err(|e| self.keep(e))
    }
}
