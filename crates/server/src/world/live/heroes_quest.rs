//! Heroes' Quest in the live world (docs/heroes-quest.md, "The live binding"):
//! `HeroesQuestListener`'s lambdas (the Black Arm Gang's office door, the
//! kitchen door and wall, the mansion's front door, Grip's drinks cabinet, the
//! back door and the chest door with their keys, the chest and the fire
//! feather's ground-item "take") and `GripBehavior` (a Black Arm member cannot
//! attack Grip; his death moves the killer on and drops his key ring for
//! anyone), written over the live world's services with the original's
//! messages, ids, checks and their order. The dialogue files the doors open
//! are the ported ones (content::burthorpe); no corpus checks the lambdas
//! themselves: the scenario `tests/live_quests/heroes_quest.toml` walks them
//! with two characters, one per gang.
//!
//! The binding keeps no per-player state (every flag is a saved attribute), so
//! a logout leaves nothing behind.
use super::{P, host::Live};
use crate::world::{
    combat_pulse as cp,
    combat_swing::{self as cs, CombatStyle},
    content::{
        Actor, ApiContainer, Services,
        burthorpe::{
            charlie_the_cook_dialogue as charlie, files as f, garv_dialogue as garv,
            grubor_dialogue as grubor, heroes_quest as q, hq,
        },
        listener::ListenerHost,
    },
    dialogue::{self as d, Error, File, FileBody, Result},
    dialogue_dsl::{self, Dialogue, api},
    doors::{self, Location},
    ground_item::Handle as Ground,
    ground_manager as manager,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_behaviour as nb,
};
use std::sync::Arc;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn cerr(e: Error) -> cs::Error {
    match e {
        Error::Null => cs::Error::Null,
        other => cs::Error::Binding(format!("{other:?}")),
    }
}
type R<T> = std::result::Result<T, String>;

/// The scanned class this module installs.
pub const LISTENER_CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.heroesquest.HeroesQuestListener";

/// `Scenery.DOOR_2626` (the Black Arm Gang's office), `DOOR_2628` (the
/// kitchen), `WALL_2629` (the kitchen wall), `DOOR_2627` (the mansion's front
/// door), `CUPBOARD_2636`, `DOOR_2622` (the back door), `DOOR_2621` (the chest
/// door), `CHEST_2632` (closed) and `CHEST_2633` (open).
const OFFICE_DOOR: i32 = 2626;
const KITCHEN_DOOR: i32 = 2628;
const KITCHEN_WALL: i32 = 2629;
const FRONT_DOOR: i32 = 2627;
const CUPBOARD: i32 = 2636;
const BACK_DOOR: i32 = 2622;
const CHEST_DOOR: i32 = 2621;
const CHEST_CLOSED: i32 = 2632;
const CHEST_OPEN: i32 = 2633;
/// `Items.MISCELLANEOUS_KEY_1586`, `GRIPS_KEY_RING_1588`, `PETES_CANDLESTICK_1577`, `ICE_GLOVES_1580`.
pub const MISCELLANEOUS_KEY: i32 = 1586;
pub const GRIPS_KEY_RING: i32 = 1588;
pub const PETES_CANDLESTICK: i32 = 1577;
pub const ICE_GLOVES: i32 = 1580;
/// `NPCs.PIRATE_GUARD_799`, `NPCs.GRIP_792`.
const PIRATE_GUARD: i32 = 799;
pub const GRIP: i32 = 792;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HqLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for HqLambda {}

/// The listener's lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    OfficeDoor,
    KitchenDoor,
    KitchenWall,
    FrontDoor,
    Cupboard,
    BackDoor,
    KeyOnBackDoor,
    ChestDoor,
    KeyRingOnChestDoor,
    OpenChest,
    CloseChest,
    SearchChest,
    TakeFeather,
}

