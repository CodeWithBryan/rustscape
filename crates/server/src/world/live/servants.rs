//! House servants in the live world (`world::construction::servant`):
//! HouseServantDialogue (the guild servants' Talk-to, the servant at home),
//! HouseServantPlugin (logs used on a servant), HouseManager's
//! checkForAndSpawnServant pulse and the dialogue's return pulses.
//!
//! [`super::house::Visitor`] is the library's `Servants` host. The servant
//! NPC is a runtime NPC of the live world (`Live::npc_new`, `npc_init`)
//! spawned in the house at its enter location; its MovementPulse following
//! the player is a follow motion of the walk state whose arrival does
//! nothing (as a familiar's, `Walk::familiar_follows`). The servant's
//! attributes and NPC live in [`ServantNpc`], one per house; the manager's
//! saved fields are written back to the save view after every step.
use super::{
    P,
    host::Live,
    house::{Pending, Visitor, fail},
    items::Ctx,
};
use crate::{
    definitions::item::Shared,
    world::{
        action_locks,
        construction::{
            Error, Result,
            servant::{self, Expression, Fetch, Return, Servants, Speaker, Talk},
            tables,
            visit::House,
        },
        dialogue::{self as d, Arg, Entity, FacialExpression, Lines, Plugin, PluginBody},
        doors::Location,
        interaction::{Approach, ApproachKind, OptionData},
        packet_handlers::{
            Container,
            use_with::{Event, HandlerData, NPC_TYPE},
        },
        player_walk::{Node, NodeHandle},
    },
};
use std::{any::Any, sync::Mutex};

/// HouseServantPlugin's class.
pub const SERVANT_PLUGIN_CLASS: &str = "content.global.skill.construction.npc.HouseServantPlugin";
/// HouseServantPlugin among the world's use-with handlers
/// (super::items::milking's `use_handler_handle`).
pub const HOUSE_SERVANT_HANDLER: usize = 33;

/// A house's Servant object beyond the manager's saved fields: the NPC in
/// the world (once spawned), its "con:lastfetch" attributes and whether its
/// MovementPulse runs.
pub struct ServantNpc {
    pub house: House,
    pub npc: Option<NodeHandle>,
    pub last_fetch: Option<(i32, Fetch)>,
    pub moving: bool,
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}
fn face(expression: Option<Expression>) -> i32 {
    match expression {
        None => -1,
        Some(Expression::HalfGuilty) => FacialExpression::HalfGuilty.animation_id(),
        Some(Expression::Happy) => FacialExpression::Happy.animation_id(),
    }
}

impl Visitor<'_> {
    fn servant_record(&mut self, house: &House) -> &mut ServantNpc {
        let list = &mut self.live.inner.houses.visits.servants;
        let at = match list.iter().position(|s| s.house.same(house)) {
            Some(at) => at,
            None => {
                list.push(ServantNpc {
                    house: house.clone(),
                    npc: None,
                    last_fetch: None,
                    moving: false,
                });
                list.len() - 1
            }
        };
        &mut list[at]
    }
    fn servant_node(&mut self, house: &House) -> Option<NodeHandle> {
        self.servant_record(house).npc.clone()
    }
    fn container_of<T>(
        &mut self,
        player: &P,
        which: Container,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let node = self.item_node(player);
        let out = Ctx(self.live).with_container(&node, which, f);
        self.live.inner.drain(player);
        out.map_err(fail)
    }
    fn amount_in(&mut self, player: &P, which: Container, id: i32) -> Result<i32> {
        let item = self.native(id, 1);
        self.container_of(player, which, |c, _, _| Ok(c.amount(Some(&item))))
    }
}

