//! Skillcapes in the live world (`world::skillcapes`): `Skillcape.purchase`
//! for the skill masters' dialogues (the tutors' shared host,
//! super::ported::tutors), `Skillcape.trim` at a level-up past the first 99
//! (super::tabs), `SkillcapeEquipmentPlugin`'s `updateCapePerks` from the
//! equipment container listener and its `onEquip`/`onUnequip` lambdas from
//! the equipment interaction (super::inner), and `SkillcapePerks.isActive`
//! for every perk a ported class asks about ([`Inner::perk_active`]: the
//! perk's Boolean attribute).
//!
//! `skillcape_perks` is the world configuration's; with it off (the shipped
//! world) `activate` only reads it and `operate` says the item cannot be
//! operated. `SkillcapeOperatePlugin` is the global handlers' operate
//! handler for its ids (EquipmentTabInterface.operateItem, super::global).
//! Refused by name, each reached only with perks on: the ServerStore
//! archives of the operate effects, the two cape dialogues they open, and
//! the Temple of Ikov teleport of the firemaking cape.
use super::{
    P,
    host::Live,
    inner::{EquipmentContext, Inner},
};
use crate::{
    definitions::item::Shared,
    inventory::{self, container::Container, item::Item},
    world::{
        content::{everyday::Container as Holding, lumbridge::tutors},
        dialogue::{self as d, Entity, FacialExpression, Lines, NodeHandle},
        skillcapes::{self as capes, Error, Holder, Perk, Result},
        slayer::{self, combat as flags},
    },
};

fn refused<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn from_dialogue(e: d::Error) -> Error {
    match e {
        d::Error::Null => Error::Null,
        d::Error::Index => Error::Index,
        other => bind(other),
    }
}
fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

/// The cape rack's place among StorableFamily's constants.
const CAPE_RACK_SKILL: usize = 8;

impl Inner {
    /// Runs `f` on one of a player's containers through the canonical
    /// player's inventory services, then sends what the change queued (as
    /// `Live::content_container`).
    fn cape_container<T>(
        &mut self,
        p: &P,
        holder: Holder,
        f: impl FnOnce(
            &mut Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        let canonical = self.canonical(p).player.clone();
        let mut target = match holder {
            Holder::Inventory => canonical.inventory(),
            Holder::Equipment => canonical.equipment(),
            Holder::Bank => canonical.bank().container(),
        };
        let result = canonical.apply(
            &mut self.state,
            &mut self.frames,
            super::now_millis,
            |_, defs, ctx| f(&mut target, defs, ctx),
        );
        self.drain(p);
        result.map_err(bind)
    }
    fn cape_rack<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut crate::player::persisted::poh_storage::Container) -> T,
    ) -> Result<T> {
        self.with_profile(p, |profile| {
            profile
                .persisted
                .poh
                .containers
                .get_mut(CAPE_RACK_SKILL)
                .map(f)
        })
        .map_err(bind)?
        .ok_or(Error::Null)
    }
    /// `SkillcapePerks.isActive(perk, player)`: `getAttribute(attribute,
    /// false)`, which throws for an attribute that is not a Boolean.
    pub fn perk_active(&self, p: &P, perk: Perk) -> std::result::Result<bool, String> {
        self.canonical(p)
            .player
            .attributes()
            .boolean(perk.attribute(), false)
            .map_err(|e| format!("SkillcapePerks.isActive({}): {e:?}", perk.name()))
    }
    fn cape_attribute(&self, p: &P, key: &str) -> Result<bool> {
        self.canonical(p)
            .player
            .attributes()
            .boolean(key, false)
            .map_err(bind)
    }
    fn cape_set_attribute(&self, p: &P, key: &str) {
        // Entity.setAttribute keeps a "/save:" key's rest, saved.
        self.canonical(p).player.attributes().set_boolean(key, true);
    }
    fn cape_remove_attribute(&self, p: &P, key: &str) {
        self.canonical(p).player.attributes().remove(key);
    }
    fn cape_location(&self, p: &P) -> Result<[i32; 3]> {
        self.state
            .node_location(p.node())
            .map_err(bind)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
}

/// The equipment container listener's and the equipment interaction's
/// host: the world below the container the listener is updating.
pub struct EquipCapes<'a, 'b> {
    pub ctx: &'a mut EquipmentContext<'b>,
    /// The equipment container being updated (`c`), when the caller has it.
    pub equipment: Option<&'a Container>,
}
impl EquipCapes<'_, '_> {
    fn p(&self) -> P {
        self.ctx.p.clone()
    }
}

