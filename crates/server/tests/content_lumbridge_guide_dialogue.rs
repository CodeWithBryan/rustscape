//! Replays the JVM lumbridge-guide-dialogue corpus (oracle/lumbridge-guide-dialogue) against
//! `world::content::lumbridge::lumbridge_guide_dialogue` over the dialogue-dsl recording host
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
fn original_lumbridge_guide_dialogue_observations_match() {
    kit::replay(
        "lumbridge-guide-dialogue",
        include_str!("../../../fixtures/lumbridge-guide-dialogue/oracle.jsonl"),
        include_str!("../../../fixtures/lumbridge-guide-dialogue/provenance.json"),
        prototype,
    );
}