impl Servants for Visitor<'_> {
    type Npc = P;
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|r| r.id)
            .ok_or(Error::Null)
    }
    fn ultimate_restricted(&mut self, player: &P) -> Result<bool> {
        self.live
            .ironman_check(player, crate::world::global_handlers::IronmanMode::Ultimate)
            .map_err(fail)
    }
    fn npc_says(
        &mut self,
        player: &P,
        house: &House,
        speaker: Speaker<P>,
        expression: Option<Expression>,
        texts: &[&str],
    ) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = match speaker {
            Speaker::Npc(npc) => interpreter.send_dialogues_for(
                self.live,
                Some(&Entity::Npc(npc)),
                face(expression),
                &lines(texts),
            ),
            Speaker::Servant => {
                // The servant is never shown as another NPC.
                let kind = house
                    .manager
                    .read()
                    .servant
                    .clone()
                    .ok_or(Error::Null)?
                    .kind;
                interpreter.send_dialogues(
                    self.live,
                    tables::SERVANTS[kind].npc_id,
                    face(expression),
                    false,
                    &lines(texts),
                )
            }
        };
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn npc_id_says(
        &mut self,
        player: &P,
        id: i32,
        expression: Option<Expression>,
        texts: &[&str],
    ) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent =
            interpreter.send_dialogues(self.live, id, face(expression), false, &lines(texts));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn player_says(&mut self, player: &P, texts: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_dialogues_for(
            self.live,
            Some(&Entity::Player(player.0.clone())),
            -1,
            &lines(texts),
        );
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn plain_dialogue(&mut self, player: &P, texts: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(texts)));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn end_dialogue(&mut self, player: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
    fn is_male(&mut self, player: &P) -> Result<bool> {
        Ok(self
            .live
            .inner
            .canonical(player)
            .player
            .appearance()
            .is_male())
    }
    fn free_slots(&mut self, player: &P) -> Result<i32> {
        self.container_of(player, Container::Inventory, |c, _, _| Ok(c.free_slots()))
    }
    fn amount(&mut self, player: &P, id: i32) -> Result<i32> {
        self.amount_in(player, Container::Inventory, id)
    }
    fn add(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.native(id, amount);
        self.container_of(player, Container::Inventory, |c, defs, ctx| {
            c.add(Some(&item), true, -1, defs, ctx)
        })
    }
    fn bank_amount(&mut self, player: &P, id: i32) -> Result<i32> {
        self.amount_in(player, Container::Bank, id)
    }
    fn bank_remove(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.native(id, amount);
        self.container_of(player, Container::Bank, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn servant_item_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.inner.items.for_id(id).read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn new_servant(&mut self, house: &House, _: usize) -> Result<()> {
        // `new Servant(type)`: a new NPC object, not in the world.
        let record = self.servant_record(house);
        record.last_fetch = None;
        record.moving = false;
        Ok(())
    }
    fn last_fetch(&mut self, house: &House) -> Result<Option<(i32, Fetch)>> {
        Ok(self.servant_record(house).last_fetch)
    }
    fn set_last_fetch(&mut self, house: &House, item: i32, fetch: Fetch) -> Result<()> {
        self.servant_record(house).last_fetch = Some((item, fetch));
        Ok(())
    }
    fn servant_follow(&mut self, house: &House, player: &P) -> Result<()> {
        let Some(npc) = self.servant_node(house) else {
            return Ok(());
        };
        let option = Shared::new(OptionData::new(None, -1));
        let approach = Approach {
            player: npc.node,
            target: Some(player.node()),
            option: Some(option.clone()),
            kind: ApproachKind::Option,
        };
        let motion = self
            .live
            .with_walk(|world| world.follow_motion(approach, crate::world::movement::SMART))
            .map_err(fail)?;
        let mover = npc.node;
        let follows = &mut self.live.walk.familiar_follows;
        follows.retain(|(_, n)| *n != mover);
        follows.push((option, mover));
        self.live
            .with_walk(|world| world.run_motion(mover, motion))
            .map_err(fail)?;
        self.servant_record(house).moving = true;
        Ok(())
    }
    fn servant_moving(&mut self, house: &House) -> Result<bool> {
        Ok(self.servant_record(house).moving)
    }
    fn servant_stop(&mut self, house: &House) -> Result<()> {
        self.servant_record(house).moving = false;
        let Some(npc) = self.servant_node(house) else {
            return Ok(());
        };
        let node = npc.node;
        self.live.walk.familiar_follows.retain(|(_, n)| *n != node);
        self.live
            .with_walk(|world| world.clear_pulses(node))
            .map_err(fail)
    }
    fn servant_invisible(&mut self, house: &House, invisible: bool) -> Result<()> {
        let Some(npc) = self.servant_node(house) else {
            return Ok(());
        };
        crate::world::zones::Host::set_invisible(self.live, &npc, invisible).map_err(fail)
    }
    fn servant_lock_movement(&mut self, house: &House, ticks: i32) -> Result<()> {
        let Some(npc) = self.servant_node(house) else {
            return Ok(());
        };
        let state = &mut self.live.inner.state;
        state
            .locks(&npc)
            .map_err(fail)?
            .lock_kind(
                action_locks::Kind::Movement,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn servant_unlock_movement(&mut self, house: &House) -> Result<()> {
        let Some(npc) = self.servant_node(house) else {
            return Ok(());
        };
        let state = &mut self.live.inner.state;
        state
            .locks(&npc)
            .map_err(fail)?
            .unlock_kind(action_locks::Kind::Movement)
            .map_err(fail)
    }
    fn servant_dismiss(&mut self, house: &House) -> Result<()> {
        // `clear()`, then `setLocation(new Location(0, 0))` of the cleared NPC.
        let record = self.servant_record(house);
        record.moving = false;
        let Some(npc) = record.npc.take() else {
            return Ok(());
        };
        self.live
            .walk
            .familiar_follows
            .retain(|(_, n)| *n != npc.node);
        self.live.npc_clear(&npc).map_err(fail)
    }
    fn servant_spawn(
        &mut self,
        house: &House,
        location: Option<Location>,
        radius: i32,
    ) -> Result<()> {
        // A servant already in the world is the same Servant object init()
        // again at the enter location: the old NPC goes first.
        if let Some(old) = self.servant_record(house).npc.take() {
            self.live
                .walk
                .familiar_follows
                .retain(|(_, n)| *n != old.node);
            self.live.npc_clear(&old).map_err(fail)?;
        }
        let kind = house
            .manager
            .read()
            .servant
            .clone()
            .ok_or(Error::Null)?
            .kind;
        let npc = self
            .live
            .npc_new(tables::SERVANTS[kind].npc_id, location, None)
            .map_err(fail)?;
        if let Some(row) = self.live.inner.npcs.rows.get(&npc.node) {
            let mut fields = row.brain.fields.write();
            fields.radius = radius;
            fields.walks = true;
        }
        self.live.npc_init(npc.node).map_err(fail)?;
        let record = self.servant_record(house);
        record.npc = Some(npc);
        record.moving = false;
        Ok(())
    }
    fn submit_return(
        &mut self,
        player: &P,
        house: &House,
        delay: i32,
        pulse: Return,
    ) -> Result<()> {
        self.live.house_submit(
            None,
            Pending::Return(player.node(), house.clone(), pulse, delay),
        )
    }
    fn open_servant(&mut self, player: &P, house: &House) -> Result<()> {
        let Some(npc) = self.servant_node(house) else {
            return Err(Error::Service(
                "not ported in the live world: a servant's dialogue opened while its NPC is not in the world".into(),
            ));
        };
        let kind = house
            .manager
            .read()
            .servant
            .clone()
            .ok_or(Error::Null)?
            .kind;
        let interpreter = self.live.interpreter_of(player);
        let opened = interpreter.open(
            self.live,
            tables::SERVANTS[kind].npc_id,
            &[Arg::Npc(P(npc))],
        );
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
}

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// HouseServantDialogue: its fields between screens.
#[derive(Default)]
pub struct ServantDialogue(Mutex<Option<Talk<P>>>);
impl PluginBody<Live> for ServantDialogue {
    fn class_name(&self) -> &str {
        "HouseServantDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(servant::SERVANT_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ServantDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `npc = (NPC) args[0]`; from HouseServantPlugin `(boolean)
        // args[1]` and `(Item) args[2]`.
        let npc = match args.first().ok_or(d::Error::Index)? {
            Arg::Npc(npc) => npc.clone(),
            Arg::Null => return Err(d::Error::Null),
            _ => return Err(d::Error::Cast),
        };
        let used = if args.len() > 1 {
            let sawmill = content_bool(args, 1)?;
            let logs = match args.get(2).ok_or(d::Error::Index)? {
                Arg::Null => None,
                Arg::Object("Item", o) => {
                    Some(*o.downcast_ref::<(i32, i32)>().ok_or(d::Error::Cast)?)
                }
                _ => return Err(d::Error::Cast),
            };
            Some((sawmill, logs))
        } else {
            None
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut visitor = Visitor { live: host };
        // DialogueInterpreter.open cleared the NPC's pulses: a servant's
        // MovementPulse is gone.
        let node = npc.node();
        for record in &mut visitor.live.inner.houses.visits.servants {
            if record.npc.as_ref().is_some_and(|n| n.node == node) {
                record.moving = false;
            }
        }
        visitor
            .live
            .walk
            .familiar_follows
            .retain(|(_, n)| *n != node);
        let opened = Talk::open(&mut visitor, &p, npc, used);
        host.inner.drain(&p);
        let talk = opened.map_err(binding)?;
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(talk);
        host.house_saved(&p).map_err(binding)?;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let Some(mut talk) = self.0.lock().map_err(|_| d::Error::Null)?.take() else {
            return Err(d::Error::Null);
        };
        let handled = talk.handle(&mut Visitor { live: host }, &p, button);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(talk);
        host.house_saved(&p).map_err(binding)?;
        handled.map_err(binding)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `(boolean) args[i]`.
fn content_bool(args: &[Arg<Live>], i: usize) -> d::Result<bool> {
    match args.get(i).ok_or(d::Error::Index)? {
        Arg::Bool(b) => Ok(*b),
        Arg::Null => Err(d::Error::Null),
        _ => Err(d::Error::Cast),
    }
}

impl Live {
    /// HouseServantPlugin.newInstance: its UseWithHandler keyed by the
    /// servants' ids and the HouseServantDialogue it defines, if the class
    /// scan names the plugin.
    pub fn install_servants(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&SERVANT_PLUGIN_CLASS) {
            return Ok(());
        }
        let handler = Shared::new(HandlerData {
            name: "HouseServantPlugin".into(),
            allowed_nodes: Some(servant::USE_ITEMS.to_vec()),
            dynamic: false,
            handler: HOUSE_SERVANT_HANDLER,
        });
        for id in servant::SERVANT_IDS {
            self.item_actions
                .use_handlers
                .add_handler(id, NPC_TYPE, &handler);
        }
        let registry = self.round.talk.registry.clone();
        Plugin::prototype(ServantDialogue::default())
            .init(self, &registry)
            .map_err(|e| format!("HouseServantDialogue: {e:?}"))
    }

    /// HouseServantPlugin.handle: `open(npc.getId(), npc, true, item)`.
    pub fn servant_use(&mut self, player: &P, event: &Event<super::items::Node>) -> Result<bool> {
        let npc = match &event.with {
            super::items::Node::Npc(npc) => Some(P(npc.clone())),
            _ => None,
        };
        let used = match &event.used {
            super::items::Node::Item(item) => {
                let item = item.read();
                Some((item.id(), item.amount()))
            }
            _ => None,
        };
        let mut visitor = Visitor { live: self };
        servant::use_with(
            &mut visitor,
            npc.as_ref(),
            used.map(|u| u.0),
            |v, id, npc, _| {
                let interpreter = v.live.interpreter_of(player);
                let args = [
                    Arg::Npc(npc.clone()),
                    Arg::Bool(true),
                    Arg::Object("Item", std::sync::Arc::new(used.unwrap_or((0, 0)))),
                ];
                let opened = interpreter.open(v.live, id, &args);
                v.live.inner.drain(player);
                opened.map(|_| ()).map_err(fail)
            },
        )
    }

    /// checkForAndSpawnServant's pulse and the return pulses.
    pub(super) fn servant_pulse(
        &mut self,
        player: Node,
        house: &House,
        pulse: Option<Return>,
    ) -> Result<bool> {
        if !self.inner.players.contains_key(&player) {
            // The player left the world. The spawn pulse's checks stop it
            // first; a return pulse (no checks) would open a dialogue on a
            // player who is gone: it ends here (docs/construction.md).
            return Ok(true);
        }
        let p = P(self.inner.state.retain_node(player).map_err(fail)?);
        let mut visitor = Visitor { live: self };
        let out = match pulse {
            None => servant::spawn(&mut visitor, &p, house).map(|_| true),
            Some(pulse) => servant::returned(&mut visitor, &p, house, pulse),
        };
        self.inner.drain(&p);
        self.house_saved(&p)?;
        out
    }

    /// An NPC cleared with its house: no servant record keeps it.
    pub fn servant_cleared(&mut self, node: Node) {
        let mut cleared = false;
        for s in &mut self.inner.houses.visits.servants {
            if s.npc.as_ref().is_some_and(|n| n.node == node) {
                s.npc = None;
                s.moving = false;
                cleared = true;
            }
        }
        if cleared {
            // A retired owner's house waiting on its servant can go now.
            self.house_reclaim();
        }
        self.walk.familiar_follows.retain(|(_, n)| *n != node);
    }
}
