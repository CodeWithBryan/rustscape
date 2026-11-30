//! Clicking the minimap compass faces the camera north: an intentional
//! difference from RT4, on by default (the owner's decision of 2026-11-30;
//! `--no-compass-north` turns it off).
//!
//! In the pinned client the compass (client code 1339: 548:65 in the fixed
//! frame, 746:10 in the resizable one) does nothing when clicked. Its cached
//! components have no ops, no onOptionClick hook and no events;
//! `Cs1ScriptRunner.java:445-454` draws it and skips
//! `MiniMenu.addComponentEntries`, and `InterfaceList.processComponents` gives
//! client code 1339 no input. Later clients give the compass a "Face North"
//! option. With the option on, hovering the compass inside its click mask
//! (the mask it is drawn with) adds one client-side menu entry, "Face
//! North", which is the left-click default there. Choosing it sets the
//! camera's yaw target to 0 and leaves the pitch, through the same
//! `Follow::set_angles` that CS2 5504 uses. The follow camera draws
//! the yaw target directly (`Camera.yawTarget`), so the view snaps north.
//! Nothing is sent to the server, and no cache component or op is changed.
//!
//! With the option off, nothing here runs: the compass adds no entry and
//! is not a hit, exactly as before.
use crate::follow_camera::{Follow, Scene};
use crate::interaction::{Menu, MenuEntry};
use crate::ui::Component;

/// `Component.clientCode` of the compass.
pub const CLIENT_CODE: i32 = 1339;
/// The menu action of the client-side entry. Negative, so it is not an
/// RT4 `MiniMenu` action; no handler maps it to a packet.
pub const ACTION: i32 = -1339;
/// The entry's text, as later clients show it.
pub const OPTION: &str = "Face North";
/// `Camera.yawTarget` for north.
pub const YAW: f64 = 0.0;

/// Whether `point`, relative to the compass's top-left corner, lies inside
/// its click mask: one `[start, width]` per row, inclusive of the end, as
/// the minimap's own click test reads it (`Cs1ScriptRunner.java:415-418`).
pub fn inside(size: [i32; 2], mask: &[[i32; 2]], point: [i32; 2]) -> bool {
    let [px, py] = point;
    if px < 0 || py < 0 || px >= size[0] || py >= size[1] {
        return false;
    }
    mask.get(py as usize)
        .is_some_and(|&[start, width]| px >= start && px <= start + width)
}

/// The "Face North" entry for the compass.
pub fn entry() -> MenuEntry {
    MenuEntry {
        option: OPTION.into(),
        target: String::new(),
        action: ACTION,
        key: 0,
        args: [0; 2],
        cursor: -1,
    }
}

/// The compass's answer to `State::menu_at_with`'s special-component
/// callback. `over` tests the click mask and is asked only for the compass
/// with the option on. `Some(true)`: the entry was added and the compass is
/// a hit. `None` leaves the component to the generic walk, which is
/// always the answer with the option off, so that path is unchanged.
pub fn menu_special(
    enabled: bool,
    c: &Component,
    menu: &mut Menu,
    over: impl FnOnce() -> Result<bool, String>,
) -> Result<Option<bool>, String> {
    if !enabled || c.client_code != CLIENT_CODE || !over()? {
        return Ok(None);
    }
    menu.add(entry());
    Ok(Some(true))
}

