//! Ported content NPC option handlers in the live world
//! (`content::LIVE_NPC_OPTION_HANDLERS`): the handler object their
//! `newInstance` puts into NPC definitions, `NPCDefinition.getHandlers()`
//! (super::super::walk `npc_definition_handlers`, read by the NPC
//! InteractPlugin's getOptionHandler in super::super::items), and the
//! deferred `handle(player, npc, option)` the legacy arrival reaches.
use super::super::{P, familiars::NpcHandlerCall, host::Live};
use crate::{definitions::option_handler, world::content};

/// A ported content handler object: the scanned class it belongs to.
pub struct ContentNpcHandler {
    pub class: &'static str,
}
impl option_handler::NativeOptionHandler for ContentNpcHandler {}

impl Live {
    /// The scanned class of a ported content NPC option handler object.
    pub fn content_npc_handler_class(handle: &option_handler::Handle) -> Option<&'static str> {
        handle.read().value::<ContentNpcHandler>().map(|h| h.class)
    }
    /// `NPCDefinition.forId(npc).getHandlers().put(key, handler)`: one
    /// handler object per class (the original's plugin instance), stored
    /// under the key in that NPC id's definition.
    pub fn put_content_npc_handler(&mut self, npc: i32, key: &str, class: &'static str) {
        let existing = self
            .walk
            .npc_definition_handlers
            .values()
            .find(|h| Self::content_npc_handler_class(h) == Some(class))
            .cloned();
        let handler = existing
            .unwrap_or_else(|| option_handler::Handler::new(class, ContentNpcHandler { class }));
        self.walk
            .npc_definition_handlers
            .insert((npc, key.to_owned()), handler);
    }
    /// `NPCDefinition.setOptionHandler(option, handler)`: a new handler
    /// object of the class for the option on every NPC definition.
    pub fn set_content_npc_option_handler(&mut self, option: &str, class: &'static str) {
        let handler = option_handler::Handler::new(class, ContentNpcHandler { class });
        self.walk
            .npc_option_handlers
            .insert(option.to_owned(), handler);
    }
    /// Runs a deferred content NPC option handler; `false` sends the legacy
    /// arrival's "Nothing interesting happens."
    pub fn run_content_npc_handler(&mut self, call: NpcHandlerCall, class: &'static str) {
        let p = P(call.player.clone());
        if !self.inner.players.contains_key(&p.node()) {
            return;
        }
        if class == crate::world::farming::leprechaun::HANDLER_CLASS {
            // ToolLeprechaunHandler (super::super::items::leprechaun).
            let npc = P(call.npc.clone());
            let id = self
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .map_or(-1, |row| row.id);
            self.walk.vinesweeper.teleporter = Some(npc.node());
            let result = self.leprechaun_option(&p, id, &call.option);
            self.walk.vinesweeper.teleporter = None;
            match result {
                Ok(_) => {}
                Err(e) => self.inner.log_line(format!(
                    "{} failed: {e:?}",
                    crate::world::farming::leprechaun::HANDLER_SIMPLE_NAME
                )),
            }
            self.inner.drain(&p);
            return;
        }
        // PestControlSquire's "talk-to" and "leave"
        // (super::super::items::pest_control_game).
        if class == super::super::items::pest_control_game::SQUIRE_CLASS {
            let npc = P(call.npc.clone());
            match self.pc_squire_option(&p, &npc, &call.option) {
                Ok(true) => {}
                Ok(false) => {
                    let _ = self
                        .inner
                        .message(&p, crate::world::legacy_interaction::NOTHING);
                }
                Err(e) => self
                    .inner
                    .log_line(format!("PestControlSquire failed: {e:?}")),
            }
            self.inner.drain(&p);
            return;
        }
        // GrandExchangePlugin's and GENPCPlugin's NPC options (super::super::ge).
        if class == super::super::ge::PLUGIN_CLASS || class == super::super::ge::NPC_PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            let id = self
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .map_or(-1, |row| row.id);
            match self.ge_option(&p, Some(id), &call.option) {
                Ok(true) => {}
                Ok(false) => {
                    let _ = self
                        .inner
                        .message(&p, crate::world::legacy_interaction::NOTHING);
                }
                Err(e) => self
                    .inner
                    .log_line(format!("GrandExchangePlugin failed: {e}")),
            }
            self.inner.drain(&p);
            return;
        }
        // PCIslandOptionPlugin's "exchange" (super::super::items::pest_control).
        if class == super::super::items::pest_control::ISLAND_CLASS {
            if let Err(e) = self.pest_control_exchange(&p, &call.option) {
                self.inner
                    .log_line(format!("PCIslandOptionPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // BogrogPlugin's "swap" (super::super::items::bogrog).
        if class == crate::world::summoning::bogrog::PLUGIN_CLASS {
            if let Err(e) = self.bogrog_option(&p, &call.option) {
                self.inner.log_line(format!("BogrogPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // CustomsOfficerPlugin's "pay-fare" (super::super::items::ships).
        if class == crate::world::ships::CUSTOMS_PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.ships_customs_option(&p, &npc) {
                self.inner
                    .log_line(format!("CustomsOfficerPlugin failed: {e}"));
            }
            self.inner.drain(&p);
            return;
        }
        // DragonSlayerPlugin's NPC options (super::super::items::dragon_slayer).
        if class == crate::world::dragon_slayer::PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.ds_npc_option(&p, &npc, &call.option) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner
                    .log_line(format!("DragonSlayerPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // LostTribeOptionHandler's "follow" (super::super::lost_tribe).
        if class == crate::world::content::dorgeshuun::lost_tribe_listeners::OPTION_HANDLER_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.tlt_npc_option(&p, &npc, &call.option) {
                self.end_refused_dialogue(&p, &e);
                self.inner.log_line(e);
            }
            self.inner.drain(&p);
            return;
        }
        // LumberYardCratePlugin's "search" on a lumber kitten
        // (super::super::items::gertrudes_cat).
        if class == crate::world::gertrudes_cat::CRATE_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.gc_npc_option(&p, &npc, &call.option) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner
                    .log_line(format!("LumberYardCratePlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // PrinceAliRescuePlugin's "talk-to" on the border guard
        // (super::super::items::prince_ali_rescue).
        if class == crate::world::prince_ali_rescue::PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.par_npc_option(&p, &npc) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner
                    .log_line(format!("PrinceAliRescuePlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // SorceressApprenticePlugin's "teleport"
        // (super::super::items::sorceress_garden).
        if class == crate::world::sorceress_garden::APPRENTICE_PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.garden_apprentice(&p, &npc, &call.option) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner
                    .log_line(format!("SorceressApprenticePlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // WarriorsGuild's "claim-tokens" and "claim-shield"
        // (super::super::items::warriors_guild).
        if class == super::super::items::warriors_guild::GUILD_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.wg_npc_option(&p, &npc, &call.option) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner.log_line(format!("WarriorsGuild failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        if class == crate::world::skill_items::ghost::OPTION_CLASS {
            // TokenCollectOption (super::super::items::skill_items).
            let npc = P(call.npc.clone());
            match self.token_collect(&p, &npc, &call.option) {
                Ok(_) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("TokenCollectOption failed: {e:?}")),
            }
            self.inner.drain(&p);
            return;
        }
        // RugMerchantDialogue's RugMerchantPlugin "travel"
        // (super::super::items::region_access).
        if class == crate::world::region_access::rug::RUG_PLUGIN_CLASS {
            let npc = P(call.npc.clone());
            if let Err(e) = self.rug_travel_option(&p, &npc) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner.log_line(format!("{class} failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // ShantayPassPlugin's "bribe" and ShantayOptionPlugin's "buy-pass"
        // (super::super::items::region_access).
        if let Some(access) = crate::world::region_access::Class::of_class(class) {
            let npc = P(call.npc.clone());
            if let Err(e) = self.region_access_npc_option(&p, &npc, access, &call.option) {
                self.end_refused_dialogue(&p, &format!("{e:?}"));
                self.inner.log_line(format!("{class} failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // HunterNetPlugin's "catch" (super::super::items::hunter).
        if class == crate::world::hunter::bnet::NET_PLUGIN_CLASS {
            if let Err(e) = self.hunter_catch(&p, call.npc.node) {
                self.inner
                    .log_line(format!("HunterNetPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // PuroPuroPlugin's PuroOptionHandler (super::super::items::puro).
        if class == crate::world::hunter::puro::OPTION_CLASS {
            if let Err(e) = self.puro_npc_option(&p, call.npc.node, &call.option) {
                self.inner
                    .log_line(format!("PuroOptionHandler failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // FalconryActivityPlugin's FalconryPlugin (super::super::items::falconry).
        if class == crate::world::hunter::falconry::PLUGIN_CLASS {
            if let Err(e) = self.falconry_option(&p, call.npc.node, &call.option) {
                self.inner.log_line(format!("FalconryPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // The familiar classes' configureFamiliar option handlers
        // (super::super::familiars::specials).
        if let Some(familiar_class) = crate::world::summoning::specials::Class::ALL
            .into_iter()
            .find(|c| {
                crate::world::summoning::specials::plugins::option_handler(*c)
                    .is_some_and(|(name, ..)| name == class)
            })
        {
            let npc = P(call.npc.clone());
            if let Err(e) = self.familiar_option(&p, &npc, familiar_class) {
                self.inner.log_line(format!("{class} failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        // LavaTitanOptionPlugin, SpiritGraahkOptionPlugin,
        // SpiritKyattOptionPlugin (super::super::familiars::dialogues).
        if Live::is_familiar_option_plugin(class) {
            let npc = P(call.npc.clone());
            if let Err(e) = self.familiar_option_plugin(&p, &npc, class) {
                self.inner.log_line(format!("{class} failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        if class == crate::world::dungeon_entrances::Class::Saniboch.class() {
            // SanibochPlugin's "pay" (super::super::items::dungeon_entrances):
            // the dialogue at stage 35, then false.
            match self.saniboch_pay(&p) {
                Ok(true) => {}
                Ok(false) => {
                    let _ = self
                        .inner
                        .message(&p, crate::world::legacy_interaction::NOTHING);
                }
                Err(e) => self.inner.log_line(format!("SanibochPlugin failed: {e:?}")),
            }
            self.inner.drain(&p);
            return;
        }
        if class == super::super::slayer::REWARDS_MASTER_CLASS {
            // SlayerMasterPlugin (super::super::slayer): always true.
            if let Err(e) = self.slayer_master_rewards(&p) {
                self.inner
                    .log_line(format!("SlayerMasterPlugin failed: {e:?}"));
            }
            return;
        }
        if class == crate::world::runecrafting::PLUGIN_CLASS {
            // RunecraftingPlugin's "teleport" (super::super::items::runecrafting).
            let npc = P(call.npc.clone());
            let node = crate::world::runecrafting::Node {
                kind: crate::world::runecrafting::Kind::Npc,
                id: self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id),
                location: None,
            };
            match self.runecrafting_handle(&p, &node, Some(&npc), &call.option) {
                Ok(true) => {}
                Ok(false) => {
                    let _ = self
                        .inner
                        .message(&p, crate::world::legacy_interaction::NOTHING);
                }
                Err(e) => self
                    .inner
                    .log_line(format!("RunecraftingPlugin failed: {e:?}")),
            }
            self.inner.drain(&p);
            return;
        }
        if class == crate::world::mta::PLUGIN_CLASS {
            // MageTrainingArenaPlugin's "trade-with" and "talk-to"
            // (super::super::items::mta): always true.
            let npc = P(call.npc.clone());
            let id = self
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .map_or(-1, |row| row.id);
            let at = self
                .inner
                .state
                .node_location(npc.node())
                .ok()
                .flatten()
                .map_or([0; 3], |l| l.coordinates());
            let node = Some(super::super::items::mta::OptionNode::Npc(npc));
            if let Err(e) = self.mta_handle_node(&p, id, at, false, &call.option, node) {
                self.inner
                    .log_line(format!("MageTrainingArenaPlugin failed: {e:?}"));
            }
            self.inner.drain(&p);
            return;
        }
        let Some(handler) = content::npc_option_handler::<Live>(class) else {
            self.inner
                .log_line(format!("{class}: no native port of the NPC option handler"));
            return;
        };
        let npc = P(call.npc.clone());
        match (handler.handle)(self, &call.player, &npc, &call.option) {
            Ok(true) => {}
            Ok(false) => {
                let _ = self
                    .inner
                    .message(&p, crate::world::legacy_interaction::NOTHING);
            }
            Err(e) => self
                .inner
                .log_line(format!("{} failed: {e:?}", handler.simple_name)),
        }
        self.inner.drain(&p);
    }
}
