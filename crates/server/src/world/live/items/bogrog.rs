//! Bogrog's pouch swap in the live world (`world::summoning::bogrog`,
//! corpus `fixtures/bogrog`): BogrogPlugin's `newInstance` at boot as the
//! class scan names it ("option:swap" on Bogrog 4472 as a content NPC
//! handler, BogrogDialogue as a native DialoguePlugin), `openSwap`'s item
//! select (`Live::send_item_select` with the callback as a
//! [`LiveObject::BogrogSwap`] attribute, run by GenericItemSelect's
//! `on(12)` through `GHost::item_select_invoke`), and the Swap X amount
//! prompt (`talk.rs` `Script::Bogrog`).
//!
//! The dialogue's `npc.openShop(player)` is `Live::npc_open_shop` (Bogrog's
//! Summoning Shop, `Shops.shopsByNpc`).
use super::{Ctx, Node, P, everyday::Everyday};
use crate::world::{
    combat_swing,
    dialogue::{self as d, Arg, Entity, FacialExpression, Plugin, PluginBody, text},
    live::{global::LiveObject, host::Live},
    summoning::bogrog::{self as bg, Error, Input, Result},
};
use std::sync::Mutex;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The Swap X prompt's handler: its player and the item.
#[derive(Clone)]
pub struct BogrogScript {
    pub player: P,
    pub item: i32,
}

/// `bogrog::Host` over the live world; `plugin` is the BogrogDialogue
/// being handled (for `end`).
struct Bog<'a> {
    live: &'a mut Live,
    plugin: Option<Plugin<Live>>,
}

impl Bog<'_> {
    fn expression(name: &str) -> i32 {
        FacialExpression::or_unset(Some(if name == bg::OLD_NORMAL {
            FacialExpression::OldNormal
        } else {
            FacialExpression::Friendly
        }))
    }
}

impl bg::Host for Bog<'_> {
    type Node = P;

    fn static_level(&mut self, player: &P, skill: i32) -> Result<i32> {
        combat_swing::Host::static_level(self.live, player, skill).map_err(fail)
    }
    fn message(&mut self, player: &P, text: &str) -> Result<()> {
        self.live.inner.message(player, text).map_err(fail)
    }
    fn send_item_select(&mut self, player: &P, options: &[&str], keep_alive: bool) -> Result<()> {
        self.live
            .send_item_select(
                player,
                options,
                keep_alive,
                LiveObject::BogrogSwap(player.clone()),
            )
            .map_err(fail)
    }
    fn send_input_amount(&mut self, player: &P, prompt: &str, item: i32) -> Result<()> {
        let script = BogrogScript {
            player: player.clone(),
            item,
        };
        self.live
            .bogrog_prompt(player, prompt, script)
            .map_err(fail)
    }
    fn inventory_get(&mut self, player: &P, slot: i32) -> Result<Option<i32>> {
        let inventory = self.live.inner.canonical(player).player.inventory();
        Ok(inventory.get(slot).map(|item| item.read().id()))
    }
    fn inventory_amount(&mut self, player: &P, id: i32) -> Result<i32> {
        let items = self.live.inner.items.clone();
        Ok(self
            .live
            .inner
            .canonical(player)
            .player
            .inventory()
            .amount_id(id, &items))
    }
    fn inventory_remove(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(player.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item).map_err(fail);
        self.live.inner.drain(player);
        removed
    }
    fn inventory_add(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(player.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(player);
        added.map_err(fail)
    }
    fn note_change(&mut self, id: i32) -> Result<i32> {
        let note = self.live.inner.items.for_id(id).read().note_id;
        Ok(if note > -1 { note } else { id })
    }
    fn open_shop(&mut self, npc: &P, player: &P) -> Result<()> {
        let opened = self.live.npc_open_shop(npc, player);
        self.live.inner.drain(player);
        opened.map(drop).map_err(fail)
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn npc_dialogue(&mut self, npc: &P, expression: &str, lines: &[&str]) -> Result<()> {
        let player = self.dialogue_player()?;
        let interpreter = self.live.interpreter_of(&player);
        let sent = interpreter.send_dialogues_for(
            self.live,
            Some(&Entity::Npc(npc.clone())),
            Self::expression(expression),
            &super::super::talk::lines(lines),
        );
        self.live.inner.drain(&player);
        sent.map(drop).map_err(fail)
    }
    fn npc_id_dialogue(&mut self, id: i32, expression: &str, lines: &[&str]) -> Result<()> {
        let player = self.dialogue_player()?;
        let interpreter = self.live.interpreter_of(&player);
        let sent = interpreter.send_dialogues(
            self.live,
            id,
            Self::expression(expression),
            false,
            &super::super::talk::lines(lines),
        );
        self.live.inner.drain(&player);
        sent.map(drop).map_err(fail)
    }
    fn player_dialogue(&mut self, player: &P, lines: &[&str]) -> Result<()> {
        // sendDialogues(player, null, messages).
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_dialogues_for(
            self.live,
            Some(&Entity::Player(player.0.clone())),
            FacialExpression::or_unset(None),
            &super::super::talk::lines(lines),
        );
        self.live.inner.drain(player);
        sent.map(drop).map_err(fail)
    }
    fn options(&mut self, player: &P, options: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_options(
            self.live,
            Some(text("Select an Option")),
            &super::super::talk::lines(options),
        );
        self.live.inner.drain(player);
        sent.map(drop).map_err(fail)
    }
    fn end(&mut self, player: &P) -> Result<()> {
        // DialoguePlugin.end(): `interpreter.close()` of its player.
        let ended = match self.plugin.clone() {
            Some(plugin) => plugin.end(self.live).map_err(fail),
            None => {
                let interpreter = self.live.interpreter_of(player);
                interpreter.close(self.live).map(drop).map_err(fail)
            }
        };
        self.live.inner.drain(player);
        ended
    }
    fn put_npc_handler(&mut self, npc: i32, key: &str) -> Result<()> {
        self.live
            .put_content_npc_handler(npc, key, bg::PLUGIN_CLASS);
        Ok(())
    }
    fn define_dialogue(&mut self) -> Result<()> {
        // ClassScanner.definePlugin(new BogrogDialogue()): newInstance(null),
        // then init() under its id.
        let registry = self.live.round.talk.registry.clone();
        if registry.contains(bg::BOGROG) {
            return Ok(());
        }
        Plugin::prototype(BogrogTalk::default())
            .init(self.live, &registry)
            .map_err(fail)
    }
}

impl Bog<'_> {
    /// The dialogue's player (the interpreter whose `sendDialogues` runs).
    fn dialogue_player(&self) -> Result<P> {
        self.plugin
            .as_ref()
            .and_then(Plugin::player)
            .map(P)
            .ok_or(Error::Null)
    }
}

