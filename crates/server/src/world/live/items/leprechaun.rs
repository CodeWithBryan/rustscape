//! The tool leprechauns in the live world (`world::farming::leprechaun`,
//! corpus `fixtures/farming`): ToolLeprechaunInterface's listeners on the
//! farming tools interface (125: `onOpen`, `onClose`, `on`) and its side
//! tab (126: `on`), LeprechaunNoter's `onUseAnyWith` on the four
//! leprechauns and ToolLeprechaunHandler's "exchange" and "teleport" in
//! their NPC definitions.
//!
//! [`Shed`] is the library's `Store` over the live world: the farming host
//! (varbits; the store's are saved, `setVarbit(..., true)`), the canonical
//! inventory through [`Farm`], ContentAPI's `openSingleTab`,
//! `closeTabInterface`, `openInterface` and `getItemName` (the ported
//! bodies over `LiveApi`), the dialogue interpreter's `sendDialogues` and
//! `sendItemMessage` (super::super::talk's `content_send_item_dialogue`)
//! and the amount prompts (super::super::talk). The Vinesweeper teleport is
//! the Vinesweeper binding's (super::vinesweeper), refused by name when the
//! class scan does not name `Vinesweeper`.
use super::{
    super::{
        P,
        host::Live,
        ported::content_api::{LiveApi, Node as ApiNode},
    },
    farming::Farm,
};
use crate::world::{
    content_api as api,
    farming::{
        Error, Host, Level, PatchDefinition, Result,
        actions::Actions,
        leprechaun::{self, Held, Input, InputKind, Noting, Pending, Store},
    },
    interface_listeners::{Button, Callback},
    player_walk::NodeHandle,
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// ToolLeprechaunInterface's `onOpen(125)`, `onClose(125)`, `on(125)` and
/// `on(126)` lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreListener {
    Open,
    Close,
    Withdraw,
    Deposit,
}
impl crate::world::component_objects::NativeObject for StoreListener {}

/// LeprechaunNoter's `onUseAnyWith` lambda.
#[derive(Clone, Copy, Debug)]
pub struct NoterUse;
impl crate::world::component_objects::NativeObject for NoterUse {}

/// A store amount prompt's handler: the player and what it captured.
#[derive(Clone, Debug)]
pub struct LeprechaunScript(pub P, pub Pending);

/// `Store` over the live world for one player.
pub struct Shed<'x, 'a, 'b>(pub &'x mut Farm<'a, 'b>);

impl Shed<'_, '_, '_> {
    fn p(&self) -> P {
        self.0.farm.p.clone()
    }
    fn live(&mut self) -> &mut Live {
        self.0.farm.live
    }
    fn api<T>(
        &mut self,
        f: impl FnOnce(&mut LiveApi<'_>, &ApiNode) -> api::Result<T>,
    ) -> Result<T> {
        let p = self.p();
        let live = self.live();
        let node = live.content_api_player(&p.0).map_err(fail)?;
        let result = live.with_content_api(|h| f(h, &node)).map_err(fail);
        live.inner.drain(&p);
        result
    }
}

impl Host for Shed<'_, '_, '_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        self.0.varbit(id)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        self.0.set_varbit(id, value)
    }
    fn now(&mut self) -> Result<i64> {
        self.0.now()
    }
    fn minute(&mut self) -> Result<i32> {
        self.0.minute()
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.0.next_int(bound)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.0.log(origin, level, message)
    }
    fn username(&mut self) -> Result<String> {
        self.0.username()
    }
    fn debug(&mut self, message: &str) -> Result<()> {
        self.0.debug(message)
    }
    fn patch_definition(&mut self, varbit: i32) -> Result<Option<PatchDefinition>> {
        self.0.patch_definition(varbit)
    }
}

