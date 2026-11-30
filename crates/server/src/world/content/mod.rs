//! Ported content: the original's region, NPC and item content classes,
//! each written against the native library it runs on (the dialogue DSLs,
//! InteractionListeners, ...) and checked against its own JVM corpus. See
//! docs/content-porting.md for the recipe and `tools/content_scaffold.py`
//! for the generator that lays a port out.
//!
//! Every call a port makes outside its library is a required service with
//! no default: shared ones on [`Services`], a port's own on its module's
//! `Host` trait. A host that cannot answer refuses (it never fabricates a
//! success). [`dialogue_plugin`] is the table the replay tests read; the
//! live world registers only the classes of [`LIVE_DIALOGUES`], in the class
//! scan's order among themselves (world/live/ported).
use crate::world::{
    dialogue::{self, Plugin},
    dialogue_dsl,
};

pub mod java_plugin;
pub mod lumbridge;
pub mod varrock;
// content-scaffold: modules

/// Services content in general reads, beyond the dialogue DSLs' host.
pub trait Services: dialogue_dsl::Host {
    /// `GameWorld.settings?.name`: `None` when there are no settings.
    fn settings_name(&mut self) -> dialogue_dsl::Result<Option<dialogue_dsl::Text>>;
}

/// Declares [`Host`], everything the ported content calls ([`Services`]
/// and each port's own `Host` trait), with its blanket implementation.
macro_rules! hosts {
    ($($port:path),* $(,)?) => {
        /// Everything the ported content calls: [`Services`] and each
        /// port's own `Host` trait.
        pub trait Host: Services $(+ $port)* {}
        impl<T: Services $(+ $port)*> Host for T {}
    };
}
hosts! {
    lumbridge::donie_dialogue::Host,
    lumbridge::crafting_tutor_dialogue::Host,
    lumbridge::woodsman_tutor_dialogue::Host,
    lumbridge::fishing_tutor_dialogue::Host,
    lumbridge::miningtutor_dialogue::Host,
    lumbridge::cooking_tutor_dialogue::Host,
    lumbridge::prayer_tutor_dialogue::Host,
    lumbridge::lumbridge_guide_dialogue::Host,
    lumbridge::tutors::Host,
    lumbridge::harlan_dialogue::Host,
    lumbridge::ranged_tutor_dialogue::Host,
    lumbridge::magic_tutor_dialogue::Host,
    varrock::smithing_apparentice_dialogue::Host,
    // content-scaffold: hosts
}

/// The dialogue plugins the live world registers (`Live::install_ported`).
/// A class goes here by hand once its bodies are ported, its corpus has
/// designed cases and replays, and its live Host answers are written
/// (docs/content-porting.md, step 6): until then Talk-to keeps the named
/// not_ported answer. The scaffold never adds one, and the content_registry
/// test fails while a module of a listed class keeps a "not ported yet" stub.
pub const LIVE_DIALOGUES: &[&str] = &[
    "content.region.misthalin.lumbridge.dialogue.DonieDialogue",
    "content.region.misthalin.lumbridge.dialogue.CookingTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.CraftingTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.FishingTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.LumbridgeGuideDialogue",
    "content.region.misthalin.lumbridge.dialogue.MiningtutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.PrayerTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.WoodsmanTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.HarlanDialogue",
    "content.region.misthalin.lumbridge.dialogue.RangedTutorDialogue",
    "content.region.misthalin.lumbridge.dialogue.MagicTutorDialogue",
    "content.region.misthalin.varrock.dialogue.SmithingApparenticeDialogue",
];

/// The NPC option handler plugins the live world registers
/// (`Live::install_ported`, ClassScanner's OPTION_HANDLER branch:
/// `newInstance(null)`), by scanned class name.
pub const LIVE_NPC_OPTION_HANDLERS: &[&str] = &[lumbridge::game_instructor::CLASS];

/// A ported NPC option handler plugin (an OptionHandler whose
/// `newInstance` writes itself into NPC definitions): its registration and
/// its `handle(player, npc, option)`.
pub struct NpcOptionHandler<H: Host> {
    /// `getClass().getSimpleName()`.
    pub simple_name: &'static str,
    pub new_instance: fn(&mut H) -> dialogue::Result<()>,
    pub handle: fn(&mut H, &dialogue::NodeHandle, &H::Npc, &str) -> dialogue::Result<bool>,
}

/// The native port of a scanned NPC option handler class.
pub fn npc_option_handler<H: Host>(class: &str) -> Option<NpcOptionHandler<H>> {
    match class {
        lumbridge::game_instructor::CLASS => Some(NpcOptionHandler {
            simple_name: lumbridge::game_instructor::SIMPLE_NAME,
            new_instance: lumbridge::game_instructor::new_instance::<H>,
            handle: lumbridge::game_instructor::handle::<H>,
        }),
        _ => None,
    }
}

/// The native prototype of a ported `DialoguePlugin`, by the scanned class
/// name (`scan.initializable`), for ClassScanner's DIALOGUE branch
/// (`init()` registers its ids).
pub fn dialogue_plugin<H: Host>(class: &str) -> Option<Plugin<H>> {
    let plugin = match class {
        "content.region.misthalin.lumbridge.dialogue.DonieDialogue" => {
            lumbridge::donie_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.CraftingTutorDialogue" => {
            lumbridge::crafting_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.WoodsmanTutorDialogue" => {
            lumbridge::woodsman_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.FishingTutorDialogue" => {
            lumbridge::fishing_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.MiningtutorDialogue" => {
            lumbridge::miningtutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.CookingTutorDialogue" => {
            lumbridge::cooking_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.PrayerTutorDialogue" => {
            lumbridge::prayer_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.LumbridgeGuideDialogue" => {
            lumbridge::lumbridge_guide_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.HarlanDialogue" => {
            lumbridge::harlan_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.RangedTutorDialogue" => {
            lumbridge::ranged_tutor_dialogue::prototype()
        }
        "content.region.misthalin.lumbridge.dialogue.MagicTutorDialogue" => {
            lumbridge::magic_tutor_dialogue::prototype()
        }
        "content.region.misthalin.varrock.dialogue.SmithingApparenticeDialogue" => {
            varrock::smithing_apparentice_dialogue::prototype()
        }
        // content-scaffold: dialogue plugins
        _ => return None,
    };
    Some(plugin)
}
