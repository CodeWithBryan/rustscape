//! DecantListener in the live world (`world::creatures::decant`, replayed
//! against the equipment-registers oracle): the catch-all NPC option
//! "decant", the potions and kegs combined by hand, a keg poured into a beer
//! glass and barbarian decanting, with its `DecantingDialogue` as a native
//! DialogueFile of the player's interpreter.
//!
//! The library's calls are `creatures::Host` methods of the live world
//! (super::milking). ContentAPI `decantContainer` is answered here over the
//! inventory and the `Consumables` table; its HashMap of potion objects is
//! iterated in `java_hash_order` of stand-in hash codes (the table row), one
//! of the orders the original's identity hash codes can give. CalquatDecant's
//! `decantCalquat` is refused by name while a keg is held (its HashMap order
//! is not ported, docs/cooking-recipes.md); with no keg it answers the empty
//! lists the original's does. `combineKegs` and `pourIntoGlass` run the
//! ported `world::brewing` functions over the brewing host.
use super::{super::host::Live, Ctx, Node, P};
use crate::world::{
    combat_swing::{Error, Result},
    creatures::decant,
    dialogue::{self as d, File, FileBody},
    dragonfire::ItemValue,
    interaction_listeners::{Function, FunctionKind, Kind},
    packet_handlers::Container as Held,
};

/// DecantListener's class.
pub const CLASS: &str = "content.global.handlers.npc.DecantListener";
const DIALOGUE_CLASS: &str = "content.global.handlers.npc.DecantListener$DecantingDialogue";