/// Faces the camera north: the yaw target becomes 0, the pitch target is
/// kept, and both are clamped as CS2 5504 clamps them.
pub fn face_north(camera: &mut Follow, plane: i32, scene: &impl Scene) {
    camera.set_angles(camera.pitch_target, YAW, plane, scene);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat;
    impl Scene for Flat {
        fn ground(&self, _: i32, _: [i32; 2]) -> i32 {
            0
        }
        fn flags(&self, _: i32, _: i32, _: i32) -> u8 {
            0
        }
        fn height(&self, _: i32, _: i32, _: i32) -> i32 {
            0
        }
        fn occlusion(&self, _: i32, _: i32, _: i32) -> u8 {
            0
        }
    }

    #[test]
    fn faces_north_and_keeps_the_pitch() {
        for (pitch, yaw) in [(128.0, 1024.0), (300.0, 1.0), (383.0, 2046.0), (200.0, 0.0)] {
            let mut camera = Follow {
                pitch_target: pitch,
                yaw_target: yaw,
                ..Follow::default()
            };
            face_north(&mut camera, 0, &Flat);
            assert_eq!(camera.yaw_target, 0.0);
            assert_eq!(camera.pitch_target, pitch);
        }
    }

    #[test]
    fn the_entry_is_face_north_with_a_client_only_action() {
        let e = entry();
        assert_eq!(e.option, "Face North");
        assert_eq!(e.target, "");
        assert_eq!(e.action, ACTION);
        assert!(e.action < 0);
        assert_eq!(e.cursor, -1);
    }

    use crate::interaction::Menu;
    use crate::pack::Pack;
    use crate::ui::state::{DrawNode, Key, Rect, State};

    /// A frame holding only the compass: 548:65, a type 5 IF3 sprite with
    /// client code 1339, no ops and no events, as the pinned cache has it.
    fn compass() -> (State, Vec<DrawNode>) {
        let manifest =
            serde_json::to_vec(&serde_json::json!({"source":"compass test","files":{}})).unwrap();
        let mut bytes = b"RS09VIS1".to_vec();
        bytes.extend((manifest.len() as u32).to_le_bytes());
        bytes.extend(manifest);
        let mut state = State::new(Pack::decode(bytes).unwrap());
        let key = Key::component(548 << 16 | 65);
        state.components.insert(
            key,
            Component {
                id: 548 << 16 | 65,
                created_component_id: -1,
                kind: 5,
                if3: true,
                client_code: CLIENT_CODE,
                ..Default::default()
            },
        );
        let rect = Rect {
            x: 545,
            y: 4,
            w: 33,
            h: 33,
        };
        let node = DrawNode {
            key,
            rect,
            clip: rect,
            paint_clip: rect,
            subtree_end: 1,
        };
        (state, vec![node])
    }

    fn cancel() -> Menu {
        let mut menu = Menu::default();
        menu.add(MenuEntry {
            option: "Cancel".into(),
            target: String::new(),
            action: 1005,
            key: 0,
            args: [0; 2],
            cursor: -1,
        });
        menu
    }

    /// The menu and hit with the client's callback for the compass, whose
    /// mask test answers `over`.
    fn walk(enabled: bool, over: bool) -> (Vec<(i32, String)>, bool, usize) {
        let (mut state, nodes) = compass();
        let mut menu = cancel();
        let mut asked = 0;
        let hit = state.menu_at_with(&nodes, [560, 20], &mut menu, |c, _, menu| {
            menu_special(enabled, c, menu, || {
                asked += 1;
                Ok(over)
            })
            .unwrap()
        });
        let entries = menu
            .entries
            .into_iter()
            .map(|e| (e.action, e.option))
            .collect();
        (entries, hit, asked)
    }

    /// The same walk without any special callback: the original's path.
    fn generic() -> (Vec<(i32, String)>, bool) {
        let (mut state, nodes) = compass();
        let mut menu = cancel();
        let hit = state.menu_at(&nodes, [560, 20], &mut menu);
        let entries = menu
            .entries
            .into_iter()
            .map(|e| (e.action, e.option))
            .collect();
        (entries, hit)
    }

    #[test]
    fn on_the_compass_adds_face_north_on_top() {
        let (entries, hit, asked) = walk(true, true);
        assert_eq!(
            entries,
            [(1005, "Cancel".into()), (ACTION, "Face North".into())]
        );
        assert!(hit);
        assert_eq!(asked, 1);
    }

    #[test]
    fn off_the_compass_is_left_to_the_original_walk() {
        let (entries, hit, asked) = walk(false, true);
        assert_eq!((entries.clone(), hit), generic());
        assert_eq!(entries, [(1005, "Cancel".into())]);
        // The mask is not even read with the option off.
        assert_eq!(asked, 0);
    }

    #[test]
    fn outside_the_mask_is_left_to_the_original_walk() {
        let (entries, hit, _) = walk(true, false);
        assert_eq!((entries, hit), generic());
    }

    #[test]
    fn other_components_are_never_asked() {
        let mut menu = cancel();
        let minimap = Component {
            client_code: 1338,
            ..Default::default()
        };
        let answer = menu_special(true, &minimap, &mut menu, || panic!("asked")).unwrap();
        assert_eq!(answer, None);
        assert_eq!(menu.entries.len(), 1);
    }

    #[test]
    fn the_mask_bounds_the_hit() {
        // A 4 x 3 compass whose middle row is narrower.
        let mask = [[0, 3], [1, 1], [0, 3]];
        assert!(inside([4, 3], &mask, [0, 0]));
        assert!(inside([4, 3], &mask, [3, 0]));
        assert!(!inside([4, 3], &mask, [0, 1]));
        assert!(inside([4, 3], &mask, [2, 1]));
        assert!(!inside([4, 3], &mask, [3, 1]));
        assert!(!inside([4, 3], &mask, [4, 0]));
        assert!(!inside([4, 3], &mask, [0, 3]));
        assert!(!inside([4, 3], &mask, [-1, 0]));
        assert!(!inside([4, 3], &[], [0, 0]));
    }
}
