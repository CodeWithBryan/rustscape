//! `SlayerManager` (its save and parse hooks, the NPC kill hook, the task
//! accessors) and `SlayerUtils` (generate, canBeAssigned, assign,
//! pluralise), with `Master.hasRequirements` and `Master.hasSameTask`.
//!
//! Every call that leaves the slayer classes is one [`Host`] method, called
//! in the original's order. The player's manager is the caller's
//! (`getAttribute(player, "slayer-manager", ...)` after the login listener).
use super::data::{Master, Task};
use super::flags::Flags;
use super::{Error, Result};
use rs09_game_core::java_json::Json;

/// `Skills.SLAYER`.
pub const SLAYER: i32 = 18;
/// The varp the task flags are sent on (`taskFlags shr 4`).
pub const TASK_VARP: i32 = 2502;
/// `Items.DRAGON_SLAYER_GLOVES_12862`.
pub const DRAGON_SLAYER_GLOVES: i32 = 12862;

/// What the slayer classes reach outside themselves, one original call each.
pub trait Host {
    /// `SlayerManager.getInstance(player)`: the attribute read. The manager
    /// itself is the caller's argument; this only marks the read.
    fn instance(&mut self) -> Result<()>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `player.getSkills().getLevel(Skills.SLAYER)`.
    fn slayer_level(&mut self) -> Result<i32>;
    /// `player.getProperties().getCurrentCombatLevel()`.
    fn combat_level(&mut self) -> Result<i32>;
    /// ContentAPI `hasRequirement(player, quest, false)` (`Quests` constant).
    fn quest_requirement(&mut self, quest: &str) -> Result<bool>;
    /// `achievementDiaryManager.finishTask(player, diary, level, task)`.
    fn finish_diary_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()>;
    /// ContentAPI `setVarp(player, varp, value)` (save false).
    fn set_varp(&mut self, varp: i32, value: i32) -> Result<()>;
    /// `NPCDefinition.forId(id).getName()`; `None` is a null name.
    fn npc_name(&mut self, id: i32) -> Result<Option<String>>;
    /// ContentAPI `inEquipment(player, id)` (amount 1).
    fn in_equipment(&mut self, id: i32) -> Result<bool>;
    /// `FOGGlovesManager.updateCharges(player)`.
    fn update_fog_charges(&mut self) -> Result<()>;
    /// The killed NPC's `skills.maximumLifepoints`.
    fn npc_max_lifepoints(&mut self) -> Result<i32>;
    /// ContentAPI `rewardXP(player, skill, xp)`.
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `player.sendMessages(lines...)`.
    fn send_messages(&mut self, lines: &[String]) -> Result<()>;
    /// `player.spellBookManager.spellBook` (an interface id).
    fn spell_book(&mut self) -> Result<i32>;
}

/// One player's `SlayerManager`: its flags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manager {
    pub flags: Flags,
}

impl Manager {
    /// `hasTask()`: `amount > 0`.
    pub fn has_task(&self) -> bool {
        self.flags.task_amount() > 0
    }
    /// `getAmount()`.
    pub fn amount(&self) -> i32 {
        self.flags.task_amount()
    }
    /// `isCompleted`.
    pub fn is_completed(&self) -> bool {
        self.flags.task_amount() <= 0
    }
    /// `hasStarted()`.
    pub fn has_started(&self) -> bool {
        self.flags.completed_tasks > 0 || self.flags.task_amount() > 0
    }
    /// `getActiveTask()`: the task while one is held.
    pub fn active_task(&self) -> Result<Option<Task>> {
        if self.has_task() {
            return self.flags.task().map(Some);
        }
        Ok(None)
    }
    /// `clear()`: amount 0.
    pub fn clear(&mut self) {
        self.flags.set_task_amount(0);
    }
    /// `decrementAmount(amount)`: then the task varp.
    pub fn decrement_amount<H: Host + ?Sized>(&mut self, h: &mut H, amount: i32) -> Result<()> {
        self.flags.decrement_task_amount(amount);
        h.set_varp(TASK_VARP, self.flags.task_flags >> 4)
    }
    /// `getTaskName()`: the first NPC's name in lower case.
    pub fn task_name<H: Host + ?Sized>(&self, h: &mut H) -> Result<String> {
        let task = self.flags.task()?;
        let id = *task.row().ids.first().ok_or(Error::Index)?;
        let name = h.npc_name(id)?.ok_or(Error::Null)?;
        Ok(rs09_game_core::java_lower::lowercase_root(&name))
    }

