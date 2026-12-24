//! TreeSpiritNPC (content/region/misthalin/lumbridge/quest/lostcity/TreeSpiritNPC.kt):
//! the Tree Spirit (655) that DramenTreeHook spawns from the Dramen tree on
//! Entrana. Its constructor makes it walk and not respawn; each tick
//! without a target clears it, else it attacks the target when out of
//! combat and is cleared (the target's `treeSpawned` attribute removed)
//! once the target is inactive or more than 15 tiles away; its death by a
//! player at stage 20 is stage 21 and the dialogue.
//!
//! Each body is over [`World`] (the live world's, super::super::super::live::lost_city;
//! the corpus's recording world, oracle/lost-city/native.rs). Checked
//! against fixtures/lost-city (docs/lost-city.md).
use super::lost_city_listeners::{Loc, Result};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.lostcity.TreeSpiritNPC";
/// `NPCs.TREE_SPIRIT_655`: `getIds()`.
pub const IDS: [i32; 1] = [655];
/// The attribute DramenTreeHook sets on the player.
pub const TREE_SPAWNED: &str = "treeSpawned";

/// `finalizeDeath`'s killer.
#[derive(Clone, Debug)]
pub enum Killer<P, N> {
    Player(P),
    Npc(N),
}

/// The world the NPC's members run over.
pub trait World {
    type P: Clone;
    type N: Clone;
    /// `isWalks = walks`.
    fn set_walks(&mut self, n: &Self::N, walks: bool) -> Result<()>;
    /// `isRespawn = respawn`.
    fn set_respawn(&mut self, n: &Self::N, respawn: bool) -> Result<()>;
    /// The `target` field.
    fn target(&mut self, n: &Self::N) -> Result<Option<Self::P>>;
    /// `clear()`.
    fn clear(&mut self, n: &Self::N) -> Result<()>;
    /// `super.handleTickActions()` (NPC's).
    fn super_tick(&mut self, n: &Self::N) -> Result<()>;
    /// `inCombat()`.
    fn in_combat(&mut self, n: &Self::N) -> Result<bool>;
    /// `attack(target)`.
    fn attack(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    /// `target.isActive()`.
    fn player_active(&mut self, p: &Self::P) -> Result<bool>;
    /// `target.getLocation()`.
    fn player_location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `getLocation()`.
    fn npc_location(&mut self, n: &Self::N) -> Result<Loc>;
    /// `target.removeAttribute(key)`.
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `super.finalizeDeath(killer)` (NPC's).
    fn super_finalize_death(
        &mut self,
        n: &Self::N,
        killer: &Killer<Self::P, Self::N>,
    ) -> Result<()>;
    /// ContentAPI `getQuestStage(player, LOST_CITY)`.
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// ContentAPI `setQuestStage(player, LOST_CITY, stage)`.
    fn set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// ContentAPI `sendDialogue(player, text)`.
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
}

/// The constructor's init block (after AbstractNPC's).
pub fn init_block<W: World + ?Sized>(w: &mut W, n: &W::N) -> Result<()> {
    w.set_walks(n, true)?;
    w.set_respawn(n, false)
}

/// `Location.getDistance(first, second)`: Euclidean, the plane ignored.
pub fn distance(a: Loc, b: Loc) -> f64 {
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    f64::from(dx * dx + dy * dy).sqrt()
}

/// `handleTickActions()`.
pub fn tick<W: World + ?Sized>(w: &mut W, n: &W::N) -> Result<()> {
    let Some(target) = w.target(n)? else {
        return w.clear(n);
    };
    w.super_tick(n)?;
    if !w.in_combat(n)? {
        w.attack(n, &target)?;
    }
    let gone = !w.player_active(&target)? || {
        let (theirs, mine) = (w.player_location(&target)?, w.npc_location(n)?);
        distance(theirs, mine) > 15.0
    };
    if gone {
        w.clear(n)?;
        w.remove_attribute(&target, TREE_SPAWNED)?;
    }
    Ok(())
}

/// `finalizeDeath(killer)`.
pub fn finalize_death<W: World + ?Sized>(
    w: &mut W,
    n: &W::N,
    killer: &Killer<W::P, W::N>,
) -> Result<()> {
    w.super_finalize_death(n, killer)?;
    if let Killer::Player(p) = killer
        && w.quest_stage(p)? == 20
    {
        w.set_quest_stage(p, 21)?;
        w.send_dialogue(
            p,
            "With the Tree Spirit defeated you can now chop the tree.",
        )?;
    }
    Ok(())
}
