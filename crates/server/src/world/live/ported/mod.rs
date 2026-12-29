//! Ported content in the live world (`world::content`): the live world as
//! its host and the registration of the ported classes. The class scan's
//! `scan.initializable` is walked in the original's order; a class of a
//! `content::PORTS` entry marked `live` goes through ClassScanner's branch for its plugin type
//! (DIALOGUE: `init()`, which adds its ids to `DialogueInterpreter.PLUGINS`).
//! Every other scanned class stays not ported, as before. See
//! docs/content-porting.md.
use super::{P, host::Live};
use crate::world::{
    content::{self, Actor, Anim, ApiContainer, Attr, Container, Gfx, ItemArg},
    content_api::{self as api, Value},
    dialogue::{Error, NodeHandle, Result, Text},
};
use content_api::Node as ApiNode;

mod chieftan_brundt;
pub mod content_api;
mod dark_mage_dialogue;
mod ds_data;
mod edmond_dialogue;
mod elnock_inquisitor_dialogue;
mod manni_dialogue;
mod peer_the_seer_dialogue;
pub use elnock_inquisitor_dialogue::ElnockExchangePlugin;
mod archaeological_expert_listener;
mod archaeologist_dialogue;
mod asyff_dialogue;
mod azzanadra_dialogue;
pub mod blast_furnace_foreman_dialogue;
mod bravek_dialogue;
mod doric_dialogue;
mod dr_harlow_dialogue;
mod estate_agent_dialogue;
mod everyday;
mod gardener_dialogue_plugin;
mod gertrude_dialogue;
pub mod gertrudes_cat_dialogue;
mod goblin_general_dialogue;
mod grand_exchange_clerk;
mod harlan_dialogue;
pub mod harold_dialogue;
pub mod listeners;
mod lumbridge_cook_dialogue;
mod lumbridge_guide_dialogue;
mod luthas_dialogue;
mod magic_tutor_dialogue;
mod malak_dialogue;
mod mathias_flaconry_dialogue;
mod mistag_dialogue;
mod mta_dialogues;
mod ned_dialogue;
mod npc_options;
pub mod priest_in_peril_option_plugin;
mod priest_in_peril_use_listener;
mod ranged_tutor_dialogue;
mod redbeard_frank_dialogue;
mod reldo_dialogue;
mod restless_ghost_plugin;
mod rune_mysteries;
mod slayer_master_dialogue;
mod tanners;
mod tool_leprechaun_dialogue;
mod tutors;
mod wizard_korvak_dialogue;
mod wormbrain_dialogue;
mod zamorak_mage_dialogue;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

type ItemHandle = crate::inventory::item::Handle;

fn utf16(text: &str) -> Text {
    text.encode_utf16().collect()
}