impl Live {
    /// The listeners of the scanned class.
    pub fn install_heroes_quest(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&LISTENER_CLASS) {
            return Ok(());
        }
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| Function::new(kind, LISTENER_CLASS, HqLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let ground = listeners::Kind::GroundItem.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |used: i32, with: i32, l: Lambda| {
            registry
                .add_use_ids(scenery, used, &[with], f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        // defineListeners, in the source's order.
        on(&[OFFICE_DOOR], scenery, &["open"], Lambda::OfficeDoor)?;
        on(&[KITCHEN_DOOR], scenery, &["open"], Lambda::KitchenDoor)?;
        on(&[KITCHEN_WALL], scenery, &["push"], Lambda::KitchenWall)?;
        on(&[FRONT_DOOR], scenery, &["open"], Lambda::FrontDoor)?;
        on(&[CUPBOARD], scenery, &["search"], Lambda::Cupboard)?;
        on(&[BACK_DOOR], scenery, &["open"], Lambda::BackDoor)?;
        use_with(MISCELLANEOUS_KEY, BACK_DOOR, Lambda::KeyOnBackDoor)?;
        on(&[CHEST_DOOR], scenery, &["open"], Lambda::ChestDoor)?;
        use_with(GRIPS_KEY_RING, CHEST_DOOR, Lambda::KeyRingOnChestDoor)?;
        on(&[CHEST_CLOSED], scenery, &["open"], Lambda::OpenChest)?;
        on(&[CHEST_OPEN], scenery, &["close"], Lambda::CloseChest)?;
        on(&[CHEST_OPEN], scenery, &["search"], Lambda::SearchChest)?;
        on(&[q::FIRE_FEATHER], ground, &["take"], Lambda::TakeFeather)?;
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn heroes_quest_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Heroes' Quest: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.hq_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Heroes' Quest {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn heroes_quest_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        _used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Heroes' Quest: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.hq_use(lambda, &p, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Heroes' Quest {lambda:?}: {e:?}"))
    }

    fn hq_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::OfficeDoor => {
                if hq::stage(self, &p.0)? >= 2
                    && hq::attr(self, &p.0, q::ATTR_GRUBOR_LETS_YOU_IN)?
                    && hq::is_black_arm(self, &p.0)?
                {
                    self.hq_door(p, node)?;
                } else {
                    self.hq_open_file(p, grubor::file()?, grubor::NPC)?;
                }
            }
            Lambda::KitchenDoor => {
                if hq::stage(self, &p.0)? >= 3 && hq::is_phoenix(self, &p.0)? {
                    self.hq_door(p, node)?;
                } else {
                    f::send_dialogue(self, &p.0, "This door is locked.")?;
                }
            }
            Lambda::KitchenWall => {
                if hq::stage(self, &p.0)? >= 4 && hq::is_phoenix(self, &p.0)? {
                    self.hq_door(p, node)?;
                } else {
                    self.hq_open_file(p, charlie::file()?, charlie::NPC)?;
                }
            }
            Lambda::FrontDoor => {
                if hq::stage(self, &p.0)? >= 4 && hq::is_black_arm(self, &p.0)? {
                    self.hq_door(p, node)?;
                } else {
                    self.hq_open_file(p, garv::file()?, garv::NPC)?;
                }
            }
            Lambda::Cupboard => {
                let file = File::new(CupboardDialogue);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
            }
            Lambda::BackDoor => {
                if hq::attr(self, &p.0, q::ATTR_HAS_OPENED_BACKDOOR)? {
                    self.hq_door(p, node)?;
                } else {
                    f::send_dialogue(self, &p.0, "This door is locked.")?;
                }
            }
            Lambda::ChestDoor => {
                if hq::attr(self, &p.0, q::ATTR_HAS_OPENED_CHEST_DOOR)? {
                    self.hq_door(p, node)?;
                } else {
                    f::send_dialogue(self, &p.0, "This door is locked.")?;
                }
            }
            Lambda::OpenChest => {
                let chest = scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, CHEST_OPEN, -1, None)?;
            }
            Lambda::CloseChest => {
                let chest = scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, CHEST_CLOSED, -1, None)?;
            }
            Lambda::SearchChest => {
                if self.api_in_inventory(&p.0, PETES_CANDLESTICK, 1)? {
                    self.inner
                        .message(p, "You search the chest but find nothing.")
                        .map_err(bind)?;
                } else {
                    hq::advance(self, &p.0, 4, 5)?;
                    f::send_dialogue(
                        self,
                        &p.0,
                        "You find two candlesticks in the chest. So that will be one for you, and one for the person who killed Grip for you.",
                    )?;
                    self.api_add_item_or_drop(&p.0, PETES_CANDLESTICK, 2)?;
                }
            }
            Lambda::TakeFeather => {
                let ground = ground_of(node)?;
                if self.api_in_equipment(&p.0, ICE_GLOVES, 1)? {
                    self.api_add_item(&p.0, q::FIRE_FEATHER, 1, ApiContainer::Inventory)?;
                    self.hq_remove_ground(p, &ground)?;
                } else {
                    self.api_send_chat(Actor::Player(&p.0), "Ouch!", -1)?;
                    cp::impact::manual_hit(self, p, Some(p), 9, Some(cp::HitsplatType::Normal))
                        .map_err(bind)?;
                    self.inner.drain(p);
                    self.inner
                        .message(
                            p,
                            "It is too hot to take. You need something cold to pick it up with.",
                        )
                        .map_err(bind)?;
                }
            }
            _ => return Err(Error::Binding(format!("{lambda:?} is not an `on` lambda"))),
        }
        Ok(true)
    }

    fn hq_use(&mut self, lambda: Lambda, p: &P, with: &super::items::Node) -> Result<bool> {
        let key = match lambda {
            Lambda::KeyOnBackDoor => q::ATTR_HAS_OPENED_BACKDOOR,
            Lambda::KeyRingOnChestDoor => q::ATTR_HAS_OPENED_CHEST_DOOR,
            _ => {
                return Err(Error::Binding(format!(
                    "{lambda:?} is not a use-with lambda"
                )));
            }
        };
        hq::set_attr(self, &p.0, key)?;
        self.hq_door(p, with)?;
        Ok(true)
    }

    /// `handleAutowalkDoor(player, node.asScenery())`.
    fn hq_door(&mut self, p: &P, node: &super::items::Node) -> Result<()> {
        let door = scenery_of(node)?;
        ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
        Ok(())
    }

    /// `openDialogue(player, file, NPC(id))`: a new NPC of the type, not in
    /// the world, as the file's NPC.
    fn hq_open_file(&mut self, p: &P, file: File<Live>, npc: i32) -> Result<()> {
        let npc = dialogue_dsl::Host::new_npc(self, npc)?;
        api::open_dialogue(self, &p.0, &Dialogue::File(file), &[d::Arg::Npc(npc)])
    }

    /// `removeGroundItem(groundItem)`: GroundItemManager.destroy.
    fn hq_remove_ground(&mut self, p: &P, ground: &Ground) -> Result<()> {
        let destroyed = super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            manager::destroy(w, &manager, Some(ground.clone()))
        });
        self.inner.drain(p);
        destroyed.map(|_| ()).map_err(bind)
    }

    /// `Repository.findNPC(id)`: the first active NPC of the type.
    fn hq_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .find(|(_, row)| row.id == id && row.active)
            .map(|(node, _)| *node);
        match node {
            None => Ok(None),
            Some(node) => self
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(bind),
        }
    }

    /// The cupboard file's stage 2: `end()`, then Grip's chat and his walk
    /// to the cabinet (`forceWalk(grip, Location(2777, 3198, 0), "smart")`).
    fn hq_grip_to_cabinet(&mut self) -> Result<()> {
        let grip = self.hq_find_npc(GRIP)?.ok_or(Error::Null)?;
        self.api_send_chat(Actor::Npc(&grip), "Stay out of my drinks cabinet!", -1)?;
        let node = grip.node();
        self.with_walk(|world| {
            let path = world.find_path(
                node,
                Location::new(2777, 3198, 0),
                crate::world::movement::SMART,
                true,
            )?;
            world.walk_path(node, path)
        })
        .map_err(bind)?;
        self.drain_all();
        Ok(())
    }

    /// GripBehavior.canBeAttackedBy: a Black Arm member is refused (with the
    /// anonymous DialogueFile); anyone else may attack.
    fn hq_grip_attackable(&mut self, attacker: &P) -> Result<bool> {
        if self.inner.is_player_node(attacker.node()) && hq::is_black_arm(self, &attacker.0)? {
            let file = File::new(GripRefusal);
            api::open_dialogue(self, &attacker.0, &Dialogue::File(file), &[])?;
            self.inner.drain(attacker);
            return Ok(false);
        }
        Ok(true)
    }

    /// GripBehavior.onDeathFinished: stage 4 to 5 for a player killer, and
    /// Grip's key ring where he died, for 5000 ticks, visible to all.
    fn hq_grip_died(&mut self, grip: &P, killer: &P) -> Result<()> {
        if !self.inner.is_player_node(killer.node()) {
            return Ok(());
        }
        hq::advance(self, &killer.0, 4, 5)?;
        let at = self
            .inner
            .state
            .node_location(grip.node())
            .map_err(bind)?
            .ok_or(Error::Null)?;
        let item = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            GRIPS_KEY_RING,
            1,
            1000,
            &self.inner.items,
        ));
        super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            let ground = crate::world::ground_item::construct(w, &item, Some(at), 5000, None)?;
            {
                let mut g = ground.write();
                g.force_visible = true;
                g.remain_private = false;
            }
            let created = manager::create(w, &manager, Some(ground))?;
            created.write().remain_private = false;
            Ok::<(), manager::Error>(())
        })
        .map_err(bind)?;
        self.drain_all();
        Ok(())
    }
}

