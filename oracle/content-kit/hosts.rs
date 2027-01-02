//! The recording host's answers to every ported content service: the shared
//! [`content::Services`] and each port's own `Host` trait. One file for all
//! ports because `content::Host` (what `content::dialogue_plugin` needs) is
//! the union of them; every content test includes it beside the kit:
//!
//! ```ignore
//! #[path = "../../../oracle/content-kit/hosts.rs"]
//! mod hosts;
//! ```
//!
//! Each answer records its call as the oracle's stand-in does (same name,
//! same value from the case). tools/content_scaffold.py appends a block per
//! port at the marker.
#![allow(unused_imports)]
use super::{kit, native::Model};
use rs09_server::{
    player::ironman::Mode,
    world::{
        content::{self, lumbridge::tutors::Container},
        dialogue::{self as d, NodeHandle, Result, Text},
        dialogue_dsl::Host as _,
        farming::FarmingPatch,
        player_managers::diary_data::TYPES,
    },
};
use serde_json::{Value as J, json};
// The everyday services' types (world/content/everyday.rs).
use rs09_server::world::content::{Actor, Anim, ApiContainer, Attr, Gfx, ItemArg};

/// The kit's stand-ins for the shared content services: ServerConstants
/// (SERVER_NAME, an unrecorded field from the case's "serverName"),
/// RandomFunction (RANDOM.nextInt from the case's "draws" in order), NPC
/// (openShop from the case's "shop") and AchievementDiary (isComplete from
/// the case's "diaryComplete").
impl content::Services for Model {
    fn settings_name(&mut self) -> Result<Option<Text>> {
        kit::settings_name(self)
    }
    fn server_name(&mut self) -> Result<Text> {
        let name = self.source["serverName"].as_str().unwrap_or("2009scape");
        Ok(name.encode_utf16().collect())
    }
    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit("RANDOM.nextInt", vec![json!(bound)])?;
        let next = self
            .source
            .get_mut("draws")
            .and_then(J::as_array_mut)
            .filter(|draws| !draws.is_empty())
            .map(|draws| draws.remove(0));
        Ok(next.and_then(|v| v.as_i64()).map_or(0, |v| v as i32))
    }
    fn open_shop(&mut self, npc: &usize, _: &NodeHandle) -> Result<bool> {
        self.emit("openShop", vec![json!(npc), json!(0)])?;
        Ok(self.source.get("shop") != Some(&J::Bool(false)))
    }
    fn diary_is_complete(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
    ) -> Result<bool> {
        self.emit(
            "diaryComplete",
            vec![json!(diary), json!(level), json!(index)],
        )?;
        Ok(self.source["diaryComplete"] == J::Bool(true))
    }
    fn diary_update_task(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
        complete: bool,
    ) -> Result<()> {
        self.emit(
            "diaryUpdateTask",
            vec![
                json!(diary),
                json!(0),
                json!(level),
                json!(index),
                json!(complete),
            ],
        )
    }

    // The everyday services, answered as the kit's stand-ins answer them
    // (Container, Player, Skills, ContentAPIContent.kt): each container's
    // items come from the case ("inventory", "bankItems" (the primary bank),
    // "bankSecondary", "equipment": id -> amount) and change with every add
    // and remove; its size is the original container's (inventory 28,
    // equipment 14, a bank 496); a bank always stacks, and elsewhere an item
    // takes one slot per stack ("stackable") or per unit ("unstackable"), a
    // size check of an item the case lists in neither failing; the case's "freeSlots" and
    // "room" override the size and the adds that succeed. "worn" (slot ->
    // [id, amount]) is the equipment's `get`, "equipSlots" (id -> slot) the
    // definitions', "varps"/"varbits" the variables', "levels"/"skills" the
    // ContentAPI levels, "npcShops" the NPC ids with a shop: a ContentAPI
    // answer the case does not give fails.
    fn container_add(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("add", vec![json!(kind(self, c)), json!(id), json!(amount)])?;
        let k = kind(self, c);
        add(self, k, id, amount)
    }
    fn container_remove(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit(
            "remove",
            vec![json!(kind(self, c)), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(take(self, k, id, amount))
    }
    fn container_contains(
        &mut self,
        _: &NodeHandle,
        c: Container,
        id: i32,
        amount: i32,
    ) -> Result<bool> {
        self.emit(
            "contains",
            vec![json!(kind(self, c)), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(amount_of(self, k, id) >= i64::from(amount))
    }
    fn container_contains_item(
        &mut self,
        _: &NodeHandle,
        c: Container,
        item: &usize,
    ) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit(
            "containsItem",
            vec![json!(kind(self, c)), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(amount_of(self, k, id) >= i64::from(amount))
    }
    fn container_free_slots(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        self.emit("freeSlots", vec![json!(kind(self, c))])?;
        let k = kind(self, c);
        free(self, k).map(|n| n as i32)
    }
    fn container_has_space_for(
        &mut self,
        _: &NodeHandle,
        c: Container,
        item: &usize,
    ) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit(
            "hasSpaceFor",
            vec![json!(kind(self, c)), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(need(self, k, id, amount)? <= free(self, k)?)
    }
    fn container_amount(&mut self, _: &NodeHandle, c: Container, id: i32) -> Result<i32> {
        self.emit("getAmount", vec![json!(kind(self, c)), json!(id)])?;
        let k = kind(self, c);
        Ok(amount_of(self, k, id) as i32)
    }
    fn container_get(&mut self, _: &NodeHandle, c: Container, slot: i32) -> Result<Option<usize>> {
        self.emit("get", vec![json!(kind(self, c)), json!(slot)])?;
        worn(self, c, slot)
    }
    fn send_chat(&mut self, entity: Actor<'_, usize>, text: &str) -> Result<bool> {
        self.emit("sendChat", vec![actor(entity), json!(text)])?;
        Ok(true)
    }
    fn animate(&mut self, entity: Actor<'_, usize>, animation: Anim) -> Result<bool> {
        self.emit("animate", vec![actor(entity), anim(animation)])?;
        Ok(true)
    }
    fn force_animation(&mut self, entity: Actor<'_, usize>, animation: Anim) -> Result<()> {
        self.emit("forceAnimation", vec![actor(entity), anim(animation)])
    }
    fn graphics(&mut self, entity: Actor<'_, usize>, graphics: Gfx) -> Result<bool> {
        self.emit("graphics", vec![actor(entity), gfx(graphics)])?;
        Ok(true)
    }
    fn visualize(
        &mut self,
        entity: Actor<'_, usize>,
        animation: Option<Anim>,
        graphics: Option<Gfx>,
    ) -> Result<bool> {
        let (a, g) = (
            animation.map_or(J::Null, anim),
            graphics.map_or(J::Null, gfx),
        );
        self.emit("visualize", vec![actor(entity), a, g])?;
        Ok(true)
    }
    fn attribute(&mut self, _: &NodeHandle, key: &str) -> Result<Option<Attr>> {
        // The Player stand-in's getAttribute(key, fail).
        self.emit("getAttribute", vec![json!(0), json!(key)])?;
        stored(self, key)
    }
    fn put_attribute(&mut self, _: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        // The Player stand-in records and stores a String as Describe.value
        // describes it, ["s", text].
        let value = attr_stored(&value);
        self.emit("setAttribute", vec![json!(0), json!(key), value.clone()])?;
        // The quest kit's overlay Player (a case with questStages) stores a
        // "/save:" key without its prefix, as GameAttributes does.
        let stored = match key.strip_prefix("/save:") {
            Some(bare) if self.source.get("questStages").is_some() => bare,
            _ => key,
        };
        self.store_attribute(stored, Some(value));
        Ok(())
    }
    fn remove_attribute_key(&mut self, _: &NodeHandle, key: &str) -> Result<()> {
        self.emit("removeAttribute", vec![json!(0), json!(key)])?;
        self.store_attribute(key, None);
        Ok(())
    }
    fn add_experience(&mut self, _: &NodeHandle, skill: i32, experience: f64) -> Result<()> {
        self.emit(
            "addExperience",
            vec![json!(0), json!(skill), json!(experience)],
        )
    }

    // ContentAPI functions: one recorded call each ("ContentAPI.<name>"),
    // answered from the same case state (the bodies themselves are
    // content-api-oracle's).
    fn api_add_item(
        &mut self,
        _: &NodeHandle,
        id: i32,
        amount: i32,
        c: ApiContainer,
    ) -> Result<bool> {
        let args = vec![json!(0), json!(id), json!(amount), json!(c.name())];
        self.emit("ContentAPI.addItem", args)?;
        let k = api_kind(self, c);
        add(self, k, id, amount)
    }
    fn api_remove_item(
        &mut self,
        _: &NodeHandle,
        item: ItemArg<'_, usize>,
        c: ApiContainer,
    ) -> Result<bool> {
        if let (ItemArg::Item(item), ApiContainer::Inventory) = (&item, c) {
            // removeItem(player, item): the dialogue-dsl adapter's, answered
            // by the case's "remove" flag.
            self.emit("removeItem", vec![json!(0), item_ref(**item)])?;
            return Ok(self.case_flag("remove"));
        }
        let (arg, id, amount) = match item {
            ItemArg::Item(item) => (
                item_ref(*item),
                d::Host::item_id(self, item)?,
                d::Host::item_amount(self, item)?,
            ),
            ItemArg::Id(id) => (json!(id), id, 1),
        };
        self.emit(
            "ContentAPI.removeItem",
            vec![json!(0), arg, json!(c.name())],
        )?;
        // The bank falls through to the secondary bank.
        let first = api_kind(self, c);
        Ok(take(self, first, id, amount)
            || (c == ApiContainer::Bank && take(self, "bankSecondary", id, amount)))
    }
    fn api_add_item_or_drop(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<()> {
        self.emit(
            "ContentAPI.addItemOrDrop",
            vec![json!(0), json!(id), json!(amount)],
        )?;
        let units = if amount == 1 || stackable(self, id)? {
            vec![amount]
        } else {
            vec![1; amount.max(0) as usize]
        };
        for n in units {
            if !add(self, "inventory", id, n)? {
                let dropped = self.kit.get("dropped").and_then(J::as_i64).unwrap_or(0);
                self.kit
                    .insert("dropped".into(), json!(dropped + i64::from(n)));
            }
        }
        Ok(())
    }
    fn api_in_inventory(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        let args = vec![json!(0), json!(id), json!(amount)];
        self.emit("ContentAPI.inInventory", args)?;
        Ok(amount_of(self, "inventory", id) >= i64::from(amount))
    }
    fn api_amount_in_inventory(&mut self, _: &NodeHandle, id: i32) -> Result<i32> {
        self.emit("ContentAPI.amountInInventory", vec![json!(0), json!(id)])?;
        Ok(amount_of(self, "inventory", id) as i32)
    }
    fn api_in_bank(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        let args = vec![json!(0), json!(id), json!(amount)];
        self.emit("ContentAPI.inBank", args)?;
        let held = amount_of(self, "bank", id) + amount_of(self, "bankSecondary", id);
        Ok(held >= i64::from(amount))
    }
    fn api_amount_in_bank(&mut self, _: &NodeHandle, id: i32, secondary: bool) -> Result<i32> {
        let args = vec![json!(0), json!(id), json!(secondary)];
        self.emit("ContentAPI.amountInBank", args)?;
        let mut held = amount_of(self, "bank", id);
        if secondary {
            held += amount_of(self, "bankSecondary", id);
        }
        Ok(held as i32)
    }
    fn api_in_equipment(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        let args = vec![json!(0), json!(id), json!(amount)];
        self.emit("ContentAPI.inEquipment", args)?;
        Ok(i64::from(worn_amount(self, id)?) >= i64::from(amount))
    }
    fn api_amount_in_equipment(&mut self, _: &NodeHandle, id: i32) -> Result<i32> {
        self.emit("ContentAPI.amountInEquipment", vec![json!(0), json!(id)])?;
        worn_amount(self, id)
    }
    /// ContentAPI `hasAnItem` (oracle/content-kit/stand-ins/core/api/
    /// ContentAPIHasAnItem.kt): the inventory, the equipment, the active
    /// bank, the inactive one when asked, each id in turn; then the case's
    /// "pohStorage" when asked.
    fn api_has_an_item(
        &mut self,
        _: &NodeHandle,
        ids: &[i32],
        inactive: bool,
        poh: bool,
    ) -> Result<Option<i32>> {
        let args = vec![json!(0), json!(ids), json!(inactive), json!(poh)];
        self.emit("ContentAPI.hasAnItem", args)?;
        let (active, other) = if self.source["useSecondaryBank"] == json!(true) {
            ("bankSecondary", "bank")
        } else {
            ("bank", "bankSecondary")
        };
        let mut space = vec!["inventory", "equipment", active];
        if inactive {
            space.push(other);
        }
        for kind in space {
            for id in ids {
                if amount_of(self, kind, *id) >= 1 {
                    return Ok(Some(*id));
                }
            }
        }
        if poh {
            let stored = self.source["pohStorage"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            for id in ids {
                if stored.iter().any(|v| v.as_i64() == Some(i64::from(*id))) {
                    return Ok(Some(*id));
                }
            }
        }
        Ok(None)
    }
    fn api_free_slots(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("ContentAPI.freeSlots", vec![json!(0)])?;
        free(self, "inventory").map(|n| n as i32)
    }
    fn api_has_space_for(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("ContentAPI.hasSpaceFor", vec![json!(0), item_ref(*item)])?;
        Ok(need(self, "inventory", id, amount)? <= free(self, "inventory")?)
    }
    fn api_send_chat(&mut self, entity: Actor<'_, usize>, message: &str, delay: i32) -> Result<()> {
        let args = vec![actor(entity), json!(message), json!(delay)];
        self.emit("ContentAPI.sendChat", args)
    }
    fn api_animate(
        &mut self,
        entity: Actor<'_, usize>,
        animation: Anim,
        forced: bool,
    ) -> Result<()> {
        let args = vec![actor(entity), anim(animation), json!(forced)];
        self.emit("ContentAPI.animate", args)
    }
    fn api_visualize(
        &mut self,
        entity: Actor<'_, usize>,
        animation: Anim,
        graphics: Gfx,
    ) -> Result<()> {
        let args = vec![actor(entity), anim(animation), gfx(graphics)];
        self.emit("ContentAPI.visualize", args)
    }
    fn api_get_attribute(
        &mut self,
        _: &NodeHandle,
        key: &str,
        default: Option<Attr>,
    ) -> Result<Option<Attr>> {
        let fail = default.as_ref().map_or(J::Null, attr_json);
        self.emit("ContentAPI.getAttribute", vec![json!(0), json!(key), fail])?;
        Ok(stored(self, key)?.or(default))
    }
    fn api_set_attribute(&mut self, _: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        let value = attr_json(&value);
        self.emit(
            "ContentAPI.setAttribute",
            vec![json!(0), json!(key), value.clone()],
        )?;
        self.store_attribute(key, Some(value));
        Ok(())
    }
    fn api_remove_attribute(&mut self, _: &NodeHandle, key: &str) -> Result<()> {
        self.emit("ContentAPI.removeAttribute", vec![json!(0), json!(key)])?;
        self.store_attribute(&key.replace("/save:", ""), None);
        Ok(())
    }
    fn get_varp(&mut self, _: &NodeHandle, index: i32) -> Result<i32> {
        self.emit("ContentAPI.getVarp", vec![json!(0), json!(index)])?;
        var(self, "varps", index)
    }
    fn set_varp(&mut self, _: &NodeHandle, index: i32, value: i32, save: bool) -> Result<()> {
        let args = vec![json!(0), json!(index), json!(value), json!(save)];
        // The quest kit's name (its ContentAPI.kt defines setVarp for Java).
        self.emit("setVarp", args)?;
        self.kit.insert(format!("varps:{index}"), json!(value));
        Ok(())
    }
    fn get_varbit(&mut self, _: &NodeHandle, id: i32) -> Result<i32> {
        self.emit("ContentAPI.getVarbit", vec![json!(0), json!(id)])?;
        var(self, "varbits", id)
    }
    fn set_varbit(&mut self, _: &NodeHandle, id: i32, value: i32, save: bool) -> Result<()> {
        let args = vec![json!(0), json!(id), json!(value), json!(save)];
        self.emit("setVarbit", args)?;
        self.kit.insert(format!("varbits:{id}"), json!(value));
        Ok(())
    }
    fn api_open_interface(&mut self, _: &NodeHandle, id: i32) -> Result<()> {
        self.emit("ContentAPI.openInterface", vec![json!(0), json!(id)])
    }
    fn api_close_interface(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("ContentAPI.closeInterface", vec![json!(0)])
    }
    fn api_send_message(&mut self, _: &NodeHandle, message: &str) -> Result<()> {
        // The dialogue-dsl adapter's sendMessage: "apiMessage", unsplit.
        self.emit("apiMessage", vec![json!(0), json!(message)])
    }
    fn api_reward_xp(&mut self, _: &NodeHandle, skill: i32, amount: f64) -> Result<()> {
        let args = vec![json!(0), json!(skill), json!(amount)];
        self.emit("ContentAPI.rewardXP", args)
    }
    fn api_get_stat_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        // The quest kit's record: "statLevel" with the skill alone.
        self.emit("statLevel", vec![json!(skill)])?;
        level(self, "levels", skill)
    }
    fn api_get_dyn_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("ContentAPI.getDynLevel", vec![json!(0), json!(skill)])?;
        level(self, "skills", skill)
    }
    fn api_open_npc_shop(&mut self, _: &NodeHandle, npc: i32) -> Result<bool> {
        self.emit("ContentAPI.openNpcShop", vec![json!(0), json!(npc)])?;
        let shops = case(self, "npcShops")?;
        Ok(shops
            .as_array()
            .is_some_and(|ids| ids.contains(&json!(npc))))
    }
}

/// A case value the answer needs: missing is an error (no default answer).
fn case(model: &Model, key: &str) -> Result<J> {
    match model.source.get(key) {
        Some(v) if !v.is_null() => Ok(v.clone()),
        _ => Err(d::Error::Binding(format!(
            "the case gives no {key:?} for this answer"
        ))),
    }
}
/// The state kind of a container, as the kit's Player stand-in hands it out:
/// the primary bank is "bank" (the case's "bankItems"); `getBank()` is the
/// secondary one when the case sets "useSecondaryBank".
fn kind(model: &Model, c: Container) -> &'static str {
    match c {
        Container::Bank if model.source["useSecondaryBank"] == json!(true) => "bankSecondary",
        Container::Bank | Container::BankPrimary => "bank",
        Container::BankSecondary => "bankSecondary",
        Container::Inventory => "inventory",
        Container::Equipment => "equipment",
    }
}
fn api_kind(model: &Model, c: ApiContainer) -> &'static str {
    match c {
        ApiContainer::Inventory => "inventory",
        ApiContainer::Bank => kind(model, Container::Bank),
        ApiContainer::Equipment => "equipment",
    }
}
/// A container's items in the kit's per-case state, from the case ("bank":
/// "bankItems").
fn items(model: &mut Model, kind: &str) -> serde_json::Map<String, J> {
    let key = format!("everyday:{kind}");
    if !model.kit.contains_key(&key) {
        let source = if kind == "bank" { "bankItems" } else { kind };
        let held = model.source[source]
            .as_object()
            .cloned()
            .unwrap_or_default();
        model.kit.insert(key.clone(), J::Object(held));
    }
    model.kit[&key].as_object().unwrap().clone()
}
fn amount_of(model: &mut Model, kind: &str, id: i32) -> i64 {
    items(model, kind)
        .get(&id.to_string())
        .and_then(J::as_i64)
        .unwrap_or(0)
}
/// Whether an item stacks, as the case lists it: "stackable" or
/// "unstackable" (neither fails).
fn stackable(model: &Model, id: i32) -> Result<bool> {
    let listed = |key: &str| {
        model.source[key]
            .as_array()
            .is_some_and(|ids| ids.contains(&json!(id)))
    };
    if listed("stackable") {
        return Ok(true);
    }
    if listed("unstackable") {
        return Ok(false);
    }
    Err(d::Error::Binding(format!(
        "the case gives no stackability for item {id}"
    )))
}
/// The slots an add of `amount` of `id` needs.
fn need(model: &mut Model, kind: &str, id: i32, amount: i32) -> Result<i64> {
    if kind.starts_with("bank") || stackable(model, id)? {
        Ok(i64::from(amount_of(model, kind, id) == 0))
    } else {
        Ok(i64::from(amount.max(0)))
    }
}
/// The original container's size: inventory 28, equipment 14, a bank 496.
fn capacity(kind: &str) -> i64 {
    match kind {
        "inventory" => 28,
        "equipment" => 14,
        _ => 496,
    }
}
/// freeSlots(): the case's "freeSlots" when given, otherwise the size less
/// the slots the items take.
fn free(model: &mut Model, kind: &str) -> Result<i64> {
    if let Some(v) = model.source.get("freeSlots").and_then(J::as_i64) {
        return Ok(v);
    }
    let held = items(model, kind);
    let mut used = 0;
    for (id, n) in &held {
        let id: i32 = id.parse().unwrap();
        used += if kind.starts_with("bank") || stackable(model, id)? {
            1
        } else {
            n.as_i64().unwrap()
        };
    }
    Ok(capacity(kind) - used)
}
/// An add: with the case's "room" (successful adds) used up, or no room for
/// the item, false with nothing stored; otherwise stored.
fn add(model: &mut Model, kind: &str, id: i32, amount: i32) -> Result<bool> {
    if model.source.get("room").is_some() {
        let room = match model.kit.get("room") {
            Some(room) => room.as_i64().unwrap(),
            None => model.source["room"].as_i64().unwrap(),
        };
        if room <= 0 {
            return Ok(false);
        }
        model.kit.insert("room".into(), json!(room - 1));
    } else if need(model, kind, id, amount)? > free(model, kind)? {
        return Ok(false);
    }
    let mut held = items(model, kind);
    let now = held.get(&id.to_string()).and_then(J::as_i64).unwrap_or(0);
    held.insert(id.to_string(), json!(now + i64::from(amount)));
    model
        .kit
        .insert(format!("everyday:{kind}"), J::Object(held));
    Ok(true)
}
/// A remove: true and taken when the container holds the amount, else false.
fn take(model: &mut Model, kind: &str, id: i32, amount: i32) -> bool {
    let mut held = items(model, kind);
    let now = held.get(&id.to_string()).and_then(J::as_i64).unwrap_or(0);
    // None of the id: the original's slot -1, false.
    if now == 0 || now < i64::from(amount) {
        return false;
    }
    if now == i64::from(amount) {
        held.remove(&id.to_string());
    } else {
        held.insert(id.to_string(), json!(now - i64::from(amount)));
    }
    model
        .kit
        .insert(format!("everyday:{kind}"), J::Object(held));
    true
}
/// The equipment's `get(slot)`: the case's "worn" slot as a new item.
fn worn(model: &mut Model, c: Container, slot: i32) -> Result<Option<usize>> {
    if c != Container::Equipment {
        return Err(d::Error::Binding(
            "the case gives get(slot) only for the equipment (\"worn\")".into(),
        ));
    }
    let worn = case(model, "worn")?;
    match worn[slot.to_string()].as_array() {
        Some(pair) => {
            let (id, amount) = (pair[0].as_i64().unwrap(), pair[1].as_i64().unwrap());
            model.new_item_amount(id as i32, amount as i32).map(Some)
        }
        None => Ok(None),
    }
}
/// amountInEquipment's answer: the "worn" item of the id's "equipSlots" slot.
fn worn_amount(model: &Model, id: i32) -> Result<i32> {
    // The original reads equipment[-1] for an item without an EQUIP_SLOT,
    // which fails: so does an id the case's "equipSlots" does not list.
    let slots = case(model, "equipSlots")?;
    let Some(slot) = slots[id.to_string()].as_i64() else {
        return Err(d::Error::Binding(format!(
            "the case gives no equipSlots.{id}"
        )));
    };
    let worn = case(model, "worn")?;
    Ok(match worn[slot.to_string()].as_array() {
        Some(pair) if pair[0].as_i64() == Some(i64::from(id)) => pair[1].as_i64().unwrap() as i32,
        _ => 0,
    })
}
/// A varp or varbit: what this case set, else the case's value.
fn var(model: &Model, kind: &str, id: i32) -> Result<i32> {
    if let Some(v) = model.kit.get(&format!("{kind}:{id}")) {
        return Ok(v.as_i64().unwrap() as i32);
    }
    let values = case(model, kind)?;
    Ok(values[id.to_string()].as_i64().unwrap_or(0) as i32)
}
fn level(model: &Model, key: &str, skill: i32) -> Result<i32> {
    case(model, key)?[skill.to_string()]
        .as_i64()
        .map(|v| v as i32)
        .ok_or_else(|| d::Error::Binding(format!("the case gives no {key}.{skill}")))
}
/// A new character's level (the Skills stand-in's answer without a case
/// value): Hitpoints (3) starts at 10, every other skill at 1.
fn fresh(skill: i32) -> i32 {
    if skill == 3 { 10 } else { 1 }
}
fn attr_json(value: &Attr) -> J {
    match value {
        Attr::Int(v) => json!(v),
        Attr::Long(v) => json!(v),
        Attr::Bool(v) => json!(v),
        Attr::Text(t) => json!(t),
    }
}
/// An attribute as the Player stand-in records and stores it: a String as
/// the harness's Describe.value describes it, `["s", text]`.
fn attr_stored(value: &Attr) -> J {
    match value {
        Attr::Text(t) => json!(["s", t]),
        other => attr_json(other),
    }
}
/// A stored attribute as content reads it (a script is `Cast`).
fn stored(model: &Model, key: &str) -> Result<Option<Attr>> {
    match model.stored_attribute(key) {
        None => Ok(None),
        Some(None) => Err(d::Error::Cast),
        Some(Some(J::Bool(v))) => Ok(Some(Attr::Bool(v))),
        Some(Some(J::Number(n))) => Ok(Some(match n.as_i64().unwrap() {
            v if i32::try_from(v).is_ok() => Attr::Int(v as i32),
            v => Attr::Long(v),
        })),
        Some(Some(J::String(t))) => Ok(Some(Attr::Text(t))),
        Some(Some(J::Array(a))) if a.len() == 2 && a[0] == json!("s") => match &a[1] {
            J::String(t) => Ok(Some(Attr::Text(t.clone()))),
            _ => Err(d::Error::Cast),
        },
        Some(Some(_)) => Err(d::Error::Cast),
    }
}
/// A recorded entity: the player's oid 0, or `["npc", index]`.
fn actor(entity: Actor<'_, usize>) -> J {
    match entity {
        Actor::Player(_) => json!(0),
        Actor::Npc(n) => json!(["npc", n]),
    }
}
fn anim(a: Anim) -> J {
    json!([a.id, a.priority.name()])
}
fn gfx(g: Gfx) -> J {
    json!([g.id, g.height, g.delay])
}

/// An item's recorded ref: the kit's Item stand-in records a content
/// constant (`constant_item`, which the dialogue-dsl Model numbers from 1 << 32)
/// as -1.
fn item_ref(item: usize) -> J {
    if item >= 1 << 32 {
        json!(-1)
    } else {
        json!(item)
    }
}

/// The ironman mode as the kit's IronmanManager stand-in holds it: the
/// case's `ironman` (absent: NONE, null: a null mode), rewritten by
/// setIronmanMode for the rest of the case.
fn ironman(model: &Model) -> Option<&str> {
    match model.source.get("ironman") {
        None => Some("NONE"),
        Some(mode) => mode.as_str(),
    }
}

fn ironman_name(mode: Mode) -> &'static str {
    match mode {
        Mode::None => "NONE",
        Mode::Standard => "STANDARD",
        Mode::Hardcore => "HARDCORE",
        Mode::Ultimate => "ULTIMATE",
    }
}

/// The kit's Player, IronmanManager, Properties, AchievementDiaryManager,
/// ModeratorZone and Graphics stand-ins.
impl content::lumbridge::lumbridge_guide_dialogue::Host for Model {
    fn guide_quest_stage(&mut self, player: &NodeHandle, quest: &str) -> Result<i32> {
        // The dialogue-dsl QuestRepository stand-in's record and answer.
        rs09_server::world::dialogue_dsl::Host::quest_stage(self, player, quest)
    }
    fn is_staff(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isStaff", vec![json!(0)])?;
        Ok(self.source["staff"] == json!(true))
    }
    fn is_ironman(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isIronman", vec![json!(0)])?;
        Ok(ironman(self) != Some("NONE"))
    }
    fn ironman_mode(&mut self, _: &NodeHandle) -> Result<Option<Mode>> {
        self.emit("ironmanMode", vec![json!(0)])?;
        Ok(ironman(self).map(|name| match name {
            "NONE" => Mode::None,
            "STANDARD" => Mode::Standard,
            "HARDCORE" => Mode::Hardcore,
            "ULTIMATE" => Mode::Ultimate,
            other => panic!("unknown ironman mode {other}"),
        }))
    }
    fn set_ironman_mode(&mut self, _: &NodeHandle, mode: Option<Mode>) -> Result<()> {
        let name = mode.map(ironman_name);
        self.emit("setIronmanMode", vec![json!(0), json!(name)])?;
        self.source["ironman"] = json!(name);
        Ok(())
    }
    fn current_combat_level(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("combatLevel", vec![json!(0)])?;
        Ok(self.source["combatLevel"].as_i64().map_or(3, |v| v as i32))
    }
    fn finish_diary_task(
        &mut self,
        _: &NodeHandle,
        diary: usize,
        level: i32,
        index: i32,
    ) -> Result<()> {
        let kind = TYPES[diary].constant;
        let args = vec![json!(0), json!(0), json!(kind), json!(level), json!(index)];
        self.emit("finishTask", args)
    }
    fn moderator_teleport(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("moderatorTeleport", vec![json!(0)])
    }
    fn send_graphics(&mut self, id: i32, l: &(i32, i32, i32)) -> Result<()> {
        self.emit("graphicsSend", vec![json!(id), json!([l.0, l.1, l.2])])
    }
}

/// The case's ground items ([id, x, y, z, uidMatches, dropper]), whose
/// dropper droppedBy changes.
fn ground(model: &mut Model) -> &mut Vec<J> {
    if !model.kit.contains_key("ground") {
        let ground = model.source["ground"].clone();
        model.kit.insert(
            "ground".into(),
            if ground.is_null() { json!([]) } else { ground },
        );
    }
    model.kit.get_mut("ground").unwrap().as_array_mut().unwrap()
}

impl content::lumbridge::tutors::Host for Model {
    fn constant_item(&mut self, id: i32, amount: i32) -> Result<usize> {
        Ok(Model::constant_item(self, id, amount))
    }
    fn contains_item(&mut self, p: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        content::Services::container_contains_item(self, p, c, item)
    }
    fn add_item(&mut self, p: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        content::Services::container_add(self, p, c, item)
    }
    fn free_slots(&mut self, p: &NodeHandle, c: Container) -> Result<i32> {
        content::Services::container_free_slots(self, p, c)
    }
    // The Woodsman tutor's, from the kit's Skills and Container stand-ins
    // (the player's oid is 0, and so is its inventory's).
    fn skill_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("skillLevel", vec![json!(0), json!(skill)])?;
        let level = &self.source["skills"][skill.to_string()];
        Ok(level.as_i64().map_or(fresh(skill), |v| v as i32))
    }
    fn mastered_skills(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("masteredSkills", vec![json!(0)])?;
        Ok(self.source["mastered"].as_i64().map_or(0, |v| v as i32))
    }
    fn inventory_contains(&mut self, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        content::Services::container_contains(self, p, Container::Inventory, id, amount)
    }
    fn inventory_remove(&mut self, p: &NodeHandle, item: &usize) -> Result<bool> {
        content::Services::container_remove(self, p, Container::Inventory, item)
    }
    fn static_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("staticLevel", vec![json!(skill)])?;
        Ok(self.source["levels"][skill.to_string()]
            .as_i64()
            .map_or(fresh(skill), |v| v as i32))
    }
    fn skillcape_purchase(&mut self, _: &NodeHandle, skill: i32) -> Result<bool> {
        self.emit("skillcapePurchase", vec![json!(0), json!(skill)])?;
        Ok(self.source["bank"]["skillcape"] == json!(true))
    }
    fn tutor_claim(&mut self, _: &NodeHandle) -> Result<i64> {
        self.emit("tutorClaim", vec![json!(0)])?;
        Ok(match self.kit.get("tutorClaim") {
            Some(v) => v.as_i64().unwrap(),
            None => self.source["tutorClaim"].as_i64().unwrap_or(0),
        })
    }
    fn set_tutor_claim(&mut self, _: &NodeHandle, value: i64) -> Result<()> {
        self.emit("setTutorClaim", vec![json!(0), json!(value)])?;
        self.kit.insert("tutorClaim".into(), json!(value));
        Ok(())
    }
    fn current_time_millis(&mut self) -> Result<i64> {
        self.emit("now", vec![])?;
        Ok(self.source["now"].as_i64().unwrap_or(1_700_000_000_000))
    }
    fn transform(&mut self, l: &(i32, i32, i32), dx: i32, dy: i32, dz: i32) -> (i32, i32, i32) {
        (l.0 + dx, l.1 + dy, l.2 + dz)
    }
    type GroundItem = usize;
    fn ground_item(
        &mut self,
        id: i32,
        l: &(i32, i32, i32),
        player: Option<&NodeHandle>,
    ) -> Result<Option<usize>> {
        let who = player.map_or(J::Null, |_| json!(0));
        self.emit(
            "groundItem",
            vec![json!(id), json!(l.0), json!(l.1), json!(l.2), who],
        )?;
        let at = |g: &J| [0, 1, 2, 3].map(|i| g[i].as_i64().unwrap() as i32) == [id, l.0, l.1, l.2];
        Ok(ground(self).iter().position(at))
    }
    fn dropped_by(&mut self, item: &usize, _: &NodeHandle) -> Result<bool> {
        self.emit("droppedBy", vec![json!(item), json!(0)])?;
        let g = &mut ground(self)[*item];
        if g[4] == json!(true) {
            g[5] = json!("self");
            return Ok(true);
        }
        Ok(false)
    }
    fn put_npc_option_handler(&mut self, npc: i32, key: &str, class: &'static str) -> Result<()> {
        // Describe.value(handler): the class's simple name.
        let simple = class.rsplit('.').next().unwrap_or(class);
        self.emit("npcDef", vec![json!(npc)])?;
        self.emit("npcHandlerPut", vec![json!(npc), json!(key), json!(simple)])?;
        self.kit
            .insert(format!("npcHandler:{npc}:{key}"), json!(class));
        Ok(())
    }
    fn dropper_is(&mut self, item: &usize, _: &NodeHandle) -> Result<Option<bool>> {
        self.emit("dropper", vec![json!(item)])?;
        Ok(ground(self)[*item][5].as_str().map(|who| who == "self"))
    }
}

