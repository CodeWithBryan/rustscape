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

    // The everyday services, decided by the case (no default answers): each
    // container's items come from the case ("inventory", "bankPrimary" (or
    // "bankItems"), "bankSecondary", "equipment": id -> amount) and change
    // with every add and remove; its size is the case's "slots" (kind ->
    // slots), a stack of an id in "stackable" taking one slot and any other
    // item one slot per unit; an add needs room, a remove needs the amount.
    // "worn" (slot -> [id, amount]) is the equipment's `get`, "equipSlots"
    // (id -> slot) the definitions', "varps"/"varbits" the variables',
    // "levels"/"skills" the static/dynamic levels, "npcShops" the NPC ids
    // with a shop. A call whose answer the case does not give fails.
    fn container_add(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("add", vec![json!(c.name()), json!(id), json!(amount)])?;
        let k = kind(self, c);
        add(self, k, id, amount)
    }
    fn container_remove(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("remove", vec![json!(c.name()), json!(id), json!(amount)])?;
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
        self.emit("contains", vec![json!(c.name()), json!(id), json!(amount)])?;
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
            vec![json!(c.name()), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(amount_of(self, k, id) >= i64::from(amount))
    }
    fn container_free_slots(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        self.emit("freeSlots", vec![json!(c.name())])?;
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
            vec![json!(c.name()), json!(id), json!(amount)],
        )?;
        let k = kind(self, c);
        Ok(need(self, k, id, amount) <= free(self, k)?)
    }
    fn container_amount(&mut self, _: &NodeHandle, c: Container, id: i32) -> Result<i32> {
        self.emit("getAmount", vec![json!(c.name()), json!(id)])?;
        let k = kind(self, c);
        Ok(amount_of(self, k, id) as i32)
    }
    fn container_get(&mut self, _: &NodeHandle, c: Container, slot: i32) -> Result<Option<usize>> {
        self.emit("get", vec![json!(c.name()), json!(slot)])?;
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
        stored(self, &key.replace("/save:", ""))
    }
    fn put_attribute(&mut self, _: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        let value = attr_json(&value);
        self.emit("setAttribute", vec![json!(0), json!(key), value.clone()])?;
        self.store_attribute(&key.replace("/save:", ""), Some(value));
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
        let units = if amount == 1 || stackable(self, id) {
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
        let held = amount_of(self, "bankPrimary", id) + amount_of(self, "bankSecondary", id);
        Ok(held >= i64::from(amount))
    }
    fn api_amount_in_bank(&mut self, _: &NodeHandle, id: i32, secondary: bool) -> Result<i32> {
        let args = vec![json!(0), json!(id), json!(secondary)];
        self.emit("ContentAPI.amountInBank", args)?;
        let mut held = amount_of(self, "bankPrimary", id);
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
        Ok(need(self, "inventory", id, amount) <= free(self, "inventory")?)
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
        Ok(stored(self, &key.replace("/save:", ""))?.or(default))
    }
    fn api_set_attribute(&mut self, _: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        let value = attr_json(&value);
        self.emit(
            "ContentAPI.setAttribute",
            vec![json!(0), json!(key), value.clone()],
        )?;
        self.store_attribute(&key.replace("/save:", ""), Some(value));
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
        self.emit("ContentAPI.setVarp", args)?;
        self.kit.insert(format!("varps:{index}"), json!(value));
        Ok(())
    }
    fn get_varbit(&mut self, _: &NodeHandle, id: i32) -> Result<i32> {
        self.emit("ContentAPI.getVarbit", vec![json!(0), json!(id)])?;
        var(self, "varbits", id)
    }
    fn set_varbit(&mut self, _: &NodeHandle, id: i32, value: i32, save: bool) -> Result<()> {
        let args = vec![json!(0), json!(id), json!(value), json!(save)];
        self.emit("ContentAPI.setVarbit", args)?;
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
        self.emit("ContentAPI.sendMessage", vec![json!(0), json!(message)])
    }
    fn api_reward_xp(&mut self, _: &NodeHandle, skill: i32, amount: f64) -> Result<()> {
        let args = vec![json!(0), json!(skill), json!(amount)];
        self.emit("ContentAPI.rewardXP", args)
    }
    fn api_get_stat_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("ContentAPI.getStatLevel", vec![json!(0), json!(skill)])?;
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
/// The state kind of a container: the active bank is the primary one
/// unless the case sets "useSecondaryBank".
fn kind(model: &Model, c: Container) -> &'static str {
    match c {
        Container::Bank if model.source["useSecondaryBank"] == json!(true) => "bankSecondary",
        Container::Bank | Container::BankPrimary => "bankPrimary",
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
/// A container's items in the kit's per-case state.
fn items(model: &mut Model, kind: &str) -> serde_json::Map<String, J> {
    let key = format!("everyday:{kind}");
    if !model.kit.contains_key(&key) {
        let source = match kind {
            "bankPrimary" if model.source.get("bankPrimary").is_none() => "bankItems",
            other => other,
        };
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
fn stackable(model: &Model, id: i32) -> bool {
    model.source["stackable"]
        .as_array()
        .is_some_and(|ids| ids.contains(&json!(id)))
}
/// The slots an add of `amount` of `id` needs.
fn need(model: &mut Model, kind: &str, id: i32, amount: i32) -> i64 {
    if stackable(model, id) {
        i64::from(amount_of(model, kind, id) == 0)
    } else {
        i64::from(amount.max(0))
    }
}
/// The case's size of the container less the slots its items take.
fn free(model: &mut Model, kind: &str) -> Result<i64> {
    let slots = case(model, "slots")?[kind]
        .as_i64()
        .ok_or_else(|| d::Error::Binding(format!("the case gives no slots.{kind}")))?;
    let held = items(model, kind);
    let used: i64 = held
        .iter()
        .map(|(id, n)| {
            let id: i32 = id.parse().unwrap();
            if stackable(model, id) {
                1
            } else {
                n.as_i64().unwrap()
            }
        })
        .sum();
    Ok(slots - used)
}
/// An add: true and stored when the container has room, else false.
fn add(model: &mut Model, kind: &str, id: i32, amount: i32) -> Result<bool> {
    if need(model, kind, id, amount) > free(model, kind)? {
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
    if now < i64::from(amount) {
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
    let slots = case(model, "equipSlots")?;
    let Some(slot) = slots[id.to_string()].as_i64() else {
        return Ok(0);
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
fn attr_json(value: &Attr) -> J {
    match value {
        Attr::Int(v) => json!(v),
        Attr::Long(v) => json!(v),
        Attr::Bool(v) => json!(v),
        Attr::Text(t) => json!(t),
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

/// The kit's per-case state: a container's items, from the case's
/// "inventory", "bankItems" or "equipment" (id -> amount), changed by adds.
fn container(model: &mut Model, kind: &str) -> serde_json::Map<String, J> {
    let key = format!("container:{kind}");
    if !model.kit.contains_key(&key) {
        let source = if kind == "bank" { "bankItems" } else { kind };
        let items = model.source[source]
            .as_object()
            .cloned()
            .unwrap_or_default();
        model.kit.insert(key.clone(), J::Object(items));
    }
    model.kit[&key].as_object().unwrap().clone()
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
    fn contains_item(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit(
            "containsItem",
            vec![json!(c.name()), json!(id), json!(amount)],
        )?;
        let held = container(self, c.name())
            .get(&id.to_string())
            .and_then(J::as_i64)
            .unwrap_or(0);
        Ok(held >= i64::from(amount))
    }
    fn add_item(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("add", vec![json!(c.name()), json!(id), json!(amount)])?;
        let room = match self.kit.get("room") {
            Some(room) => room.as_i64().unwrap(),
            None => self.source["room"].as_i64().unwrap_or(i64::MAX),
        };
        if room <= 0 {
            return Ok(false);
        }
        self.kit.insert("room".into(), json!(room - 1));
        let mut items = container(self, c.name());
        let held = items.get(&id.to_string()).and_then(J::as_i64).unwrap_or(0);
        items.insert(id.to_string(), json!(held + i64::from(amount)));
        self.kit
            .insert(format!("container:{}", c.name()), J::Object(items));
        Ok(true)
    }
    fn free_slots(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        self.emit("freeSlots", vec![json!(c.name())])?;
        Ok(self.source["freeSlots"].as_i64().unwrap_or(28) as i32)
    }
    // The Woodsman tutor's, from the kit's Skills and Container stand-ins
    // (the player's oid is 0, and so is its inventory's).
    fn skill_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("skillLevel", vec![json!(0), json!(skill)])?;
        let level = &self.source["skills"][skill.to_string()];
        Ok(level.as_i64().map_or(1, |v| v as i32))
    }
    fn mastered_skills(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("masteredSkills", vec![json!(0)])?;
        Ok(self.source["mastered"].as_i64().map_or(0, |v| v as i32))
    }
    fn inventory_contains(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.emit("invContains", vec![json!(0), json!(id), json!(amount)])?;
        let held = self.source["inventory"][id.to_string()]
            .as_i64()
            .unwrap_or(0);
        Ok(held >= i64::from(amount))
    }
    fn inventory_remove(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        self.emit("invRemove", vec![json!(0), item_ref(*item)])?;
        Ok(true)
    }
    fn static_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("staticLevel", vec![json!(skill)])?;
        Ok(self.source["levels"][skill.to_string()]
            .as_i64()
            .unwrap_or(1) as i32)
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

// content-scaffold: recording hosts
