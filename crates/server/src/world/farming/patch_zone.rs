//! `FarmingPatchZone` (the pinned `content/global/skill/farming/FarmingPatchZone.kt`):
//! a MapArea and TickListener over the farming regions that sends Githan,
//! the gardening spirit, to a low-level player standing there, and its
//! nested `SpiritDialogue`.
//!
//! The bodies are functions over [`Host`] and [`SpiritHost`]; every call the
//! original makes outside the class is a required method with no default.
//! `playersInZone` is a `HashMap<Player, Int>`: its iteration order follows
//! the players' identity hashes. Under the pinned identity hash (the
//! oracle's `-XX:hashCode=2`, every hash 1) that is insertion order, which
//! [`PatchZone`] keeps (a removal keeps the others' order, a re-entry goes
//! last).
use super::{Result, farmers::Expression};

pub const CLASS: &str = "content.global.skill.farming.FarmingPatchZone";
/// `this::class.java.simpleName`: the zone's name is `<simple name>MapArea`.
pub const SIMPLE_NAME: &str = "FarmingPatchZone";
pub const DIALOGUE_CLASS: &str = "content.global.skill.farming.FarmingPatchZone$SpiritDialogue";
pub const GITHAN: i32 = 7122;
pub const FARMING: i32 = 19;
/// `getStatLevel(entity, FARMING) <= 15`.
pub const MAX_LEVEL: i32 = 15;
/// The ticks in the zone at which Githan comes: the first line, the second.
pub const FIRST_TICKS: i32 = 500;
pub const SECOND_TICKS: i32 = 1000;

pub const FIRST_LINE: &str = "In case you didn't know, you don't have to stand by your Farming patch. Your crops will grow even if you're not around.";
pub const SECOND_LINE: &str = "Did you know that if your Farming patch has fully grown, it will never catch disease or die? It will be perfectly safe until you choose to harvest it.";

/// `ZoneBorders.forRegion(regionId)`: `[x1, y1, x2, y2, plane]`.
pub fn region_borders(region: i32) -> [i32; 5] {
    let base_x = ((region >> 8) & 0xFF) << 6;
    let base_y = (region & 0xFF) << 6;
    let size = 64 - 1;
    [base_x, base_y, base_x + size, base_y + size, 0]
}

/// `defineAreaBorders()`: regions 12083 and 10548 and the box by Port
/// Phasmatys, in order.
pub fn borders() -> [[i32; 5]; 3] {
    [
        region_borders(12083),
        region_borders(10548),
        [3594, 3521, 3608, 3532, 0],
    ]
}

pub trait Host {
    type Player: Clone + PartialEq;
    type Npc: Clone;
    /// `getStatLevel(player, Skills.FARMING)`.
    fn static_level(&mut self, player: &Self::Player) -> Result<i32>;
    /// `player.isArtificial`.
    fn is_artificial(&mut self, player: &Self::Player) -> Result<bool>;
    /// `NPC(NPCs.GITHAN_7122)`.
    fn npc_new(&mut self, id: i32) -> Result<Self::Npc>;
    /// `npc.location = player.location`.
    fn set_npc_location_to(&mut self, npc: &Self::Npc, player: &Self::Player) -> Result<()>;
    /// `npc.init()`.
    fn npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.moveStep()`.
    fn npc_move_step(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.face(player)`.
    fn npc_face(&mut self, npc: &Self::Npc, player: &Self::Player) -> Result<()>;
    /// `openDialogue(player, SpiritDialogue(firstDialogue), npc)`.
    fn open_spirit_dialogue(
        &mut self,
        player: &Self::Player,
        first: bool,
        npc: &Self::Npc,
    ) -> Result<()>;
}

/// The zone object: `playersInZone`, in its iteration order.
#[derive(Clone, Debug)]
pub struct PatchZone<P> {
    pub players: Vec<(P, i32)>,
}
impl<P> Default for PatchZone<P> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
        }
    }
}

