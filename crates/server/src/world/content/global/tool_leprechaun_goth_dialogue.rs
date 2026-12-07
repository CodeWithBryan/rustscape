//! `ToolLeprechaunGothDialogue` (content/global/skill/farming/ToolLeprechaunDialogue.kt).
//! The Goth leprechaun (8000): the tool leprechaun's lines with HAPPY and
//! NEUTRAL expressions; the body is
//! [`super::tool_leprechaun_dialogue::Leprechaun`] with `Kind::Goth`.
//!
//! Checked against fixtures/tool-leprechaun-goth-dialogue
//! (oracle/tool-leprechaun-goth-dialogue); docs/farming.md has the scope.
use super::tool_leprechaun_dialogue::{Kind, Leprechaun};
use crate::world::{content, dialogue::Plugin};

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.farming.ToolLeprechaunGothDialogue",
    topic: "tool-leprechaun-goth-dialogue",
    live: true,
};

/// `ToolLeprechaunGothDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(Leprechaun(Kind::Goth))
}
