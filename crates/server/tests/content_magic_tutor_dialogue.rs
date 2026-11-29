//! Replays the JVM magic-tutor-dialogue corpus (oracle/magic-tutor-dialogue) against
//! `world::content::lumbridge::magic_tutor_dialogue` over the dialogue-dsl recording host
//! and the dialogue content kit (oracle/content-kit), and pins the fixture.
#[path = "../../../oracle/content-kit/hosts.rs"]
mod hosts;
#[path = "../../../oracle/content-kit/dialogue.rs"]
mod kit;
#[path = "../../../oracle/dialogue-dsl/native.rs"]
mod native;
use native::Model;
use rs09_server::world::{content, dialogue::Plugin};

fn prototype(class: &str) -> Option<Plugin<Model>> {
    content::dialogue_plugin(class)
}

#[test]
fn original_magic_tutor_dialogue_observations_match() {
    kit::replay(
        "magic-tutor-dialogue",
        include_str!("../../../fixtures/magic-tutor-dialogue/oracle.jsonl"),
        include_str!("../../../fixtures/magic-tutor-dialogue/provenance.json"),
        prototype,
    );
}