    /// `savePlayer`: the `slayer` object, put into the root.
    pub fn save<H: Host + ?Sized>(&self, h: &mut H, root: &mut Json) -> Result<()> {
        h.instance()?;
        let mut slayer = Json::object();
        let mut put =
            |key: &str, value: Json| slayer.put(key, value).map(|_| ()).map_err(|_| Error::Cast);
        if !self.flags.removed.is_empty() {
            let removed = self
                .flags
                .removed
                .iter()
                .map(|task| Json::Text(task.ordinal().to_string()))
                .collect();
            put("removedTasks", Json::Array(removed))?;
        }
        put("taskStreak", Json::Text(self.flags.task_streak.to_string()))?;
        put(
            "totalTasks",
            Json::Text(self.flags.completed_tasks.to_string()),
        )?;
        put(
            "equipmentFlags",
            Json::Int(self.flags.equipment_flags as i64),
        )?;
        put("taskFlags", Json::Int(self.flags.task_flags as i64))?;
        put("rewardFlags", Json::Int(self.flags.reward_flags as i64))?;
        root.put("slayer", slayer)
            .map(|_| ())
            .map_err(|_| Error::Cast)
    }

    /// `parsePlayer`: reads the root's `slayer` object into these flags, in
    /// the original's order; a failure keeps every earlier write.
    pub fn parse<H: Host + ?Sized>(&mut self, h: &mut H, root: &Json) -> Result<()> {
        let data = object(root.get("slayer"))?.ok_or(Error::Null)?;
        h.instance()?;
        let flags = &mut self.flags;
        if let Some(m) = present(data.get("master")) {
            let master = Master::for_id(int(&m.text())?).ok_or(Error::Null)?;
            flags.set_master(master);
        }
        if let Some(t) = present(data.get("taskId")) {
            let task = Task::from_ordinal(int(&t.text())?).ok_or(Error::Index)?;
            flags.set_task(task)?;
        }
        if let Some(a) = present(data.get("taskAmount")) {
            flags.set_task_amount(int(&a.text())?);
        }
        if let Some(points) = present(data.get("points")) {
            flags.set_points(int(&points.text())?);
        }
        if let Some(streak) = present(data.get("taskStreak")) {
            flags.task_streak = int(&streak.text())?;
        }
        if present(data.get("learned_rewards")).is_some() {
            let learned = array(data.get("learned_rewards"))?.ok_or(Error::Null)?;
            for (i, value) in learned.iter().enumerate() {
                let unlocked = match value {
                    Json::Bool(b) => *b,
                    Json::Null => return Err(Error::Null),
                    _ => return Err(Error::Cast),
                };
                match i {
                    0 if unlocked => flags.unlock_broads(),
                    1 if unlocked => flags.unlock_ring(),
                    2 if unlocked => flags.unlock_helm(),
                    _ => {}
                }
            }
        }
        if let Some(removed) = array(data.get("removedTasks"))? {
            for value in removed {
                let task = Task::from_ordinal(int(&value.text())?).ok_or(Error::Index)?;
                flags.removed.push(task);
            }
        }
        // `slayerData["totalTasks"].toString()`: a missing value reads "null".
        let total = data
            .get("totalTasks")
            .map_or_else(|| "null".into(), Json::text);
        flags.completed_tasks = int(&total)?;
        if flags.completed_tasks >= 4 {
            flags.flag_can_earn_points();
        }
        if data.get("equipmentFlags").is_some() {
            flags.equipment_flags = int(&text_of(data.get("equipmentFlags")))?;
        }
        if data.get("taskFlags").is_some() {
            flags.task_flags = int(&text_of(data.get("taskFlags")))?;
        }
        if data.get("rewardFlags").is_some() {
            flags.reward_flags = int(&text_of(data.get("rewardFlags")))?;
        }
        Ok(())
    }

