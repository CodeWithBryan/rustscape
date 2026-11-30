//! The full-window modal backdrop: an opt-in difference from RT4, off by
//! default (the owner's decision of 2026-11-29; `--full-window-backdrop`).
//!
//! Some modal interfaces start with a filled rectangle as large as their
//! container (skill guide 499's component 0: colour 0x46341D, alpha 80,
//! size mode 2 at 16391/16384). The server opens modals into the resizable
//! frame's slot 746:6, which is 512 x 334 and centred, so in the original
//! that backdrop dims only the centre of a large resizable window. With the
//! option on, such a backdrop is drawn over the whole scene viewport (the
//! component with client code 1337) instead. Only that fill grows: every
//! other component, input hit tests included, keeps the original layout.
//! The fixed frame (548) is unchanged, and so is everything with the option
//! off.
use super::{
    Component,
    state::{DrawNode, Rect, State},
};

/// The resizable and full-screen top level (`Components.TOPLEVEL_FULLSCREEN_746`).
pub const RESIZABLE_ROOT: i32 = 746;
/// The resizable frame's modal slot: `InterfaceType.DEFAULT`'s child 6.
pub const MODAL_SLOT: i32 = (RESIZABLE_ROOT << 16) | 6;
/// Size mode 2's whole parent (`baseWidth * parentW >> 14`).
const WHOLE: i32 = 1 << 14;

/// Whether a component is a full-container backdrop: a translucent IF3
/// filled rectangle at the top of its interface, placed at (0, 0) and sized
/// to at least the whole of its container by size mode 2. An opaque one
/// (alpha 0) is a background, not a dim, and is left alone.
pub fn is_backdrop(c: &Component) -> bool {
    c.if3
        && c.kind == 3
        && c.filled
        && c.alpha != 0
        && c.overlayer == -1
        && c.dynamic_width_value == 2
        && c.dynamic_height_value == 2
        && c.base_width >= WHOLE
        && c.base_height >= WHOLE
        && c.base_x == 0
        && c.base_y == 0
        && c.x_mode == 0
        && c.y_mode == 0
}

/// The rectangle (laid out, then clipped) a node's fill is drawn over. It is
/// the node's own, as in the original, unless `enabled`, the resizable frame
/// is the root, the node is an [`is_backdrop`] component of the interface
/// open in the modal slot and a scene viewport is laid out: then it is the
/// viewport's visible rectangle.
pub fn fill_rect(
    state: &State,
    nodes: &[DrawNode],
    node: &DrawNode,
    enabled: bool,
) -> (Rect, Rect) {
    let own = (node.rect, node.clip);
    if !enabled || state.root != RESIZABLE_ROOT || node.key.child != -1 {
        return own;
    }
    let group = node.key.id >> 16;
    if state.subinterfaces.get(&MODAL_SLOT).map(|entry| entry.0) != Some(group) {
        return own;
    }
    if !state.components.get(&node.key).is_some_and(is_backdrop) {
        return own;
    }
    match super::viewport::find(state, nodes) {
        Some((_, visible)) if visible.w > 0 && visible.h > 0 => (visible, visible),
        _ => own,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pack::Pack, ui::state::Key};

    fn state() -> State {
        let manifest =
            serde_json::to_vec(&serde_json::json!({"source":"backdrop test","files":{}})).unwrap();
        let mut bytes = b"RS09VIS1".to_vec();
        bytes.extend((manifest.len() as u32).to_le_bytes());
        bytes.extend(manifest);
        State::new(Pack::decode(bytes).unwrap())
    }

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    fn node(key: Key, r: Rect) -> DrawNode {
        DrawNode {
            key,
            rect: r,
            clip: r,
            paint_clip: r,
            subtree_end: 0,
        }
    }

    /// 499:0 as the pinned cache has it.
    fn skill_guide_backdrop() -> Component {
        Component {
            if3: true,
            kind: 3,
            filled: true,
            overlayer: -1,
            color: 0x46341D,
            alpha: 80,
            dynamic_width_value: 2,
            dynamic_height_value: 2,
            base_width: 16391,
            base_height: 16391,
            ..Component::default()
        }
    }

    /// A 1024 x 768 resizable window with 499 open in 746:6: the viewport
    /// fills the window and the modal slot is the centred 512 x 334.
    fn resizable() -> (State, Vec<DrawNode>, Key) {
        let mut state = state();
        state.root = RESIZABLE_ROOT;
        let view = Key::component((RESIZABLE_ROOT << 16) | 2);
        state.components.insert(
            view,
            Component {
                if3: true,
                client_code: super::super::viewport::CLIENT_CODE,
                ..Component::default()
            },
        );
        let backdrop = Key::component(499 << 16);
        state.components.insert(backdrop, skill_guide_backdrop());
        state.subinterfaces.insert(MODAL_SLOT, (499, 0));
        let nodes = vec![
            node(view, rect(0, 0, 1024, 768)),
            node(backdrop, rect(256, 217, 512, 334)),
        ];
        (state, nodes, backdrop)
    }

    fn sides((r, c): (Rect, Rect)) -> [[i32; 4]; 2] {
        [[r.x, r.y, r.w, r.h], [c.x, c.y, c.w, c.h]]
    }

    const MODAL: [[i32; 4]; 2] = [[256, 217, 512, 334]; 2];

    #[test]
    fn off_keeps_the_original_modal_rectangle() {
        let (state, nodes, _) = resizable();
        assert_eq!(sides(fill_rect(&state, &nodes, &nodes[1], false)), MODAL);
    }

    #[test]
    fn on_covers_the_whole_viewport_in_the_resizable_frame() {
        let (state, nodes, _) = resizable();
        assert_eq!(
            sides(fill_rect(&state, &nodes, &nodes[1], true)),
            [[0, 0, 1024, 768]; 2]
        );
    }

    #[test]
    fn the_fixed_frame_and_other_components_are_unchanged() {
        let (mut state, nodes, backdrop) = resizable();
        let changes: [fn(&mut Component); 7] = [
            |c| c.alpha = 0,
            |c| c.dynamic_width_value = 0,
            |c| c.base_height = 16000,
            |c| c.base_x = 1,
            |c| c.filled = false,
            |c| c.if3 = false,
            |c| c.overlayer = (499 << 16) | 27,
        ];
        for change in changes {
            let mut c = skill_guide_backdrop();
            change(&mut c);
            state.components.insert(backdrop, c);
            assert_eq!(sides(fill_rect(&state, &nodes, &nodes[1], true)), MODAL);
        }
        state.components.insert(backdrop, skill_guide_backdrop());
        // Open somewhere other than the modal slot.
        state.subinterfaces.insert(MODAL_SLOT, (500, 0));
        assert_eq!(sides(fill_rect(&state, &nodes, &nodes[1], true)), MODAL);
        state.subinterfaces.insert(MODAL_SLOT, (499, 0));
        // The fixed frame.
        state.root = 548;
        assert_eq!(sides(fill_rect(&state, &nodes, &nodes[1], true)), MODAL);
        // No viewport laid out.
        state.root = RESIZABLE_ROOT;
        assert_eq!(
            sides(fill_rect(&state, &nodes[1..], &nodes[1], true)),
            MODAL
        );
    }
}