impl content::lumbridge::harlan_dialogue::Host for Model {}

impl content::lumbridge::ranged_tutor_dialogue::Host for Model {}

impl content::lumbridge::magic_tutor_dialogue::Host for Model {}

/// The quest kit's stand-ins (oracle/quest-kit/stand-ins): the overlay
/// Player's original QuestRepository, registered from the case's
/// `questClasses` and `questDefinitions` and loaded with its `questStages`,
/// and the recorded calls the quest framework reaches (setVarp, setVarbit,
/// jingle without its id, openComponent, addExperience, removeAttribute,
/// statLevel, log). The native framework runs over `QuestModel`; the
/// repository is kept in the case's kit state between calls.
mod quest_kit {
    use super::{J, Model, json};
    use rs09_server::{
        player::persisted::{IntHashMap, quests::Repository},
        world::{
            content::{
                self,
                ardougne::plague_city::PlagueCity,
                lumbridge::{cooks_assistant::CooksAssistant, rune_mysteries::RuneMysteries},
                misthalin::priest_in_peril::PriestInPeril,
                taverley::{druidic_ritual::DruidicRitual, wolf_whistle::WolfWhistle},
                varrock::dragon_slayer::DragonSlayer,
            },
            dialogue::{self as d, Error as DError, NodeHandle, Text},
            dialogue_dsl::{self as dsl, CloseEvent},
            quests::{
                self, Definition, Error, Level, Player, Quest, Registry, Result, RewardClose, quest,
            },
        },
    };
    use std::sync::Arc;

    const COOKS_ASSISTANT: &str =
        "content.region.misthalin.lumbridge.quest.cooksassistant.CooksAssistant";
    const RUNE_MYSTERIES: &str = rs09_server::world::content::lumbridge::rune_mysteries::CLASS;
    const WOLF_WHISTLE: &str = rs09_server::world::content::taverley::wolf_whistle::CLASS;
    const DRUIDIC_RITUAL: &str = rs09_server::world::content::taverley::druidic_ritual::CLASS;
    const DEATH_PLATEAU: &str = rs09_server::world::content::burthorpe::death_plateau::CLASS;
    const DRAGON_SLAYER: &str = rs09_server::world::content::varrock::dragon_slayer::CLASS;
    const PRIEST_IN_PERIL: &str = rs09_server::world::content::misthalin::priest_in_peril::CLASS;
    const PLAGUE_CITY: &str = rs09_server::world::content::ardougne::plague_city::CLASS;
    const DESERT_TREASURE: &str = rs09_server::world::content::desert::desert_treasure::CLASS;
    const LOST_TRIBE: &str = rs09_server::world::content::dorgeshuun::lost_tribe::CLASS;
    const HORROR_FROM_THE_DEEP: &str =
        rs09_server::world::content::lighthouse::horror_from_the_deep::CLASS;
    const SHEEP_SHEARER: &str = rs09_server::world::content::lumbridge::sheep_shearer::CLASS;
    const WITCHS_POTION: &str = rs09_server::world::content::rimmington::witchs_potion::CLASS;
    const TREE_GNOME_VILLAGE: &str =
        rs09_server::world::content::kandarin::tree_gnome_village::CLASS;
    const CLOCK_TOWER: &str = rs09_server::world::content::ardougne::clock_tower::CLASS;
    const MONKS_FRIEND: &str = rs09_server::world::content::ardougne::monks_friend::CLASS;
    const WATERFALL_QUEST: &str = rs09_server::world::content::kandarin::waterfall_quest::CLASS;
    const DORICS_QUEST: &str = rs09_server::world::content::falador::dorics_quest::CLASS;
    const VAMPIRE_SLAYER: &str = rs09_server::world::content::draynor::vampire_slayer::CLASS;
    const THE_DIG_SITE: &str = rs09_server::world::content::digsite::the_dig_site::CLASS;

    /// `Player.Registered`: a quest known by its constructor values, every
    /// member the base's.
    struct Registered(Definition);
    impl Quest for Registered {
        fn class(&self) -> &str {
            "core.game.node.entity.player.Player$Registered"
        }
        fn definition(&self) -> &Definition {
            &self.0
        }
        fn finish(self: Arc<Self>, h: &mut dyn quests::Host, player: Player) -> Result<()> {
            quest::finish(h, self, player)
        }
    }

    fn int(v: &J) -> i32 {
        v.as_i64().expect("an int") as i32
    }

    fn lift(e: DError) -> Error {
        match e {
            DError::Null => Error::Null,
            DError::Cast => Error::Cast,
            other => Error::Binding(format!("{other:?}")),
        }
    }

    /// `Rec.units`: the text itself, or its UTF-16 units when it holds a
    /// surrogate.
    fn units(text: &str) -> J {
        if text.chars().all(|c| (c as u32) < 0x10000) {
            return json!(text);
        }
        json!(text.encode_utf16().collect::<Vec<u16>>())
    }