    /// `process(entity, NPCKillEvent)`: the hook of the killer's
    /// `Event.NPCKilled`, for an NPC of id `npc_id`.
    pub fn process<H: Host + ?Sized>(&mut self, h: &mut H, npc_id: i32) -> Result<()> {
        h.instance()?;
        if !(self.has_task() && self.flags.task()?.row().ids.contains(&npc_id)) {
            return Ok(());
        }
        let mut xp = h.npc_max_lifepoints()? as f64;
        if self.flags.task()?.row().dragon && h.in_equipment(DRAGON_SLAYER_GLOVES)? {
            xp *= 1.15;
            h.update_fog_charges()?;
        }
        h.reward_xp(SLAYER, xp)?;
        self.decrement_amount(h, 1)?;
        if self.has_task() {
            return Ok(());
        }
        let flags = &mut self.flags;
        flags.task_streak = flags.task_streak.wrapping_add(1);
        flags.completed_tasks = flags.completed_tasks.wrapping_add(1);
        if (flags.completed_tasks > 4 || flags.can_earn_points())
            && flags.master()? != Master::TURAEL
            && flags.points() < 64000
        {
            let row = flags.master()?.row();
            let mut points = row.streak_points[0];
            if flags.task_streak % 50 == 0 {
                points = flags.master()?.row().streak_points[2];
            } else if flags.task_streak % 10 == 0 {
                points = flags.master()?.row().streak_points[1];
            }
            flags.increment_points(points);
            if flags.points() > 64000 {
                flags.set_points(64000);
            }
            let lines = [
                format!(
                    "You've completed {} tasks in a row and received {} points, with a total of {}",
                    flags.task_streak,
                    points,
                    flags.points()
                ),
                format!(
                    "You have completed {} tasks in total. Return to a Slayer master.",
                    flags.completed_tasks
                ),
            ];
            h.send_messages(&lines)
        } else if flags.completed_tasks == 4 {
            h.send_message(
                "You've completed your task; you will start gaining points on your next task!",
            )?;
            flags.flag_can_earn_points();
            Ok(())
        } else if flags.master()? == Master::TURAEL {
            h.send_messages(&[
                "You've completed your task; Tasks from Turael do not award points.".into(),
                "Return to a Slayer master.".into(),
            ])
        } else {
            h.send_messages(&[
                format!(
                    "You've completed your task; Complete {} more task(s) to start gaining points.",
                    4i32.wrapping_sub(flags.completed_tasks)
                ),
                "Return to a Slayer master.".into(),
            ])
        }
    }

    /// `generate(master)`: `SlayerUtils.generate`, then `assign` when a
    /// task was drawn.
    pub fn generate<H: Host + ?Sized>(&mut self, h: &mut H, master: Master) -> Result<()> {
        let Some(task) = generate(self, h, master)? else {
            return Ok(());
        };
        assign(self, h, task, master)
    }
}

/// `SlayerUtils.canBeAssigned(player, task)`.
pub fn can_be_assigned<H: Host + ?Sized>(m: &Manager, h: &mut H, task: Task) -> Result<bool> {
    let row = task.row();
    Ok(h.slayer_level()? >= row.level_req
        && !{
            h.instance()?;
            m.flags.removed.contains(&task)
        }
        && match row.quest {
            None => true,
            Some(quest) => h.quest_requirement(quest)?,
        })
}

/// `SlayerUtils.generate(player, master)`: the master's index of the drawn
/// `Master.Task`, or `None`.
pub fn generate<H: Host + ?Sized>(m: &Manager, h: &mut H, master: Master) -> Result<Option<usize>> {
    let row = master.row();
    let mut tasks: Vec<usize> = Vec::new();
    let mut sum: i32 = 0;
    for (at, (task, weight, _)) in row.tasks.iter().enumerate() {
        if can_be_assigned(m, h, *task)? && task.row().combat_check <= h.combat_level()? {
            sum = sum.wrapping_add(*weight);
            tasks.push(at);
        }
    }
    // MutableList.shuffle(java.util.Random): Collections.shuffle.
    let mut i = tasks.len();
    while i > 1 {
        let j = h.next_int(i as i32)?;
        tasks.swap(i - 1, usize::try_from(j).map_err(|_| Error::Index)?);
        i -= 1;
    }
    let mut rnd = random(h, sum)?;
    for at in tasks {
        let weight = row.tasks[at].1;
        if rnd < weight {
            return Ok(Some(at));
        }
        rnd = rnd.wrapping_sub(weight);
    }
    Ok(None)
}

/// `RandomFunction.random(maxValue)`.
pub fn random<H: Host + ?Sized>(h: &mut H, max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.next_int(max)
}

/// `RandomFunction.random(a, b)`.
pub fn random_between<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    Ok(a.min(b)
        .wrapping_add(if n == 0 { 0 } else { random(h, n)? }))
}

