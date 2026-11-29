//! Replays the JVM harlan-dialogue corpus (oracle/harlan-dialogue) against
//! `world::content::lumbridge::harlan_dialogue` over the dialogue-dsl recording host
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
fn original_harlan_dialogue_observations_match() {
    kit::replay(
        "harlan-dialogue",
        include_str!("../../../fixtures/harlan-dialogue/oracle.jsonl"),
        include_str!("../../../fixtures/harlan-dialogue/provenance.json"),
        prototype,
    );
}