impl flags::Flags for EquipCapes<'_, '_> {
    type Node = P;
    fn set_equipment_flags(&mut self, player: &P, value: i32) -> slayer::Result<()> {
        // A player the login listener never reached: getInstance's fresh
        // manager takes the flags and is dropped (super::slayer).
        if let Some(m) = self.ctx.inner.slayer.managers.get_mut(&player.node()) {
            m.flags.equipment_flags = value;
        }
        Ok(())
    }
    fn tott_active(&mut self, player: &P) -> slayer::Result<bool> {
        self.ctx
            .inner
            .perk_active(player, Perk::TricksOfTheTrade)
            .map_err(slayer::Error::Host)
    }
    fn attribute(&mut self, player: &P, key: &str, default: bool) -> slayer::Result<bool> {
        self.ctx
            .inner
            .canonical(player)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(|_| slayer::Error::Cast)
    }
    fn equipment(&mut self, player: &P, slot: i32) -> slayer::Result<Option<i32>> {
        let container = match self.equipment {
            Some(c) => c.clone(),
            None => self.ctx.inner.canonical(player).player.equipment(),
        };
        Ok(container.get(slot).map(|i| i.read().id()))
    }
}

impl capes::Host for EquipCapes<'_, '_> {
    fn static_level(&mut self, _: i32) -> Result<i32> {
        refused("Skills from the equipment listener")
    }
    fn mastered_skills(&mut self) -> Result<i32> {
        refused("Skills from the equipment listener")
    }
    fn free_slots(&mut self) -> Result<i32> {
        refused("the inventory from the equipment listener")
    }
    fn player_dialogue(&mut self, _: &[&str]) -> Result<()> {
        refused("dialogue from the equipment listener")
    }
    fn contains_item(&mut self, _: i32, _: i32) -> Result<bool> {
        refused("the inventory from the equipment listener")
    }
    fn inventory_remove(&mut self, _: i32, _: i32) -> Result<bool> {
        refused("the inventory from the equipment listener")
    }
    fn inventory_add(&mut self, _: &[(i32, i32)]) -> Result<bool> {
        refused("the inventory from the equipment listener")
    }
    fn container_items(&mut self, _: Holder) -> Result<Vec<Option<(i32, i32)>>> {
        refused("containers from the equipment listener")
    }
    fn container_replace(&mut self, _: Holder, _: i32, _: i32, _: i32) -> Result<()> {
        refused("containers from the equipment listener")
    }
    fn rack_items(&mut self) -> Result<Vec<i32>> {
        refused("the POH storage from the equipment listener")
    }
    fn rack_withdraw(&mut self, _: i32) -> Result<()> {
        refused("the POH storage from the equipment listener")
    }
    fn rack_add(&mut self, _: i32) -> Result<()> {
        refused("the POH storage from the equipment listener")
    }
    fn perks_setting(&mut self) -> Result<Option<bool>> {
        Ok(Some(self.ctx.inner.settings.skillcape_perks))
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        let p = self.p();
        self.ctx.inner.cape_attribute(&p, key)
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        let p = self.p();
        self.ctx.inner.cape_set_attribute(&p, key);
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        let p = self.p();
        self.ctx.inner.cape_remove_attribute(&p, key);
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        // Player.debug: printed on a dev-mode world only; logged here.
        self.ctx.inner.log_line(format!("debug {text}"));
        Ok(())
    }
    fn check_dark_area(&mut self) -> Result<()> {
        // DarkZone.checkDarkArea needs the zone monitor, which this
        // context below the container does not reach; it is reached only
        // for the firemaking cape's perk.
        self.ctx.inner.not_ported.skip(
            "DarkZone.checkDarkArea for the firemaking cape's perk from the equipment listener",
        );
        Ok(())
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        let p = self.p();
        self.ctx.inner.cape_location(&p)
    }
    fn teleport(&mut self, _: [i32; 3]) -> Result<()> {
        refused("the firemaking cape's Temple of Ikov teleport (skillcape perks on)")
    }
    fn close_dialogue(&mut self) -> Result<()> {
        refused("closeDialogue from the equipment listener (skillcape perks on)")
    }
    fn message(&mut self, text: &str) -> Result<()> {
        let p = self.p();
        self.ctx.inner.message(&p, text).map_err(bind)
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.message(text)
    }
    fn name(&mut self) -> Result<String> {
        refused("the player's name from the equipment listener")
    }
    fn store_int(&mut self, _: &str, _: &str) -> Result<i32> {
        refused("ServerStore archives")
    }
    fn store_put_int(&mut self, _: &str, _: &str, _: i32) -> Result<()> {
        refused("ServerStore archives")
    }
    fn store_bool(&mut self, _: &str, _: &str) -> Result<bool> {
        refused("ServerStore archives")
    }
    fn interpreter_dialogue(&mut self, _: &str) -> Result<()> {
        refused("dialogue from the equipment listener")
    }
    fn open_dialogue(&mut self, _: i32) -> Result<bool> {
        refused("dialogue from the equipment listener")
    }
    fn api_dialogue(&mut self, _: &str) -> Result<()> {
        refused("dialogue from the equipment listener")
    }
    fn update_bonuses(&mut self) -> Result<()> {
        let player = self.ctx.p.0.clone();
        inventory::equipment::update_bonuses(&player, self.ctx).map_err(bind)
    }
    fn update_slayer_flags(&mut self) -> Result<()> {
        let p = self.p();
        flags::update_flags(self, &p).map_err(bind)
    }
}