impl Store for Shed<'_, '_, '_> {
    fn set_saved_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        let p = self.p();
        self.live()
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), id, value, true)
            })
            .map_err(fail)
    }
    fn open_single_tab(&mut self, component: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_single_tab(h, p, component))
    }
    fn close_tab_interface(&mut self) -> Result<()> {
        self.api(|h, p| api::ui::close_tab_interface(h, p))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        Actions::message(self.0, text)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.api(|h, _| api::visuals::get_item_name(h, id))
            .map_err(|_| Error::Null)
    }
    fn free_slots(&mut self) -> Result<i32> {
        let p = self.p();
        Ok(self
            .live()
            .inner
            .canonical(&p)
            .player
            .inventory()
            .free_slots())
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::has_space_for(self.0, id, amount)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::add_item(self.0, id, amount)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        Actions::remove_item(self.0, id, amount)
    }
    fn in_inventory(&mut self, id: i32) -> Result<bool> {
        Actions::in_inventory(self.0, id, 1)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        Actions::amount_in_inventory(self.0, id)
    }
    fn inventory_items(&mut self) -> Result<Vec<Held>> {
        let p = self.p();
        let inventory = self.live().inner.canonical(&p).player.inventory();
        let items = inventory.items();
        let items = items.read();
        Ok(items
            .iter()
            .flatten()
            .map(|i| {
                let i = i.read();
                Held {
                    id: i.id(),
                    amount: i.amount(),
                }
            })
            .collect())
    }
    fn input(&mut self, kind: InputKind, prompt: &str, pending: Pending) -> Result<()> {
        let p = self.p();
        self.live()
            .leprechaun_prompt(
                &p,
                kind == InputKind::Numeric,
                prompt,
                LeprechaunScript(p.clone(), pending),
            )
            .map_err(fail)
    }
    fn noting(&mut self, id: i32) -> Result<Noting> {
        let definition = self.live().inner.items.for_id(id);
        let d = definition.read();
        Ok(Noting {
            unnoted: d.unnoted,
            note_id: d.note_id,
        })
    }
    fn npc_dialogue(&mut self, npc: i32, expression: i32, message: &str) -> Result<()> {
        let p = self.p();
        let live = self.live();
        let interpreter = live.interpreter_of(&p);
        let lines = crate::world::content::java_plugin::lines(&[message]);
        let shown = interpreter
            .send_dialogues(live, npc, expression, false, &lines)
            .map(|_| ())
            .map_err(fail);
        live.inner.drain(&p);
        shown
    }
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()> {
        // `sendItemDialogue(player, id, msg)`: `Item(id)`, then
        // `dialogueInterpreter.sendItemMessage(item, *splitLines(msg))`.
        let p = self.p();
        let live = self.live();
        let item = crate::world::dialogue::Host::new_item(live, id).map_err(fail)?;
        let sent = live
            .content_send_item_dialogue(&p, &item, message)
            .map_err(fail);
        live.inner.drain(&p);
        sent
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_interface(h, p, id))
    }
    fn vinesweeper_teleport(&mut self, _: i32) -> Result<()> {
        // VinesweeperTeleport.teleport(node as NPC, player): the
        // leprechaun whose option runs (ported/npc_options.rs).
        let p = self.p();
        let live = self.live();
        let npc = live.walk.vinesweeper.teleporter;
        match npc {
            Some(npc) if live.walk.vinesweeper.installed => live
                .vinesweeper_teleport(&p, npc)
                .map_err(|e| Error::Binding(format!("{e:?}"))),
            _ => Err(Error::Binding(
                "not ported in the live world: Vinesweeper.VinesweeperTeleport.teleport (the Vinesweeper minigame)"
                    .into(),
            )),
        }
    }
}

impl Live {
    /// `ToolLeprechaunInterface.defineInterfaceListeners`.
    pub fn define_leprechaun_interface(&mut self) -> std::result::Result<(), String> {
        let class = leprechaun::INTERFACE_CLASS;
        let err = |e| format!("{class}: {e:?}");
        self.listeners
            .add_open(
                leprechaun::FARMING_TOOLS,
                Callback::open(StoreListener::Open),
            )
            .map_err(err)?;
        self.listeners
            .add_close(
                leprechaun::FARMING_TOOLS,
                Callback::open(StoreListener::Close),
            )
            .map_err(err)?;
        self.listeners
            .add(
                leprechaun::FARMING_TOOLS,
                None,
                Callback::button(StoreListener::Withdraw),
            )
            .map_err(err)?;
        self.listeners
            .add(
                leprechaun::TOOLS_SIDE,
                None,
                Callback::button(StoreListener::Deposit),
            )
            .map_err(err)
    }

    /// `ToolLeprechaunHandler.newInstance`: the handler under
    /// "option:exchange" and "option:teleport" of the four leprechauns.
    pub fn install_leprechaun_handler(&mut self) {
        for id in leprechaun::LEPRECHAUNS {
            for key in leprechaun::HANDLER_OPTIONS {
                self.put_content_npc_handler(id, key, leprechaun::HANDLER_CLASS);
            }
        }
    }

    fn with_shed<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Shed<'_, '_, '_>) -> Result<T>,
    ) -> Result<T> {
        self.with_farm_host(p, |farm| f(&mut Shed(farm)))
    }

    /// One of the store's listeners, if the callback is one:
    /// `onOpen`/`onClose` (no button) or `on` (a button).
    pub fn leprechaun_listener(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: Option<Button>,
    ) -> Option<Result<bool>> {
        let listener = *callback.value::<StoreListener>()?;
        let p = P(owner.clone());
        Some(self.with_shed(&p, |h| match (listener, button) {
            (StoreListener::Open, _) => leprechaun::on_open(h),
            (StoreListener::Close, _) => leprechaun::on_close(h),
            (StoreListener::Withdraw, Some(b)) => {
                leprechaun::withdraw_button(h, b.opcode, b.button)
            }
            (StoreListener::Deposit, Some(b)) => leprechaun::deposit_button(h, b.opcode, b.button),
            _ => Err(Error::Binding("a store button without its button".into())),
        }))
    }

    /// A store amount prompt answered.
    pub fn leprechaun_amount(&mut self, script: &LeprechaunScript, value: &Input) -> Result<()> {
        let p = script.0.clone();
        self.with_shed(&p, |h| leprechaun::input(h, script.1, value))
    }

    /// LeprechaunNoter's lambda: `used.asItem()` on `with.asNpc()`.
    pub fn noter_use(
        &mut self,
        player: &super::Node,
        used: &super::Node,
        with: &super::Node,
    ) -> Result<bool> {
        use super::Node;
        let Node::Player(player) = player else {
            return Err(Error::Cast);
        };
        let (Node::Item(used), Node::Npc(npc)) = (used, with) else {
            return Err(Error::Cast);
        };
        let item = used.read().id();
        let npc = self
            .inner
            .npcs
            .rows
            .get(&P(npc.clone()).node())
            .map_or(-1, |row| row.id);
        let p = P(player.clone());
        self.with_shed(&p, |h| leprechaun::note(h, item, npc))
    }

    /// ToolLeprechaunHandler's `handle(player, npc, option)`.
    pub fn leprechaun_option(&mut self, p: &P, npc: i32, option: &str) -> Result<bool> {
        self.with_shed(p, |h| leprechaun::handle(h, Some(npc), option))
    }
}