/// Which of DecantListener's lambdas a registered function is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecantLambda {
    /// `on(NPC, "decant")`.
    Decant,
    /// The decantables by hand.
    Combine,
    /// The beer glass and a keg.
    Pour,
    /// A potion and an empty vial.
    Barbarian,
}
impl DecantLambda {
    fn label(self) -> &'static str {
        match self {
            Self::Decant => "content.global.handlers.npc.DecantListener$defineListeners$1",
            Self::Combine => "content.global.handlers.npc.DecantListener$defineListeners$2",
            Self::Pour => "content.global.handlers.npc.DecantListener$defineListeners$3",
            Self::Barbarian => "content.global.handlers.npc.DecantListener$defineListeners$4",
        }
    }
}
pub struct DecantFn(pub DecantLambda);
impl crate::world::component_objects::NativeObject for DecantFn {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `DecantingDialogue` as a DialogueFile of the native interpreter.
pub struct DecantingFile;
impl FileBody<Live> for DecantingFile {
    fn class_name(&self) -> &str {
        DIALOGUE_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut stage = this.stage(host)?;
        let previous = host.round.milking.decant_file.replace(this.clone());
        let result = decant::dialogue(host, &player, &mut stage);
        host.round.milking.decant_file = previous;
        result.map_err(|e| d::Error::Binding(format!("{e:?}")))?;
        this.set_stage(host, stage)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `DecantListener.defineListeners` if the class scan names it.
    pub fn define_decant_listener(&mut self) -> std::result::Result<(), String> {
        self.round.milking.decant_uses = 0;
        decant::define_listeners(self).map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// `on(NPC, "decant")` with `ids` `None`, the catch-all.
    pub(super) fn decant_on_npc(&mut self, ids: Option<&[i32]>, options: &[&str]) -> Result<()> {
        if ids.is_some() {
            return Err(bind("DecantListener's NPC listener with ids"));
        }
        let registry = self.item_actions.listeners.clone();
        let options: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let function = Function::new(
            FunctionKind::On,
            DecantLambda::Decant.label(),
            DecantFn(DecantLambda::Decant),
        );
        registry
            .add_generics(&Ctx(self), &options, Kind::Npc.ordinal(), function)
            .map_err(bind)
    }

    /// `onUseWith(ITEM, used, *with)`: the three in their order.
    pub(super) fn decant_on_use_with(&mut self, used: &[i32], with: &[i32]) -> Result<()> {
        let lambda = match self.round.milking.decant_uses {
            0 => DecantLambda::Combine,
            1 => DecantLambda::Pour,
            2 => DecantLambda::Barbarian,
            _ => return Err(bind("a fourth DecantListener use-with")),
        };
        self.round.milking.decant_uses += 1;
        let function = Function::new(FunctionKind::UseWith, lambda.label(), DecantFn(lambda));
        self.item_actions
            .listeners
            .clone()
            .add_use_arrays(Kind::Item.ordinal(), used, with, function)
            .map_err(bind)
    }

    /// A DecantListener lambda: `node` is the NPC of the option, `with` the
    /// other item of a use-with.
    pub fn decant_lambda(
        &mut self,
        lambda: DecantLambda,
        player: &Node,
        node: &Node,
        with: Option<&Node>,
    ) -> std::result::Result<bool, String> {
        let Node::Player(handle) = player else {
            return Err(format!("{CLASS}: a lambda of a node that is not a player"));
        };
        let p = P(handle.clone());
        let item = |n: Option<&Node>| match n {
            Some(Node::Item(i)) => Some(i.clone()),
            _ => None,
        };
        let result = match lambda {
            DecantLambda::Decant => {
                let npc = match node {
                    Node::Npc(n) => Some(P(n.clone())),
                    _ => None,
                };
                decant::decant(self, &p, npc.as_ref())
            }
            DecantLambda::Combine => {
                decant::combine(self, &p, item(Some(node)).as_ref(), item(with).as_ref())
            }
            DecantLambda::Pour => {
                decant::pour(self, &p, item(Some(node)).as_ref(), item(with).as_ref())
            }
            DecantLambda::Barbarian => {
                decant::barbarian(self, &p, item(Some(node)).as_ref(), item(with).as_ref())
            }
        };
        self.inner.drain(&p);
        result.map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// `player.dialogueInterpreter.open(DecantingDialogue(), npc)`.
    pub(super) fn open_decanting(&mut self, p: &P, npc: &P) -> Result<()> {
        let file = File::new(DecantingFile);
        let interpreter = self.interpreter_of(p);
        let opened = interpreter
            .open_file(self, Some(&file), &[d::Arg::Npc(npc.clone())])
            .map_err(bind);
        self.inner.drain(p);
        opened.map(|_| ())
    }

    /// `npc(text)` or `player(text)` of the open DecantingDialogue.
    pub(super) fn decanting_line(&mut self, npc: bool, text: &str) -> Result<()> {
        let file = self
            .round
            .milking
            .decant_file
            .clone()
            .ok_or_else(|| bind("DecantingDialogue's line outside its handle"))?;
        let lines = crate::world::dialogue_dsl::lines(&[text.encode_utf16().collect()]);
        if npc {
            file.npc_lines(self, &lines).map(|_| ()).map_err(bind)
        } else {
            file.player_lines(self, &lines).map(|_| ()).map_err(bind)
        }
    }

    /// ContentAPI `decantContainer(player.inventory)`.
    pub(super) fn decant_inventory(&mut self, p: &P) -> Result<(Vec<ItemValue>, Vec<ItemValue>)> {
        let node = Node::Player(p.0.clone());
        let items = Ctx(self)
            .with_container(&node, Held::Inventory, |c, _, _| {
                Ok(c.items().read().clone())
            })
            .map_err(bind)?;
        let table = self.round.eat.table.clone();
        // (row, ids, total dose) in first-seen order.
        let mut potions: Vec<(usize, Vec<i32>, i32)> = Vec::new();
        let mut remove = Vec::new();
        for item in items.into_iter().flatten() {
            let (id, amount, charge, name) = {
                let i = item.read();
                (i.id(), i.amount(), i.charge(), i.name.clone())
            };
            let Some(row) = table.lookup(id) else {
                continue;
            };
            let consumable = &table.rows[row].consumable;
            if !matches!(
                consumable.kind,
                crate::world::consumables::Kind::Potion
                    | crate::world::consumables::Kind::BarbarianMix
            ) {
                continue;
            }
            let name = name.ok_or(Error::Null)?;
            let Some(dosage) = dose_of(&name) else {
                continue;
            };
            match potions.iter_mut().find(|(r, _, _)| *r == row) {
                Some(entry) => entry.2 = entry.2.wrapping_add(dosage),
                None => potions.push((row, consumable.ids.clone(), dosage)),
            }
            remove.push((id, amount, charge));
        }
        let hashes: Vec<i32> = potions.iter().map(|(row, _, _)| *row as i32).collect();
        let mut add = Vec::new();
        for index in crate::world::content_api::items::java_hash_order(&hashes) {
            let (_, ids, count) = &potions[index];
            let max = ids.len() as i32;
            let full = count / max;
            let rest = count % max;
            if full > 0 {
                add.push((ids[0], full, 1000));
            }
            if rest > 0 {
                add.push((ids[(max - rest) as usize], 1, 1000));
            }
        }
        let added = add.iter().fold(0i32, |n, (_, a, _)| n.wrapping_add(*a));
        let vials = (remove.len() as i32).wrapping_sub(added);
        if vials > 0 {
            add.push((decant::VIAL, vials, 1000));
        }
        Ok((remove, add))
    }

    /// CalquatDecant `decantCalquat(player.inventory)`: refused while a keg
    /// is held.
    pub(super) fn decant_kegs(&mut self, p: &P) -> Result<(Vec<ItemValue>, Vec<ItemValue>)> {
        let node = Node::Player(p.0.clone());
        let items = Ctx(self)
            .with_container(&node, Held::Inventory, |c, _, _| {
                Ok(c.items().read().clone())
            })
            .map_err(bind)?;
        if items
            .into_iter()
            .flatten()
            .any(|i| crate::world::brewing::is_keg(i.read().id()))
        {
            return Err(Error::Binding(
                "not ported in the live world: CalquatDecant.decantCalquat with a keg held (its HashMap order)"
                    .into(),
            ));
        }
        Ok((Vec::new(), Vec::new()))
    }
}

/// The first `(n)` of a name, as `Pattern.compile("(\\([0-9]\\))")` finds it.
fn dose_of(name: &str) -> Option<i32> {
    let chars: Vec<char> = name.chars().collect();
    chars
        .windows(3)
        .find(|w| w[0] == '(' && w[1].is_ascii_digit() && w[2] == ')')
        .map(|w| w[1] as i32 - '0' as i32)
}
