//! The live world's answer to `world::content::desert::archaeologist_dialogue::Host`
//! (content/region/desert/quest/deserttreasure/ArchaeologistDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::desert::archaeologist_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

impl archaeologist_dialogue::Host for Live {
    /// `BookInterface.openBook(player, FANCY_BOOK_3_49, TranslationBook::display)`:
    /// the book interface is not installed in the live world (docs/books.md),
    /// so "Read book" refuses by name (docs/live-world.md's dead ends); "Don't
    /// read book" hands the translation over as in the original.
    fn open_translation_book(&mut self, _: &NodeHandle) -> Result<()> {
        Err(Error::Binding(
            "the Desert Treasure translation book (BookInterface, TranslationBook) is not ported to the live world"
                .into(),
        ))
    }
}
