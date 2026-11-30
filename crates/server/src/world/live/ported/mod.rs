//! Ported content in the live world (`world::content`): the live world as
//! its host and the registration of the ported classes. The class scan's
//! `scan.initializable` is walked in the original's order; a class of a
//! `content::PORTS` entry marked `live` goes through ClassScanner's branch for its plugin type
//! (DIALOGUE: `init()`, which adds its ids to `DialogueInterpreter.PLUGINS`).
//! Every other scanned class stays not ported, as before. See
//! docs/content-porting.md.
use super::{P, host::Live};
use crate::world::{
    content::{self, Actor, Anim, Attr, Container, Gfx},
    dialogue::{Error, NodeHandle, Result, Text},
};

mod everyday;
mod harlan_dialogue;
mod lumbridge_guide_dialogue;
mod magic_tutor_dialogue;
mod npc_options;
mod ranged_tutor_dialogue;
mod tutors;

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
    fn diary_is_complete(&mut self, _: &NodeHandle, diary: &str, _: i32, _: i32) -> Result<bool> {
        // Only ManDialoguePlugin's cider branch calls it, which no caller of
        // the pinned source reaches (it needs an Item argument to open).
        Err(content::refused(&format!(
            "AchievementDiary.isComplete of {diary} from content (diaries from dialogues are not joined)"
        )))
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
    fn bank_first_amount(&mut self, p: &NodeHandle, bank: Container, id: i32) -> Result<i32> {
        self.content_bank_first_amount(p, bank, id)
    }
    fn item_stackable(&mut self, item: &ItemHandle) -> Result<bool> {
        self.content_item_stackable(item)
    }
    fn item_equip_slot(&mut self, id: i32) -> Result<i32> {
        self.content_equip_slot(id)
    }
    fn drop_item(&mut self, item: &ItemHandle, player: &NodeHandle) -> Result<()> {
        self.content_drop(item, player)
    }
    fn send_chat(&mut self, entity: Actor<'_, P>, text: &[u16]) -> Result<bool> {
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
    fn get_varp(&mut self, player: &NodeHandle, index: i32) -> Result<i32> {
        let p = self.content_player(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::get_varp(ctx, Some(owner), index)
            })
            .map_err(bind)
    }
    fn set_varp(&mut self, player: &NodeHandle, index: i32, value: i32, save: bool) -> Result<()> {
        let p = self.content_player(player)?;
        let set = self
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
            })
            .map_err(bind);
        self.inner.drain(&p);
        set
    }
    fn get_varbit(&mut self, player: &NodeHandle, id: i32) -> Result<i32> {
        let p = self.content_player(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::get_varbit(ctx, Some(owner), id)
            })
            .map_err(bind)
    }
    fn set_varbit(&mut self, player: &NodeHandle, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.content_player(player)?;
        let set = self
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(bind);
        self.inner.drain(&p);
        set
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
    fn open_interface(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        self.content_open_interface(player, id)
    }
    fn close_interface(&mut self, player: &NodeHandle) -> Result<bool> {
        self.content_close_interface(player)
    }
    fn send_messages(&mut self, player: &NodeHandle, lines: &[Text]) -> Result<()> {
        self.content_send_messages(player, lines)
    }
    fn add_experience(&mut self, player: &NodeHandle, skill: i32, experience: f64) -> Result<()> {
        self.content_add_experience(player, skill, experience)
    }
    fn open_npc_shop(&mut self, player: &NodeHandle, npc: i32) -> Result<bool> {
        self.content_open_npc_shop(player, npc)
    }
}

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
            if !content::live_dialogues().any(|class| class == name) {
                continue;
            }
            let Some(plugin) = content::dialogue_plugin::<Live>(name) else {
                return Err(format!(
                    "{name} is a live content::PORTS class without a dialogue_plugin"
                ));
            };
            if let Err(e) = plugin.init(self, &registry) {
                // definePlugin's catch: e.printStackTrace(), no log line.
                self.inner
                    .log_line(format!("printStackTrace {name}.init: {e:?}"));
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