impl content::Services for Live {
    fn settings_name(&mut self) -> crate::world::dialogue::Result<Option<Text>> {
        // The live world always has its settings (GameSettings.name is
        // ServerConstants.SERVER_NAME).
        Ok(Some(utf16(&self.inner.constants.server_name)))
    }
    fn server_name(&mut self) -> Result<Text> {
        Ok(utf16(&self.inner.constants.server_name))
    }
    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.RANDOM, the world's shared generator (Random.nextInt
        // throws IllegalArgumentException for a bound below 1).
        self.inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::IllegalArgument("bound must be positive".into()))
    }
    fn open_shop(&mut self, npc: &P, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.npc_open_shop(npc, &p)
            .map_err(|e| Error::Binding(format!("NPC.openShop: {e:?}")))
    }
    fn diary_is_complete(
        &mut self,
        player: &NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
    ) -> Result<bool> {
        // `getDiary(type).isComplete(level, index)`, the manager's
        // hasCompletedTask, over the save's diaries (as the Lumbridge
        // Guide's finishTask, super::super::subclasses).
        let kind = crate::world::player_managers::diary_data::TYPES
            .iter()
            .position(|t| t.constant == diary)
            .ok_or_else(|| content::refused(&format!("DiaryType.{diary}")))?;
        let p = P(player.clone());
        super::subclasses::with_diaries(self, &p, |h, owner| {
            crate::world::player_managers::diary::has_completed_task(
                h,
                owner,
                Some(kind),
                level,
                index,
            )
        })
        .map_err(|e| Error::Binding(format!("{e:?}")))
    }
    fn diary_update_task(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        _: i32,
        _: i32,
        _: bool,
    ) -> Result<()> {
        Err(content::refused(&format!(
            "AchievementDiary.updateTask of {diary} from content (diaries from dialogues are not joined)"
        )))
    }
    fn container_add(&mut self, p: &NodeHandle, c: Container, item: &ItemHandle) -> Result<bool> {
        // Container.add(item): add(item, true, -1).
        self.content_container(p, c, |c, defs, ctx| c.add(Some(item), true, -1, defs, ctx))
    }
    fn container_remove(
        &mut self,
        p: &NodeHandle,
        c: Container,
        item: &ItemHandle,
    ) -> Result<bool> {
        // Container.remove(item): remove(item, true) at the item's slot.
        self.content_container(p, c, |c, defs, ctx| {
            c.remove(Some(item), None, true, defs, ctx)
        })
    }
    fn container_contains(
        &mut self,
        p: &NodeHandle,
        c: Container,
        id: i32,
        n: i32,
    ) -> Result<bool> {
        self.content_container(p, c, |c, _, _| Ok(c.contains(id, n)))
    }
    fn container_contains_item(
        &mut self,
        p: &NodeHandle,
        c: Container,
        item: &ItemHandle,
    ) -> Result<bool> {
        self.content_container(p, c, |c, _, _| c.contains_item(Some(item)))
    }
    fn container_free_slots(&mut self, p: &NodeHandle, c: Container) -> Result<i32> {
        self.content_container(p, c, |c, _, _| Ok(c.free_slots()))
    }
    fn container_has_space_for(
        &mut self,
        p: &NodeHandle,
        c: Container,
        item: &ItemHandle,
    ) -> Result<bool> {
        self.content_container(p, c, |c, _, _| c.has_space_for(Some(item)))
    }
    fn container_amount(&mut self, p: &NodeHandle, c: Container, id: i32) -> Result<i32> {
        self.content_container(p, c, |c, defs, _| Ok(c.amount_id(id, defs)))
    }
    fn container_get(
        &mut self,
        p: &NodeHandle,
        c: Container,
        slot: i32,
    ) -> Result<Option<ItemHandle>> {
        self.content_container(p, c, |c, _, _| Ok(c.get(slot)))
    }
    fn send_chat(&mut self, entity: Actor<'_, P>, text: &str) -> Result<bool> {
        self.content_send_chat(entity, text)
    }
    fn animate(&mut self, entity: Actor<'_, P>, animation: Anim) -> Result<bool> {
        self.content_visualize(entity, Some(animation), None)
    }
    fn force_animation(&mut self, entity: Actor<'_, P>, animation: Anim) -> Result<()> {
        self.content_force_animation(entity, animation)
    }
    fn graphics(&mut self, entity: Actor<'_, P>, graphics: Gfx) -> Result<bool> {
        self.content_visualize(entity, None, Some(graphics))
    }
    fn visualize(
        &mut self,
        entity: Actor<'_, P>,
        animation: Option<Anim>,
        graphics: Option<Gfx>,
    ) -> Result<bool> {
        self.content_visualize(entity, animation, graphics)
    }
    fn attribute(&mut self, player: &NodeHandle, key: &str) -> Result<Option<Attr>> {
        self.content_attribute(player, key)
    }
    fn put_attribute(&mut self, player: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        self.content_put_attribute(player, key, Some(value))
    }
    fn remove_attribute_key(&mut self, player: &NodeHandle, key: &str) -> Result<()> {
        self.content_put_attribute(player, key, None)
    }
    fn add_experience(&mut self, player: &NodeHandle, skill: i32, experience: f64) -> Result<()> {
        self.content_add_experience(player, skill, experience)
    }

    // ContentAPI: the ported bodies (world/content_api) over the live binding.
    fn api_add_item(
        &mut self,
        p: &NodeHandle,
        id: i32,
        amount: i32,
        c: ApiContainer,
    ) -> Result<bool> {
        self.content_api_call(p, |h, p| {
            api::items::add_item(h, p, id, amount, api_container(c))
        })
    }
    fn api_remove_item(
        &mut self,
        p: &NodeHandle,
        item: ItemArg<'_, ItemHandle>,
        c: ApiContainer,
    ) -> Result<bool> {
        let item = match item {
            ItemArg::Item(item) => Value::Node(ApiNode::Item(item.clone())),
            ItemArg::Id(id) => Value::Int(id),
        };
        self.content_api_call(p, |h, p| {
            api::items::remove_item(h, p, &item, api_container(c))
        })
    }
    fn api_add_item_or_drop(&mut self, p: &NodeHandle, id: i32, amount: i32) -> Result<()> {
        self.content_api_call(p, |h, p| api::items::add_item_or_drop(h, p, id, amount))
    }
    fn api_in_inventory(&mut self, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.content_api_call(p, |h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn api_amount_in_inventory(&mut self, p: &NodeHandle, id: i32) -> Result<i32> {
        self.content_api_call(p, |h, p| api::items::amount_in_inventory(h, p, id))
    }
    fn api_in_bank(&mut self, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.content_api_call(p, |h, p| api::items::in_bank(h, p, id, amount))
    }
    fn api_amount_in_bank(&mut self, p: &NodeHandle, id: i32, secondary: bool) -> Result<i32> {
        self.content_api_call(p, |h, p| api::items::amount_in_bank(h, p, id, secondary))
    }
    fn api_in_equipment(&mut self, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.content_api_call(p, |h, p| api::items::in_equipment(h, p, id, amount))
    }
    fn api_amount_in_equipment(&mut self, p: &NodeHandle, id: i32) -> Result<i32> {
        self.content_api_call(p, |h, p| api::items::amount_in_equipment(h, p, id))
    }
    fn api_has_an_item(
        &mut self,
        p: &NodeHandle,
        ids: &[i32],
        inactive: bool,
        poh: bool,
    ) -> Result<Option<i32>> {
        self.content_api_call(p, |h, p| {
            let found = api::items::has_an_item(h, p, ids, inactive, poh)?;
            Ok(found.exists().then_some(found.item_id))
        })
    }
    fn api_free_slots(&mut self, p: &NodeHandle) -> Result<i32> {
        self.content_api_call(p, |h, p| api::items::free_slots(h, p))
    }
    fn api_has_space_for(&mut self, p: &NodeHandle, item: &ItemHandle) -> Result<bool> {
        let item = ApiNode::Item(item.clone());
        self.content_api_call(p, |h, p| api::items::has_space_for(h, p, &item))
    }
    fn api_send_chat(&mut self, entity: Actor<'_, P>, message: &str, delay: i32) -> Result<()> {
        self.content_api_entity(entity, |h, e| api::ui::send_chat(h, e, message, delay))
    }
    fn api_animate(&mut self, entity: Actor<'_, P>, animation: Anim, forced: bool) -> Result<()> {
        let anim = everyday::api_anim(animation);
        self.content_api_entity(entity, |h, e| api::visuals::animate(h, e, &anim, forced))
    }
    fn api_visualize(
        &mut self,
        entity: Actor<'_, P>,
        animation: Anim,
        graphics: Gfx,
    ) -> Result<()> {
        let (anim, gfx) = (everyday::api_anim(animation), Value::Gfx(graphics));
        self.content_api_entity(entity, |h, e| api::visuals::visualize(h, e, &anim, &gfx))
    }
    fn api_get_attribute(
        &mut self,
        p: &NodeHandle,
        key: &str,
        default: Option<Attr>,
    ) -> Result<Option<Attr>> {
        let default = default.map_or(Value::Null, everyday::api_value);
        let value =
            self.content_api_call(p, |h, p| api::state::get_attribute(h, p, key, default))?;
        everyday::attr_value(value)
    }
    fn api_set_attribute(&mut self, p: &NodeHandle, key: &str, value: Attr) -> Result<()> {
        let value = everyday::api_value(value);
        self.content_api_call(p, |h, p| api::state::set_attribute(h, p, key, &value))
    }
    fn api_remove_attribute(&mut self, p: &NodeHandle, key: &str) -> Result<()> {
        self.content_api_call(p, |h, p| api::state::remove_attribute(h, p, key))
    }
    fn get_varp(&mut self, player: &NodeHandle, index: i32) -> Result<i32> {
        let p = self.content_player(player)?;
        self.inner
            .variables(&p, |ctx, owner| api::vars::get_varp(ctx, owner, index))
            .map_err(bind)
    }
    fn set_varp(&mut self, player: &NodeHandle, index: i32, value: i32, save: bool) -> Result<()> {
        let p = self.content_player(player)?;
        let set = self
            .inner
            .variables(&p, |ctx, owner| {
                api::vars::set_varp(ctx, owner, index, value, save)
            })
            .map_err(bind);
        self.inner.drain(&p);
        set
    }
    fn get_varbit(&mut self, player: &NodeHandle, id: i32) -> Result<i32> {
        let p = self.content_player(player)?;
        self.inner
            .variables(&p, |ctx, owner| api::vars::get_varbit(ctx, owner, id))
            .map_err(bind)
    }
    fn set_varbit(&mut self, player: &NodeHandle, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.content_player(player)?;
        let set = self
            .inner
            .variables(&p, |ctx, owner| {
                api::vars::set_varbit(ctx, owner, id, value, save)
            })
            .map_err(bind);
        self.inner.drain(&p);
        set
    }
    fn api_open_interface(&mut self, p: &NodeHandle, id: i32) -> Result<()> {
        self.content_api_call(p, |h, p| api::ui::open_interface(h, p, id))
    }
    fn api_close_interface(&mut self, p: &NodeHandle) -> Result<()> {
        self.content_api_call(p, |h, p| api::ui::close_interface(h, p))
    }
    fn api_send_message(&mut self, p: &NodeHandle, message: &str) -> Result<()> {
        self.content_api_call(p, |h, p| api::ui::send_message(h, p, message))
    }
    fn api_reward_xp(&mut self, p: &NodeHandle, skill: i32, amount: f64) -> Result<()> {
        self.content_api_call(p, |h, p| api::services::reward_xp(h, p, skill, amount))
    }
    fn api_get_stat_level(&mut self, p: &NodeHandle, skill: i32) -> Result<i32> {
        self.content_api_call(p, |h, p| api::services::get_stat_level(h, p, skill))
    }
    fn api_get_dyn_level(&mut self, p: &NodeHandle, skill: i32) -> Result<i32> {
        self.content_api_call(p, |h, p| api::services::get_dyn_level(h, p, skill))
    }
    fn api_open_npc_shop(&mut self, p: &NodeHandle, npc: i32) -> Result<bool> {
        self.content_api_call(p, |h, p| api::services::open_npc_shop(h, p, npc))
    }
}

/// ContentAPI's `Container` constant.
fn api_container(c: ApiContainer) -> api::api_files::Container {
    match c {
        ApiContainer::Inventory => api::api_files::Container::Inventory,
        ApiContainer::Bank => api::api_files::Container::Bank,
        ApiContainer::Equipment => api::api_files::Container::Equipment,
    }
}

/// The scanned name of the core's SimpleDialoguePlugin.
const SIMPLE_DIALOGUE_CLASS: &str = "core.game.dialogue.SimpleDialoguePlugin";

impl Live {
    /// Registers the ported content of [`content::live_dialogues`], walking
    /// `scan.initializable` so those classes keep the original's order among
    /// themselves. Called once at boot after the install round and the other
    /// installs (the original registers every scanned plugin in one pass; the
    /// native world installs its libraries first, so ported content comes
    /// last). As in ClassScanner.definePlugin, a failing `init()` is printed
    /// and the scan goes on: it does not stop the boot.
    pub fn install_ported(&mut self) -> std::result::Result<(), String> {
        let registry = self.round.talk.registry.clone();
        for name in crate::startup::scan::section("scan.initializable") {
            if content::LIVE_NPC_OPTION_HANDLERS.contains(&name) {
                // ClassScanner's OPTION_HANDLER branch: newInstance(null).
                let Some(handler) = content::npc_option_handler::<Live>(name) else {
                    return Err(format!(
                        "{name} is in LIVE_NPC_OPTION_HANDLERS without an npc_option_handler arm"
                    ));
                };
                if let Err(e) = (handler.new_instance)(self) {
                    self.inner
                        .log_line(format!("printStackTrace {name}.newInstance: {e:?}"));
                }
                continue;
            }
            // SimpleDialoguePlugin (world::dialogue, 70099): the core's plain
            // message dialogue, which content opens by key (ChampionsGuildDoor,
            // CowMilkingPlugin's "steal-cowbell").
            if name == SIMPLE_DIALOGUE_CLASS {
                let plugin = crate::world::dialogue::SimpleDialoguePlugin::prototype::<Live>();
                if let Err(e) = plugin.init(self, &registry) {
                    self.inner
                        .log_line(format!("printStackTrace {name}.init: {e:?}"));
                }
                continue;
            }
            // A scanned class that is not ported itself but whose
            // `newInstance` registers ported classes (ClassScanner.definePlugin):
            // only those registrations run (content::DEFINED_BY).
            if name == crate::world::content::kandarin::barcrawl::DIALOGUE_CLASS {
                // BarcrawlDialogue (super::super::barcrawl, no content PORT).
                if let Err(e) = self.barcrawl_register_dialogue(&registry) {
                    self.inner
                        .log_line(format!("printStackTrace {name}.init: {e:?}"));
                }
                continue;
            }
            if name == crate::world::content::tutisland::skippy::DIALOGUE_CLASS {
                // SkipTutorialDialogue (super::super::tutorial: Tutorial
                // Island's corpus is tests/tutorial.rs, not a content PORT).
                let plugin = crate::world::content::tutisland::skippy::prototype::<Live>();
                if let Err(e) = plugin.init(self, &registry) {
                    self.inner
                        .log_line(format!("printStackTrace {name}.init: {e:?}"));
                }
                continue;
            }
            let defined: Vec<&str> = content::live_defined_by(name).collect();
            let scanned = content::live_dialogues().any(|class| class == name);
            for class in scanned.then_some(name).into_iter().chain(defined) {
                let Some(plugin) = content::dialogue_plugin::<Live>(class) else {
                    return Err(format!(
                        "{class} is a live content::PORTS class without a dialogue_plugin"
                    ));
                };
                if let Err(e) = plugin.init(self, &registry) {
                    // definePlugin's catch: e.printStackTrace(), no log line.
                    self.inner
                        .log_line(format!("printStackTrace {class}.init: {e:?}"));
                }
            }
        }
        // The option handlers ported quest classes define
        // (PiratesTreasure's PiratesTreasurePlugin): their newInstance(null).
        for name in content::LIVE_QUEST_OPTION_HANDLERS {
            let Some(handler) = content::npc_option_handler::<Live>(name) else {
                return Err(format!("{name} has no npc_option_handler arm"));
            };
            if let Err(e) = (handler.new_instance)(self) {
                self.inner
                    .log_line(format!("printStackTrace {name}.newInstance: {e:?}"));
            }
        }
        // A test's probe of the everyday services (not original content;
        // never set by rs09-server), registered after the ported classes.
        if let Some(npc) = self.inner.content_probe {
            content::probe::prototype::<Live>(npc)
                .init(self, &registry)
                .map_err(|e| format!("the content probe: {e:?}"))?;
        }
        Ok(())
    }
}
