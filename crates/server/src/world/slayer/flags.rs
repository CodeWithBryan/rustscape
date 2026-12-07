//! `SlayerFlags`: the bit-packed slayer state of one player, with Java's
//! `Int` arithmetic (two's complement, wrapping, shift counts masked to 31).
//!
//! `taskFlags`: bits 0-3 the master's ordinal, 4-10 the task's ordinal,
//! 11-18 the task amount, 20 "can earn points". `rewardFlags`: bit 0 broads,
//! 1 the slayer ring, 2 the slayer helm, 15-30 the points.
use super::data::{Master, Task};
use super::{Error, Result};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub task_flags: i32,
    pub reward_flags: i32,
    pub equipment_flags: i32,
    pub completed_tasks: i32,
    pub task_streak: i32,
    /// `removed`: an `ArrayList<Tasks>` (duplicates kept, in insertion order).
    pub removed: Vec<Task>,
}

fn shl(value: i32, by: i32) -> i32 {
    value.wrapping_shl(by as u32 & 31)
}

impl Flags {
    /// `getMaster()`: `Master.values()[taskFlags and 0xF]`.
    pub fn master(&self) -> Result<Master> {
        Master::from_ordinal(self.task_flags & 0xF).ok_or(Error::Index)
    }
    /// `setMaster(master)`.
    pub fn set_master(&mut self, master: Master) {
        self.task_flags = self.task_flags.wrapping_sub(self.task_flags & 0xF) | master.ordinal();
    }
    /// `getTask()`: `Tasks.values()[(taskFlags shr 4) and 0x7F]`.
    pub fn task(&self) -> Result<Task> {
        Task::from_ordinal((self.task_flags >> 4) & 0x7F).ok_or(Error::Index)
    }
    /// `setTask(tasks)`: reads the current task first.
    pub fn set_task(&mut self, task: Task) -> Result<()> {
        let current = self.task()?;
        self.task_flags =
            self.task_flags.wrapping_sub(shl(current.ordinal(), 4)) | shl(task.ordinal(), 4);
        Ok(())
    }
    /// `getTaskAmount()`.
    pub fn task_amount(&self) -> i32 {
        (self.task_flags >> 11) & 0xFF
    }
    /// `setTaskAmount(amount)`.
    pub fn set_task_amount(&mut self, amount: i32) {
        self.task_flags =
            self.task_flags.wrapping_sub(shl(self.task_amount(), 11)) | shl(amount, 11);
    }
    /// `decrementTaskAmount(amount)`.
    pub fn decrement_task_amount(&mut self, amount: i32) {
        self.set_task_amount(self.task_amount().wrapping_sub(amount));
    }
    /// `canEarnPoints()`.
    pub fn can_earn_points(&self) -> bool {
        (self.task_flags >> 20) & 1 == 1
    }
    /// `flagCanEarnPoints()`.
    pub fn flag_can_earn_points(&mut self) {
        self.task_flags |= 1 << 20;
    }
    pub fn is_broads_unlocked(&self) -> bool {
        self.reward_flags & 1 == 1
    }
    pub fn unlock_broads(&mut self) {
        self.reward_flags |= 1;
    }
    pub fn is_ring_unlocked(&self) -> bool {
        (self.reward_flags >> 1) & 1 == 1
    }
    pub fn unlock_ring(&mut self) {
        self.reward_flags |= 1 << 1;
    }
    pub fn is_helm_unlocked(&self) -> bool {
        (self.reward_flags >> 2) & 1 == 1
    }
    pub fn unlock_helm(&mut self) {
        self.reward_flags |= 1 << 2;
    }
    /// `setPoints(amount)`.
    pub fn set_points(&mut self, amount: i32) {
        self.reward_flags =
            self.reward_flags.wrapping_sub(shl(self.points(), 15)) | shl(amount, 15);
    }
    /// `getPoints()`.
    pub fn points(&self) -> i32 {
        (self.reward_flags >> 15) & 0xFFFF
    }
    /// `incrementPoints(amount)`.
    pub fn increment_points(&mut self, amount: i32) {
        self.set_points(self.points().wrapping_add(amount));
    }
    /// `clearTask()`: task 0, amount 0.
    pub fn clear_task(&mut self) -> Result<()> {
        self.set_task(Task(0))?;
        self.set_task_amount(0);
        Ok(())
    }
    /// `hasTask()` of the flags (`getTaskAmount() != 0`).
    pub fn has_task(&self) -> bool {
        self.task_amount() != 0
    }
    /// `fullClear()`: the removed list stays.
    pub fn full_clear(&mut self) {
        self.task_flags = 0;
        self.reward_flags = 0;
        self.equipment_flags = 0;
        self.completed_tasks = 0;
        self.task_streak = 0;
    }
}