/// BogrogDialogue as a native DialoguePlugin: its fields between screens.
#[derive(Default)]
pub struct BogrogTalk {
    fields: Mutex<Option<bg::Dialogue<P>>>,
}
impl BogrogTalk {
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Bog<'_>, &mut bg::Dialogue<P>) -> Result<T>,
    ) -> d::Result<T> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut fields = self
            .fields
            .lock()
            .map_err(|_| d::Error::Null)?
            .clone()
            .unwrap_or_else(|| bg::Dialogue::new(player.clone()));
        let mut h = Bog {
            live: host,
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &mut fields);
        host.inner.drain(&player);
        this.set_stage(fields.stage);
        *self.fields.lock().map_err(|_| d::Error::Null)? = Some(fields);
        result.map_err(|e| match e {
            Error::Null => d::Error::Null,
            Error::ClassCast => d::Error::Cast,
            Error::Index => d::Error::Index,
            Error::Binding(t) => d::Error::Binding(format!("{}: {t}", bg::DIALOGUE_CLASS)),
        })
    }
}
impl PluginBody<Live> for BogrogTalk {
    fn class_name(&self) -> &str {
        "BogrogDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![bg::BOGROG])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, BogrogTalk::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let args: Vec<bg::Arg<P>> = args
            .iter()
            .map(|a| match a {
                Arg::Npc(n) => bg::Arg::Npc(n.clone()),
                _ => bg::Arg::Other,
            })
            .collect();
        if let Some(bg::Arg::Npc(n)) = args.first() {
            this.set_npc(Some(n.clone()));
        }
        self.run(host, this, |h, fields| bg::dialogue_open(h, fields, &args))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, fields| {
            bg::dialogue_handle(h, fields, button)
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// BogrogPlugin's `newInstance`, as the class scan names it.
    pub fn install_bogrog(&mut self) -> std::result::Result<(), String> {
        if crate::startup::scan::section("scan.initializable").contains(&bg::PLUGIN_CLASS) {
            bg::new_instance(&mut Bog {
                live: self,
                plugin: None,
            })
            .map_err(|e| format!("{}: {e:?}", bg::PLUGIN_CLASS))?;
        }
        Ok(())
    }

    /// BogrogPlugin's `handle(player, node, option)` (always true).
    pub fn bogrog_option(&mut self, p: &P, option: &str) -> Result<bool> {
        let result = bg::handle(
            &mut Bog {
                live: self,
                plugin: None,
            },
            p,
            option,
        );
        self.inner.drain(p);
        result
    }

    /// The item select's callback `{ slot, index -> BogrogPouchSwapper
    /// .handle(player, index, slot) }`.
    pub fn bogrog_select(&mut self, p: &P, slot: i32, option: i32) -> Result<bool> {
        let result = bg::select(
            &mut Bog {
                live: self,
                plugin: None,
            },
            p,
            slot,
            option,
        );
        self.inner.drain(p);
        result
    }

    /// The Swap X prompt's handler.
    pub fn bogrog_amount(&mut self, script: &BogrogScript, value: &Input) -> Result<()> {
        let p = script.player.clone();
        if !self.inner.players.contains_key(&p.node()) {
            return Ok(());
        }
        let result = bg::swap_input(
            &mut Bog {
                live: self,
                plugin: None,
            },
            &p,
            script.item,
            value,
        );
        self.inner.drain(&p);
        result
    }
}