impl<P: Clone + PartialEq> PatchZone<P> {
    fn position(&self, player: &P) -> Option<usize> {
        self.players.iter().position(|(p, _)| p == player)
    }

    /// `areaEnter(entity)`; `None` for an entity that is not a player.
    pub fn area_enter<H: Host<Player = P>>(&mut self, h: &mut H, player: Option<&P>) -> Result<()> {
        let Some(player) = player else {
            return Ok(());
        };
        if self.position(player).is_none() && h.static_level(player)? <= MAX_LEVEL {
            self.players.push((player.clone(), 0));
        }
        Ok(())
    }

    /// `areaLeave(entity, logout)`; `None` for an entity that is not a
    /// player.
    pub fn area_leave(&mut self, player: Option<&P>) {
        if let Some(player) = player
            && let Some(at) = self.position(player)
        {
            self.players.remove(at);
        }
    }

    /// `tick()`: over a copy of the map, every player who is not
    /// artificial counts one more tick, after Githan at 500 and 1000.
    pub fn tick<H: Host<Player = P>>(&mut self, h: &mut H) -> Result<()> {
        for (player, ticks) in self.players.clone() {
            if !h.is_artificial(&player)? {
                if ticks == FIRST_TICKS {
                    spawn_githan(h, &player, true)?;
                } else if ticks == SECOND_TICKS {
                    spawn_githan(h, &player, false)?;
                }
                // `playersInZone[player] = ticks + 1`: a put, which adds a
                // player the spawn removed back at the end.
                let next = ticks.wrapping_add(1);
                match self.position(&player) {
                    Some(at) => self.players[at].1 = next,
                    None => self.players.push((player, next)),
                }
            }
        }
        Ok(())
    }
}

/// `spawnGithan(player, firstDialogue)`.
pub fn spawn_githan<H: Host>(h: &mut H, player: &H::Player, first: bool) -> Result<()> {
    let npc = h.npc_new(GITHAN)?;
    h.set_npc_location_to(&npc, player)?;
    h.npc_init(&npc)?;
    h.npc_move_step(&npc)?;
    h.npc_face(&npc, player)?;
    h.open_spirit_dialogue(player, first, &npc)
}

/// SpiritDialogue's calls outside its class.
pub trait SpiritHost {
    /// The DialogueFile's `stage`.
    fn stage(&mut self) -> Result<i32>;
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `npcl(expression, message)`.
    fn npcl(&mut self, expression: Expression, message: &str) -> Result<()>;
    /// The overridden `end()` (dispatched virtually: [`spirit_end`]).
    fn end(&mut self) -> Result<()>;
    /// DialogueFile's own `end()` (`super.end()`).
    fn base_end(&mut self) -> Result<()>;
    /// Whether the file's `npc` is set.
    fn has_npc(&mut self) -> Result<bool>;
    /// `poofClear(npc)` of the file's NPC.
    fn poof_clear(&mut self) -> Result<()>;
}

/// `SpiritDialogue.handle(componentID, buttonID)`.
pub fn spirit_handle<H: SpiritHost>(h: &mut H, first: bool) -> Result<()> {
    match h.stage()? {
        0 => {
            h.npcl(
                Expression::Neutral,
                if first { FIRST_LINE } else { SECOND_LINE },
            )?;
            let stage = h.stage()?;
            h.set_stage(stage.wrapping_add(1))
        }
        1 => h.end(),
        _ => Ok(()),
    }
}

/// `SpiritDialogue.end()`: `super.end()`, then `poofClear(npc ?: return)`.
pub fn spirit_end<H: SpiritHost>(h: &mut H) -> Result<()> {
    h.base_end()?;
    if !h.has_npc()? {
        return Ok(());
    }
    h.poof_clear()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_borders_are_the_two_regions_and_the_box() {
        assert_eq!(region_borders(12083), [3008, 3264, 3071, 3327, 0]);
        assert_eq!(borders()[1], [2624, 3328, 2687, 3391, 0]);
    }
}
