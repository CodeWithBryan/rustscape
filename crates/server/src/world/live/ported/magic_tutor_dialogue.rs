//! The live world's answers to `world::content::lumbridge::magic_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java): all of its
//! outside calls are the tutors' shared services (super::tutors).
use super::super::host::Live;
use crate::world::content::lumbridge::magic_tutor_dialogue;

impl magic_tutor_dialogue::Host for Live {}
