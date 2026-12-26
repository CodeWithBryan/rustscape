//! Desert Treasure in the live world (docs/desert-treasure.md): the queued
//! scripts the quest's content asks for, run on the player's script queue
//! (super::scripts' `Queued::DesertTreasure`).
//!
//! - The troll reunion (`ChatFatherAndMotherTrollDialogueFile`'s stage-13
//!   `queueScript(player, 0, SOFT)`): fade to black (component 120), six
//!   ticks, teleport to (2836, 3739, 0), one tick, fade from black (170),
//!   six ticks, close the overlay and open
//!   `ChatFatherAndMotherTrollAfterDialogueFile`.
use super::{P, host::Live};
use crate::scripts::Strength;
use crate::world::{
    activities::Host as _,
    content::desert::father_troll_dialogue as ft,
    dialogue::{self as d, File, NodeHandle},
    dialogue_dsl::{Dialogue, api},
    interaction_listeners::{Function, FunctionKind},
};

/// A Desert Treasure script on a player's queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// The troll parents' fade back to their son.
    Reunion,
}

const LABEL: &str = "content.region.desert.quest.deserttreasure";
/// `Components.FADE_TO_BLACK_120`, `Components.FADE_FROM_BLACK_170`.
const FADE_TO_BLACK: i32 = 120;
const FADE_FROM_BLACK: i32 = 170;

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("Desert Treasure: {e:?}"))
}

impl Live {
    /// `queueScript(player, delay, strength) { ... }` of one of [`Script`].
    pub fn desert_treasure_queue(
        &mut self,
        p: &P,
        script: Script,
        delay: i32,
        strength: Strength,
    ) -> d::Result<()> {
        let body = super::scripts::Queued::DesertTreasure(script);
        let function = Function::new(FunctionKind::Void, LABEL, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, delay, strength, false),
        )
        .map(|_| ())
        .map_err(bind)
    }

    fn dt_delay(&mut self, p: &P, ticks: i32) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Delay(ticks))
    }
    fn dt_stop(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Stop)
    }

    /// One stage of a queued [`Script`].
    pub fn desert_treasure_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        match script {
            Script::Reunion => self.reunion(p, stage),
        }
    }

    fn reunion(&mut self, p: &P, stage: i32) -> crate::scripts::Result<bool> {
        match stage {
            0 => {
                self.close_overlay(&p.0).map_err(serr)?;
                self.open_overlay(&p.0, FADE_TO_BLACK).map_err(serr)?;
                self.dt_delay(p, 6)
            }
            1 => {
                self.set_teleport_location_of(p.node(), [2836, 3739, 0])
                    .map_err(serr)?;
                self.dt_delay(p, 1)
            }
            2 => {
                self.open_overlay(&p.0, FADE_FROM_BLACK).map_err(serr)?;
                self.dt_delay(p, 6)
            }
            3 => {
                self.close_overlay(&p.0).map_err(serr)?;
                let file = File::new(ft::ChatAfter);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[]).map_err(serr)?;
                self.dt_stop(p)
            }
            _ => self.dt_stop(p),
        }
    }
}

impl ft::Host for Live {
    fn troll_reunion_queue(&mut self, player: &NodeHandle) -> d::Result<()> {
        self.desert_treasure_queue(&P(player.clone()), Script::Reunion, 0, Strength::Soft)
    }
}
