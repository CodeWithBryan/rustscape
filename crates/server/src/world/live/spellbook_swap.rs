//! `SpellbookSwapDialogue` (dialogue 3264731) in the live world: the
//! Spellbook Swap spell's choice of book (`world::spells::lunar::swap_open`
//! and `swap_handle` over [`ModernHost`]), registered when the class scan
//! names it. Its close reaches the `SpellbookSwap` timer's
//! DialogueCloseEvent hook through the interpreter's close event (its
//! `getIds()` holds 3264731).
use super::{P, host::Live, modern_spells::ModernHost};
use crate::world::{
    dialogue::{self as d, Arg, Plugin, PluginBody},
    spells::lunar as l,
};
use std::{any::Any, sync::Mutex};

/// The class scan's name.
pub const CLASS: &str = "content.global.skill.magic.SpellbookSwapDialogue";

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// SpellbookSwapDialogue: whether it is the perk's (open with more than one
/// argument) and its stage.
#[derive(Default)]
pub struct SwapDialogue(Mutex<(bool, i32)>);

impl PluginBody<Live> for SwapDialogue {
    fn class_name(&self) -> &str {
        "SpellbookSwapDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![l::SWAP_DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, SwapDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let perk = args.len() > 1;
        if perk {
            self.0.lock().map_err(|_| d::Error::Null)?.0 = true;
        }
        let opened = l::swap_open(
            &mut ModernHost {
                live: host,
                p: p.clone(),
            },
            perk,
        );
        host.inner.drain(&p);
        opened.map_err(binding)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let (perk, stage) = *self.0.lock().map_err(|_| d::Error::Null)?;
        let handled = l::swap_handle(
            &mut ModernHost {
                live: host,
                p: p.clone(),
            },
            perk,
            stage,
            button,
        );
        host.inner.drain(&p);
        handled.map_err(binding)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// SpellbookSwapDialogue's registration (`init()`) if the class scan
    /// names it.
    pub fn install_spellbook_swap(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.initializable").contains(&CLASS) {
            return Ok(());
        }
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(SwapDialogue::default())
            .init(self, &registry)
            .map_err(|e| format!("{CLASS}: {e:?}"))
    }
}
