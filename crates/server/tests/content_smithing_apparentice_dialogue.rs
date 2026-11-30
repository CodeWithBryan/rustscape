//! Replays the JVM smithing-apparentice-dialogue corpus (oracle/smithing-apparentice-dialogue) against
//! `world::content::varrock::smithing_apparentice_dialogue` over the dialogue-dsl recording host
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
fn original_smithing_apparentice_dialogue_observations_match() {
    kit::replay(
        "smithing-apparentice-dialogue",
        include_str!("../../../fixtures/smithing-apparentice-dialogue/oracle.jsonl"),
        include_str!("../../../fixtures/smithing-apparentice-dialogue/provenance.json"),
        prototype,
    );
}