/// `SlayerUtils.assign(player, task, master)`; `task` is the index in the
/// master's list.
pub fn assign<H: Host + ?Sized>(
    m: &mut Manager,
    h: &mut H,
    task: usize,
    master: Master,
) -> Result<()> {
    let (task, _, range) = *master.row().tasks.get(task).ok_or(Error::Index)?;
    h.instance()?;
    m.flags.set_master(master);
    h.instance()?;
    m.flags.set_task(task)?;
    h.instance()?;
    let amount = match range {
        None => {
            let [a, b] = master.row().default_range;
            random_between(h, a, b)?
        }
        Some([a, b]) => random_between(h, a, b)?,
    };
    m.flags.set_task_amount(amount);
    if master == Master::DURADEL {
        h.finish_diary_task("KARAMJA", 2, 8)?;
    } else if master == Master::VANNAKA {
        h.finish_diary_task("VARROCK", 1, 14)?;
    }
    h.instance()?;
    h.set_varp(TASK_VARP, m.flags.task_flags >> 4)
}

/// `Master.hasRequirements(player)`.
pub fn has_requirements<H: Host + ?Sized>(h: &mut H, master: Master) -> Result<bool> {
    let row = master.row();
    Ok(h.combat_level()? >= row.required_combat && h.slayer_level()? >= row.required_slayer)
}

/// `Master.hasSameTask(master, player)`: the stream reads the player's task
/// once per listed task (no short circuit).
pub fn has_same_task<H: Host + ?Sized>(m: &Manager, h: &mut H, master: Master) -> Result<bool> {
    let mut count = 0;
    for (task, _, _) in master.row().tasks {
        h.instance()?;
        if *task == m.flags.task()? {
            count += 1;
        }
    }
    Ok(count != 0)
}

/// `SlayerUtils.hasBroadWeaponEquipped(player, state)`: the battle state's
/// weapon id, ammunition item id and spell id (`None` for null).
pub fn has_broad_weapon_equipped<H: Host + ?Sized>(
    h: &mut H,
    weapon: Option<i32>,
    ammunition: Option<i32>,
    spell: Option<i32>,
) -> Result<bool> {
    Ok(weapon == Some(LEAF_BLADED_SPEAR)
        || weapon == Some(LEAF_BLADED_SWORD)
        || ammunition.is_some_and(|id| id == BROAD_ARROW || id == BROAD_TIPPED_BOLTS)
        || (spell == Some(31) && h.spell_book()? == MODERN_BOOK))
}

/// `Items.LEAF_BLADED_SPEAR_4158`.
pub const LEAF_BLADED_SPEAR: i32 = 4158;
/// `Items.LEAF_BLADED_SWORD_13290`.
pub const LEAF_BLADED_SWORD: i32 = 13290;
/// `Items.BROAD_ARROW_4160`.
pub const BROAD_ARROW: i32 = 4160;
/// `Items.BROAD_TIPPED_BOLTS_13280`.
pub const BROAD_TIPPED_BOLTS: i32 = 13280;
/// `SpellBook.MODERN.getInterfaceId()`.
pub const MODERN_BOOK: i32 = 192;

/// `SlayerUtils.pluralise(str)`.
pub fn pluralise(name: &str) -> String {
    match name {
        "black bear" => "bears".into(),
        "cyclops" => "cyclopes".into(),
        "guard dog" => "dogs".into(),
        "dwarf" => "dwarves".into(),
        "elf warrior" => "elves".into(),
        "jelly" => "jellies".into(),
        "nechryael" | "turoth" => name.into(),
        "tzhaar-mej" => "tzHaar".into(),
        "werewolf" => "werewolves".into(),
        "wolf" => "wolves".into(),
        "kalphite worker" => "kalphites".into(),
        "scarab swarm" => "scabarites".into(),
        _ => format!("{name}s"),
    }
}

fn present(value: Option<&Json>) -> Option<&Json> {
    value.filter(|v| !matches!(v, Json::Null))
}
fn text_of(value: Option<&Json>) -> String {
    value.map_or_else(|| "null".into(), Json::text)
}
fn int(text: &str) -> Result<i32> {
    rs09_game_core::java_string::parse_i32(text).ok_or(Error::Number)
}
/// Kotlin `as JSONObject` (nullable): another type fails as a cast.
fn object(value: Option<&Json>) -> Result<Option<&Json>> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(o @ Json::Object(_)) => Ok(Some(o)),
        Some(_) => Err(Error::Cast),
    }
}
/// Kotlin `as JSONArray?`.
fn array(value: Option<&Json>) -> Result<Option<&[Json]>> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Array(values)) => Ok(Some(values)),
        Some(_) => Err(Error::Cast),
    }
}