    /// The quest framework's host over the recording host.
    pub struct QuestModel<'a> {
        m: &'a mut Model,
        registry: Arc<Registry>,
        repository: Repository,
        /// The case's first use: the overlay registers the quest classes
        /// (their `newInstance`) only then.
        fresh: bool,
    }

    impl<'a> QuestModel<'a> {
        /// The repository of the case: made at its first use (the overlay
        /// Player's `getQuestRepository`), kept in the kit state after.
        pub fn load(m: &'a mut Model) -> Result<Self> {
            let mut this = Self {
                m,
                registry: Arc::new(Registry::default()),
                repository: Repository {
                    stages: IntHashMap::default(),
                    points: 0,
                },
                fresh: false,
            };
            this.fresh = !this.m.kit.contains_key("questRepository");
            let mut registry = Registry::default();
            let classes = this.m.source["questClasses"].as_array().cloned();
            for name in classes.unwrap_or_default() {
                let quest: Arc<dyn Quest> = match name.as_str() {
                    Some(COOKS_ASSISTANT) => Arc::new(CooksAssistant::default()),
                    Some(RUNE_MYSTERIES) => Arc::new(RuneMysteries::default()),
                    Some(WOLF_WHISTLE) => Arc::new(WolfWhistle::default()),
                    Some(DRUIDIC_RITUAL) => Arc::new(DruidicRitual::default()),
                    Some(DEATH_PLATEAU) => Arc::new(
                        rs09_server::world::content::burthorpe::death_plateau::DeathPlateau::default(),
                    ),
                    Some(DRAGON_SLAYER) => Arc::new(DragonSlayer::default()),
                    Some(PRIEST_IN_PERIL) => Arc::new(PriestInPeril::default()),
                    Some(PLAGUE_CITY) => Arc::new(PlagueCity::default()),
                    Some(DESERT_TREASURE) => Arc::new(
                        rs09_server::world::content::desert::desert_treasure::DesertTreasure::default(),
                    ),
                    Some(LOST_TRIBE) => Arc::new(
                        rs09_server::world::content::dorgeshuun::lost_tribe::LostTribe::default(),
                    ),
                    Some(HORROR_FROM_THE_DEEP) => Arc::new(
                        rs09_server::world::content::lighthouse::horror_from_the_deep::HorrorFromTheDeep::default(),
                    ),
                    Some(SHEEP_SHEARER) => Arc::new(
                        rs09_server::world::content::lumbridge::sheep_shearer::SheepShearer::default(),
                    ),
                    Some(WATERFALL_QUEST) => Arc::new(rs09_server::world::content::kandarin::waterfall_quest::WaterfallQuest::default()),
                    Some(MONKS_FRIEND) => Arc::new(rs09_server::world::content::ardougne::monks_friend::MonksFriend::default()),
                    Some(CLOCK_TOWER) => Arc::new(rs09_server::world::content::ardougne::clock_tower::ClockTower::default()),
                    Some(TREE_GNOME_VILLAGE) => Arc::new(rs09_server::world::content::kandarin::tree_gnome_village::TreeGnomeVillage::default()),
                    Some(WITCHS_POTION) => Arc::new(
                        rs09_server::world::content::rimmington::witchs_potion::WitchsPotion::default(),
                    ),
                    Some(DORICS_QUEST) => Arc::new(
                        rs09_server::world::content::falador::dorics_quest::DoricsQuest::default(),
                    ),
                    Some(VAMPIRE_SLAYER) => Arc::new(
                        rs09_server::world::content::draynor::vampire_slayer::VampireSlayer::default(),
                    ),
                    Some(THE_DIG_SITE) => Arc::new(
                        rs09_server::world::content::digsite::the_dig_site::TheDigSite::default(),
                    ),
                    Some(rs09_server::world::content::portsarim::pirates_treasure::CLASS) => {
                        Arc::new(rs09_server::world::content::portsarim::pirates_treasure::PiratesTreasure::default())
                    }
                    Some(rs09_server::world::content::lumbridge::restless_ghost::CLASS) => {
                        Arc::new(rs09_server::world::content::lumbridge::restless_ghost::RestlessGhost::default())
                    }
                    Some(rs09_server::world::content::draynor::ernest_the_chicken::CLASS) => {
                        Arc::new(rs09_server::world::content::draynor::ernest_the_chicken::ErnestTheChicken::default())
                    }
                    Some(rs09_server::world::content::falador::black_knights_fortress::CLASS) => {
                        Arc::new(rs09_server::world::content::falador::black_knights_fortress::BlackKnightsFortress::default())
                    }
                    Some(rs09_server::world::content::falador::the_knights_sword::CLASS) => {
                        Arc::new(rs09_server::world::content::falador::the_knights_sword::TheKnightsSword::default())
                    }
                    Some(rs09_server::world::content::varrock::romeo_juliet::CLASS) => {
                        Arc::new(rs09_server::world::content::varrock::romeo_juliet::RomeoJuliet::default())
                    }
                    Some(rs09_server::world::content::varrock::shield_of_arrav::CLASS) => {
                        Arc::new(rs09_server::world::content::varrock::shield_of_arrav::ShieldofArrav::default())
                    }
                    Some(rs09_server::world::content::burthorpe::heroes_quest::CLASS) => {
                        Arc::new(rs09_server::world::content::burthorpe::heroes_quest::HeroesQuest::default())
                    }
                    Some(rs09_server::world::content::burthorpe::troll_stronghold::CLASS) => {
                        Arc::new(rs09_server::world::content::burthorpe::troll_stronghold::TrollStronghold::default())
                    }
                    Some(rs09_server::world::content::varrock::family_crest::CLASS) => {
                        Arc::new(rs09_server::world::content::varrock::family_crest::FamilyCrest::default())
                    }
                    Some(rs09_server::world::content::wiztower::imp_catcher::CLASS) => {
                        Arc::new(rs09_server::world::content::wiztower::imp_catcher::ImpCatcher::default())
                    }
                    Some(rs09_server::world::content::varrock::demon_slayer::CLASS) => {
                        Arc::new(rs09_server::world::content::varrock::demon_slayer::DemonSlayer::default())
                    }
                    Some(rs09_server::world::content::morytania::nature_spirit::CLASS) => {
                        Arc::new(rs09_server::world::content::morytania::nature_spirit::NatureSpiritQuest::default())
                    }
                    Some(rs09_server::world::content::morytania::creature_of_fenkenstrain::CLASS) => {
                        Arc::new(rs09_server::world::content::morytania::creature_of_fenkenstrain::CreatureOfFenkenstrain::default())
                    }
                    Some(rs09_server::world::content::morytania::haunted_mine::CLASS) => {
                        Arc::new(rs09_server::world::content::morytania::haunted_mine::HauntedMine::default())
                    }
                    Some(rs09_server::world::content::taverley::witchs_house::CLASS) => {
                        Arc::new(rs09_server::world::content::taverley::witchs_house::WitchsHouse::default())
                    }
                    Some(rs09_server::world::content::kandarin::scorpion_catcher::CLASS) => {
                        Arc::new(rs09_server::world::content::kandarin::scorpion_catcher::ScorpionCatcher::default())
                    }
                    Some(rs09_server::world::content::karamja::jungle_potion::CLASS) => {
                        Arc::new(rs09_server::world::content::karamja::jungle_potion::JunglePotion::default())
                    }
                    Some(rs09_server::world::content::lumbridge::tears_of_guthix::CLASS) => {
                        Arc::new(rs09_server::world::content::lumbridge::tears_of_guthix::TearsOfGuthix::default())
                    }
                    other => panic!("the quest kit ports no quest class {other:?}"),
                };
                // A class whose registration failed at the case's first use
                // stays unregistered (the overlay registers once a case).
                let failed = this.m.kit.get("questUnregistered").cloned();
                if failed
                    .iter()
                    .flat_map(|f| f.as_array())
                    .flatten()
                    .any(|f| *f == name)
                {
                    continue;
                }
                let before = registry.len();
                quests::scan_register(&mut this, &mut registry, quest)?;
                if this.fresh && registry.len() == before {
                    let mut failed = failed.unwrap_or_else(|| json!([]));
                    failed.as_array_mut().expect("a list").push(name.clone());
                    this.m.kit.insert("questUnregistered".into(), failed);
                }
            }
            let definitions = this.m.source["questDefinitions"].as_array().cloned();
            for d in definitions.unwrap_or_default() {
                let l = d.as_array().expect("a definition");
                let constant = l[0].as_str().expect("a Quests constant");
                registry.register(Arc::new(Registered(Definition {
                    quest: quests::quest_ordinal(constant).expect("a Quests constant"),
                    index: int(&l[1]),
                    button: int(&l[2]),
                    points: int(&l[3]),
                    configs: l[4..].iter().map(int).collect(),
                })));
            }
            this.registry = Arc::new(registry);
            this.repository = match this.m.kit.get("questRepository") {
                Some(saved) => {
                    let mut r = Repository {
                        stages: IntHashMap::default(),
                        points: 0,
                    };
                    for e in saved["stages"].as_array().expect("stages") {
                        r.stages.put(int(&e[0]), int(&e[1]));
                    }
                    r.points = int(&saved["points"]);
                    r
                }
                None => {
                    let mut r = Repository::new(this.registry.persisted());
                    if let Some(stages) = this.m.source["questStages"].as_object() {
                        for (index, stage) in stages {
                            r.stages.put(index.parse().expect("an index"), int(stage));
                        }
                    }
                    // The case's quest points (`incrementPoints`).
                    if let Some(points) = this.m.source.get("questPoints") {
                        r.points += int(points);
                    }
                    r
                }
            };
            Ok(this)
        }
        /// Keeps the repository for the case's next call.
        pub fn save(self) {
            let r = &self.repository;
            let stages: Vec<J> = r
                .stages
                .keys()
                .into_iter()
                .map(|k| json!([k, r.stages.get(k).copied()]))
                .collect();
            let saved = json!({"stages": stages, "points": r.points});
            self.m.kit.insert("questRepository".into(), saved);
        }
        fn emit(&mut self, name: &str, args: Vec<J>) -> Result<()> {
            self.m.emit(name, args).map_err(lift)
        }
        fn node(&self) -> NodeHandle {
            self.m.node.clone()
        }
        fn text(text: &str) -> Text {
            text.encode_utf16().collect()
        }
    }

    impl quests::Host for QuestModel<'_> {
        fn registry(&self) -> Arc<Registry> {
            self.registry.clone()
        }
        fn repository(&mut self, _: Player) -> Result<&mut Repository> {
            Ok(&mut self.repository)
        }
        fn name(&mut self, _: Player) -> Result<String> {
            Ok("Player0".into())
        }
        fn username(&mut self, _: Player) -> Result<String> {
            self.emit("username", vec![json!(0)])?;
            Ok("Player0".into())
        }
        fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
            let level = match level {
                Level::Warn => "WARN",
                Level::Err => "ERR",
            };
            // the kit's log records the origin class's simpleName
            let simple = origin.rsplit('.').next().unwrap_or(origin);
            self.emit("log", vec![json!(simple), json!(level), units(message)])
        }
        /// The overlay's catch around a quest's registration:
        /// `String.valueOf(e)`, the recording failure's class name.
        fn print_stack_trace(&mut self, error: &Error) -> Result<()> {
            let text = match error {
                Error::Binding(e) if e.contains("recording failure") => "oracle.Rec$Failure".into(),
                other => format!("{other:?}"),
            };
            self.emit("printStackTrace", vec![json!(text)])
        }
        fn not_ported(&mut self, class: &str, member: &str) -> Result<()> {
            panic!("the quest kit registers no NotPorted quest ({class}.{member})")
        }
        fn varp(&mut self, _: Player, id: i32, value: i32, save: bool) -> Result<()> {
            let args = vec![json!(0), json!(id), json!(value), json!(save)];
            self.emit("setVarp", args)
        }
        fn varbit(&mut self, _: Player, id: i32, value: i32, save: bool) -> Result<()> {
            let args = vec![json!(0), json!(id), json!(value), json!(save)];
            self.emit("setVarbit", args)
        }
        fn send_string(&mut self, _: Player, text: &str, interface: i32, child: i32) -> Result<()> {
            let node = self.node();
            let dispatch = d::Host::dispatch(self.m, &node).map_err(lift)?;
            let text = Some(Self::text(text));
            d::Host::send_string(self.m, dispatch, text, interface, child).map_err(lift)
        }
        fn packet_message(&mut self, _: Player, text: &str) -> Result<()> {
            let node = self.node();
            let dispatch = d::Host::dispatch(self.m, &node).map_err(lift)?;
            dsl::Host::dispatch_message(self.m, dispatch, Self::text(text)).map_err(lift)
        }
        fn player_message(&mut self, _: Player, text: &str) -> Result<()> {
            self.emit("message", vec![json!(0), units(text)])
        }
        fn api_message(&mut self, _: Player, text: &str) -> Result<()> {
            self.emit("apiMessage", vec![json!(0), units(text)])
        }
        fn run_script(&mut self, _: Player, id: i32, _: &str, _: &[i32]) -> Result<()> {
            Err(Error::Binding(format!(
                "sendRunScript {id}: not in the quest kit"
            )))
        }
        fn open_component(&mut self, _: Player, id: i32, close: Option<RewardClose>) -> Result<()> {
            // player.getInterfaceManager().open(new Component(id).setCloseEvent(...)).
            let node = self.node();
            d::Host::manager(self.m, &node).map_err(lift)?;
            let component = self.m.new_component(id);
            let has = close.is_some();
            if has {
                dsl::Host::set_close_event(self.m, &component, CloseEvent::Unclosable)
                    .map_err(lift)?;
            }
            let args = vec![json!(0), json!(id), json!(component), json!(has)];
            self.emit("openComponent", args)
        }
        fn open_interface(&mut self, _: Player, id: i32) -> Result<()> {
            Err(Error::Binding(format!(
                "openInterface {id}: not in the quest kit"
            )))
        }
        fn close_interface(&mut self, _: Player) -> Result<()> {
            Err(Error::Binding(
                "closeInterface: not in the quest kit".into(),
            ))
        }
        fn interface_text(&mut self, _: Player, _: &str, interface: i32, child: i32) -> Result<()> {
            Err(Error::Binding(format!(
                "setInterfaceText {interface}:{child}: not in the quest kit"
            )))
        }
        fn jingle(&mut self, _: Player, _: i32) -> Result<()> {
            // Recorded without its id: the oracle draws it unseeded.
            self.emit("jingle", vec![json!(0)])
        }
        /// `new Random().nextInt(bound)`: the oracle's generator is
        /// unseeded and the jingle it picks unrecorded, so the case states
        /// the draws (`questRandom`, in order); a draw the case does not
        /// give is a malformed case.
        fn random(&mut self, bound: i32) -> Result<i32> {
            let k = self.m.kit.get("questRandomUsed").map_or(0, int) as usize;
            let draw = self.m.source["questRandom"]
                .get(k)
                .map(int)
                .unwrap_or_else(|| panic!("the case gives no questRandom[{k}] (bound {bound})"));
            assert!(
                (0..bound).contains(&draw),
                "questRandom[{k}] = {draw} outside 0..{bound}"
            );
            self.m.kit.insert("questRandomUsed".into(), json!(k + 1));
            Ok(draw)
        }
        /// `getStatLevel`: the case's `levels`; a level the case does not
        /// give is a malformed case (the overlay throws).
        fn stat_level(&mut self, _: Player, skill: i32) -> Result<i32> {
            self.emit("statLevel", vec![json!(skill)])?;
            let levels = &self.m.source["levels"];
            Ok(levels
                .get(skill.to_string())
                .map(int)
                .unwrap_or_else(|| panic!("the case gives no levels[{skill}]")))
        }
        fn player_by_name(&mut self, name: &str) -> Result<Option<Player>> {
            Err(Error::Binding(format!(
                "getPlayerByName {name}: not in the quest kit"
            )))
        }
        fn attribute_bool(&mut self, _: Player, key: &str, default: bool) -> Result<bool> {
            let node = self.node();
            dsl::Host::attribute_bool(self.m, &node, key, default).map_err(lift)
        }
        fn attribute_int(&mut self, _: Player, key: &str, default: i32) -> Result<i32> {
            let node = self.node();
            match content::Services::attribute(self.m, &node, key).map_err(lift)? {
                None => Ok(default),
                Some(super::Attr::Int(n)) => Ok(n),
                Some(_) => Err(Error::Cast),
            }
        }
        /// The kit's ContentAPI `getAttribute` (recorded "ContentAPI.getAttribute").
        fn api_attribute_int(&mut self, _: Player, key: &str, default: i32) -> Result<i32> {
            let node = self.node();
            let fallback = Some(super::Attr::Int(default));
            match content::Services::api_get_attribute(self.m, &node, key, fallback)
                .map_err(lift)?
            {
                None => Ok(default),
                Some(super::Attr::Int(n)) => Ok(n),
                Some(_) => Err(Error::Cast),
            }
        }
        /// Tears of Guthix's `System.currentTimeMillis()` (its package's clock
        /// stand-in, recorded "now").
        fn current_time_millis(&mut self) -> Result<i64> {
            content::lumbridge::juna_dialogue::Host::tog_current_time_millis(self.m).map_err(lift)
        }
        fn total_xp(&mut self, _: Player) -> Result<i32> {
            let node = self.node();
            content::lumbridge::juna_dialogue::Host::tog_total_xp(self.m, &node).map_err(lift)
        }
        fn api_attribute_long(&mut self, _: Player, key: &str, default: i64) -> Result<i64> {
            let node = self.node();
            let fallback = Some(super::Attr::Long(default));
            match content::Services::api_get_attribute(self.m, &node, key, fallback)
                .map_err(lift)?
            {
                None => Ok(default),
                Some(super::Attr::Long(n)) => Ok(n),
                Some(_) => Err(Error::Cast),
            }
        }
        fn attribute_string(&mut self, _: Player, key: &str, default: &str) -> Result<String> {
            let node = self.node();
            match content::Services::attribute(self.m, &node, key).map_err(lift)? {
                None => Ok(default.to_string()),
                Some(super::Attr::Text(t)) => Ok(t),
                Some(_) => Err(Error::Cast),
            }
        }
        fn remove_attribute(&mut self, _: Player, key: &str) -> Result<()> {
            self.emit("removeAttribute", vec![json!(0), json!(key)])?;
            self.m.remove_attr(key);
            Ok(())
        }
        /// `player.setAttribute(key, value)` of a Boolean: the overlay Player's (recorded "setAttribute").
        fn set_attribute_bool(&mut self, _: Player, key: &str, value: bool) -> Result<()> {
            let node = self.node();
            dsl::Host::set_value(self.m, &node, key, dsl::Value::Bool(value)).map_err(lift)
        }
        /// ContentAPI `setAttribute(entity, key, value)` of an Int: the overlay Player's (recorded "setAttribute").
        /// The kit's ContentAPI `setAttribute` (one call, "ContentAPI.setAttribute").
        fn api_set_attribute_int(&mut self, _: Player, key: &str, value: i32) -> Result<()> {
            let node = self.node();
            let value = super::Attr::Int(value);
            content::Services::api_set_attribute(self.m, &node, key, value).map_err(lift)
        }
        /// `getAttributes().containsKey(key)`: the kit's stored attribute (not recorded).
        fn attribute_present(&mut self, _: Player, key: &str) -> Result<bool> {
            let node = self.node();
            Ok(content::Services::attribute(self.m, &node, key)
                .map_err(lift)?
                .is_some())
        }
        fn inventory_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            use rs09_server::world::content::lumbridge::tutors::Host as _;
            let node = self.node();
            self.m.inventory_contains(&node, id, amount).map_err(lift)
        }
        fn item_zoom(
            &mut self,
            _: Player,
            item: i32,
            zoom: i32,
            interface: i32,
            child: i32,
        ) -> Result<()> {
            let node = self.node();
            let dispatch = d::Host::dispatch(self.m, &node).map_err(lift)?;
            dsl::Host::send_item_zoom_on_interface(self.m, dispatch, item, zoom, interface, child)
                .map_err(lift)
        }
        fn add_experience(&mut self, _: Player, skill: i32, experience: f64) -> Result<()> {
            let args = vec![json!(0), json!(skill), json!(experience)];
            self.emit("addExperience", args)
        }
        fn api_in_inventory(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            content::Services::api_in_inventory(self.m, &node, id, amount).map_err(lift)
        }
        fn get_varp(&mut self, _: Player, id: i32) -> Result<i32> {
            let node = self.node();
            content::Services::get_varp(self.m, &node, id).map_err(lift)
        }
        fn skill_level(&mut self, _: Player, skill: i32) -> Result<i32> {
            use rs09_server::world::content::lumbridge::tutors::Host as _;
            let node = self.node();
            self.m.skill_level(&node, skill).map_err(lift)
        }
        fn static_level(&mut self, _: Player, skill: i32) -> Result<i32> {
            use rs09_server::world::content::lumbridge::tutors::Host as _;
            let node = self.node();
            self.m.static_level(&node, skill).map_err(lift)
        }
        /// `player.skills.staticLevels`: only ScorpionCatcher's journal reads it, which no kit dialogue draws.
        fn combat_level(&mut self, _: Player) -> Result<i32> {
            Err(Error::Binding(
                "getCombatLevel is not modelled by the kit".into(),
            ))
        }
        fn npc_new(&mut self, _: &str, _: i32, _: [i32; 3]) -> Result<i32> {
            Err(Error::Binding(
                "a quest's NPCs are not modelled by the kit".into(),
            ))
        }
        fn npc_set_walks(&mut self, _: i32, _: bool) -> Result<()> {
            Err(Error::Binding(
                "a quest's NPCs are not modelled by the kit".into(),
            ))
        }
        fn npc_set_respawn(&mut self, _: i32, _: bool) -> Result<()> {
            Err(Error::Binding(
                "a quest's NPCs are not modelled by the kit".into(),
            ))
        }
        fn npc_init(&mut self, _: i32) -> Result<()> {
            Err(Error::Binding(
                "a quest's NPCs are not modelled by the kit".into(),
            ))
        }
        fn npc_set_direction(&mut self, _: i32, _: &str) -> Result<()> {
            Err(Error::Binding(
                "a quest's NPCs are not modelled by the kit".into(),
            ))
        }
        fn static_levels(&mut self, _: Player) -> Result<Vec<i32>> {
            Err(Error::Binding(
                "staticLevels is not modelled by the kit".into(),
            ))
        }
        /// The overlay Container's `add(item, player)` of a new Item: the
        /// recorded add, then `GroundItemManager.create(item, player)` when
        /// it fails.
        fn inventory_add(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            // `new Item(id, amount)` (recorded), then the add.
            let item = dsl::Host::new_item_amount(self.m, id, amount).map_err(lift)?;
            let node = self.node();
            let inventory = super::Container::Inventory;
            if content::Services::container_add(self.m, &node, inventory, &item).map_err(lift)? {
                return Ok(true);
            }
            let args = vec![json!(id), json!(amount), json!(0)];
            self.emit("groundCreatePlayer", args)?;
            Ok(false)
        }
        fn item_zoom_amount(
            &mut self,
            _: Player,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
            _: i32,
        ) -> Result<()> {
            Err(Error::Binding(
                "the quest overlay has no five-argument sendItemZoomOnInterface".into(),
            ))
        }
        /// The kit's ContentAPI `addItemOrDrop` (one call,
        /// "ContentAPI.addItemOrDrop").
        fn api_add_item_or_drop(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
            let node = self.node();
            content::Services::api_add_item_or_drop(self.m, &node, id, amount).map_err(lift)
        }
        /// The kit's ContentAPI `removeAttribute` (one call,
        /// "ContentAPI.removeAttribute", the key as given).
        fn api_remove_attribute(&mut self, _: Player, key: &str) -> Result<()> {
            let node = self.node();
            content::Services::api_remove_attribute(self.m, &node, key).map_err(lift)
        }
        /// The overlay Container's `add(item)` of a new Item.
        /// The kit's ContentAPI `addItem` (one call, "ContentAPI.addItem", the inventory).
        fn api_add_item(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            let inventory = super::ApiContainer::Inventory;
            content::Services::api_add_item(self.m, &node, id, amount, inventory).map_err(lift)
        }
        fn inventory_add_item(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let item = dsl::Host::new_item_amount(self.m, id, amount).map_err(lift)?;
            let node = self.node();
            let inventory = super::Container::Inventory;
            content::Services::container_add(self.m, &node, inventory, &item).map_err(lift)
        }
        /// `add` of a static Item constant: the kit's Item records no
        /// constant built by a class initialiser.
        fn inventory_add_constant(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let item = content::lumbridge::tutors::Host::constant_item(self.m, id, amount)
                .map_err(lift)?;
            let node = self.node();
            let inventory = super::Container::Inventory;
            content::Services::container_add(self.m, &node, inventory, &item).map_err(lift)
        }
        /// The overlay's `GroundItemManager.create(item, player)`.
        fn ground_create(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
            self.emit(
                "groundCreatePlayer",
                vec![json!(id), json!(amount), json!(0)],
            )
        }
        fn open_info_bars(&mut self, _: Player) -> Result<()> {
            let node = self.node();
            d::Host::manager(self.m, &node).map_err(lift)?;
            self.emit("openInfoBars", vec![json!(0)])
        }
        /// The kit's ContentAPI `rewardXP` (recorded "ContentAPI.rewardXP").
        fn reward_xp(&mut self, _: Player, skill: i32, amount: f64) -> Result<()> {
            let node = self.node();
            content::Services::api_reward_xp(self.m, &node, skill, amount).map_err(lift)
        }
        fn close_chatbox(&mut self, _: Player) -> Result<()> {
            let node = self.node();
            let m = d::Host::manager(self.m, &node).map_err(lift)?;
            d::Host::close_chatbox(self.m, m).map_err(lift)
        }
        /// The overlay's GameAttributes (`player.getGameAttributes()`):
        /// `getAttribute(key, fail)` recorded "gameAttribute".
        fn game_attribute_int(&mut self, _: Player, key: &str, default: i32) -> Result<i32> {
            self.emit("gameAttribute", vec![json!(0), json!(key)])?;
            match self.m.stored_attribute(key) {
                None => Ok(default),
                Some(Some(J::Number(n))) => Ok(n.as_i64().unwrap() as i32),
                Some(_) => Err(rs09_server::world::quests::Error::Cast),
            }
        }
        /// `player.unlock()`, recorded "unlock" (the quest kit's Player).
        fn unlock(&mut self, _: Player) -> Result<()> {
            self.emit("unlock", vec![json!(0)])
        }
        /// The overlay's GameAttributes `removeAttribute(key)`, recorded
        /// "gameRemoveAttribute".
        fn game_remove_attribute(&mut self, _: Player, key: &str) -> Result<()> {
            self.emit("gameRemoveAttribute", vec![json!(0), json!(key)])?;
            self.m.remove_attr(key);
            Ok(())
        }
        /// `GroundItemManager.create(new Item(id, amount),
        /// player.getLocation(), player)`: "newItem", "location", then
        /// "groundCreate".
        fn ground_create_here(
            &mut self,
            _: Player,
            id: i32,
            amount: i32,
            constant: bool,
        ) -> Result<()> {
            if !constant {
                dsl::Host::new_item_amount(self.m, id, amount).map_err(lift)?;
            }
            let node = self.node();
            let at = dsl::Host::location(self.m, &node).map_err(lift)?;
            let l = at.ok_or(rs09_server::world::quests::Error::Null)?;
            let args = vec![json!(id), json!(amount), json!([l.0, l.1, l.2]), json!(0)];
            self.emit("groundCreate", args)
        }
        /// The overlay's `queueScript`: recorded, never run (the corpora do
        /// not reach a queued script's body; the quests corpus does).
        fn queue_script(
            &mut self,
            _: Player,
            delay: i32,
            strength: rs09_server::scripts::Strength,
            persist: bool,
            _: rs09_server::world::quests::Queued,
        ) -> Result<()> {
            let name = format!("{strength:?}").to_uppercase();
            self.emit(
                "queueScript",
                vec![json!(0), json!(delay), json!(name), json!(persist)],
            )
        }
        /// The kit Player's `getBank().contains(id, amount)` (DragonSlayer's
        /// journal, LostCity's through `hasItem`).
        fn bank_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            let bank = super::Container::Bank;
            content::Services::container_contains(self.m, &node, bank, id, amount).map_err(lift)
        }
        /// The overlay Player's `getLocation()` (recorded "location").
        fn location(&mut self, _: Player) -> Result<[i32; 3]> {
            let node = self.node();
            let at = dsl::Host::location(self.m, &node).map_err(lift)?;
            let l = at.ok_or(rs09_server::world::quests::Error::Null)?;
            Ok([l.0, l.1, l.2])
        }
        /// The kit's ContentAPI `inBank` (recorded "ContentAPI.inBank").
        fn api_in_bank(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            content::Services::api_in_bank(self.m, &node, id, amount).map_err(lift)
        }
        /// The kit's ContentAPI `inEquipment` (recorded "ContentAPI.inEquipment").
        fn api_in_equipment(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            content::Services::api_in_equipment(self.m, &node, id, amount).map_err(lift)
        }
        /// The kit Player's `getEquipment().contains(id, amount)`.
        fn equipment_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
            let node = self.node();
            let equipment = super::Container::Equipment;
            content::Services::container_contains(self.m, &node, equipment, id, amount)
                .map_err(lift)
        }
        /// The kit's QuestData: recorded "dsAttribute", answered from the
        /// case's `dsAttributes`.
        fn dragon_slayer_attribute(&mut self, _: Player, name: &str) -> Result<bool> {
            self.emit("dsAttribute", vec![json!(0), json!(name)])?;
            let held = self.m.source["dsAttributes"].as_array().cloned();
            Ok(held
                .unwrap_or_default()
                .iter()
                .any(|a| a.as_str() == Some(name)))
        }
        /// The overlay Player's `hook(event, hook)`: recorded with the event's
        /// simple name.
        fn hook(&mut self, _: Player, hook: rs09_server::world::quests::Hook) -> Result<()> {
            self.emit("hook", vec![json!(0), json!(hook.event())])
        }
        /// The overlay Player's `unhook(hook)`.
        fn unhook(&mut self, _: Player, _: rs09_server::world::quests::Hook) -> Result<()> {
            self.emit("unhook", vec![json!(0)])
        }
        /// The kit's RandomFunction: `RANDOM.nextInt` from the case's draws.
        fn random_function_next_int(&mut self, bound: i32) -> Result<i32> {
            content::Services::random_next_int(self.m, bound).map_err(lift)
        }
        /// The content kit's FamiliarManager `hasFamiliar()`: recorded
        /// "hasFamiliar", answered from the case's `familiar` flag.
        fn api_amount_in_inventory(&mut self, _: Player, id: i32) -> Result<i32> {
            let node = self.node();
            content::Services::api_amount_in_inventory(self.m, &node, id).map_err(lift)
        }
        fn has_familiar(&mut self, _: Player) -> Result<bool> {
            self.emit("hasFamiliar", vec![json!(0)])?;
            Ok(self.m.source["familiar"].as_bool().unwrap_or(false))
        }
        /// The content kit's FamiliarManager `summon(item, pet, deleteItem)`:
        /// recorded "summon" with the item's id.
        fn summon_pet(&mut self, _: Player, id: i32, pet: bool, delete: bool) -> Result<()> {
            self.emit(
                "summon",
                vec![json!(0), json!(id), json!(pet), json!(delete)],
            )
        }
        /// The quest kit's ContentAPI `addItemOrBank`: recorded.
        fn api_add_item_or_bank(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
            self.emit("addItemOrBank", vec![json!(0), json!(id), json!(amount)])
        }
        fn api_get_varbit(&mut self, _: Player, id: i32) -> Result<i32> {
            let node = self.node();
            content::Services::get_varbit(self.m, &node, id).map_err(lift)
        }
        /// The kit's ContentAPI `getAttribute` (recorded "ContentAPI.getAttribute").
        fn api_attribute_bool(&mut self, _: Player, key: &str, default: bool) -> Result<bool> {
            let node = self.node();
            let fallback = Some(super::Attr::Bool(default));
            match content::Services::api_get_attribute(self.m, &node, key, fallback)
                .map_err(lift)?
            {
                None => Ok(default),
                Some(super::Attr::Bool(b)) => Ok(b),
                Some(_) => Err(Error::Cast),
            }
        }
        /// The Dig Site overlay's PacketDispatch `sendModelOnInterface`:
        /// recorded "model" with the dispatch.
        fn model_on_interface(
            &mut self,
            _: Player,
            model: i32,
            interface: i32,
            child: i32,
            zoom: i32,
        ) -> Result<()> {
            let node = self.node();
            let dispatch = d::Host::dispatch(self.m, &node).map_err(lift)?;
            self.emit(
                "model",
                vec![
                    json!(dispatch),
                    json!(model),
                    json!(interface),
                    json!(child),
                    json!(zoom),
                ],
            )
        }
        fn angle_on_interface(
            &mut self,
            _: Player,
            interface: i32,
            child: i32,
            zoom: i32,
            pitch: i32,
            yaw: i32,
        ) -> Result<()> {
            let node = self.node();
            let dispatch = d::Host::dispatch(self.m, &node).map_err(lift)?;
            d::Host::send_angle_on_interface(self.m, dispatch, interface, child, zoom, pitch, yaw)
                .map_err(lift)
        }
        /// The kit's RegionManager `getObject`: recorded "getObject" and
        /// answered from the case's "objects".
        fn scenery_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
            self.emit("getObject", vec![json!(at)])?;
            let objects = self.m.source["objects"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            Ok(objects.iter().find_map(|o| {
                let n = |i: usize| o[i].as_i64().unwrap() as i32;
                ([n(1), n(2), n(3)] == at).then(|| n(0))
            }))
        }
        /// The overlay's SceneryBuilder `replace(remove, construct, ticks)`:
        /// recorded "sceneryReplace" with the removed id and location, the
        /// new id and the ticks.
        fn scenery_replace(&mut self, at: [i32; 3], from: i32, id: i32, ticks: i32) -> Result<()> {
            self.emit(
                "sceneryReplace",
                vec![json!(from), json!(at), json!(id), json!(ticks)],
            )
        }
        /// The kit's ClassScanner `definePlugin`: recorded, at the case's
        /// registration only (the overlay registers once a case).
        fn define_plugin(&mut self, class: &str) -> Result<()> {
            if !self.fresh {
                return Ok(());
            }
            self.emit("definePlugin", vec![json!(class)])
        }
    }
}

