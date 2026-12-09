//! `world::spells::lunar` (`LunarListeners` and the lunar `MagicSpell`
//! plugins) over the live world: `lunar::Host` for the listeners'
//! [`ModernHost`].
//!
//! A service of another player ([`Who::Other`]) runs on a `ModernHost` of
//! that player. The services of the listeners the live world does not bind
//! yet are refused by name (and those listeners are refused before their
//! lookup: super::modern_spells::other_registration).
use super::{P, items::Node, modern_spells::ModernHost};
use crate::world::spells::{
    lunar::{self as l, Consumable, Local, Who},
    modern::{self as m, Animation, Attr, Error, Graphics, Result},
    plugins as p,
};
use crate::world::{combat_pulse as cp, combat_swing as cs};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

impl ModernHost<'_> {
    /// The player a service acts on.
    fn who(&self, who: Who<'_, Node>) -> Result<P> {
        match who {
            Who::Caster => Ok(self.p.clone()),
            Who::Other(Node::Player(handle)) => Ok(P(handle.clone())),
            Who::Other(_) => Err(Error::Cast),
        }
    }
    /// Runs `f` on a host of that player.
    fn on<T>(
        &mut self,
        who: Who<'_, Node>,
        f: impl FnOnce(&mut ModernHost<'_>) -> Result<T>,
    ) -> Result<T> {
        let p = self.who(who)?;
        let mut h = ModernHost {
            live: &mut *self.live,
            p,
        };
        f(&mut h)
    }
}

