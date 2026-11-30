//! Replays the JVM crafting-tutor-dialogue corpus (oracle/crafting-tutor-dialogue) against
//! `world::content::lumbridge::crafting_tutor_dialogue` over the dialogue-dsl recording host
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
fn original_crafting_tutor_dialogue_observations_match() {
    kit::replay(
        "crafting-tutor-dialogue",
        include_str!("../../../fixtures/crafting-tutor-dialogue/oracle.jsonl"),
        include_str!("../../../fixtures/crafting-tutor-dialogue/provenance.json"),
        prototype,
    );
}