/// The overlay Player's QuestRepository through the quest framework, and
/// GameAttributes' "/save:" keys stored without the prefix.
impl content::lumbridge::lumbridge_cook_dialogue::Host for Model {
    fn cook_quest(
        &mut self,
        _: &NodeHandle,
        quest: &str,
        call: content::lumbridge::lumbridge_cook_dialogue::QuestCall,
    ) -> Result<Option<i32>> {
        use content::lumbridge::lumbridge_cook_dialogue::{dialogue_error, quest_call};
        let mut h = quest_kit::QuestModel::load(self).map_err(dialogue_error)?;
        let answer = quest_call(&mut h, rs09_server::world::quests::Player(0), quest, call);
        h.save();
        answer.map_err(dialogue_error)
    }
    fn cook_saved_attribute(&mut self, _: &NodeHandle, key: &str, value: bool) -> Result<()> {
        let full = format!("/save:{key}");
        self.emit("setAttribute", vec![json!(0), json!(full), json!(value)])?;
        self.put_attr(key, json!(value));
        Ok(())
    }
}

/// The slayer masters: the quest kit's framework for Animal Magnetism; the
/// kit's Master, SlayerManager and Tasks stand-ins (the manager's state a
/// copy of the case's "slayer", kept in the kit state); the overlay's
/// Player.hasItem, Container.remove(Item...) and AchievementDiary statics.
mod slayer_master {
    use super::*;
    use content::global::slayer_master_dialogue::DiaryCall;
    use rs09_server::world::slayer::Master;

    pub fn state(m: &mut Model) -> &mut J {
        if !m.kit.contains_key("slayer") {
            let s = m.source["slayer"].clone();
            m.kit
                .insert("slayer".into(), if s.is_object() { s } else { json!({}) });
        }
        m.kit.get_mut("slayer").unwrap()
    }
    pub fn name(master: Master) -> &'static str {
        master.row().name
    }
    pub fn diary(call: DiaryCall) -> (&'static str, &'static str) {
        match call {
            DiaryCall::CanClaim => ("diaryCanClaim", "diaryCanClaim"),
            DiaryCall::CanReplace => ("diaryCanReplace", "diaryCanReplace"),
            DiaryCall::GrantReplacement => ("diaryGrantReplacement", "diaryGrant"),
        }
    }
}