impl l::Host for ModernHost<'_> {
    fn is_player_node(&mut self, node: &Node) -> bool {
        matches!(node, Node::Player(_))
    }
    fn username(&mut self, who: Who<'_, Node>) -> Result<String> {
        let p = self.who(who)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn location_of(&mut self, who: Who<'_, Node>) -> Result<[i32; 3]> {
        self.on(who, |h| m::Host::location(h)?.ok_or(Error::Null))
    }
    fn local_players(&mut self, at: [i32; 3], distance: i32) -> Result<Vec<Local<Node>>> {
        let [x, y, z] = at;
        let nodes = self
            .live
            .local(
                crate::world::doors::Location::new(x, y, z),
                distance,
                crate::world::entity_regions::Select::Players,
            )
            .map_err(bind)?;
        Ok(nodes
            .into_iter()
            .map(|n| {
                if n.node == self.p.node() {
                    Local::Caster
                } else {
                    Local::Other(Node::Player(n))
                }
            })
            .collect())
    }
    fn active(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        Ok(self
            .live
            .inner
            .players
            .get(&p.node())
            .is_some_and(|slot| slot.active))
    }
    fn interaction_locked_of(&mut self, who: Who<'_, Node>) -> Result<bool> {
        self.on(who, |h| p::Host::interaction_locked(h))
    }
    fn accept_aid(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        Ok(settings.fields.read().accept_aid)
    }
    fn tele_blocked_of(&mut self, who: Who<'_, Node>) -> Result<bool> {
        self.on(who, |h| m::Host::is_tele_blocked(h))
    }
    fn ironman(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        let manager = self.live.inner.canonical(&p).player.ironman();
        Ok(manager
            .mode()
            .is_some_and(|m| m != crate::player::ironman::Mode::None))
    }
    fn attribute_of(&mut self, who: Who<'_, Node>, key: &str) -> Result<Option<Attr>> {
        self.on(who, |h| m::Host::attribute(h, key))
    }
    fn set_attribute_of(&mut self, who: Who<'_, Node>, key: &str, value: Attr) -> Result<()> {
        self.on(who, |h| m::Host::set_attribute(h, key, value))
    }
    fn open_interface_of(&mut self, who: Who<'_, Node>, id: i32) -> Result<()> {
        self.on(who, |h| p::Host::open_interface(h, id))
    }
    fn interface_text(
        &mut self,
        who: Who<'_, Node>,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        let p = self.who(who)?;
        self.live.inner.text(&p, text, iface, child).map_err(bind)
    }
    fn open_single_tab(&mut self, _: i32) -> Result<()> {
        refuse("InterfaceManager.openSingleTab (Monster Examine, Stat Spy)")
    }
    fn poisoned(&mut self, _: Who<'_, Node>) -> Result<bool> {
        refuse("isPoisoned from the lunar book")
    }
    fn cure_poison(&mut self, _: Who<'_, Node>) -> Result<()> {
        refuse("curePoison from the lunar book")
    }
    fn api_message_of(&mut self, who: Who<'_, Node>, text: &str) -> Result<()> {
        self.on(who, |h| m::Host::api_message(h, text))
    }
    fn visualize_of(&mut self, who: Who<'_, Node>, a: Animation, g: Graphics) -> Result<()> {
        self.on(who, |h| m::Host::visualize(h, a, g))
    }
    fn graphics_of(&mut self, who: Who<'_, Node>, g: Graphics) -> Result<()> {
        self.on(who, |h| p::Host::graphics(h, Some(g)))
    }
    fn face_entity(&mut self, target: Who<'_, Node>, _: i32) -> Result<()> {
        let target = self.who(target)?;
        let p = self.p.clone();
        self.live
            .face_entity(&p, Some(&target))
            .map_err(Error::Binding)
    }
    fn lifepoints(&mut self, who: Who<'_, Node>) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::lifepoints(self.live, &p).map_err(bind)
    }
    fn maximum_lifepoints(&mut self, who: Who<'_, Node>) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::maximum_lifepoints(self.live, &p).map_err(bind)
    }
    fn level_of(&mut self, who: Who<'_, Node>, skill: i32) -> Result<i32> {
        self.on(who, |h| m::Host::level(h, skill))
    }
    fn static_level(&mut self, who: Who<'_, Node>, skill: i32) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::static_level(self.live, &p, skill).map_err(bind)
    }
    fn heal(&mut self, who: Who<'_, Node>, amount: i32) -> Result<()> {
        let p = self.who(who)?;
        let healed = cp::Host::heal(self.live, &p, amount)
            .map(|_| ())
            .map_err(bind);
        self.live.inner.drain(&p);
        healed
    }
    fn impact(&mut self, _: i32) -> Result<()> {
        refuse("ContentAPI impact from the lunar book")
    }
    fn manual_hit(&mut self, amount: i32, kind: Option<&str>) -> Result<()> {
        // `player.getImpactHandler().manualHit(player, amount, kind)`.
        let kind = match kind {
            None => None,
            Some("NORMAL") => Some(cp::HitsplatType::Normal),
            Some(other) => return refuse(&format!("manualHit with {other}")),
        };
        let p = self.p.clone();
        let hit = cp::impact::manual_hit(self.live, &p, Some(&p), amount, kind)
            .map(|_| ())
            .map_err(bind);
        self.live.inner.drain(&p);
        hit
    }
    fn run_energy(&mut self, _: Who<'_, Node>) -> Result<f64> {
        refuse("Settings.runEnergy from the lunar book")
    }
    fn set_run_energy(&mut self, _: Who<'_, Node>, _: f64) -> Result<()> {
        refuse("Settings.runEnergy from the lunar book")
    }
    fn special_energy(&mut self, _: Who<'_, Node>) -> Result<i32> {
        refuse("Settings.specialEnergy from the lunar book")
    }
    fn set_special_energy(&mut self, _: Who<'_, Node>, _: i32) -> Result<()> {
        refuse("Settings.specialEnergy from the lunar book")
    }
    fn free_slots(&mut self) -> Result<i32> {
        refuse("freeSlots from the lunar book")
    }
    fn remove_item(&mut self, _: i32, _: i32) -> Result<bool> {
        refuse("removeItem from the lunar book")
    }
    fn random_double(&mut self, _: f64) -> Result<f64> {
        refuse("RandomFunction.randomDouble from the lunar book")
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(crate::world::animation::Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn delay_entity(&mut self, _: i32) -> Result<()> {
        refuse("delayEntity from the lunar book")
    }
    fn send_graphics(&mut self, _: i32, _: [i32; 3]) -> Result<()> {
        refuse("Graphics.send from the lunar book")
    }
    fn reset_animator(&mut self) -> Result<()> {
        refuse("resetAnimator from the lunar book")
    }
    fn get_or_start_timer(&mut self, _: &str) -> Result<()> {
        refuse("getOrStartTimer from the lunar book")
    }
    fn heal_amount(&mut self) -> Result<i32> {
        refuse("SkillRestore.getHealAmount from the lunar book")
    }
    fn teleport_as(&mut self, at: [i32; 3], kind: &str) -> Result<bool> {
        use crate::world::teleport::{self as tp, TeleportType};
        let kind = match kind {
            "LUNAR" => TeleportType::Lunar,
            other => return refuse(&format!("TeleportManager.send with {other}")),
        };
        let [x, y, z] = at;
        let location = crate::world::doors::Location::new(x, y, z);
        let p = self.p.clone();
        let sent = self
            .live
            .with_teleports(|h| {
                let manager = tp::Host::teleporter(h, &p)?;
                manager.send_type(h, Some(&location), Some(kind))
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        sent
    }
    fn pulse_delay(&mut self, _: i32) -> Result<()> {
        refuse("a lunar pulse's delay")
    }
    fn compost_bin(&mut self, _: &Node) -> Result<bool> {
        refuse("CompostBins.forObject from the lunar book")
    }
    fn compost_bin_id(&mut self, _: i32) -> Result<bool> {
        refuse("CompostBins.forObjectID from the lunar book")
    }
    fn farming_patch(&mut self, _: &Node) -> Result<bool> {
        refuse("FarmingPatch.forObject from the lunar book")
    }
    fn patch_for(&mut self) -> Result<()> {
        refuse("FarmingPatch.getPatchFor from the lunar book")
    }
    fn patch(&mut self, query: &str) -> Result<bool> {
        refuse(&format!("Patch.{query} from the lunar book"))
    }
    fn cure_disease(&mut self) -> Result<()> {
        refuse("Patch.cureDisease from the lunar book")
    }
    fn supercompost(&mut self) -> Result<()> {
        refuse("Patch.compost from the lunar book")
    }
    fn npc_name(&mut self, _: &Node) -> Result<String> {
        refuse("NPC definitions from Monster Examine")
    }
    fn npc_combat_level(&mut self, _: &Node) -> Result<i32> {
        refuse("NPC definitions from Monster Examine")
    }
    fn npc_lifepoints(&mut self, _: &Node) -> Result<Option<String>> {
        refuse("NPC definitions from Monster Examine")
    }
    fn npc_max_hit(&mut self, _: &Node) -> Result<i32> {
        refuse("the NPC swing handler from Monster Examine")
    }
    fn npc_poison_immune(&mut self, _: &Node) -> Result<bool> {
        refuse("NPC.isPoisonImmune from Monster Examine")
    }
    fn consumable(&mut self, id: i32) -> Result<Option<Consumable>> {
        use crate::world::consumables::Kind;
        let table = self.live.round.eat.table.clone();
        Ok(table.lookup(id).map(|row| {
            let row = &table.rows[row];
            match row.consumable.kind {
                // BarbarianMix extends Potion.
                Kind::Potion | Kind::BarbarianMix => Consumable::Potion {
                    name: row.name.to_string(),
                    ids: row.consumable.ids.clone(),
                },
                _ => Consumable::Other,
            }
        }))
    }
    fn potion_effect(&mut self, who: Who<'_, Node>, potion: &str) -> Result<()> {
        let p = self.who(who)?;
        self.live
            .consumable_effect(&p, potion)
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
}