/// `Skillcape.trim`'s host: the containers and the cape rack, all the
/// level-up (super::tabs) reaches.
pub struct TrimCapes<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
}
impl capes::Host for TrimCapes<'_> {
    fn static_level(&mut self, _: i32) -> Result<i32> {
        refused("Skills in Skillcape.trim")
    }
    fn mastered_skills(&mut self) -> Result<i32> {
        refused("Skills in Skillcape.trim")
    }
    fn free_slots(&mut self) -> Result<i32> {
        refused("freeSlots in Skillcape.trim")
    }
    fn player_dialogue(&mut self, _: &[&str]) -> Result<()> {
        refused("dialogue in Skillcape.trim")
    }
    fn contains_item(&mut self, _: i32, _: i32) -> Result<bool> {
        refused("containsItem in Skillcape.trim")
    }
    fn inventory_remove(&mut self, _: i32, _: i32) -> Result<bool> {
        refused("remove in Skillcape.trim")
    }
    fn inventory_add(&mut self, _: &[(i32, i32)]) -> Result<bool> {
        refused("add in Skillcape.trim")
    }
    fn container_items(&mut self, holder: Holder) -> Result<Vec<Option<(i32, i32)>>> {
        let p = self.p.clone();
        self.inner.cape_container(&p, holder, |c, _, _| {
            Ok(c.items()
                .read()
                .iter()
                .map(|i| {
                    i.as_ref().map(|i| {
                        let i = i.read();
                        (i.id(), i.amount())
                    })
                })
                .collect())
        })
    }
    fn container_replace(&mut self, holder: Holder, id: i32, amount: i32, slot: i32) -> Result<()> {
        // container.replace(new Item(id, amount), slot): replace(item, slot, true).
        let item = Shared::new(Item::new(id, amount, 1000, &self.inner.items));
        let p = self.p.clone();
        if let Holder::Equipment = holder {
            // The equipment's listeners (the EquipmentListener's slot and
            // appearance update) are the live equipment context's.
            let mut equipment = self.inner.canonical(&p).player.equipment();
            let definitions = self.inner.items.clone();
            let mut ctx = EquipmentContext {
                inner: &mut *self.inner,
                p: p.clone(),
                listeners: None,
                in_falconry: None,
                falconry_refused: false,
            };
            let result = equipment.replace(Some(&item), slot, true, &definitions, &mut ctx);
            self.inner.drain(&p);
            return result.map(|_| ()).map_err(bind);
        }
        self.inner.cape_container(&p, holder, |c, defs, ctx| {
            c.replace(Some(&item), slot, true, defs, ctx).map(|_| ())
        })
    }
    fn rack_items(&mut self) -> Result<Vec<i32>> {
        let p = self.p.clone();
        self.inner.cape_rack(&p, |c| c.stored.clone())
    }
    fn rack_withdraw(&mut self, id: i32) -> Result<()> {
        let p = self.p.clone();
        self.inner.cape_rack(&p, |c| {
            c.withdraw(id);
        })
    }
    fn rack_add(&mut self, id: i32) -> Result<()> {
        let p = self.p.clone();
        self.inner.cape_rack(&p, |c| c.add_item(id))
    }
    fn perks_setting(&mut self) -> Result<Option<bool>> {
        refused("perks in Skillcape.trim")
    }
    fn attribute(&mut self, _: &str) -> Result<bool> {
        refused("attributes in Skillcape.trim")
    }
    fn set_attribute(&mut self, _: &str) -> Result<()> {
        refused("attributes in Skillcape.trim")
    }
    fn remove_attribute(&mut self, _: &str) -> Result<()> {
        refused("attributes in Skillcape.trim")
    }
    fn debug(&mut self, _: &str) -> Result<()> {
        refused("debug in Skillcape.trim")
    }
    fn check_dark_area(&mut self) -> Result<()> {
        refused("DarkZone in Skillcape.trim")
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        refused("location in Skillcape.trim")
    }
    fn teleport(&mut self, _: [i32; 3]) -> Result<()> {
        refused("teleport in Skillcape.trim")
    }
    fn close_dialogue(&mut self) -> Result<()> {
        refused("dialogue in Skillcape.trim")
    }
    fn message(&mut self, _: &str) -> Result<()> {
        refused("messages in Skillcape.trim")
    }
    fn api_message(&mut self, _: &str) -> Result<()> {
        refused("messages in Skillcape.trim")
    }
    fn name(&mut self) -> Result<String> {
        refused("name in Skillcape.trim")
    }
    fn store_int(&mut self, _: &str, _: &str) -> Result<i32> {
        refused("ServerStore in Skillcape.trim")
    }
    fn store_put_int(&mut self, _: &str, _: &str, _: i32) -> Result<()> {
        refused("ServerStore in Skillcape.trim")
    }
    fn store_bool(&mut self, _: &str, _: &str) -> Result<bool> {
        refused("ServerStore in Skillcape.trim")
    }
    fn interpreter_dialogue(&mut self, _: &str) -> Result<()> {
        refused("dialogue in Skillcape.trim")
    }
    fn open_dialogue(&mut self, _: i32) -> Result<bool> {
        refused("dialogue in Skillcape.trim")
    }
    fn api_dialogue(&mut self, _: &str) -> Result<()> {
        refused("dialogue in Skillcape.trim")
    }
    fn update_bonuses(&mut self) -> Result<()> {
        refused("updateBonuses in Skillcape.trim")
    }
    fn update_slayer_flags(&mut self) -> Result<()> {
        refused("slayer flags in Skillcape.trim")
    }
}

