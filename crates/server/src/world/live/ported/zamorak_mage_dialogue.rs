//! The live world's answer to `world::content::global::zamorak_mage_dialogue::Host`
//! (content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java): its
//! calls are all shared services (the quest framework through
//! `rune_mysteries::quest_value`, the varps, the canonical containers and
//! experience, `player.hasItem` as the slayer masters', the ground item
//! manager as Pikkupstix's).
use super::super::host::Live;
use crate::world::content::global::zamorak_mage_dialogue;

impl zamorak_mage_dialogue::Host for Live {}
