//! Dragging with the middle mouse button turns the follow camera: an
//! intentional difference (the owner's request of 2027-01-01), on by default,
//! off with `--no-middle-drag`. The original ignores the button. It moves the
//! targets the arrow keys move, one unit (2048 to a turn) a pixel: dragging
//! left is the right arrow, dragging down the up arrow.

/// Whether a drag that began over the world is under way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drag {
    held: bool,
}
impl Drag {
    /// One frame: `pressed` when the button went down in it, `down` while it
    /// is held. A press over an interface starts no drag; one that began over
    /// the world lasts until the button is released, wherever the pointer is.
    pub fn step(&mut self, pressed: bool, down: bool, over_world: bool) -> bool {
        self.held = down && (self.held || pressed && over_world);
        self.held
    }
}

/// The pitch and yaw targets after the pointer moved by `moved` pixels
/// (right and down positive). The caller clamps them as it does the keys'.
pub fn turn([pitch, yaw]: [f64; 2], moved: [f64; 2]) -> [f64; 2] {
    [pitch + moved[1], yaw - moved[0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_starts_over_the_world_and_lasts_until_the_release() {
        let mut drag = Drag::default();
        assert!(!drag.step(false, false, true));
        assert!(drag.step(true, true, true));
        // Over an interface now: still the same drag.
        assert!(drag.step(false, true, false));
        assert!(!drag.step(false, false, true));
    }

    #[test]
    fn a_press_on_an_interface_never_becomes_a_drag() {
        let mut drag = Drag::default();
        assert!(!drag.step(true, true, false));
        assert!(!drag.step(false, true, true));
    }

    #[test]
    fn a_pixel_is_a_unit_and_follows_the_keys_directions() {
        assert_eq!(turn([200.0, 100.0], [10.0, 0.0]), [200.0, 90.0]);
        assert_eq!(turn([200.0, 100.0], [0.0, 10.0]), [210.0, 100.0]);
    }
}