/// The Live host: purchase, trim and the perks' operate effects.
pub struct LiveCapes<'a> {
    pub live: &'a mut Live,
    pub p: P,
}
impl LiveCapes<'_> {
    fn node(&self) -> NodeHandle {
        self.p.0.clone()
    }
}

impl capes::Host for LiveCapes<'_> {
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        let node = self.node();
        tutors::Host::static_level(self.live, &node, skill).map_err(from_dialogue)
    }
    fn mastered_skills(&mut self) -> Result<i32> {
        let node = self.node();
        tutors::Host::mastered_skills(self.live, &node).map_err(from_dialogue)
    }
    fn free_slots(&mut self) -> Result<i32> {
        let node = self.node();
        tutors::Host::free_slots(self.live, &node, Holding::Inventory).map_err(from_dialogue)
    }
    fn player_dialogue(&mut self, texts: &[&str]) -> Result<()> {
        // dialogueInterpreter.sendDialogues(player, HALF_GUILTY, lines...).
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogues_for(
            self.live,
            Some(&Entity::Player(self.node())),
            FacialExpression::HalfGuilty.animation_id(),
            &lines(texts),
        );
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(from_dialogue)
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let item = tutors::Host::constant_item(self.live, id, amount).map_err(from_dialogue)?;
        tutors::Host::contains_item(self.live, &node, Holding::Inventory, &item)
            .map_err(from_dialogue)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let item = tutors::Host::constant_item(self.live, id, amount).map_err(from_dialogue)?;
        tutors::Host::inventory_remove(self.live, &node, &item).map_err(from_dialogue)
    }
    fn inventory_add(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        // Container.add(Item...): add(true, items).
        let node = self.node();
        let mut handles = Vec::new();
        for (id, amount) in items {
            handles
                .push(tutors::Host::constant_item(self.live, *id, *amount).map_err(from_dialogue)?);
        }
        self.live
            .content_container(&node, Holding::Inventory, |c, defs, ctx| {
                let items = crate::definitions::item::Shared::new(
                    handles.iter().cloned().map(Some).collect::<Vec<_>>(),
                );
                c.add_many(&items, defs, ctx)
            })
            .map_err(from_dialogue)
    }
    fn container_items(&mut self, holder: Holder) -> Result<Vec<Option<(i32, i32)>>> {
        TrimCapes {
            inner: &mut self.live.inner,
            p: self.p.clone(),
        }
        .container_items(holder)
    }
    fn container_replace(&mut self, holder: Holder, id: i32, amount: i32, slot: i32) -> Result<()> {
        TrimCapes {
            inner: &mut self.live.inner,
            p: self.p.clone(),
        }
        .container_replace(holder, id, amount, slot)
    }
    fn rack_items(&mut self) -> Result<Vec<i32>> {
        TrimCapes {
            inner: &mut self.live.inner,
            p: self.p.clone(),
        }
        .rack_items()
    }
    fn rack_withdraw(&mut self, id: i32) -> Result<()> {
        TrimCapes {
            inner: &mut self.live.inner,
            p: self.p.clone(),
        }
        .rack_withdraw(id)
    }
    fn rack_add(&mut self, id: i32) -> Result<()> {
        TrimCapes {
            inner: &mut self.live.inner,
            p: self.p.clone(),
        }
        .rack_add(id)
    }
    fn perks_setting(&mut self) -> Result<Option<bool>> {
        Ok(Some(self.live.inner.settings.skillcape_perks))
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.live.inner.cape_attribute(&self.p, key)
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.live.inner.cape_set_attribute(&self.p, key);
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.live.inner.cape_remove_attribute(&self.p, key);
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        self.live.inner.log_line(format!("debug {text}"));
        Ok(())
    }
    fn check_dark_area(&mut self) -> Result<()> {
        let node = self.node();
        crate::world::dark_zone::check_dark_area(self.live, &node)
            .map(|_| ())
            .map_err(bind)
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        self.live.inner.cape_location(&self.p)
    }
    fn teleport(&mut self, _: [i32; 3]) -> Result<()> {
        refused("the firemaking cape's Temple of Ikov teleport (skillcape perks on)")
    }
    fn close_dialogue(&mut self) -> Result<()> {
        self.live
            .close_dialogue_of(&self.p)
            .map(|_| ())
            .map_err(from_dialogue)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(bind)
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.message(text)
    }
    fn name(&mut self) -> Result<String> {
        Ok(self.live.inner.slot(&self.p).name.clone())
    }
    fn store_int(&mut self, archive: &str, _: &str) -> Result<i32> {
        refused(&format!(
            "ServerStore archive {archive} (skillcape perks on)"
        ))
    }
    fn store_put_int(&mut self, archive: &str, _: &str, _: i32) -> Result<()> {
        refused(&format!(
            "ServerStore archive {archive} (skillcape perks on)"
        ))
    }
    fn store_bool(&mut self, archive: &str, _: &str) -> Result<bool> {
        refused(&format!(
            "ServerStore archive {archive} (skillcape perks on)"
        ))
    }
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(&[text])));
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(from_dialogue)
    }
    fn open_dialogue(&mut self, id: i32) -> Result<bool> {
        refused(&format!("the skillcape dialogue {id} (skillcape perks on)"))
    }
    fn api_dialogue(&mut self, _: &str) -> Result<()> {
        refused("ContentAPI sendDialogue from a skillcape (skillcape perks on)")
    }
    fn update_bonuses(&mut self) -> Result<()> {
        refused("EquipmentContainer.updateBonuses outside the equipment listener")
    }
    fn update_slayer_flags(&mut self) -> Result<()> {
        self.live.slayer_update_flags(&self.p).map_err(bind)
    }
}

