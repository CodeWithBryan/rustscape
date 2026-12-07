//! Graphics at a location: `PacketDispatch.sendPositionedGraphic` (one
//! player's `PositionedGraphic` packet) and `Graphics.send(graphic,
//! location)` (a `GraphicUpdateFlag` on the location's region chunk, written
//! to every player the chunk updates reach, as a `chunk_sync::Flag::Foreign`
//! whose key names the graphic).
use super::{P, host::Live};
use crate::{
    definitions::item::Shared,
    world::{chunk_sync, doors::Location, ground_manager as gm},
};
use std::collections::HashMap;

/// The foreign chunk flag keys of the graphics (above the scenery
/// animations' `1 << 41`).
const GRAPHIC_BASE: usize = 1 << 42;

/// Whether a foreign chunk flag key is a `GraphicUpdateFlag`'s.
pub fn owns_flag(key: usize) -> bool {
    key >= GRAPHIC_BASE
}

/// This tick's `GraphicUpdateFlag`s by key: the location and the graphic's
/// id, height and delay.
#[derive(Default)]
pub struct GraphicFlags {
    flags: HashMap<usize, ([i32; 3], [i32; 3])>,
    next: usize,
}

impl Live {
    /// `player.getPacketDispatch().sendPositionedGraphic(id, height, delay,
    /// location)`: the scene position (26) and the graphic (17) relative to
    /// the player's last scene base, with no offset in the chunk. `false`
    /// when the player has no scene yet.
    pub fn send_positioned_graphic(
        &mut self,
        p: &P,
        [id, height, delay]: [i32; 3],
        at: [i32; 3],
    ) -> bool {
        let Some(last) = self.inner.canonical(p).render.read().last_scene.clone() else {
            return false;
        };
        let [lx, ly, _] = last.coordinates();
        let scene_x = at[0] - (((lx >> 3) - 6) << 3);
        let scene_y = at[1] - (((ly >> 3) - 6) << 3);
        for frame in
            rs09_protocol::game::updates::positioned_graphic(scene_x, scene_y, 0, id, height, delay)
        {
            self.inner.queue_native(p, frame);
        }
        true
    }

    /// `Graphics.send(graphic, location)`: a `GraphicUpdateFlag` flagged on
    /// the location's region chunk.
    pub fn send_graphics_at(&mut self, graphic: [i32; 3], at: [i32; 3]) -> Result<(), String> {
        let key = GRAPHIC_BASE + self.round.graphics.next;
        self.round.graphics.next += 1;
        self.round.graphics.flags.insert(key, (at, graphic));
        let [x, y, z] = at;
        let chunk =
            gm::Context::chunk(self, Location::new(x, y, z)).map_err(|e| format!("{e:?}"))?;
        let live = &mut *self;
        chunk_sync::flag_with(
            &chunk,
            Some(Shared::new(chunk_sync::Flag::Foreign(key))),
            &mut |c| {
                gm::Context::flagged(live, c)
                    .map_err(|e| chunk_sync::Error::Binding(format!("{e:?}")))
            },
        )
        .map_err(|e| format!("{e:?}"))
    }

    /// `GraphicUpdateFlag.write(buffer)` for the flag `key`.
    pub fn write_graphic_flag(
        &mut self,
        key: usize,
        buffer: &chunk_sync::Buffer,
    ) -> chunk_sync::Result<()> {
        let ([x, y, _], [id, height, delay]) =
            *self.round.graphics.flags.get(&key).ok_or_else(|| {
                chunk_sync::Error::Binding(format!("an unknown chunk flag {key}"))
            })?;
        let mut w = rs09_protocol::buffer::Writer::new();
        w.p1(17);
        // (getChunkOffsetX() << 4) | (getChunkOffsetY() & 0x7).
        w.p1(((x & 7) << 4) | (y & 7));
        w.p2(id);
        w.p1(height);
        w.p2(delay);
        buffer.write().payload.extend(w.into_vec());
        Ok(())
    }

    /// `ChunkUpdateTracker.resetAll`: the graphic flags go with the other
    /// chunk flags.
    pub fn clear_graphic_flags(&mut self) {
        self.round.graphics.flags.clear();
    }
}
