//! Tears of Guthix in the live world (docs/tears-of-guthix.md): the services of Juna's file and the chasm's
//! listeners (world::content::lumbridge::juna_dialogue::Host). The listeners themselves, JunaDialogue and
//! TearsOfGuthixListeners, are listener-kit ports the live world registers from the class scan
//! (world/live/ported/listeners.rs); the quest class is in world/live/quests.rs' PORTED.
//!
//! - the clock and the total experience as the quest class reads them (world/live/quests.rs);
//! - the rocks' climb: `ForceMovement.run(..., Animation(1148), Animation(1148), Direction.WEST, 13)` with its end
//!   animation set to `Animation.RESET` (the live ForceMovement pulse, as All Fired Up's climb);
//! - `LightCreatureBehavior.moveLightCreature`: `setNextWalk()` (ticks + 5 + randomize(10) on the world's shared
//!   generator), then `Pathfinder.find(npc, location, true, Pathfinder.PROJECTILE).walk(npc)`: the projectile
//!   traversal over the scene's clipping, its points walked (`Path.walk`: nothing while movement-locked, the queue
//!   reset, each point added);
//! - ContentAPI `forceMove` (no callback) and `Entity.teleport`;
//! - `TearsOfGuthixMinigame.startGame` is refused by name: the minigame (its tab, the queued walk and bowl, the
//!   streams' global tick and the rewards) is not ported (a named dead end, docs/live-world.md).
use super::{P, host::Live};
use crate::world::{
    content::lumbridge::juna_dialogue as juna,
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
    pathfinding::{self as pf, projectile},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The scene's clipping flags as the projectile traversal reads them.
struct Flags<'a>(&'a mut Live);
impl projectile::Context for Flags<'_> {
    fn flag(&mut self, z: i32, x: i32, y: i32, projectile: bool) -> pf::Result<i32> {
        let walk = &mut self.0.walk;
        walk.scene
            .context(&mut walk.maps)
            .clipping(Location::new(x, y, z), projectile)
            .map_err(|e| pf::Error::Binding(e.0))
    }
}

impl juna::Host for Live {
    fn tog_current_time_millis(&mut self) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(bind)?;
        Ok(now.as_millis() as i64)
    }
    fn tog_total_xp(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| profile.skills.total_xp())
            .map_err(bind)
    }
    fn tog_start_game(&mut self, _: &NodeHandle) -> Result<()> {
        Err(Error::Binding(
            "not ported in the live world: TearsOfGuthixMinigame.startGame (the Tears of Guthix minigame)".into(),
        ))
    }
    fn tog_climb(&mut self, player: &NodeHandle, start: [i32; 3], destination: [i32; 3]) -> Result<()> {
        use crate::world::force_movement as fm;
        let p = P(player.clone());
        let movement = self
            .force_movement_anims(
                &p,
                start,
                destination,
                1148,
                1148,
                fm::Direction::West,
                13,
            )
            .map_err(bind)?;
        // `.endAnimation = Animation.RESET`: (-1, VERY_HIGH).
        movement.write().end_animation = Some(crate::definitions::item::Shared::new(fm::Animation {
            id: -1,
            priority: fm::Priority::VeryHigh,
        }));
        Ok(())
    }
    fn tog_move_light_creature(&mut self, npc: &P, location: [i32; 3]) -> Result<()> {
        let node = npc.node();
        // setNextWalk(): nextWalk = GameWorld.ticks + 5 + RandomFunction.randomize(10).
        let delay = self
            .inner
            .generators
            .shared_next_int(10)
            .ok_or_else(|| Error::Binding("Random.nextInt(10)".into()))?;
        let ticks = self.inner.ticks;
        if let Some(row) = self.inner.npcs.rows.get(&node) {
            row.brain.fields.write().next_walk = ticks.wrapping_add(5).wrapping_add(delay);
        }
        let start = self.inner.state.node_location(node).map_err(bind)?;
        let [x, y, z] = location;
        let end = Location::new(x, y, z);
        let path = projectile::find(&mut Flags(self), start.as_ref(), Some(&end)).map_err(bind)?;
        let path = pf::Path {
            successful: path.successful,
            move_near: path.move_near,
            points: path.points.iter().map(|p| [p.x, p.y]).collect(),
        };
        self.with_walk(|world| world.walk_path(node, path)).map_err(bind)
    }
    fn tog_force_move(
        &mut self,
        player: &NodeHandle,
        start: [i32; 3],
        destination: [i32; 3],
        start_arrive: i32,
        destination_arrive: i32,
        anim: i32,
    ) -> Result<()> {
        let p = P(player.clone());
        self.plain_force_move(
            &p,
            start,
            destination,
            start_arrive,
            destination_arrive,
            None,
            anim,
        )
        .map_err(Error::Binding)
    }
    fn tog_teleport(&mut self, player: &NodeHandle, location: [i32; 3]) -> Result<()> {
        let p = P(player.clone());
        self.set_teleport_location_of(p.node(), location)
            .map_err(Error::Binding)
    }
}