impl Live {
    /// `Skillcape.purchase(player, skill)`.
    pub fn purchase_skillcape(&mut self, p: &P, skill: i32) -> Result<bool> {
        capes::purchase(
            &mut LiveCapes {
                live: self,
                p: p.clone(),
            },
            skill,
        )
    }
}

impl Live {
    /// `SkillcapeOperatePlugin.handle(player, item, "operate")`: the perk
    /// of the cape's skill operates.
    pub fn skillcape_operate(&mut self, p: &P, id: i32) -> Result<bool> {
        capes::operate_option(
            &mut LiveCapes {
                live: self,
                p: p.clone(),
            },
            id,
        )
    }
}

impl EquipmentContext<'_> {
    /// `SkillcapeEquipmentPlugin.updateCapePerks(player, c, slot)`.
    pub fn update_cape_perks(&mut self, c: &Container, slot: usize) -> inventory::Result<()> {
        let cape = c.get(slot as i32).map(|i| i.read().id());
        capes::update_cape_perks(
            &mut EquipCapes {
                ctx: self,
                equipment: Some(c),
            },
            slot as i32,
            cape,
        )
        .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
    }
    /// The skillcapes' `onEquip` (true) and `onUnequip` lambdas, for an id
    /// the plugin registers.
    pub fn skillcape_listener(&mut self, id: i32, equip: bool) -> Option<inventory::Result<bool>> {
        if !capes::cape_ids().contains(&id) {
            return None;
        }
        if equip {
            return Some(Ok(true));
        }
        Some(
            capes::unequip(
                &mut EquipCapes {
                    ctx: self,
                    equipment: None,
                },
                id,
            )
            .map_err(|e| inventory::Error::Binding(format!("{e:?}"))),
        )
    }
}
