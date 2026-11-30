# Ported content

Every piece of original content ported through the content kit (docs/content-porting.md), with its JVM corpus and
case count. Before changing a port, read its doc's Rules section; before changing the kit, read
[content-porting.md](content-porting.md)'s. A new port adds its row here and its rules to its own doc, not to
AGENTS.md.

| Content | Module (`crates/server/src/`) | Doc | Corpus (`cargo xtask <corpus>-oracle --check`) | Cases | Suite |
| --- | --- | --- | --- | --- | --- |
| Donie (`DonieDialogue`) | `world/content/lumbridge/donie_dialogue.rs` | [donie-dialogue.md](donie-dialogue.md) | `donie-dialogue` | 322 | `suite::content_donie_dialogue::` |
| Woodsman tutor (Wilfred) | `world/content/lumbridge/woodsman_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `woodsman-tutor-dialogue` | 1,165 | `suite::content_woodsman_tutor_dialogue::` |
| Fishing tutor | `world/content/lumbridge/fishing_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `fishing-tutor-dialogue` | 460 | `suite::content_fishing_tutor_dialogue::` |
| Mining tutor | `world/content/lumbridge/miningtutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `miningtutor-dialogue` | 287 | `suite::content_miningtutor_dialogue::` |
| Cooking tutor | `world/content/lumbridge/cooking_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `cooking-tutor-dialogue` | 601 | `suite::content_cooking_tutor_dialogue::` |
| Crafting tutor | `world/content/lumbridge/crafting_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `crafting-tutor-dialogue` | 227 | `suite::content_crafting_tutor_dialogue::` |
| Prayer tutor | `world/content/lumbridge/prayer_tutor_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `prayer-tutor-dialogue` | 368 | `suite::content_prayer_tutor_dialogue::` |
| Lumbridge Guide | `world/content/lumbridge/lumbridge_guide_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `lumbridge-guide-dialogue` | 1,398 | `suite::content_lumbridge_guide_dialogue::` |
| Smelting tutor and Varrock Smithing apprentice (`SmithingApparenticeDialogue`) | `world/content/varrock/smithing_apparentice_dialogue.rs` | [lumbridge-tutors.md](lumbridge-tutors.md) | `smithing-apparentice-dialogue` | 219 | `suite::content_smithing_apparentice_dialogue::` |
| Harlan (melee tutor) | `world/content/lumbridge/harlan_dialogue.rs` | [combat-tutors.md](combat-tutors.md), [harlan-dialogue.md](harlan-dialogue.md) | `harlan-dialogue` | 582 | `suite::content_harlan_dialogue::` |
| Nemarti (ranged tutor) and GameInstructorPlugin | `world/content/lumbridge/ranged_tutor_dialogue.rs`, `game_instructor.rs` | [combat-tutors.md](combat-tutors.md), [ranged-tutor-dialogue.md](ranged-tutor-dialogue.md) | `ranged-tutor-dialogue` | 715 | `suite::content_ranged_tutor_dialogue::` |
| Mikasi (magic tutor) | `world/content/lumbridge/magic_tutor_dialogue.rs` | [combat-tutors.md](combat-tutors.md), [magic-tutor-dialogue.md](magic-tutor-dialogue.md) | `magic-tutor-dialogue` | 835 | `suite::content_magic_tutor_dialogue::` |

Every port also runs the dialogue_dsl, dialogue, plain_dialogue, content_registry and live_world checks that
content-porting.md's Rules list.
