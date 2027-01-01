//! Dialogue files that a listener opens with `openDialogue(player, File(...), npc)` or
//! `DialogueLabeller.open(player, File(...), npc)` where the listener itself is a live-only binding (no corpus
//! registers it): their constructors by class name, for the listener kit's `openFile` action
//! (oracle/content-kit/listener-ops/openFile.java), which builds the original by reflection and opens it. Each
//! file's port keeps its own corpus (docs/content-porting.md, "The listener kit").
use super::Host;
use crate::world::dialogue_dsl::{File, labeller};

/// The corpora of these files (`oracle/<topic>`, `fixtures/<topic>`), replayed by
/// `suite::content_listeners::dialogue_files` and checked by `cargo xtask <topic>-oracle --check`.
pub const CORPORA: &[&str] = &[
    "fenkenstrain-files",
    "hudon-dialogue-file",
    "nature-spirit-files",
    "tree-gnome-village-dialogues",
];

/// A file's constructor arguments: each a String or null; an integer (the listener kit's `openFileArgs`) as its
/// decimal text.
pub type Args<'a> = &'a [Option<String>];

/// The file of this simple or full class name built from `args`, and whether it is a DialogueLabeller (opened
/// through `DialogueLabeller.open`); `None` for a class no port lists.
pub fn file<H: Host>(class: &str, args: Args<'_>) -> Option<(File<H>, bool)> {
    use super::kandarin::{golrie_dialogue::GolrieDialogueFile, hudon_dialogue_file};
    Some(match class {
        hudon_dialogue_file::CLASS => {
            (labeller::file(hudon_dialogue_file::HudonDialogueFile), true)
        }
        "content.region.kandarin.quest.waterfall.GolrieDialogueFile" => {
            let start = args.first().cloned().flatten();
            (labeller::file(GolrieDialogueFile { start }), true)
        }
        _ if class.starts_with(super::morytania::fenkenstrain_files::PACKAGE) => {
            // Creature of Fenkenstrain's files (the bookcases' search, the brain's take, the gardener's talk-to).
            (
                super::morytania::fenkenstrain_files::file(class, args)?,
                false,
            )
        }
        _ if class.starts_with(super::morytania::nature_spirit_files::PACKAGE) => {
            // Nature Spirit's files (DrezelMonumentDialogue, the journal's read, the grotto altar's search).
            (super::morytania::nature_spirit_files::file(class)?, false)
        }
        _ => {
            // Tree Gnome Village's files (TreeGnomeVillageListeners' talk-to and the ballista's fire).
            let file = super::kandarin::tree_gnome_village_dialogues::file(class)?;
            (file, false)
        }
    })
}