/// The cupboard's anonymous DialogueFile.
pub struct CupboardDialogue;
impl FileBody<Live> for CupboardDialogue {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> Result<()> {
        let p = P(this.player().ok_or(Error::Null)?);
        match this.stage(host)? {
            0 => {
                host.content_send_npc_dialogue(
                    &p,
                    PIRATE_GUARD,
                    d::FacialExpression::Neutral,
                    false,
                    "I don't think Mr Grip will like you opening that. That's his private drinks cabinet.",
                )?;
                this.set_stage(host, 1)
            }
            1 => {
                let topics = [
                    f::topic(
                        d::FacialExpression::Neutral,
                        "He won't notice me having a quick look.",
                        2,
                    ),
                    f::topic(
                        d::FacialExpression::Neutral,
                        "Ok, I'll leave it.",
                        d::END_DIALOGUE,
                    ),
                ];
                f::topics(host, this, &topics)
            }
            2 => {
                this.end(host)?;
                host.hq_grip_to_cabinet()
            }
            _ => Ok(()),
        }
    }
}

/// GripBehavior.canBeAttackedBy's anonymous DialogueFile.
pub struct GripRefusal;
impl FileBody<Live> for GripRefusal {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> Result<()> {
        let p = this.player().ok_or(Error::Null)?;
        match this.stage(host)? {
            0 => {
                f::send_player_dialogue(
                    host,
                    &p,
                    "I can't attack the head guard here! There are too many witnesses around to see me do it! I'd have the whole of Brimhaven after me! Besides, if he dies I want the promotion!",
                )?;
                this.set_stage(host, 1)
            }
            1 => {
                let lines = dialogue_dsl::lines(&dialogue_dsl::texts(&[
                    "Perhaps you need another player's help...?",
                ]));
                let interpreter = d::Host::interpreter(host, &p)?.ok_or(Error::Null)?;
                interpreter.send_dialogue(host, Some(&lines))?;
                this.set_stage(host, d::END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}

/// GripBehavior.
pub struct GripBehaviour;
impl nb::Behaviour<Live> for GripBehaviour {
    fn can_be_attacked_by(
        &self,
        h: &mut Live,
        _: &P,
        attacker: &P,
        _: CombatStyle,
        _: bool,
    ) -> cs::Result<bool> {
        h.hq_grip_attackable(attacker).map_err(cerr)
    }
    fn on_death_finished(&self, h: &mut Live, npc: &P, killer: &P) -> cs::Result<()> {
        h.hq_grip_died(npc, killer).map_err(cerr)
    }
}

/// The behaviour `NPCBehavior.forId` answers for Grip.
pub fn behaviour_for(id: i32) -> Option<Arc<dyn nb::Behaviour<Live>>> {
    (id == GRIP).then(|| Arc::new(GripBehaviour) as Arc<dyn nb::Behaviour<Live>>)
}

fn scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
    match node {
        super::items::Node::Scenery(o) => Ok(o.clone()),
        _ => Err(Error::Null),
    }
}
fn ground_of(node: &super::items::Node) -> Result<Ground> {
    match node {
        super::items::Node::Ground(g) => Ok(g.clone()),
        _ => Err(Error::Null),
    }
}
