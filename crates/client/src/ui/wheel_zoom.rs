//! Mouse-wheel zoom in live play: an intentional difference from RT4, on by
//! default (the owner's decision of 2027-01-01; `--no-wheel-zoom` turns it
//! off).
//!
//! Nothing in the pinned client reads the wheel for the camera; only its
//! plugin API changes `Camera.ZOOM` (`API.UpdateCameraZoom`, API.java:190).
//! This takes that method's step and limits, once per wheel detent: up moves
//! the camera in, down moves it out. The wheel zooms only where the world
//! could be clicked and nothing under the pointer scrolls, so interfaces keep
//! their own wheel input. Nothing is sent to the server.
use super::state::{DrawNode, State};

/// `API.UpdateCameraZoom`'s step and the limits of its clamp.
pub const STEP: i32 = 50;
pub const MIN: i32 = 1;
pub const MAX: i32 = 2000;

/// `Camera.ZOOM` after `rotation` detents, positive downwards.
pub fn step(zoom: i32, rotation: i32) -> i32 {
    zoom.saturating_add(rotation.saturating_mul(STEP))
        .clamp(MIN, MAX)
}

/// Whether a component under `point` scrolls with the wheel: an IF3 one with
/// an onScroll hook, or an IF1 layer with a scrollbar, whose 16 pixel bar
/// stands right of the layer and whose bottom edge counts
/// (`scrollbar::Drag::handle`).
pub fn taken(state: &State, nodes: &[DrawNode], point: [i32; 2]) -> bool {
    nodes.iter().any(|node| {
        let Some(c) = state.components.get(&node.key) else {
            return false;
        };
        if c.if3 {
            c.on_scroll.is_some() && node.rect.contains(point) && node.clip.contains(point)
        } else {
            let r = node.rect;
            c.scroll_max_v > r.h
                && (r.x..r.x + r.w + 16).contains(&point[0])
                && (r.y..=r.y + r.h).contains(&point[1])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pack::Pack,
        ui::{
            Component,
            state::{Key, Rect},
        },
    };

    #[test]
    fn up_zooms_in_and_down_zooms_out_within_the_limits() {
        assert_eq!(step(600, -1), 550);
        assert_eq!(step(600, 1), 650);
        assert_eq!(step(600, 3), 750);
        assert_eq!(step(30, -1), MIN);
        assert_eq!(step(1990, 1), MAX);
        assert_eq!(step(600, i32::MIN), MIN);
        assert_eq!(step(600, i32::MAX), MAX);
    }

    /// One component laid out at (10, 20), 100 x 50.
    fn over(component: Component, point: [i32; 2]) -> bool {
        let manifest =
            serde_json::to_vec(&serde_json::json!({"source":"wheel test","files":{}})).unwrap();
        let mut bytes = b"RS09VIS1".to_vec();
        bytes.extend((manifest.len() as u32).to_le_bytes());
        bytes.extend(manifest);
        let mut state = State::new(Pack::decode(bytes).unwrap());
        let key = Key::component(7 << 16);
        state.components.insert(key, component);
        let rect = Rect {
            x: 10,
            y: 20,
            w: 100,
            h: 50,
        };
        let node = DrawNode {
            key,
            rect,
            clip: rect,
            paint_clip: rect,
            subtree_end: 1,
        };
        taken(&state, &[node], point)
    }

    #[test]
    fn components_that_scroll_keep_the_wheel() {
        let scrolls = || Component {
            if3: true,
            on_scroll: Some(Vec::new()),
            ..Component::default()
        };
        assert!(over(scrolls(), [10, 20]));
        assert!(!over(scrolls(), [110, 20]));
        let still = Component {
            if3: true,
            ..Component::default()
        };
        assert!(!over(still, [10, 20]));
    }

    #[test]
    fn a_legacy_layer_keeps_the_wheel_over_its_scrollbar_too() {
        let layer = |range| Component {
            if3: false,
            scroll_max_v: range,
            ..Component::default()
        };
        assert!(over(layer(200), [125, 70]));
        assert!(!over(layer(200), [126, 70]));
        assert!(!over(layer(200), [125, 71]));
        // Nothing to scroll.
        assert!(!over(layer(50), [50, 40]));
    }
}