impl content::global::slayer_master_dialogue::Host for Model {
    fn slayer_master_quest(
        &mut self,
        _: &NodeHandle,
        call: content::lumbridge::lumbridge_cook_dialogue::QuestCall,
    ) -> Result<Option<i32>> {
        use content::lumbridge::lumbridge_cook_dialogue::{dialogue_error, quest_call};
        let mut h = quest_kit::QuestModel::load(self).map_err(dialogue_error)?;
        let answer = quest_call(
            &mut h,
            rs09_server::world::quests::Player(0),
            content::global::slayer_master_dialogue::ANIMAL_MAGNETISM,
            call,
        );
        h.save();
        answer.map_err(dialogue_error)
    }
    fn slayer_has_started(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("slayerHasStarted", vec![json!(0)])?;
        Ok(slayer_master::state(self)["started"] == json!(true))
    }
    fn slayer_has_task(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("slayerHasTask", vec![json!(0)])?;
        Ok(slayer_master::state(self)["amount"].as_i64().unwrap_or(0) > 0)
    }
    fn slayer_generate(
        &mut self,
        _: &NodeHandle,
        master: rs09_server::world::slayer::Master,
    ) -> Result<()> {
        self.emit(
            "slayerGenerate",
            vec![json!(0), json!(slayer_master::name(master))],
        )?;
        let state = slayer_master::state(self);
        if let Some(next) = state["next"].as_object().cloned() {
            for (k, v) in next {
                state[k] = v;
            }
        }
        Ok(())
    }
    fn slayer_task_name(&mut self, _: &NodeHandle) -> Result<String> {
        self.emit("slayerTaskName", vec![json!(0)])?;
        let name = slayer_master::state(self)["taskName"]
            .as_str()
            .map(str::to_owned);
        name.ok_or(d::Error::Null)
    }
    fn slayer_amount(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("slayerAmount", vec![json!(0)])?;
        Ok(slayer_master::state(self)["amount"].as_i64().unwrap_or(0) as i32)
    }
    fn slayer_tip(&mut self, _: &NodeHandle) -> Result<Vec<String>> {
        self.emit("slayerTask", vec![json!(0)])?;
        let tip = slayer_master::state(self)["tip"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(tip.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
    }
    fn master_has_requirements(
        &mut self,
        _: &NodeHandle,
        master: rs09_server::world::slayer::Master,
    ) -> Result<bool> {
        self.emit(
            "masterHasRequirements",
            vec![json!(0), json!(slayer_master::name(master))],
        )?;
        Ok(self.source["masterRequirements"] != json!(false))
    }
    fn master_has_same_task(
        &mut self,
        _: &NodeHandle,
        master: rs09_server::world::slayer::Master,
    ) -> Result<bool> {
        self.emit(
            "masterHasSameTask",
            vec![json!(0), json!(slayer_master::name(master))],
        )?;
        Ok(self.source["sameTask"] == json!(true))
    }
    fn player_has_item(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("hasItem", vec![json!(0), json!(id), json!(amount)])?;
        Ok(self.source["hasItem"] == json!(true))
    }
    fn inventory_remove_all(&mut self, _: &NodeHandle, items: &[usize]) -> Result<bool> {
        let mut all = Vec::new();
        for item in items {
            all.push((
                d::Host::item_id(self, item)?,
                d::Host::item_amount(self, item)?,
            ));
        }
        let listed: Vec<J> = all.iter().map(|(id, n)| json!([id, n])).collect();
        self.emit("removeAll", vec![json!("inventory"), json!(listed)])?;
        let mut ok = true;
        for (id, n) in all {
            if !take(self, "inventory", id, n) {
                ok = false;
            }
        }
        Ok(ok)
    }
    fn varrock_diary(
        &mut self,
        _: &NodeHandle,
        call: content::global::slayer_master_dialogue::DiaryCall,
    ) -> Result<bool> {
        let (name, flag) = slayer_master::diary(call);
        self.emit(name, vec![json!(0), json!("VARROCK"), json!(2)])?;
        Ok(self.source[flag] == json!(true))
    }
}

/// The quest kit's GroundItemManager.create(item, player).
impl content::taverley::pikkupstix_dialogue::Host for Model {
    fn ground_create_player(&mut self, _: &NodeHandle, item: &usize) -> Result<()> {
        let id = rs09_server::world::dialogue::Host::item_id(self, item)?;
        let amount = rs09_server::world::dialogue::Host::item_amount(self, item)?;
        self.emit(
            "groundCreatePlayer",
            vec![json!(id), json!(amount), json!(0)],
        )
    }
}

/// The overlay Player's QuestRepository through the quest framework, and
/// the quest kit's GroundItemManager, Skillcape, EssenceTeleport, Player
/// `lock` and GameWorld Pulser stand-ins.
/// PriestInPerilUseListener's Drezel: the quest kit overlay's NPC.create
/// (recorded "npcCreate" with the id and the location; a new NPC of the
/// scenario's list) and setName (recorded "npcSetName").
impl content::digsite::archaeological_expert_listener::Host for Model {
    // The Dig Site overlay's model (oracle/dig-site/stand-ins: Container.getSlot, ContentAPI.replaceSlot): one slot per
    // held id, in ascending id order.
    fn expert_inventory_slot(&mut self, _: &NodeHandle, item: &usize) -> Result<i32> {
        let id = d::Host::item_id(self, item)?;
        self.emit("getSlot", vec![json!("inventory"), json!(id)])?;
        Ok(held_ids(self, "inventory")
            .iter()
            .position(|&h| h == id)
            .map_or(-1, |i| i as i32))
    }
    fn expert_replace_slot(&mut self, _: &NodeHandle, slot: i32, item: &usize) -> Result<()> {
        self.emit(
            "ContentAPI.replaceSlot",
            vec![json!(0), json!(slot), json!(item)],
        )?;
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        let ids = held_ids(self, "inventory");
        if let Some(&old) = usize::try_from(slot).ok().and_then(|s| ids.get(s)) {
            take(self, "inventory", old, 1);
        }
        add(self, "inventory", id, amount)?;
        Ok(())
    }
}
/// The ids a container holds, ascending (the Dig Site overlay's slot model).
fn held_ids(model: &mut Model, kind: &str) -> Vec<i32> {
    let mut ids: Vec<i32> = items(model, kind)
        .iter()
        .filter(|(_, v)| v.as_i64().unwrap_or(0) > 0)
        .filter_map(|(k, _)| k.parse().ok())
        .collect();
    ids.sort_unstable();
    ids
}

impl content::misthalin::priest_in_peril_use_listener::Host for Model {
    fn pip_npc_create(&mut self, id: i32, location: Option<(i32, i32, i32)>) -> Result<usize> {
        let at = location.map(|l| json!([l.0, l.1, l.2])).unwrap_or(J::Null);
        self.emit("npcCreate", vec![json!(id), at])?;
        Ok(self.add_npc(id))
    }
    fn pip_npc_set_name(&mut self, npc: &usize, name: &str) -> Result<()> {
        self.emit("npcSetName", vec![json!(npc), json!(name)])
    }
}

impl content::lumbridge::rune_mysteries::Host for Model {
    fn rune_quest(
        &mut self,
        _: &NodeHandle,
        quest: &str,
        call: content::lumbridge::rune_mysteries::QuestCall,
    ) -> Result<Option<i32>> {
        use content::lumbridge::{lumbridge_cook_dialogue::dialogue_error, rune_mysteries};
        let mut h = quest_kit::QuestModel::load(self).map_err(dialogue_error)?;
        let me = rs09_server::world::quests::Player(0);
        let answer = rune_mysteries::quest_call(&mut h, me, quest, call);
        h.save();
        answer.map_err(dialogue_error)
    }
    fn ground_create(&mut self, _: &NodeHandle, item: &usize, l: &(i32, i32, i32)) -> Result<()> {
        let id = rs09_server::world::dialogue::Host::item_id(self, item)?;
        let amount = rs09_server::world::dialogue::Host::item_amount(self, item)?;
        let args = vec![json!(id), json!(amount), json!([l.0, l.1, l.2]), json!(0)];
        self.emit("groundCreate", args)
    }
    fn skillcape_master(&mut self, _: &NodeHandle, skill: i32) -> Result<bool> {
        self.emit("skillcapeMaster", vec![json!(0), json!(skill)])?;
        Ok(self.case_flag("master"))
    }
    fn essence_teleport(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit("essenceTeleport", vec![json!(npc), json!(0)])
    }
    fn lock_player(&mut self, _: &NodeHandle, ticks: i32) -> Result<()> {
        self.emit("lock", vec![json!(0), json!(ticks)])
    }
    fn submit_retrieval_pulse(&mut self, _: &NodeHandle, delay: i32) -> Result<()> {
        self.emit("submitPulse", vec![json!(delay)])
    }
}

/// The estate agent's HouseManager stand-in
/// (oracle/content-kit/stand-ins/content/global/skill/construction/HouseManager.java):
/// the location and style from the case's "house" (NOWHERE and BASIC_WOOD
/// when absent), changed by the calls; and Location.isInRegion over the
/// player's location (the case's "at", Lumbridge by default).
fn house(model: &mut Model) -> &mut J {
    if !model.kit.contains_key("house") {
        use rs09_server::world::construction::tables;
        let h = &model.source["house"];
        let location = h["location"].as_str().map_or(0, |n| {
            tables::HOUSE_LOCATIONS
                .iter()
                .position(|l| l.name == n)
                .unwrap()
        });
        let style = h["style"].as_str().map_or(0, |n| {
            tables::HOUSING_STYLES
                .iter()
                .position(|s| s.name == n)
                .unwrap()
        });
        model.kit.insert(
            "house".into(),
            json!({"location": location, "style": style}),
        );
    }
    model.kit.get_mut("house").unwrap()
}

fn house_value(model: &mut Model, key: &str) -> usize {
    house(model)[key].as_u64().unwrap() as usize
}

impl content::global::estate_agent_dialogue::Host for Model {
    fn house_has_house(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("hasHouse", vec![json!(0)])?;
        Ok(house_value(self, "location") != 0)
    }
    fn house_location(&mut self, _: &NodeHandle) -> Result<usize> {
        self.emit("houseLocation", vec![json!(0)])?;
        Ok(house_value(self, "location"))
    }
    fn house_set_location(&mut self, _: &NodeHandle, location: usize) -> Result<()> {
        use rs09_server::world::construction::tables::HOUSE_LOCATIONS;
        self.emit(
            "setHouseLocation",
            vec![json!(0), json!(HOUSE_LOCATIONS[location].name)],
        )?;
        house(self)["location"] = json!(location);
        Ok(())
    }
    fn house_style(&mut self, _: &NodeHandle) -> Result<usize> {
        self.emit("houseStyle", vec![json!(0)])?;
        Ok(house_value(self, "style"))
    }
    fn house_redecorate(&mut self, _: &NodeHandle, style: usize) -> Result<()> {
        use rs09_server::world::construction::tables::HOUSING_STYLES;
        self.emit(
            "redecorate",
            vec![json!(0), json!(HOUSING_STYLES[style].name)],
        )?;
        house(self)["style"] = json!(style);
        Ok(())
    }
    fn house_create_new_house_at(&mut self, _: &NodeHandle, location: usize) -> Result<()> {
        use rs09_server::world::construction::tables::HOUSE_LOCATIONS;
        self.emit(
            "createNewHouseAt",
            vec![json!(0), json!(HOUSE_LOCATIONS[location].name)],
        )?;
        let h = house(self);
        h["style"] = json!(0);
        h["location"] = json!(location);
        Ok(())
    }
    fn location_in_region(&mut self, l: &(i32, i32, i32), region: i32) -> Result<bool> {
        Ok((l.0 >> 6 << 8 | (l.1 >> 6)) == region)
    }
}

impl content::global::tool_leprechaun_dialogue::Host for Model {
    fn vinesweeper_teleport(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit("vinesweeperTeleport", vec![json!(npc), json!(0)])
    }
}

impl content::global::dark_mage_dialogue::Host for Model {
    /// `player.pouchManager.repair()`.
    fn player_pouch_manager_repair(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("pouchManager.repair", vec![])?;
        Ok(self.source["pouchRepair"] == json!(true))
    }
}

impl content::global::zamorak_mage_dialogue::Host for Model {}

/// The port's overlay Container (oracle/mathias-flaconry-dialogue/stand-ins):
/// EquipmentContainer's add(item, fire, fromInventory) ("equipRefused"
/// answers false), remove(item, fire) and update().
impl content::pisc::mathias_flaconry_dialogue::Host for Model {
    fn equipment_add(
        &mut self,
        _: &NodeHandle,
        item: &usize,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        let k = kind(self, Container::Equipment);
        self.emit(
            "addEquip",
            vec![
                json!(k),
                json!(id),
                json!(amount),
                json!(fire),
                json!(from_inventory),
            ],
        )?;
        if self.source["equipRefused"] == json!(true) {
            return Ok(false);
        }
        add(self, k, id, amount)
    }
    fn container_remove_fire(
        &mut self,
        _: &NodeHandle,
        c: Container,
        item: &usize,
        fire: bool,
    ) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        let k = kind(self, c);
        self.emit(
            "removeFire",
            vec![json!(k), json!(id), json!(amount), json!(fire)],
        )?;
        Ok(take(self, k, id, amount))
    }
    fn container_update(&mut self, _: &NodeHandle, c: Container) -> Result<()> {
        let k = kind(self, c);
        self.emit("update", vec![json!(k)])
    }
}

/// The tanners' dialogues (global::tanners): the kit's TanningProduct stand-in records `open(player, npc)`.
impl content::global::tanners::Host for Model {
    fn tanning_product_open(&mut self, _: &NodeHandle, npc: i32) -> Result<()> {
        self.emit("TanningProduct.open", vec![json!(0), json!(npc)])
    }
}

/// CraftingGuildListeners' location check: the listener kit's Location
/// equality (the same x, y and z), unrecorded.
impl content::asgarnia::crafting_guild_listeners::Host for Model {
    fn location_equals(&mut self, l: &(i32, i32, i32), at: [i32; 3]) -> Result<bool> {
        Ok([l.0, l.1, l.2] == at)
    }
}

/// ElnockInquisitorDialogue's overlay (oracle/elnock-inquisitor-dialogue/stand-ins)
/// and the kit stand-ins it adds: ActivityData's elnockSupplies, ClassScanner's
/// definePlugin, ComponentDefinition's setPlugin (kept for the "component"
/// action), InterfaceManager's open(Component) and close(), and the
/// "exchange" attribute holding an ElnockExchange (recorded by its name).
impl content::minigame::elnock_inquisitor_dialogue::Host for Model {
    fn elnock_supplies(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isElnockSupplies", vec![json!(0)])?;
        let key = "elnockSupplies";
        Ok(match self.kit.get(key) {
            Some(v) => v == &json!(true),
            None => self.source[key] == json!(true),
        })
    }
    fn set_elnock_supplies(&mut self, _: &NodeHandle, value: bool) -> Result<()> {
        self.emit("setElnockSupplies", vec![json!(0), json!(value)])?;
        self.kit.insert("elnockSupplies".into(), json!(value));
        Ok(())
    }
    fn define_plugin(&mut self, class: &'static str) -> Result<()> {
        self.emit("definePlugin", vec![json!(class)])
    }
    fn set_component_plugin(&mut self, id: i32) -> Result<()> {
        let class = content::minigame::elnock_inquisitor_dialogue::HANDLER_CLASS;
        self.emit("componentPlugin", vec![json!(id), json!(class)])?;
        self.kit
            .insert(format!("componentPlugin:{id}"), json!(class));
        Ok(())
    }
    fn open_component(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        d::Host::manager(self, player)?;
        let component = self.new_component(id);
        let args = vec![json!(0), json!(id), json!(component), json!(false)];
        self.emit("openComponent", args)
    }
    fn close_interfaces(&mut self, player: &NodeHandle) -> Result<bool> {
        d::Host::manager(self, player)?;
        self.emit("close", vec![json!(0)])?;
        Ok(true)
    }
    fn exchange_attribute(
        &mut self,
        _: &NodeHandle,
    ) -> Result<Option<content::minigame::elnock_inquisitor_dialogue::Exchange>> {
        use content::minigame::elnock_inquisitor_dialogue::Exchange;
        self.emit("getAttribute", vec![json!(0), json!("exchange")])?;
        match self.stored_attribute("exchange") {
            None => Ok(None),
            // An enum is described by its name (Describe.value).
            Some(Some(J::String(name))) => Exchange::by_name(&name).map(Some).ok_or(d::Error::Cast),
            Some(_) => Err(d::Error::Cast),
        }
    }
    fn set_exchange_attribute(
        &mut self,
        _: &NodeHandle,
        exchange: content::minigame::elnock_inquisitor_dialogue::Exchange,
    ) -> Result<()> {
        let args = vec![json!(0), json!("exchange"), json!(exchange.name())];
        self.emit("setAttribute", args)?;
        self.store_attribute("exchange", Some(json!(exchange.name())));
        Ok(())
    }
}

/// The Mage Training Arena dialogues' overlay (oracle/mta-dialogues/stand-ins)
/// and the kit's content/minigame/mta stand-ins: ActivityData's startedMta
/// and getPizazzPoints, MTAShop.open, TelekineticZone.getZone and setUp, and
/// NPC.clear.
impl content::minigame::mta_dialogues::Host for Model {
    fn mta_started(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isStartedMta", vec![json!(0)])?;
        let key = "startedMta";
        Ok(match self.kit.get(key) {
            Some(v) => v == &json!(true),
            None => self.source[key] == json!(true),
        })
    }
    fn mta_set_started(&mut self, _: &NodeHandle, value: bool) -> Result<()> {
        self.emit("setStartedMta", vec![json!(0), json!(value)])?;
        self.kit.insert("startedMta".into(), json!(value));
        Ok(())
    }
    fn mta_pizazz_points(&mut self, _: &NodeHandle, index: i32) -> Result<i32> {
        self.emit("getPizazzPoints", vec![json!(0), json!(index)])?;
        let points = match self.source.get("pizazz") {
            Some(J::Array(l)) => l
                .iter()
                .take(4)
                .map(|v| v.as_i64().unwrap_or(0) as i32)
                .collect(),
            _ => vec![0; 4],
        };
        points.get(index as usize).copied().ok_or(d::Error::Index)
    }
    fn mta_shop_open(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("mtaShopOpen", vec![json!(0)])
    }
    fn mta_telekinetic_zone(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("telekineticZone", vec![json!(0)])
    }
    fn mta_telekinetic_set_up(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("telekineticSetUp", vec![json!(0)])
    }
    fn npc_clear(&mut self, npc: &usize) -> Result<()> {
        self.emit("npcClear", vec![json!(npc)])
    }
}

impl content::varrock::asyff_dialogue::Host for Model {
    fn open_fur_component(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        // player.getInterfaceManager().open(new Component(id)), as the
        // port's overlay InterfaceManager records it.
        d::Host::manager(self, player)?;
        let component = self.new_component(id);
        let args = vec![json!(0), json!(id), json!(component), json!(false)];
        self.emit("openComponent", args)
    }
}

impl content::wiztower::wizard_korvak_dialogue::Host for Model {
    /// `player.pouchManager.repair(targetPouchId)`.
    fn player_pouch_manager_repair_pouch(&mut self, _: &NodeHandle, id: i32) -> Result<bool> {
        self.emit("pouchManager.repair", vec![json!(id)])?;
        Ok(self.source["pouchRepair"] == json!(true))
    }
}

/// GardenerDialoguePlugin's farming calls, as the kit's farming stand-ins
/// (oracle/content-kit/stand-ins/content/global/skill/farming) record and
/// answer them: the case's "patches" (name -> {"plantable", "grown"}) and
/// "kdraws".
impl content::global::gardener_dialogue_plugin::Host for Model {
    fn farming_patch_for(&mut self, _: &NodeHandle, patch: FarmingPatch) -> Result<()> {
        self.emit(
            "FarmingPatch.getPatchFor",
            vec![json!(patch.name()), json!(true)],
        )
    }
    fn patch_plantable(&mut self, _: &NodeHandle, patch: FarmingPatch) -> Result<bool> {
        self.emit("Patch.plantable", vec![json!(patch.name())])?;
        Ok(self.source["patches"][patch.name()]["plantable"] == json!(true))
    }
    fn patch_is_grown(&mut self, _: &NodeHandle, patch: FarmingPatch) -> Result<bool> {
        self.emit("Patch.isGrown", vec![json!(patch.name())])?;
        Ok(self.source["patches"][patch.name()]["grown"] == json!(true))
    }
    fn patch_clear(&mut self, _: &NodeHandle, patch: FarmingPatch) -> Result<()> {
        self.emit("Patch.clear", vec![json!(patch.name())])
    }
    fn farmer_pay_option_dialogue(
        &mut self,
        _: &NodeHandle,
        patch: FarmingPatch,
    ) -> Result<d::File<Self>> {
        self.emit(
            "FarmerPayOptionDialogue",
            vec![json!(patch.name()), json!(false)],
        )?;
        Ok(d::File::new(PayOptionStandIn))
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        self.emit("kotlinRandom", vec![json!(size)])?;
        let next = self
            .source
            .get_mut("kdraws")
            .and_then(J::as_array_mut)
            .filter(|draws| !draws.is_empty())
            .map(|draws| draws.remove(0));
        Ok(next.and_then(|v| v.as_i64()).map_or(0, |v| v as i32))
    }
}

/// The kit's FarmerPayOptionDialogue stand-in: its handle recorded, then
/// `end()`.
struct PayOptionStandIn;
impl d::FileBody<Model> for PayOptionStandIn {
    fn class_name(&self) -> &str {
        "FarmerPayOptionDialogue"
    }
    fn handle(
        &self,
        host: &mut Model,
        this: &d::File<Model>,
        component: i32,
        button: i32,
    ) -> Result<()> {
        host.emit(
            "FarmerPayOptionDialogue.handle",
            vec![json!(component), json!(button)],
        )?;
        this.end(host)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// BlastFurnaceForemanDialogue's overlay (oracle/blast-furnace-foreman-dialogue/stand-ins):
/// setComponentVisibility, and submitIndividualPulse recording the pulse's
/// delay then running it twice.
impl content::keldagrim::blast_furnace_foreman_dialogue::Host for Model {
    fn set_component_visibility(
        &mut self,
        _: &NodeHandle,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        let args = vec![json!(0), json!(iface), json!(child), json!(hide)];
        self.emit("ContentAPI.setComponentVisibility", args)
    }
    fn submit_flash_pulse(&mut self, player: &NodeHandle, child: i32) -> Result<()> {
        self.emit("ContentAPI.submitIndividualPulse", vec![json!(0), json!(1)])?;
        let mut on = true;
        for _ in 0..2 {
            content::keldagrim::blast_furnace_foreman_dialogue::flash(
                self, player, child, &mut on,
            )?;
        }
        Ok(())
    }
}

/// GrandExchangeClerk's Grand Exchange calls, as the kit's stand-ins record
/// them (oracle/content-kit/stand-ins/core/game/ge/GrandExchangeRecords.java,
/// content/global/handlers/iface/ge/StockMarket.java and ExchangeItemSets.java):
/// the player is the case's player, oid 0.
impl content::varrock::grand_exchange_clerk::Host for Model {
    fn stock_market_open_for(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("StockMarket.openFor", vec![json!(0)])
    }
    fn records_open_collection_box(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("GrandExchangeRecords.getInstance", vec![json!(0)])?;
        self.emit("GrandExchangeRecords.openCollectionBox", vec![json!(0)])
    }
    fn records_open_history_log(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("GrandExchangeRecords.getInstance", vec![json!(0)])?;
        self.emit(
            "GrandExchangeRecords.openHistoryLog",
            vec![json!(0), json!(0)],
        )
    }
    fn exchange_item_sets_open_for(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("ExchangeItemSets.openFor", vec![json!(0)])
    }
}

impl content::ardougne::bravek_dialogue::Host for Model {
    /// The kit's findLocalNPC (stand-ins/core/api/ContentAPIFindLocalNPC.kt):
    /// "ContentAPI.findLocalNPC" recorded, then the first NPC of the id
    /// (every NPC of the case is local), or null.
    fn find_local_npc(&mut self, _: &NodeHandle, id: i32) -> Result<Option<usize>> {
        self.emit("ContentAPI.findLocalNPC", vec![json!(0), json!(id)])?;
        Ok(self.npc_ids().iter().position(|&n| n == id))
    }
}

impl content::rellekka::manni_dialogue::Host for Model {
    /// The quest kit's GameWorld.submit(pulse) (stand-ins/core/game/world/GameWorld.kt): "submitPulse" with the
    /// pulse's delay (DrinkingPulse's no-argument Pulse: 1), never run.
    fn manni_submit_drinking_pulse(
        &mut self,
        _: &NodeHandle,
        _: Option<&usize>,
        _: bool,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])
    }
}

impl content::desert::azzanadra_dialogue::Host for Model {
    /// The port's SpellBookManager stand-in (oracle/azzanadra-dialogue/
    /// stand-ins): `player.spellBookManager` recorded "spellBookManager"
    /// each time, `setSpellBook(ANCIENT)` "setSpellBook" and
    /// `update(player)` "spellBookUpdate", none run.
    fn azzanadra_ancient_spellbook(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("spellBookManager", vec![json!(0)])?;
        self.emit("setSpellBook", vec![json!(0), json!("ANCIENT")])?;
        self.emit("spellBookManager", vec![json!(0)])?;
        self.emit("spellBookUpdate", vec![json!(0), json!(0)])
    }
}

impl content::desert::father_troll_dialogue::Host for Model {
    /// The quest kit's ContentAPI `queueScript` (recorded "queueScript":
    /// the player, the delay, the strength, persist; the body never run).
    fn troll_reunion_queue(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit(
            "queueScript",
            vec![json!(0), json!(0), json!("SOFT"), json!(false)],
        )
    }
}

impl content::desert::malak_dialogue::Host for Model {
    /// The port's ImpactHandler stand-in (oracle/malak-dialogue/stand-ins):
    /// `manualHit(player, amount, NORMAL)` recorded "manualHit" (the hit
    /// player, the source, the hit, the type), never run.
    fn malak_manual_hit(&mut self, _: &NodeHandle, amount: i32) -> Result<()> {
        self.emit(
            "manualHit",
            vec![json!(0), json!(0), json!(amount), json!("NORMAL")],
        )
    }
}

impl content::desert::archaeologist_dialogue::Host for Model {
    /// The kit's BookInterface (stand-ins/content/global/handlers/iface/
    /// BookInterface.kt): `openBook(player, 49, TranslationBook::display)`
    /// recorded as "BookInterface.openBook" (the player, the component),
    /// never run.
    fn open_translation_book(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("BookInterface.openBook", vec![json!(0), json!(49)])
    }
}

impl content::ardougne::edmond_dialogue::Host for Model {
    /// The kit's UndergroundCutscene (stand-ins/content/region/kandarin/
    /// ardougne/quest/plaguecity/UndergroundCutscene.kt): `start()` recorded
    /// as "UndergroundCutscene.start", never run.
    fn underground_cutscene_start(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("UndergroundCutscene.start", vec![json!(0)])
    }
}

impl content::dorgeshuun::mistag_dialogue::Host for Model {
    /// The kit's GoblinFollower (stand-ins/content/region/misthalin/
    /// dorgeshuun/quest/thelosttribe/GoblinFollower.kt): each call recorded,
    /// never run.
    fn goblin_follower_to_mines(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("GoblinFollower.sendToMines", vec![json!(0)])
    }
    fn goblin_follower_to_lumbridge(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("GoblinFollower.sendToLumbridge", vec![json!(0)])
    }
    /// The kit's LostTribeCutscene: `start()` recorded as
    /// "LostTribeCutscene.start", never run.
    fn lost_tribe_cutscene_start(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("LostTribeCutscene.start", vec![json!(0)])
    }
}

impl content::falador::doric_dialogue::Host for Model {
    /// The kit's Cutscene (stand-ins/core/game/activity/Cutscene.kt):
    /// `start()` recorded as "cutscene.start" with the subclass's simple name,
    /// never run.
    fn doric_cutscene_start(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("cutscene.start", vec![json!("PDC"), json!(0)])
    }
}

impl content::draynor::vampire_slayer_plugin::Host for Model {
    /// Morgan's corpus's overlay (oracle/morgan-dialogue/stand-ins): the
    /// Player's getAttribute("count", null), its kept NPC (stored as
    /// Describe.value describes it, "NPC") or a failed cast.
    fn vs_count(&mut self, _: &NodeHandle) -> Result<Option<usize>> {
        self.emit("getAttribute", vec![json!(0), json!("count")])?;
        match stored(self, "count")? {
            None => Ok(None),
            Some(Attr::Text(t)) if t == "NPC" => self
                .kit
                .get("vampireCount")
                .and_then(|n| n.as_u64())
                .map(|n| Some(n as usize))
                .ok_or(d::Error::Cast),
            Some(_) => Err(d::Error::Cast),
        }
    }
    fn vs_set_count(&mut self, _: &NodeHandle, npc: &usize) -> Result<()> {
        self.emit("setAttribute", vec![json!(0), json!("count"), json!("NPC")])?;
        self.store_attribute("count", Some(json!("NPC")));
        self.kit.insert("vampireCount".into(), json!(npc));
        Ok(())
    }
    /// "npcActive", answered from the case's "npcActive" (true when absent).
    fn vs_npc_active(&mut self, npc: &usize) -> Result<bool> {
        self.emit("npcActive", vec![json!(npc)])?;
        Ok(self.source.get("npcActive") != Some(&json!(false)))
    }
    fn vs_npc_set_respawn(&mut self, npc: &usize, respawn: bool) -> Result<()> {
        self.emit("npcSetRespawn", vec![json!(npc), json!(respawn)])
    }
    /// "npcSetAttribute" with the value described ("Player"), unstored.
    fn vs_npc_set_player(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit(
            "npcSetAttribute",
            vec![json!(npc), json!("player"), json!("Player")],
        )
    }
    /// "npcInit" with the NPC's id: the plugin initialises only the Count
    /// Draynor it makes.
    fn vs_npc_init(&mut self, npc: &usize) -> Result<()> {
        let id = content::draynor::vampire_slayer_plugin::COUNT_DRAYNOR;
        self.emit("npcInit", vec![json!(npc), json!(id)])
    }
    /// "npcProperties", then the combat pulse's "combatAttack" of a Player.
    fn vs_npc_attack(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        let id = content::draynor::vampire_slayer_plugin::COUNT_DRAYNOR;
        self.emit("npcProperties", vec![json!(npc), json!(id)])?;
        self.emit("combatAttack", vec![json!(npc), json!("Player")])
    }
}

impl content::varrock::dr_harlow_dialogue::Host for Model {
    /// The quest kit NPC's `getLocation()`: recorded "npcLocation" with the
    /// oid, answered from the case's "npcAt" (2906, 3537, 0 when absent).
    fn harlow_npc_location(&mut self, npc: &usize) -> Result<(i32, i32, i32)> {
        self.emit("npcLocation", vec![json!(npc)])?;
        let at = self.source.get("npcAt").and_then(|v| v.as_array()).cloned();
        let n = |i: usize, d: i32| {
            at.as_ref()
                .and_then(|a| a.get(i))
                .and_then(|v| v.as_i64())
                .map_or(d, |v| v as i32)
        };
        Ok(match at {
            Some(_) => (n(0, 0), n(1, 0), n(2, 0)),
            None => (2906, 3537, 0),
        })
    }
}

impl content::varrock::wormbrain_dialogue::Host for Model {
    /// The kit's Discord: `sendToOpenRSC(player.getName(), message)` recorded
    /// as "discordOpenRSC" (the overlay Player's name is unrecorded).
    fn discord_send_to_open_rsc(&mut self, _: &NodeHandle, message: &str) -> Result<()> {
        self.emit("discordOpenRSC", vec![json!("Player0"), json!(message)])
    }
}

/// The kit's QuestData (Dragon Slayer's members): the attributes, items and
/// plank count start from the case's `dsAttributes`, `dsItems` and
/// `dsPlanks` and change with each write for the rest of the case.
fn ds_state(model: &mut Model) -> &mut J {
    if !model.kit.contains_key("dsState") {
        let list = |k: &str| model.source[k].as_array().cloned().unwrap_or_default();
        let planks = model.source["dsPlanks"].as_i64().unwrap_or(0);
        let state =
            json!({"attributes": list("dsAttributes"), "items": list("dsItems"), "planks": planks});
        model.kit.insert("dsState".into(), state);
    }
    model.kit.get_mut("dsState").unwrap()
}

impl content::varrock::ds_data::Host for Model {
    fn ds_attribute(&mut self, _: &NodeHandle, name: &str) -> Result<bool> {
        self.emit("dsAttribute", vec![json!(0), json!(name)])?;
        let held = ds_state(self)["attributes"].as_array().unwrap();
        Ok(held.iter().any(|a| a.as_str() == Some(name)))
    }
    fn set_ds_attribute(&mut self, _: &NodeHandle, name: &str, value: bool) -> Result<()> {
        self.emit("setDsAttribute", vec![json!(0), json!(name), json!(value)])?;
        let held = ds_state(self)["attributes"].as_array_mut().unwrap();
        held.retain(|a| a.as_str() != Some(name));
        if value {
            held.push(json!(name));
        }
        Ok(())
    }
    fn ds_item(&mut self, _: &NodeHandle, name: &str) -> Result<bool> {
        self.emit("dsItem", vec![json!(0), json!(name)])?;
        if !["lobster", "bowl", "silk", "wizard"].contains(&name) {
            return Err(rs09_server::world::dialogue::Error::Binding(format!(
                "no Dragon Slayer item {name}"
            )));
        }
        let held = ds_state(self)["items"].as_array().unwrap();
        Ok(held.iter().any(|a| a.as_str() == Some(name)))
    }
    fn ds_planks(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("dsPlanks", vec![json!(0)])?;
        Ok(ds_state(self)["planks"].as_i64().unwrap() as i32)
    }
    fn set_ds_planks(&mut self, _: &NodeHandle, value: i32) -> Result<()> {
        self.emit("setDsPlanks", vec![json!(0), json!(value)])?;
        ds_state(self)["planks"] = json!(value);
        Ok(())
    }
}

impl content::varrock::ned_dialogue::Host for Model {
    /// The kit's NedDiaryDialogue stand-in: its handle recorded as
    /// "NedDiaryDialogue.handle" (componentID, buttonID).
    fn ned_diary_handle(&mut self, _: &NodeHandle, component: i32, button: i32) -> Result<()> {
        self.emit(
            "NedDiaryDialogue.handle",
            vec![json!(component), json!(button)],
        )
    }
}

/// PriestInPerilOptionPlugin's calls, as the quest kit's overlay records
/// them: the content kit's SceneryDefinition handler puts ("sceneryDef",
/// "sceneryHandlerPut"; the handler kept for the `sceneryOption` action),
/// ContentAPI handleDoor, Properties' setTeleportLocation and combat pulse,
/// the ImpactHandler and the GameAttributes read.
/// The Restless Ghost's game attributes, as its overlay Player's
/// GameAttributes records them.
impl content::lumbridge::restless_ghost_plugin::Host for Model {
    fn rg_game_attribute_present(&mut self, _: &NodeHandle, key: &str) -> Result<bool> {
        self.emit("gameContainsKey", vec![json!(0), json!(key)])?;
        Ok(self.stored_attribute(key).is_some())
    }
    fn rg_game_set_attribute_bool(&mut self, _: &NodeHandle, key: &str, value: bool) -> Result<()> {
        self.emit("gameSetAttribute", vec![json!(0), json!(key), json!(value)])?;
        let key = key.strip_prefix("/save:").unwrap_or(key);
        self.store_attribute(key, Some(json!(value)));
        Ok(())
    }
    /// The case's GHOST (the resetStatic action clears it before each case).
    fn rg_ghost(&mut self) -> Result<Option<usize>> {
        Ok(self
            .kit
            .get("rgGhost")
            .and_then(J::as_u64)
            .map(|n| n as usize))
    }
    /// The overlay's AbstractNPC: "abstractNpc" with the oid, the id and the
    /// location; the NPC joins the case's list.
    fn rg_new_ghost(&mut self, id: i32, at: [i32; 3]) -> Result<usize> {
        let n = self.add_npc(id);
        self.emit("abstractNpc", vec![json!(n), json!(id), json!(at)])?;
        self.kit.insert(format!("rgNpc:{n}"), json!(id));
        self.kit.insert("rgGhost".into(), json!(n));
        Ok(n)
    }
    /// NPC.init's "npcInit"; the ghost's RestlessGhostNPC.init then sets its
    /// combat style ("npcProperties", "combatStyle").
    fn rg_npc_init(&mut self, npc: &usize) -> Result<()> {
        let id = rg_npc_id(self, *npc);
        self.emit("npcInit", vec![json!(npc), json!(id)])?;
        if self.kit.get("rgGhost").and_then(J::as_u64) == Some(*npc as u64) {
            self.emit("npcProperties", vec![json!(npc), json!(id)])?;
            self.emit("combatStyle", vec![json!(npc), json!("MELEE")])?;
        }
        Ok(())
    }
    fn rg_npc_set_invisible(&mut self, npc: &usize, invisible: bool) -> Result<()> {
        let id = rg_npc_id(self, *npc);
        self.emit(
            "npcSetInvisible",
            vec![json!(npc), json!(id), json!(invisible)],
        )?;
        self.kit
            .insert(format!("rgInvisible:{npc}"), json!(invisible));
        Ok(())
    }
    fn rg_npc_invisible(&mut self, npc: &usize) -> Result<bool> {
        let id = rg_npc_id(self, *npc);
        self.emit("npcInvisible", vec![json!(npc), json!(id)])?;
        Ok(self.kit.get(&format!("rgInvisible:{npc}")) == Some(&json!(true)))
    }
    fn rg_submit_hide(&mut self, _: &usize) -> Result<()> {
        self.emit(
            "submitPulse",
            vec![json!(content::lumbridge::restless_ghost_plugin::SHOW_TICKS)],
        )?;
        let f: KeptPulse =
            std::sync::Arc::new(|m: &mut Model| content::lumbridge::restless_ghost_plugin::hide(m));
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn rg_scenery_replace(&mut self, scenery: &content::SceneryRef, with: i32) -> Result<()> {
        self.emit(
            "sceneryReplace",
            vec![json!(scenery.id), json!(scenery.at), json!(with)],
        )
    }
    fn rg_npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<usize> {
        self.emit("npcCreate", vec![json!(id), json!(at)])?;
        let n = self.add_npc(id);
        self.kit.insert(format!("rgNpc:{n}"), json!(id));
        Ok(n)
    }
    fn rg_npc_set_walks(&mut self, npc: &usize, walks: bool) -> Result<()> {
        self.emit("setWalks", vec![json!(npc), json!(walks)])
    }
    fn rg_npc_set_respawn(&mut self, npc: &usize, respawn: bool) -> Result<()> {
        self.emit("npcSetRespawn", vec![json!(npc), json!(respawn)])
    }
    fn rg_npc_set_player(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit(
            "npcSetAttribute",
            vec![json!(npc), json!("player"), json!("Player")],
        )
    }
    fn rg_npc_melee(&mut self, npc: &usize) -> Result<()> {
        let id = rg_npc_id(self, *npc);
        self.emit("npcProperties", vec![json!(npc), json!(id)])?;
        self.emit("combatStyle", vec![json!(npc), json!("MELEE")])
    }
    fn rg_define_npc_class(&mut self) -> Result<()> {
        // The kit's AbstractNPC.newInstance returns itself, unrecorded.
        Ok(())
    }
    fn rg_npc_attack(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        let id = rg_npc_id(self, *npc);
        self.emit("npcProperties", vec![json!(npc), json!(id)])?;
        self.emit("combatAttack", vec![json!(npc), json!("Player")])
    }
    /// The overlay's UseWithHandler.addHandler (OBJECT_TYPE 2), kept for
    /// the useWith action.
    fn rg_add_use_handler(&mut self, scenery: i32) -> Result<()> {
        let class = content::lumbridge::restless_ghost_plugin::SKULL_CLASS;
        self.emit("addHandler", vec![json!(scenery), json!(2), json!(class)])?;
        self.kit.insert(
            format!("useHandler:{scenery}"),
            json!([class, content::lumbridge::restless_ghost::SKULL]),
        );
        Ok(())
    }
}

/// The id of an NPC The Restless Ghost's plugin made.
fn rg_npc_id(model: &Model, npc: usize) -> i64 {
    model
        .kit
        .get(&format!("rgNpc:{npc}"))
        .and_then(J::as_i64)
        .unwrap_or(-1)
}

impl content::misthalin::priest_in_peril_option_plugin::Host for Model {
    fn put_scenery_option_handler(
        &mut self,
        id: i32,
        key: &str,
        class: &'static str,
    ) -> Result<()> {
        // Describe.value(handler): the class's simple name.
        let simple = class.rsplit('.').next().unwrap_or(class);
        self.emit("sceneryDef", vec![json!(id)])?;
        self.emit(
            "sceneryHandlerPut",
            vec![json!(id), json!(key), json!(simple)],
        )?;
        self.kit
            .insert(format!("sceneryHandler:{id}:{key}"), json!(class));
        Ok(())
    }
    fn pip_handle_door(&mut self, _: &NodeHandle, door: &content::SceneryRef) -> Result<()> {
        let [x, y, z] = door.at;
        let args = vec![json!(0), json!(door.id), json!(x), json!(y), json!(z)];
        self.emit("handleDoor", args)
    }
    fn pip_teleport(&mut self, _: &NodeHandle, at: [i32; 3]) -> Result<()> {
        self.emit("teleportLocation", vec![json!(0), json!(at)])
    }
    fn pip_melee_impact(&mut self, _: &NodeHandle, hit: i32) -> Result<()> {
        let args = vec![json!(0), json!(0), json!(hit), json!("MELEE")];
        self.emit("handleImpact", args)
    }
    fn pip_combat_attack(&mut self, _: &NodeHandle, npc: &usize) -> Result<()> {
        self.emit("combatAttack", vec![json!(0), json!(["npc", npc])])
    }
    fn pip_combat_stop(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("combatStop", vec![json!(0)])
    }
    fn pip_game_attribute_int(&mut self, _: &NodeHandle, key: &str, default: i32) -> Result<i32> {
        self.emit("gameAttribute", vec![json!(0), json!(key)])?;
        match self.stored_attribute(key) {
            None => Ok(default),
            Some(Some(J::Number(n))) if n.is_i64() => Ok(n.as_i64().unwrap() as i32),
            Some(_) => Err(rs09_server::world::dialogue::Error::Cast),
        }
    }
    fn pip_game_set_attribute_int(&mut self, _: &NodeHandle, key: &str, value: i32) -> Result<()> {
        self.emit("gameSetAttribute", vec![json!(0), json!(key), json!(value)])?;
        let key = key.strip_prefix("/save:").unwrap_or(key);
        self.store_attribute(key, Some(json!(value)));
        Ok(())
    }
    fn pip_talked_drezel(&mut self, _: &NodeHandle) -> Result<bool> {
        // The content kit's QuestData: the case's "talkedDrezel", then what
        // the case set.
        self.emit("talkedDrezel", vec![json!(0)])?;
        Ok(self
            .kit
            .get("talkedDrezel")
            .and_then(J::as_bool)
            .unwrap_or(self.source["talkedDrezel"] == json!(true)))
    }
    fn pip_set_talked_drezel(&mut self, _: &NodeHandle, value: bool) -> Result<()> {
        self.emit("setTalkedDrezel", vec![json!(0), json!(value)])?;
        self.kit.insert("talkedDrezel".into(), json!(value));
        Ok(())
    }
    fn pip_npc_definition_set_name(&mut self, id: i32, name: &str) -> Result<()> {
        // The quest kit's NPCDefinition: forId, then setName.
        self.emit("npcDef", vec![json!(id)])?;
        self.emit("npcDefSetName", vec![json!(id), json!(name)])?;
        self.kit.insert(format!("npcDefName:{id}"), json!(name));
        Ok(())
    }
    fn pip_game_attribute_bool(
        &mut self,
        _: &NodeHandle,
        key: &str,
        default: bool,
    ) -> Result<bool> {
        self.emit("gameAttribute", vec![json!(0), json!(key)])?;
        match self.stored_attribute(key) {
            None => Ok(default),
            Some(Some(J::Bool(b))) => Ok(b),
            Some(_) => Err(rs09_server::world::dialogue::Error::Cast),
        }
    }
}

/// ChieftanBrundt's name draws, as the kit's Kotlin platform stand-in
/// (oracle/content-kit/stand-ins/kotlin/internal/jdk8) records and answers
/// them: `from` plus the case's next "kdraws" (0 when they run out).
impl content::rellekka::chieftan_brundt::Host for Model {
    fn ft_kotlin_random(&mut self, from: i32, until: i32) -> Result<i32> {
        self.emit("kotlinRandomRange", vec![json!(from), json!(until)])?;
        let next = self
            .source
            .get_mut("kdraws")
            .and_then(J::as_array_mut)
            .filter(|draws| !draws.is_empty())
            .map(|draws| draws.remove(0));
        Ok(from + next.and_then(|v| v.as_i64()).map_or(0, |v| v as i32))
    }
}

impl content::lumbridge::shamus_dialogue::Host for Model {
    fn disappear_shamus(&mut self) -> Result<()> {
        self.emit("disappearShamus", vec![])
    }
}

/// ShamusTreeListener's static Shamus (the quest kit's NPC static-NPC members, oid -1): its flags per case in the
/// kit state (as made: visible, not walking), each call recorded with the oid and the id; getHatchet answered from
/// the case's "hatchet".
impl content::lumbridge::shamus_tree_listener::Host for Model {
    fn shamus_init(&mut self) -> Result<()> {
        self.emit("npcInit", vec![json!(-1), json!(654)])
    }
    fn shamus_set_walks(&mut self, walks: bool) -> Result<()> {
        self.emit("npcSetWalks", vec![json!(-1), json!(654), json!(walks)])?;
        self.kit.insert("shamus:walks".into(), json!(walks));
        Ok(())
    }
    fn shamus_invisible(&mut self) -> Result<bool> {
        self.emit("npcInvisible", vec![json!(-1), json!(654)])?;
        Ok(self.kit.get("shamus:invisible") == Some(&J::Bool(true)))
    }
    fn shamus_set_invisible(&mut self, invisible: bool) -> Result<()> {
        self.emit(
            "npcSetInvisible",
            vec![json!(-1), json!(654), json!(invisible)],
        )?;
        self.kit.insert("shamus:invisible".into(), json!(invisible));
        Ok(())
    }
    fn shamus_teleport_to_spawn(&mut self) -> Result<()> {
        self.emit("npcProperties", vec![json!(-1), json!(654)])?;
        self.emit("npcProperties", vec![json!(-1), json!(654)])?;
        self.emit("spawnLocation", vec![json!(-1)])?;
        let [x, y, z] = content::lumbridge::shamus_tree_listener::SHAMUS_SPAWN;
        self.emit("teleportLocation", vec![json!(-1), json!([x, y, z])])
    }
    fn shamus_dialogue_player_none(&mut self) -> Result<bool> {
        unreachable!("the kit never runs a submitted pulse")
    }
    fn shamus_hatchet(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("getHatchet", vec![json!(0)])?;
        Ok(self.source.get("hatchet") == Some(&J::Bool(true)))
    }
    fn shamus_submit_pulse(&mut self, delay: i32) -> Result<()> {
        self.emit("submitPulse", vec![json!(delay)])
    }
}

/// CaveMonk's prayer points and teleport (the quest kit's Skills and Properties stand-ins; the player's oid is 0).
impl content::entrana::cave_monk::Host for Model {
    fn prayer_points(&mut self, _: &NodeHandle) -> Result<f64> {
        self.emit("prayerPoints", vec![json!(0)])?;
        Ok(self.source["prayerPoints"]
            .as_f64()
            .expect("the case has no prayerPoints"))
    }
    fn decrement_prayer_points(&mut self, _: &NodeHandle, amount: f64) -> Result<()> {
        self.emit("decrementPrayerPoints", vec![json!(0), json!(amount)])
    }
    fn set_teleport_location(&mut self, _: &NodeHandle, at: [i32; 3]) -> Result<()> {
        self.emit("teleportLocation", vec![json!(0), json!(at)])
    }
}

/// The kit's kept function objects for the current case: the tasks
/// `runTask` kept, in order (the quest kit's KitTasks; the `runTask`
/// action runs one by index, oracle/content-kit/ops/runTask.java), and the
/// function objects stored as attributes (the `attrCall` action,
/// ops/attrCall.java). A thread's store belongs to the case whose kit map
/// has the "kept" mark; another case clears it.
type KeptFn = std::sync::Arc<dyn Fn(&mut Model) -> Result<()>>;
#[derive(Default)]
struct Kept {
    tasks: Vec<KeptFn>,
    attributes: std::collections::BTreeMap<String, KeptFn>,
    pulses: Vec<KeptPulse>,
}
type KeptPulse = std::sync::Arc<dyn Fn(&mut Model) -> Result<bool>>;
thread_local! {
    static KEPT: std::cell::RefCell<Kept> = std::cell::RefCell::new(Kept::default());
}
fn kept<T>(model: &mut Model, f: impl FnOnce(&mut Kept) -> T) -> T {
    if model.kit.insert("kept".into(), J::Bool(true)).is_none() {
        KEPT.with(|k| *k.borrow_mut() = Kept::default());
    }
    KEPT.with(|k| f(&mut k.borrow_mut()))
}
/// The `runTask` action: the case's `i`-th kept task run ("none" when
/// there is none).
pub fn run_kept_task(model: &mut Model, i: usize) -> Result<J> {
    let Some(task) = kept(model, |k| k.tasks.get(i).cloned()) else {
        return Ok(json!("none"));
    };
    task(model)?;
    Ok(J::Null)
}
/// The `attrCall` action: the function object stored under `key`
/// invoked ("none" when the attribute holds none).
pub fn call_attribute(model: &mut Model, key: &str) -> Result<J> {
    let Some(f) = kept(model, |k| k.attributes.get(key).cloned()) else {
        return Ok(json!("none"));
    };
    f(model)?;
    Ok(J::Null)
}

/// The `pulse` action: one `pulse()` of the case's `i`-th pulse the
/// Pulser was given ("none" when there is none).
#[allow(dead_code)] // the dialogue and listener replays (their "pulse" action) call it
pub fn run_kept_pulse(model: &mut Model, i: usize) -> Result<J> {
    let Some(pulse) = kept(model, |k| k.pulses.get(i).cloned()) else {
        return Ok(json!("none"));
    };
    Ok(json!(pulse(model)?))
}

/// The dice game's pulses and callback lookup (the quest kit's Pulser and
/// ContentAPIContent stand-ins).
impl content::burthorpe::dice_game_interface_listener::Host for Model {
    fn dice_submit_pulse(
        &mut self,
        player: &NodeHandle,
        pulse: content::burthorpe::dice_game_interface_listener::RollPulse,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let state = std::sync::Mutex::new(pulse);
        let player = player.clone();
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut p = *state.lock().unwrap();
            let done = content::burthorpe::dice_game_interface_listener::pulse(m, &player, &mut p);
            *state.lock().unwrap() = p;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn dice_close_callback(
        &mut self,
        _: &NodeHandle,
    ) -> Result<Option<content::burthorpe::harold_dialogue::Resume<Self>>> {
        let key = content::burthorpe::harold_dialogue::DICE_CLOSE;
        self.emit(
            "ContentAPI.getAttribute",
            vec![json!(0), json!(key), J::Null],
        )?;
        // Only HaroldDialogueFile stores one; the dice game's corpus has none.
        Ok(None)
    }
}

/// Harold's tasks and dice callback (the quest kit's runTask, NPC and
/// ContentAPIContent stand-ins; HaroldDialogueFile).
impl content::burthorpe::harold_dialogue::Host for Model {
    fn harold_run_task(
        &mut self,
        npc: &usize,
        delay: i32,
        task: content::burthorpe::harold_dialogue::Task<Self>,
    ) -> Result<()> {
        self.emit("runTask", vec![json!(["npc", npc]), json!(delay), json!(1)])?;
        let f: KeptFn = std::sync::Arc::new(move |m: &mut Model| {
            content::burthorpe::harold_dialogue::run_task(m, task.clone())
        });
        kept(self, |k| k.tasks.push(f));
        Ok(())
    }
    fn harold_set_walks(&mut self, npc: &usize, walks: bool) -> Result<()> {
        self.emit("setWalks", vec![json!(npc), json!(walks)])
    }
    fn harold_graphics_at(&mut self, npc: &usize, id: i32, _: i32) -> Result<()> {
        self.emit("npcLocation", vec![json!(npc)])?;
        let at = self
            .source
            .get("npcAt")
            .cloned()
            .unwrap_or(json!([2906, 3537, 0]));
        self.emit("graphicsSend", vec![json!(id), at])
    }
    fn harold_set_dice_close(
        &mut self,
        _: &NodeHandle,
        callback: content::burthorpe::harold_dialogue::Resume<Self>,
    ) -> Result<()> {
        let key = content::burthorpe::harold_dialogue::DICE_CLOSE;
        self.emit(
            "ContentAPI.setAttribute",
            vec![json!(0), json!(key), json!("fn")],
        )?;
        self.store_attribute(key, Some(json!("fn")));
        let f: KeptFn = std::sync::Arc::new(move |m: &mut Model| {
            content::burthorpe::harold_dialogue::resume(m, callback.clone())
        });
        kept(self, |k| k.attributes.insert(key.into(), f));
        Ok(())
    }
    fn harold_open_dice(&mut self, p: &NodeHandle) -> Result<()> {
        content::Services::api_open_interface(self, p, content::burthorpe::harold_dialogue::DICE)
    }
    fn harold_player_name(&mut self, _: &NodeHandle) -> Result<String> {
        Ok("Player0".into())
    }
}

/// Reldo's AchievementDiary statics (his overlay's AchievementDiary): recorded
/// with the type and level, answered from the case's flags.
impl content::varrock::reldo_dialogue::Host for Model {
    fn reldo_varrock_diary(
        &mut self,
        _: &NodeHandle,
        call: content::varrock::reldo_dialogue::DiaryCall,
    ) -> Result<bool> {
        use content::varrock::reldo_dialogue::DiaryCall;
        let (name, flag) = match call {
            DiaryCall::CanClaim => ("diaryCanClaim", "diaryCanClaim"),
            DiaryCall::CanReplace => ("diaryCanReplace", "diaryCanReplace"),
            DiaryCall::FlagRewarded => ("diaryFlagRewarded", "diaryFlag"),
            DiaryCall::GrantReplacement => ("diaryGrantReplacement", "diaryGrant"),
        };
        self.emit(name, vec![json!(0), json!("VARROCK"), json!(1)])?;
        Ok(self.source[flag] == json!(true))
    }
}

/// The goblin generals: the kit's Repository.findNPC (the first NPC of the
/// case's list with the id) and EmoteManager.unlock.
impl content::goblinvillage::goblin_general_dialogue::Host for Model {
    fn general_find_npc(&mut self, id: i32) -> Result<Option<usize>> {
        self.emit("findNpc", vec![json!(id)])?;
        Ok(self.npc_ids().iter().position(|&n| n == id))
    }
    fn general_unlock_emote(
        &mut self,
        _: &NodeHandle,
        emote: content::goblinvillage::goblin_general_dialogue::GoblinEmote,
    ) -> Result<()> {
        use content::goblinvillage::goblin_general_dialogue::GoblinEmote;
        let name = match emote {
            GoblinEmote::Bow => "GOBLIN_BOW",
            GoblinEmote::Salute => "GOBLIN_SALUTE",
        };
        self.emit("emoteUnlock", vec![json!(0), json!(name)])
    }
}

impl content::varrock::gertrude_dialogue::Host for Model {
    /// The content kit's FamiliarManager (stand-ins/content/global/skill/
    /// summoning): each call recorded with the player's oid, answered from
    /// the case's `familiar` ("none", "familiar", "pet") and `petItem`.
    fn has_familiar(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("hasFamiliar", vec![json!(0)])?;
        Ok(follower(self) != "none")
    }
    fn has_pet(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("hasPet", vec![json!(0)])?;
        Ok(follower(self) == "pet")
    }
    fn get_familiar(
        &mut self,
        _: &NodeHandle,
    ) -> Result<content::varrock::gertrude_dialogue::Follower> {
        use content::varrock::gertrude_dialogue::Follower;
        self.emit("getFamiliar", vec![json!(0)])?;
        Ok(match follower(self).as_str() {
            "pet" => Follower::Pet,
            "familiar" => Follower::Familiar,
            _ => Follower::None,
        })
    }
    fn pet_item_id(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("petItemId", vec![json!(0)])?;
        Ok(self.source["petItem"].as_i64().map_or(0, |v| v as i32))
    }
    fn summon(&mut self, _: &NodeHandle, item: i32, pet: bool, delete: bool) -> Result<()> {
        self.emit(
            "summon",
            vec![json!(0), json!(item), json!(pet), json!(delete)],
        )
    }
    /// Entity's `face(entity)` (the dialogue-dsl stand-in): "face" with the
    /// NPC's oid.
    fn npc_face(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit("face", vec![json!(npc)])
    }
}
/// The case's `familiar`: "none" when it gives none.
fn follower(model: &Model) -> String {
    model.source["familiar"]
        .as_str()
        .unwrap_or("none")
        .to_string()
}

/// GertrudesCatDialogue's pulses: the content kit's PulseManager records
/// `pulseRun` (the player's oid, the delay) and the quest kit's Pulser
/// `submitPulse` (the delay); both keep the pulse for the `pulse` action, in
/// the order given.
impl content::varrock::gertrudes_cat_dialogue::Host for Model {
    fn cat_pulse_run(
        &mut self,
        _: &NodeHandle,
        pulse: content::varrock::gertrudes_cat_dialogue::CatPulse<Self>,
    ) -> Result<()> {
        self.emit("pulseRun", vec![json!(0), json!(1)])?;
        let state = std::sync::Mutex::new(pulse);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut pulse = state.lock().unwrap();
            content::varrock::gertrudes_cat_dialogue::pulse(m, &mut pulse)
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn cat_submit_end(&mut self, _: &NodeHandle, plugin: d::Plugin<Self>) -> Result<()> {
        self.emit("submitPulse", vec![json!(7)])?;
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            content::varrock::gertrudes_cat_dialogue::end_pulse(m, &plugin)
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
}

/// Redbeard Frank's AchievementDiary statics (his overlay's
/// AchievementDiary): recorded with the type and level, answered from the
/// case's flags.
impl content::portsarim::redbeard_frank_dialogue::Host for Model {
    fn frank_falador_diary(
        &mut self,
        _: &NodeHandle,
        call: content::portsarim::redbeard_frank_dialogue::DiaryCall,
        level: i32,
    ) -> Result<bool> {
        use content::portsarim::redbeard_frank_dialogue::DiaryCall;
        let (name, flag) = match call {
            DiaryCall::CanReplace => ("diaryCanReplace", "diaryCanReplace"),
            DiaryCall::HasClaimed => ("diaryHasClaimed", "diaryHasClaimed"),
            DiaryCall::HasCompleted => ("diaryHasCompleted", "diaryHasCompleted"),
            DiaryCall::FlagRewarded => ("diaryFlagRewarded", "diaryFlag"),
            DiaryCall::GrantReplacement => ("diaryGrantReplacement", "diaryGrant"),
        };
        self.emit(name, vec![json!(0), json!("FALADOR"), json!(level)])?;
        Ok(self.source[flag] == json!(true))
    }
}

/// PiratesTreasurePlugin's calls as Redbeard Frank's overlay records them:
/// the dialogue-dsl ItemDefinition's handler puts and the kit's
/// DigSpadeHandler (kept for the `itemOption` and `dig` actions), QuestData's
/// gardenerAttack (the case's flag), Morgan's NPC's setAttribute, the quest
/// kit NPC's init and combat pulse, and the kit's HintIconManager.
impl content::portsarim::pirates_treasure_plugin::Host for Model {
    fn pt_put_item_option_handler(
        &mut self,
        id: i32,
        key: &str,
        class: &'static str,
    ) -> Result<()> {
        let simple = class.rsplit('.').next().unwrap_or(class);
        self.emit("itemDef", vec![json!(id)])?;
        self.emit("handlerPut", vec![json!(id), json!(key), json!(simple)])?;
        self.kit
            .insert(format!("itemHandler:{id}:{key}"), json!(class));
        Ok(())
    }
    fn pt_register_dig(&mut self, at: [i32; 3], class: &'static str) -> Result<bool> {
        let action = content::portsarim::pirates_treasure_plugin::DIG_SIMPLE_NAME;
        self.emit("digRegister", vec![json!(at), json!(action)])?;
        let key = format!("dig:{}:{}:{}", at[0], at[1], at[2]);
        if self.kit.contains_key(&key) {
            return Ok(false);
        }
        self.kit.insert(key, json!(class));
        Ok(true)
    }
    fn pt_gardener_attack(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("gardenerAttack", vec![json!(0)])?;
        Ok(self.source["gardenerAttack"] == json!(true))
    }
    fn pt_npc_set_target(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit(
            "npcSetAttribute",
            vec![json!(npc), json!("target"), json!("Player")],
        )
    }
    fn pt_npc_init(&mut self, npc: &usize) -> Result<()> {
        let id = content::portsarim::pirates_treasure_plugin::GARDENER;
        self.emit("npcInit", vec![json!(npc), json!(id)])
    }
    fn pt_npc_attack(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        let id = content::portsarim::pirates_treasure_plugin::GARDENER;
        self.emit("npcProperties", vec![json!(npc), json!(id)])?;
        self.emit("combatAttack", vec![json!(npc), json!("Player")])
    }
    /// The overlay InterfaceManager's "openComponent" of the static
    /// MESSAGE_COMPONENT: built once, when PiratesTreasure first loads in the
    /// JVM, as that case's second Component (ref 1), so it is in no case's
    /// own component list.
    fn pt_open_message(&mut self, player: &NodeHandle) -> Result<()> {
        d::Host::manager(self, player)?;
        let id = content::portsarim::pirates_treasure_plugin::MESSAGE_COMPONENT;
        self.emit(
            "openComponent",
            vec![json!(0), json!(id), json!(1), json!(false)],
        )
    }
    fn pt_hint_icon(&mut self, _: &NodeHandle, npc: &usize) -> Result<i32> {
        self.emit("hintIcon", vec![json!(0), json!(["npc", npc])])?;
        Ok(0)
    }
}

/// The GlobalData fields of the Luthas, Wydin and banana crate overlays
/// (luthasTask, karamjaBananas, wydinEmployee): "globalGet"/"globalSet" with
/// the field's name, from the case's value, then what the case wrote.
impl content::karamja::luthas_dialogue::Host for Model {
    fn global_get(
        &mut self,
        _: &NodeHandle,
        field: content::karamja::luthas_dialogue::Global,
    ) -> Result<i32> {
        let (name, boolean) = global_field(field);
        self.emit("globalGet", vec![json!(name)])?;
        let key = format!("global:{name}");
        let v = match self.kit.get(&key) {
            Some(v) => v.clone(),
            None => self.source[name].clone(),
        };
        Ok(if boolean {
            (v == json!(true)) as i32
        } else {
            v.as_i64().unwrap_or(0) as i32
        })
    }
    fn global_set(
        &mut self,
        _: &NodeHandle,
        field: content::karamja::luthas_dialogue::Global,
        value: i32,
    ) -> Result<()> {
        let (name, boolean) = global_field(field);
        let v = if boolean {
            json!(value != 0)
        } else {
            json!(value)
        };
        self.emit("globalSet", vec![json!(name), v.clone()])?;
        self.kit.insert(format!("global:{name}"), v);
        Ok(())
    }
}
fn global_field(field: content::karamja::luthas_dialogue::Global) -> (&'static str, bool) {
    use content::karamja::luthas_dialogue::Global;
    match field {
        Global::LuthasTask => ("luthasTask", true),
        Global::KaramjaBananas => ("karamjaBananas", false),
        Global::WydinEmployee => ("wydinEmployee", true),
    }
}

/// PortSarimPlugin's pulse hand-off (the quest kit's Pulser: "submitPulse"
/// with the delay, the pulse kept for the case's pulse action) and the
/// player's location (dialogue-dsl's recorded getLocation).
impl content::portsarim::port_sarim_plugin::Host for Model {
    fn psp_submit_pulse(
        &mut self,
        player: &NodeHandle,
        pulse: content::portsarim::port_sarim_plugin::SarimPulse,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let player = player.clone();
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            content::portsarim::port_sarim_plugin::pulse(m, &player, pulse)
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn psp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        let (x, y, z) = rs09_server::world::dialogue_dsl::Host::location(self, player)?
            .ok_or(d::Error::Null)?;
        Ok([x, y, z])
    }
}

/// WydinDoorPlugin's handleAutowalkDoor (this port's ContentAPI overlay):
/// "handleAutowalkDoor" with the player, the door's id and location.
impl content::portsarim::wydin_dialogue::Host for Model {
    fn wydin_autowalk_door(&mut self, _: &NodeHandle, door: &content::SceneryRef) -> Result<()> {
        self.emit(
            "handleAutowalkDoor",
            vec![json!(0), json!(door.id), json!(door.at)],
        )
    }
}

/// Professor Oddenstein's machine: Ernest the Chicken's overlay NPC
/// (faceLocation recorded "faceLocation", getLocation "npcLocation" answered
/// from the case's "npcAt", setAttribute "npcSetAttribute"), its Projectile
/// ("projectileCreate"), Player.lock() ("lockForever") and the quest kit's
/// Pulser ("submitPulse", the pulse kept for the pulse action).
impl content::wiztower::wizard_mizgog_dialogue::Host for Model {
    fn mz_npc_face_location(&mut self, npc: &usize, at: [i32; 3]) -> Result<()> {
        self.emit("faceLocation", vec![json!(npc), json!(at)])
    }
    fn mz_submit_finish_pulse(&mut self, player: &NodeHandle) -> Result<()> {
        self.emit(
            "submitPulse",
            vec![json!(
                content::wiztower::wizard_mizgog_dialogue::FINISH_DELAY
            )],
        )?;
        let player = player.clone();
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            content::wiztower::wizard_mizgog_dialogue::finish_pulse(m, &player)
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
}

/// Traiborn's closet: SceneryBuilder.add recorded "sceneryAdd" with the id,
/// location, type and rotation, remove "sceneryRemove" with the id and
/// location; the closet pulse kept for the pulse action ("submitPulse" with
/// its delay, 1).
impl content::varrock::traiborn_dialogue::Host for Model {
    fn tb_scenery_add(&mut self, o: content::varrock::traiborn_dialogue::Closet) -> Result<()> {
        self.emit(
            "sceneryAdd",
            vec![json!(o.id), json!(o.at), json!(o.kind), json!(o.rotation)],
        )
    }
    fn tb_scenery_remove(&mut self, o: content::varrock::traiborn_dialogue::Closet) -> Result<()> {
        self.emit("sceneryRemove", vec![json!(o.id), json!(o.at)])
    }
    fn tb_submit_pulse(
        &mut self,
        pulse: content::varrock::traiborn_dialogue::ClosetPulse<usize>,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let state = std::sync::Mutex::new(pulse);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut p = state.lock().unwrap().clone();
            let done = content::varrock::traiborn_dialogue::closet_pulse(m, &mut p);
            *state.lock().unwrap() = p;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
}

/// Sir Prysin's Silverlight pulse over the sir-prysin-dialogue overlay
/// (the Properties' "teleportLocation", the NPC's "npcLocation" answered
/// from "npcAt", lock/unlock recorded "lockForever"/"unlock" for the player
/// and "npcLock"/"npcUnlock" for the NPC, the walking queue's and pulse
/// manager's resets, Entity.face's "face" and the NPC's "npcTransform"),
/// the pulse kept for the pulse action.
impl content::varrock::sir_prysin_dialogue::Host for Model {
    fn sp_teleport(&mut self, entity: content::Actor<'_, usize>, at: [i32; 3]) -> Result<()> {
        match entity {
            content::Actor::Player(_) => self.emit("teleportLocation", vec![json!(0), json!(at)]),
            content::Actor::Npc(n) => {
                let id = self.npc_ids()[*n];
                self.emit("npcProperties", vec![json!(n), json!(id)])?;
                self.emit("teleportLocation", vec![json!(n), json!(at)])
            }
        }
    }
    fn sp_npc_location(&mut self, npc: &usize) -> Result<[i32; 3]> {
        content::draynor::professor_oddenstein_dialogue::Host::od_npc_location(self, npc)
    }
    fn sp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        let at = rs09_server::world::dialogue_dsl::Host::location(self, player)?
            .ok_or(rs09_server::world::dialogue::Error::Null)?;
        Ok([at.0, at.1, at.2])
    }
    fn sp_lock(&mut self, entity: content::Actor<'_, usize>) -> Result<()> {
        match entity {
            content::Actor::Player(_) => self.emit("lockForever", vec![json!(0)]),
            content::Actor::Npc(n) => self.emit("npcLock", vec![json!(n)]),
        }
    }
    fn sp_unlock(&mut self, entity: content::Actor<'_, usize>) -> Result<()> {
        match entity {
            content::Actor::Player(_) => self.emit("unlock", vec![json!(0)]),
            content::Actor::Npc(n) => self.emit("npcUnlock", vec![json!(n)]),
        }
    }
    fn sp_npc_walk_reset(&mut self, npc: &usize) -> Result<()> {
        self.emit("walkingQueue", vec![json!(npc)])?;
        self.emit("walkReset", vec![json!(npc)])
    }
    fn sp_npc_pulse_clear(&mut self, npc: &usize) -> Result<()> {
        self.emit("pulseManager", vec![json!(npc)])?;
        self.emit("pulseClear", vec![json!(npc)])
    }
    fn sp_player_face(&mut self, _: &NodeHandle, _: &usize) -> Result<()> {
        self.emit("face", vec![json!(0)])
    }
    fn sp_npc_transform(&mut self, npc: &usize, id: i32) -> Result<()> {
        self.emit("npcTransform", vec![json!(npc), json!(id)])?;
        self.set_npc_id(*npc, id);
        Ok(())
    }
    fn sp_submit_pulse(
        &mut self,
        _: &NodeHandle,
        pulse: content::varrock::sir_prysin_dialogue::SilverlightPulse<Self>,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let state = std::sync::Mutex::new(pulse);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut p = state.lock().unwrap().clone();
            let done = content::varrock::sir_prysin_dialogue::silverlight_pulse(m, &mut p);
            *state.lock().unwrap() = p;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
}

/// DemonSlayerPlugin's attack (the overlay's Properties' "combatAttack"),
/// DSlayerDrainPlugin's handler (the overlay's UseWithHandler.addHandler,
/// OBJECT_TYPE 2, kept for the useWith action with the bucket of water) and
/// the saved poured flag (the overlay's QuestData.getDemonSlayer: the case's
/// "demonSlayer", else both false, written in place).
impl content::varrock::demon_slayer_plugin::Host for Model {
    fn dp_attack(&mut self, _: &NodeHandle, npc: &usize) -> Result<()> {
        self.emit("combatAttack", vec![json!(0), json!(["npc", npc])])
    }
    fn dp_add_drain_handler(&mut self) -> Result<()> {
        use content::varrock::demon_slayer_plugin::{BUCKET_OF_WATER, DRAIN_CLASS, DRAIN_ID};
        self.emit(
            "addHandler",
            vec![json!(DRAIN_ID), json!(2), json!(DRAIN_CLASS)],
        )?;
        self.kit.insert(
            format!("useHandler:{DRAIN_ID}"),
            json!([DRAIN_CLASS, [BUCKET_OF_WATER]]),
        );
        Ok(())
    }
    fn dp_poured(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("demonSlayer", vec![json!(0)])?;
        Ok(self.demon_slayer_flags()[0])
    }
    fn dp_set_poured(&mut self, _: &NodeHandle, value: bool) -> Result<()> {
        self.emit("demonSlayer", vec![json!(0)])?;
        let mut flags = self.demon_slayer_flags();
        flags[0] = value;
        self.kit.insert("demonSlayer".into(), json!(flags));
        Ok(())
    }
}

impl Model {
    /// The overlay QuestData's `getDemonSlayer()` array of the case world.
    fn demon_slayer_flags(&self) -> [bool; 2] {
        if let Some(v) = self.kit.get("demonSlayer") {
            return serde_json::from_value(v.clone()).unwrap();
        }
        let mut flags = [false; 2];
        if let Some(v) = self.source["demonSlayer"].as_array() {
            for (f, b) in flags.iter_mut().zip(v) {
                *f = b == &json!(true);
            }
        }
        flags
    }
}

impl content::draynor::professor_oddenstein_dialogue::Host for Model {
    fn od_npc_face_location(&mut self, npc: &usize, at: [i32; 3]) -> Result<()> {
        self.emit("faceLocation", vec![json!(npc), json!(at)])
    }
    fn od_projectile_create(
        &mut self,
        npc: &usize,
        victim: Option<&usize>,
        values: [i32; 7],
    ) -> Result<()> {
        let mut args = vec![json!(npc), json!(victim)];
        args.extend(values.iter().map(|v| json!(v)));
        self.emit("projectileCreate", args)
    }
    fn od_npc_location(&mut self, npc: &usize) -> Result<[i32; 3]> {
        self.emit("npcLocation", vec![json!(npc)])?;
        let at = self.source.get("npcAt").and_then(|v| v.as_array()).cloned();
        Ok(match at {
            Some(a) => {
                let n = |i: usize| a.get(i).and_then(J::as_i64).unwrap_or(0) as i32;
                [n(0), n(1), n(2)]
            }
            None => [2906, 3537, 0],
        })
    }
    fn od_npc_set_target(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit(
            "npcSetAttribute",
            vec![json!(npc), json!("target"), json!("Player")],
        )
    }
    fn od_lock_forever(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("lockForever", vec![json!(0)])
    }
    fn od_submit_pulse(
        &mut self,
        player: &NodeHandle,
        npc: &usize,
        chicken: Option<usize>,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let (player, npc) = (player.clone(), *npc);
        let counter = std::sync::Mutex::new(0);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut c = *counter.lock().unwrap();
            let done = content::draynor::professor_oddenstein_dialogue::pulse(
                m,
                &player,
                &npc,
                chicken.as_ref(),
                &mut c,
            );
            *counter.lock().unwrap() = c;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
}

/// Draynor Manor's plugins (DraynorManorPlugin, ErnestTheChickenPlugin with
/// LeverZone) over Ernest the Chicken's overlay: the climbs, agility walks,
/// SceneryBuilder's replace/remove/add, Pathfinder, getSecondDoor (the
/// case's "secondDoor"), manualHit, the player's LeverCacheExtension and
/// the saved levers (the case's "draynorLevers", else all true), and the
/// zone's configuration (kept for the zone action).
impl content::draynor::draynor_manor_plugin::Host for Model {
    fn dm_climb(&mut self, _: &NodeHandle, a: i32, to: [i32; 3]) -> Result<()> {
        self.emit("climb", vec![json!(0), anim(Anim::new(a)), json!(to)])
    }
    fn dm_agility_walk(
        &mut self,
        _: &NodeHandle,
        course: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
    ) -> Result<()> {
        let args = vec![
            json!(course),
            json!(start),
            json!(end),
            json!(animation),
            json!(0.0),
            J::Null,
        ];
        self.emit("agilityWalk", args)
    }
    fn dm_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        let at = rs09_server::world::dialogue_dsl::Host::location(self, player)?
            .ok_or(rs09_server::world::dialogue::Error::Null)?;
        Ok([at.0, at.1, at.2])
    }
    fn dm_region_object(&mut self, at: [i32; 3]) -> Result<Option<content::SceneryRef>> {
        self.emit("getObject", vec![json!(at)])?;
        let objects = self.source["objects"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(objects.iter().find_map(|o| {
            let n = |i: usize| o[i].as_i64().unwrap() as i32;
            ([n(1), n(2), n(3)] == at).then(|| content::SceneryRef { id: n(0), at })
        }))
    }
    fn dm_replace(
        &mut self,
        object: &content::SceneryRef,
        with: content::draynor::draynor_manor_plugin::Replacement,
        ticks: i32,
    ) -> Result<()> {
        let args = vec![
            json!(object.id),
            json!(object.at),
            json!(with.id),
            json!(with.rotation),
            json!(with.at),
            json!(with.charge),
            json!(ticks),
        ];
        self.emit("sceneryReplaceFor", args)
    }
    fn dm_remove(&mut self, object: Option<&content::SceneryRef>) -> Result<()> {
        self.emit(
            "sceneryRemove",
            vec![json!(object.map(|o| o.id)), json!(object.map(|o| o.at))],
        )
    }
    fn dm_add(&mut self, id: i32, at: [i32; 3]) -> Result<()> {
        self.emit("sceneryAdd", vec![json!(id), json!(at)])
    }
    fn dm_path_walk(&mut self, _: &NodeHandle, to: [i32; 3]) -> Result<()> {
        self.emit("pathFind", vec![json!(0), json!(to)])?;
        self.emit("pathWalk", vec![json!(0)])
    }
    fn dm_face_location(&mut self, _: &NodeHandle, at: [i32; 3]) -> Result<()> {
        self.emit("faceLocation", vec![json!(0), json!(at)])
    }
    fn dm_second_door(
        &mut self,
        object: &content::SceneryRef,
        _: &NodeHandle,
    ) -> Result<Option<content::SceneryRef>> {
        self.emit("secondDoor", vec![json!(object.id), json!(object.at)])?;
        let Some(s) = self.source["secondDoor"].as_array() else {
            return Ok(None);
        };
        let n = |i: usize| s[i].as_i64().unwrap() as i32;
        Ok(Some(content::SceneryRef {
            id: n(0),
            at: [n(1), n(2), n(3)],
        }))
    }
    fn dm_submit_pulse(
        &mut self,
        player: &NodeHandle,
        pulse: content::draynor::draynor_manor_plugin::ManorPulse,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])?;
        let player = player.clone();
        let state = std::sync::Mutex::new(pulse);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut p = *state.lock().unwrap();
            let done = content::draynor::draynor_manor_plugin::pulse(m, &player, &mut p);
            *state.lock().unwrap() = p;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn dm_manual_hit(&mut self, _: &NodeHandle, hit: i32) -> Result<()> {
        self.emit(
            "manualHit",
            vec![json!(0), json!(0), json!(hit), json!("NORMAL")],
        )
    }
    fn dm_lever_extension(&mut self, _: &NodeHandle) -> Result<Option<[bool; 6]>> {
        self.emit("getExtension", vec![json!(0), json!("LeverCacheExtension")])?;
        Ok(self
            .kit
            .get("dmLevers")
            .map(|v| serde_json::from_value(v.clone()).unwrap()))
    }
    fn dm_add_lever_extension(&mut self, _: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        self.emit("addExtension", vec![json!(0), json!("LeverCacheExtension")])?;
        self.kit.insert("dmLevers".into(), json!(levers));
        Ok(())
    }
    fn dm_levers(&mut self, _: &NodeHandle) -> Result<[bool; 6]> {
        Ok(self
            .kit
            .get("dmLevers")
            .map_or([false; 6], |v| serde_json::from_value(v.clone()).unwrap()))
    }
    fn dm_store_levers(&mut self, _: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        self.kit.insert("dmLevers".into(), json!(levers));
        Ok(())
    }
    fn dm_saved_levers(&mut self, _: &NodeHandle) -> Result<[bool; 6]> {
        self.emit("draynorLevers", vec![json!(0)])?;
        if let Some(v) = self.kit.get("draynorLevers") {
            return Ok(serde_json::from_value(v.clone()).unwrap());
        }
        let mut levers = [true; 6];
        if let Some(v) = self.source["draynorLevers"].as_array() {
            for (l, b) in levers.iter_mut().zip(v) {
                *l = b == &json!(true);
            }
        }
        Ok(levers)
    }
    fn dm_store_saved_levers(&mut self, _: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        self.kit.insert("draynorLevers".into(), json!(levers));
        Ok(())
    }
    fn dm_configure_lever_zone(&mut self) -> Result<()> {
        use content::draynor::draynor_manor_plugin as dm;
        self.emit("zoneConfigure", vec![json!(dm::LEVER_ZONE)])?;
        self.kit.insert("zone".into(), json!(dm::LEVER_CLASS));
        self.emit(
            "registerRegion",
            vec![json!(dm::LEVER_ZONE), json!(dm::LEVER_REGION)],
        )
    }
}

/// FishfoodPlugin's registrations (the overlay's UseWithHandler.addHandler,
/// ITEM_TYPE 0, kept for the useItem action) and its pulse on the content
/// kit's PulseManager ("pulseRun", kept for the pulse action).
impl content::global::fishfood_plugin::Host for Model {
    fn ff_add_handler(&mut self, with: i32) -> Result<()> {
        use content::global::fishfood_plugin as ff;
        self.emit("addHandler", vec![json!(with), json!(0), json!(ff::CLASS)])?;
        let key = format!("useItemHandler:{with}");
        let mut list = self.kit.get(&key).cloned().unwrap_or(json!([]));
        list.as_array_mut()
            .unwrap()
            .push(json!([ff::CLASS, ff::usables()]));
        self.kit.insert(key, list);
        Ok(())
    }
    fn ff_pulse_run(
        &mut self,
        player: &NodeHandle,
        used: i32,
        with: i32,
        product: Option<i32>,
    ) -> Result<()> {
        self.emit("pulseRun", vec![json!(0), json!(1)])?;
        let player = player.clone();
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            content::global::fishfood_plugin::pulse(m, &player, used, with, product)
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn ff_message_null(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("dispatch", vec![json!(0)])?;
        self.emit("dmessage", vec![json!(0), J::Null])
    }
}

/// Shield of Arrav's ShieldArravPlugin and CertificatePlugin (Black Knights'
/// Fortress's overlay, oracle/weapons-master-dialogue/stand-ins): the
/// crossbow's take casts the kit's Item to a GroundItem (a
/// ClassCastException before PickupHandler.take), and CertificatePlugin's
/// handler is kept for the useItem action.
impl content::varrock::shield_arrav_plugin::Host for Model {
    /// The static MESSAGE_COMPONENT is made when the class first loads in
    /// a JVM: the generator runs the designed cases in one and the failure
    /// cases in another, so the first case of each phase to register the
    /// plugin lists it (as its second Component, ref 1).
    fn arrav_load_class(&mut self) -> Result<()> {
        thread_local! {
            static LOADED: std::cell::Cell<[bool; 2]> = const { std::cell::Cell::new([false; 2]) };
        }
        let phase = usize::from(self.source["onlyLast"] == json!(true));
        let mut loaded = LOADED.with(|l| l.get());
        if !loaded[phase] {
            loaded[phase] = true;
            LOADED.with(|l| l.set(loaded));
            self.new_component(content::varrock::shield_arrav_plugin::REPORT_INTERFACE);
        }
        Ok(())
    }
    /// The overlay NPC's isInvisible: a case NPC is made visible.
    fn arrav_npc_invisible(&mut self, npc: &usize) -> Result<bool> {
        let id = self.npc_ids()[*npc];
        self.emit("npcInvisible", vec![json!(npc), json!(id)])?;
        Ok(false)
    }
    fn arrav_open_report(&mut self, player: &NodeHandle) -> Result<()> {
        d::Host::manager(self, player)?;
        let id = content::varrock::shield_arrav_plugin::REPORT_INTERFACE;
        self.emit(
            "openComponent",
            vec![json!(0), json!(id), json!(1), json!(false)],
        )
    }
    fn arrav_take_crossbow(&mut self, _: &NodeHandle) -> Result<bool> {
        Err(rs09_server::world::dialogue::Error::Cast)
    }
    fn arrav_add_certificate_handler(&mut self) -> Result<()> {
        use content::varrock::{shield_arrav_plugin as sap, shield_of_arrav as soa};
        let with = soa::BLACKARM_CERTIFICATE;
        self.emit(
            "addHandler",
            vec![json!(with), json!(0), json!(sap::CERTIFICATE_CLASS)],
        )?;
        let key = format!("useItemHandler:{with}");
        let mut list = self.kit.get(&key).cloned().unwrap_or(json!([]));
        list.as_array_mut()
            .unwrap()
            .push(json!([sap::CERTIFICATE_CLASS, [soa::PHOENIX_CERTIFICATE]]));
        self.kit.insert(key, list);
        Ok(())
    }
}

// content-scaffold: recording hosts

/// The quest kit's RandomFunction (its nested Math), Container (isEmpty,
/// itemCount, BankContainer's openDepositBox) and ContentAPI (dumpContainer,
/// hasIronmanRestriction) stand-ins.
impl content::rellekka::peer_the_seer_dialogue::Host for Model {
    fn peer_math_random(&mut self) -> Result<f64> {
        self.emit("Math.random", vec![])?;
        let next = self
            .source
            .get_mut("mathDraws")
            .and_then(J::as_array_mut)
            .filter(|draws| !draws.is_empty())
            .map(|draws| draws.remove(0));
        Ok(next.and_then(|v| v.as_f64()).unwrap_or(0.0))
    }
    fn peer_container_is_empty(&mut self, _: &NodeHandle, c: Container) -> Result<bool> {
        let k = kind(self, c);
        self.emit("isEmpty", vec![json!(k)])?;
        Ok(free(self, k)? == capacity(k))
    }
    fn peer_item_count(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        let k = kind(self, c);
        self.emit("itemCount", vec![json!(k)])?;
        Ok((capacity(k) - free(self, k)?) as i32)
    }
    fn peer_dump_container(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        let k = kind(self, c);
        self.emit("dumpContainer", vec![json!(0), json!(k)])?;
        if self.source["bank"]["dumpFails"] == json!(true) {
            return Ok(0);
        }
        let n = capacity(k) - free(self, k)?;
        items(self, k);
        self.kit
            .insert(format!("everyday:{k}"), J::Object(Default::default()));
        Ok(n as i32)
    }
    fn peer_open_deposit_box(&mut self, _: &NodeHandle) -> Result<()> {
        let k = kind(self, Container::Bank);
        self.emit("openDepositBox", vec![json!(k)])
    }
    fn peer_ultimate_ironman(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("ironman", vec![json!(0), json!("ULTIMATE")])?;
        Ok(self.source["bank"]["uim"] == json!(true))
    }
}

/// Black Knights' Fortress's handlers (the quest's overlay: ClimbActionHandler's
/// climbLadder, the Pulser, Player.lock/unlock, ContentAPI allInEquipment).
impl content::falador::bk_fortress_plugin::Host for Model {
    fn bk_climb_ladder(
        &mut self,
        _: &NodeHandle,
        ladder: &content::SceneryRef,
        option: &str,
    ) -> Result<()> {
        let args = vec![json!(0), json!(ladder.id), json!(ladder.at), json!(option)];
        self.emit("climbLadder", args)
    }
    fn bk_all_in_equipment(&mut self, player: &NodeHandle, ids: &[i32]) -> Result<bool> {
        for &id in ids {
            if !content::Services::api_in_equipment(self, player, id, 1)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn bk_node_item(&mut self, _: i32) -> Result<usize> {
        self.last_item()
            .ok_or(rs09_server::world::dialogue::Error::Null)
    }
    fn bk_submit_pulse(
        &mut self,
        player: &NodeHandle,
        pulse: content::falador::bk_fortress_plugin::BkPulse,
    ) -> Result<()> {
        let delay = match pulse {
            content::falador::bk_fortress_plugin::BkPulse::Listen => 2,
            _ => 1,
        };
        self.emit("submitPulse", vec![json!(delay)])?;
        let player = player.clone();
        let state = std::sync::Mutex::new(pulse);
        let f: KeptPulse = std::sync::Arc::new(move |m: &mut Model| {
            let mut p = *state.lock().unwrap();
            let done = content::falador::bk_fortress_plugin::pulse(m, &player, &mut p);
            *state.lock().unwrap() = p;
            done
        });
        kept(self, |k| k.pulses.push(f));
        Ok(())
    }
    fn bk_lock(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("lockForever", vec![json!(0)])
    }
    fn bk_unlock(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("unlock", vec![json!(0)])
    }
    /// The overlay's UseWithHandler.addHandler (OBJECT_TYPE 2), kept for
    /// the useWith action with both allowed cabbages.
    fn bk_add_use_handler(&mut self) -> Result<()> {
        use content::falador::bk_fortress_plugin::{CABBAGE, CABBAGE_CLASS, HOLE, MANOR_CABBAGE};
        self.emit(
            "addHandler",
            vec![json!(HOLE), json!(2), json!(CABBAGE_CLASS)],
        )?;
        self.kit.insert(
            format!("useHandler:{HOLE}"),
            json!([CABBAGE_CLASS, [CABBAGE, MANOR_CABBAGE]]),
        );
        Ok(())
    }
}

/// FortressGuardDialogue's local NPCs (the overlay's RegionManager) and the
/// Black Knight's attack (the overlay's Properties).
impl content::falador::fortress_guard_dialogue::Host for Model {
    fn fg_local_npcs(&mut self, player: &NodeHandle) -> Result<Vec<usize>> {
        let at = rs09_server::world::dialogue_dsl::Host::location(self, player)?
            .ok_or(rs09_server::world::dialogue::Error::Null)?;
        self.emit("localNpcs", vec![json!([at.0, at.1, at.2])])?;
        Ok((0..self.npc_count()).collect())
    }
    fn fg_npc_attack(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        let id = self.npc_ids()[*npc];
        self.emit("npcProperties", vec![json!(npc), json!(id)])?;
        self.emit("combatAttack", vec![json!(npc), json!("Player")])
    }
}

/// The injured Jossik's combat check and cutscenes (the Horror from the Deep stand-ins,
/// oracle/horror-from-the-deep-kit; the player's oid is 0).
impl content::lighthouse::jossik_lighthouse_dialogue::Host for Model {
    fn jossik_in_combat(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("inCombat", vec![json!(0)])?;
        Ok(self.source["inCombat"] == json!(true))
    }
    fn dagannoth_cutscene(&mut self, _: &NodeHandle, boss: bool) -> Result<()> {
        let name = if boss {
            "DagannothBossCutscene.start"
        } else {
            "DagannothCutscene.start"
        };
        self.emit(name, vec![json!(0)])
    }
}

/// Jossik's god books (the Horror from the Deep kit's GlobalData members; GodBook's own Item constants are named
/// as the kit's Item stand-in names an Item: "Item <id>", recorded with ref -1; the player's oid is 0).
impl content::lighthouse::jossik_dialogue::Host for Model {
    fn jossik_god_book(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("godBook", vec![json!(0)])?;
        let set = self.kit.get("godBook").and_then(J::as_i64);
        Ok(set
            .or_else(|| self.source["godBook"].as_i64())
            .unwrap_or(-1) as i32)
    }
    fn jossik_set_god_book(&mut self, _: &NodeHandle, value: i32) -> Result<()> {
        self.emit("setGodBook", vec![json!(0), json!(value)])?;
        self.kit.insert("godBook".into(), json!(value));
        Ok(())
    }
    fn jossik_completed_god_book(&mut self, _: &NodeHandle, ordinal: usize) -> Result<bool> {
        self.emit("hasCompletedGodBook", vec![json!(0), json!(ordinal)])?;
        Ok(self.source["godBooks"]
            .as_array()
            .is_some_and(|l| l.iter().any(|v| v.as_u64() == Some(ordinal as u64))))
    }
    fn jossik_book_name(
        &mut self,
        ordinal: usize,
    ) -> Result<rs09_server::world::dialogue_dsl::Text> {
        self.emit("itemName", vec![json!(-1)])?;
        let id = content::lighthouse::jossik_dialogue::GOD_BOOKS[ordinal].book;
        Ok(rs09_server::world::dialogue_dsl::text(&format!(
            "Item {id}"
        )))
    }
}

/// GolrieDialogueFile's two `afterClose` scripts: the overlay's `queueScript` (recorded, never run: the player's
/// oid, the delay, the strength's name and persist).
impl content::kandarin::golrie_dialogue::Host for Model {
    fn golrie_queue_script(
        &mut self,
        _: &NodeHandle,
        script: content::kandarin::golrie_dialogue::GolrieScript,
    ) -> Result<()> {
        let args = vec![
            json!(0),
            json!(script.delay()),
            json!("NORMAL"),
            json!(false),
        ];
        self.emit("queueScript", args)
    }
}

impl content::ardougne::brother_omad_dialogue::Host for Model {
    /// The Kandarin quest kit's RegionManager.getNpc (oracle/kandarin-quests-kit/stand-ins): "getNpc" with the
    /// tile, the id and the distance, answered null.
    fn monks_friend_region_npc(
        &mut self,
        at: [i32; 3],
        id: i32,
        distance: i32,
    ) -> Result<Option<usize>> {
        self.emit("getNpc", vec![json!(at), json!(id), json!(distance)])?;
        Ok(None)
    }
    /// The quest kit's GameWorld.Pulser.submit(pulse): "submitPulse" with the party pulse's delay 1, never run.
    fn monks_friend_party(
        &mut self,
        _: &NodeHandle,
        _: Option<usize>,
        _: Option<usize>,
        _: bool,
    ) -> Result<()> {
        self.emit("submitPulse", vec![json!(1)])
    }
}

/// Tree Gnome Village's dialogue files (content::kandarin::tree_gnome_village_dialogues), as the Kandarin quest
/// kit's stand-ins record them: teleport ("teleport", oracle/kandarin-quests-kit/stand-ins/core/api/
/// ContentAPITreeGnome.kt), the NPC's attack ("attack", the kit's NPC), the player's location (the overlay Player's
/// "location") and the quest kit's Pulser ("submitPulse"; King Bolren's pulse reads getScenery when built).
impl content::kandarin::tree_gnome_village_dialogues::Host for Model {
    fn tgv_teleport(&mut self, _: &NodeHandle, [x, y, z]: [i32; 3]) -> Result<bool> {
        self.emit("teleport", vec![json!(0), json!([x, y, z])])?;
        Ok(true)
    }
    fn tgv_attack(&mut self, npc: &usize, _: &NodeHandle) -> Result<()> {
        self.emit("attack", vec![json!(["npc", npc]), json!(0)])
    }
    fn tgv_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        let at = rs09_server::world::dialogue_dsl::Host::location(self, player)?;
        let (x, y, z) = at.ok_or(rs09_server::world::dialogue::Error::Null)?;
        Ok([x, y, z])
    }
    fn tgv_submit_travel(&mut self, _: &NodeHandle, _: [i32; 3]) -> Result<()> {
        self.emit("submitPulse", vec![json!(0)])
    }
    fn tgv_submit_ceremony(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("getScenery", vec![json!(2543), json!(3168), json!(0)])?;
        self.emit("submitPulse", vec![json!(0)])
    }
}

/// Creature of Fenkenstrain's file services, as oracle/fenkenstrain-files records them (the player's oid is 0): the
/// topic's BookInterface stand-in's `pageSetup` ("BookInterface.pageSetup": the player, the component, the title,
/// the page sets, the pagination), the overlay Container's `containsAtLeastOneItem(id)` (with the kind; the held
/// amount), and the GardenerGhostNPC cast, which fails for the kit's plain NPCs.
impl content::morytania::fenkenstrain_files::Host for Model {
    fn cof_chimney_book(&mut self, _: &NodeHandle) -> Result<()> {
        use content::morytania::fenkenstrain_files::{CHIMNEY_BOOK_TITLE, FANCY_BOOK_3_49};
        self.emit(
            "BookInterface.pageSetup",
            vec![
                json!(0),
                json!(FANCY_BOOK_3_49),
                json!(CHIMNEY_BOOK_TITLE),
                json!(1),
                json!(true),
            ],
        )
    }
    fn cof_equipment_contains(&mut self, _: &NodeHandle, id: i32) -> Result<bool> {
        self.emit(
            "containsAtLeastOneItem",
            vec![json!("equipment"), json!(id)],
        )?;
        Ok(amount_of(self, "equipment", id) > 0)
    }
    fn cof_start_following(&mut self, _: &usize, _: &NodeHandle) -> Result<()> {
        Err(d::Error::Cast)
    }
}

/// Tears of Guthix's services, as oracle/tears-of-guthix-files records them (the player's oid is 0): the quest
/// package's clock ("now", the case's "now" or 1700000000000), the Skills patch's `getTotalXp` ("totalXp", the case's
/// "totalXp"), the recording TearsOfGuthixMinigame.startGame, ForceMovement.run with its endAnimation setter
/// (Animation.RESET's id, -1), LightCreatureBehavior.moveLightCreature (the NPC's oid and the location), the
/// patched ContentAPI forceMove (no direction) and the overlay Player's recorded `teleport`.
impl content::lumbridge::juna_dialogue::Host for Model {
    fn tog_current_time_millis(&mut self) -> Result<i64> {
        self.emit("now", vec![])?;
        Ok(self.source["now"].as_i64().unwrap_or(1_700_000_000_000))
    }
    fn tog_total_xp(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("totalXp", vec![json!(0)])?;
        self.source["totalXp"]
            .as_i64()
            .map(|v| v as i32)
            .ok_or_else(|| d::Error::Binding("the case has no totalXp".into()))
    }
    fn tog_start_game(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("TearsOfGuthixMinigame.startGame", vec![json!(0)])
    }
    fn tog_climb(&mut self, _: &NodeHandle, start: [i32; 3], destination: [i32; 3]) -> Result<()> {
        let mut args = vec![json!(0)];
        args.extend(start.iter().chain(destination.iter()).map(|v| json!(v)));
        args.extend([json!(1148), json!(1148), json!("WEST"), json!(13)]);
        self.emit("ForceMovement.run", args)?;
        self.emit("ForceMovement.endAnimation", vec![json!(-1)])
    }
    fn tog_move_light_creature(&mut self, npc: &usize, [x, y, z]: [i32; 3]) -> Result<()> {
        let args = vec![json!(npc), json!(x), json!(y), json!(z)];
        self.emit("LightCreatureBehavior.moveLightCreature", args)
    }
    fn tog_force_move(
        &mut self,
        _: &NodeHandle,
        start: [i32; 3],
        destination: [i32; 3],
        start_arrive: i32,
        destination_arrive: i32,
        anim: i32,
    ) -> Result<()> {
        let args = vec![
            json!(0),
            json!(start),
            json!(destination),
            json!(start_arrive),
            json!(destination_arrive),
            J::Null,
            json!(anim),
        ];
        self.emit("ContentAPI.forceMove", args)
    }
    fn tog_teleport(&mut self, _: &NodeHandle, [x, y, z]: [i32; 3]) -> Result<()> {
        self.emit("teleport", vec![json!(0), json!(x), json!(y), json!(z)])
    }
}

/// Nature Spirit's dialogue services, as oracle/nature-spirit-kit records them (the player's oid is 0): the overlay
/// Player's `lock(ticks)` ("lock") and `lock()` ("lockAll"), the kit's two-location `spawnProjectile`
/// ("spawnProjectileAt"), and the pulses: SickleBlessPulse reads the player's location when built, then the quest
/// kit's Pulser records "submitPulse" (delay 1), as it does CompleteSpellPulse's `Pulse(2)`; BlessingPulse and
/// Tarlock's `Pulse(4)` go to the kit's PulseManager ("pulseRun" with the delay). None is run.
impl content::morytania::nature_spirit::Host for Model {
    fn ns_lock(&mut self, _: &NodeHandle, ticks: i32) -> Result<()> {
        self.emit("lock", vec![json!(0), json!(ticks)])
    }
    fn ns_lock_all(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("lockAll", vec![json!(0)])
    }
    fn ns_projectile_at(&mut self, from: [i32; 3], to: [i32; 3], args: [i32; 6]) -> Result<()> {
        let mut l = vec![json!(from), json!(to)];
        l.extend(args.iter().map(|a| json!(a)));
        self.emit("spawnProjectileAt", l)
    }
    fn ns_submit(
        &mut self,
        player: &NodeHandle,
        pulse: content::morytania::nature_spirit::NsPulse<usize>,
    ) -> Result<()> {
        use content::morytania::nature_spirit::NsPulse as P;
        match pulse {
            P::SickleBless { .. } => {
                rs09_server::world::dialogue_dsl::Host::location(self, player)?;
                self.emit("submitPulse", vec![json!(1)])
            }
            P::CompleteSpell => self.emit("submitPulse", vec![json!(2)]),
            P::Blessing { .. } => self.emit("pulseRun", vec![json!(0), json!(1)]),
            P::TarlockSpell { .. } => self.emit("pulseRun", vec![json!(0), json!(4)]),
        }
    }
}
