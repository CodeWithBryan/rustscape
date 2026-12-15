//! Vinesweeper in the live world (`world::vinesweeper`, corpus
//! `fixtures/vinesweeper`; docs/vinesweeper.md).
//!
//! Installed when the class scan names the classes: `Vinesweeper` (its
//! MapArea zone over region 6473, `populateSeeds` at its `defineListeners`,
//! the scenery, NPC and use-with listeners, `on(686)`) and `VinesweeperNPC`
//! (the rabbits' and farmers' `handleTickActions` and
//! `getMovementDestination`). The Blinkin and Winkin DialogueFiles are
//! native DialogueFiles of the player's interpreter ([`FarmerFile`]); the
//! reward shop's Buy-X and Blinkin's roots prompt are `Script::Vinesweeper`
//! (live/talk.rs). `VinesweeperTeleport.teleport` answers the tool
//! leprechauns' "teleport" option and their dialogue's farm option.
//!
//! [`Sweeper`] is the library's `Host` (and `Chat`) over the live world.
//! The companion's `SEED_LOCS` and the NPCs' `seedDestinations`
//! ([`VsWorld::farm`]) are taken out for each call; a zone enter or leave
//! a call sets off while they are out runs right after it.
//!
//! Deviations, by name:
//! - `VinesweeperNPC.handleTickActions`' own part runs right before the NPC
//!   tick kernel (where the kernel reaches `handleTickActions`). When the
//!   NPC is locked, the original returns before `super.handleTickActions()`.
//!   Here the kernel's own `handleTickActions` still runs, and it moves
//!   nothing while the NPC is locked.
//! - The "flag" option's `MovementPulse`, for a player standing on the hole,
//!   is refused by name.
//! - `RegionManager.getLocalPlayers(loc)` is the world's players within 15
//!   tiles on the plane, in node order.
use super::super::{P, host::Live};
use super::Node;
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics},
        content_api as api,
        dialogue::{self as d, File, FileBody},
        doors::Location,
        drop_tables::random as rf,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        interface_listeners::Callback,
        player_walk::NodeHandle,
        scenery::{self as builder, ReplaceMode},
        vinesweeper::{self as vs, Error, Farm, Farmer, Loc, Registration, Result, Target},
        zones::{self, Borders, EntityKind, Zone},
    },
};
use std::collections::BTreeMap;

/// The classes this binding installs.
pub const CLASS: &str = "content.minigame.vinesweeper.Vinesweeper";
pub const NPC_CLASS: &str = "content.minigame.vinesweeper.VinesweeperNPC";
pub const BLINKIN_CLASS: &str = "content.minigame.vinesweeper.BlinkinDialogue";
pub const WINKIN_CLASS: &str = "content.minigame.vinesweeper.WinkinDialogue";
/// The MapArea's zone name (ClassScanner names a MapArea's zone by its
/// class's simple name).
pub const ZONE: &str = "Vinesweeper";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A `defineListeners` `on` lambda.
#[derive(Clone, Copy, Debug)]
pub struct VsOn(pub vs::Option_);
impl crate::world::component_objects::NativeObject for VsOn {}

/// The three `onUseWith` lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VsUse {
    Spade,
    Flag,
    Root,
}
impl crate::world::component_objects::NativeObject for VsUse {}

/// `on(686)`: the reward shop's buttons.
#[derive(Clone, Copy, Debug)]
pub struct VsShop;
impl crate::world::component_objects::NativeObject for VsShop {}

/// An amount prompt's lambda: the shop's Buy-X (its button) or Blinkin's
/// roots (the DialogueFile it answers).
#[derive(Clone)]
pub enum VsScript {
    Buy(P, i32),
    Roots(P, File<Live>),
}

/// The NPCs' death attribute and the binding's statics.
#[derive(Default)]
pub struct VsWorld {
    /// `Vinesweeper` (zone, listeners, shop) is installed.
    pub installed: bool,
    /// `VinesweeperNPC` is the class of the rabbits and farmers.
    pub npcs: bool,
    /// `SEED_LOCS` and each VinesweeperNPC's `seedDestinations`, by node.
    pub farm: Farm<usize, usize>,
    /// The statics are out for a call.
    pub busy: bool,
    /// Zone enters and leaves set off while the statics are out.
    pub queued: Vec<(usize, Option<bool>)>,
    /// The pulses submitted to `GameWorld.Pulser`.
    pub pulses: Vec<(pulses::Handle, vs::Pulse<usize, usize>)>,
    /// A rabbit's `"dead"` attribute.
    pub dead: BTreeMap<usize, i32>,
    /// The tool leprechaun whose "teleport" option runs.
    pub teleporter: Option<usize>,
    /// The players who left while a destination or a pulse still named them,
    /// by the stand-in node that names them now ([`DEPARTED_BASE`] onward).
    pub departed: BTreeMap<usize, Departed>,
    pub next_departed: usize,
}

/// The first stand-in node of a departed player. The farmers' and rabbits'
/// `SeedDestination`s and the "inspect" pulse hold the Player object in the
/// original, which outlives the logout: the farmer still digs, rolls the
/// points from its static Farming level and shares half with the players
/// near it, and the changes made to the departed (already saved) Player are
/// lost with it. Here the departed player's node is renamed to a stand-in
/// that keeps its name, its static Farming level and its location; the
/// binding answers its writes with nothing and never looks up a live slot
/// for it (the node itself can be reused by the next login).
pub const DEPARTED_BASE: usize = 1 << 48;

/// What a departed player's stand-in answers.
#[derive(Clone, Debug)]
pub struct Departed {
    pub name: String,
    pub farming: i32,
    pub at: Option<Loc>,
}

/// `world::vinesweeper::Host` over the live world.
pub struct Sweeper<'a> {
    pub live: &'a mut Live,
    /// The DialogueFile being handled (`Chat`).
    file: Option<File<Live>>,
}

impl Sweeper<'_> {
    fn departed(&self, node: usize) -> Option<&Departed> {
        self.live.walk.vinesweeper.departed.get(&node)
    }
    fn p(&mut self, node: usize) -> Result<P> {
        if node >= DEPARTED_BASE {
            return Err(Error::Binding(
                "a call on a departed player outside its SeedDestination".into(),
            ));
        }
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn api<T>(
        &mut self,
        node: usize,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let p = self.p(node)?;
        let api_node = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self
            .live
            .with_content_api(|h| f(h, &api_node))
            .map_err(fail);
        self.live.inner.drain(&p);
        result
    }
    fn object(&mut self, [x, y, z]: Loc) -> Result<Option<crate::world::doors::Handle>> {
        // RegionManager.getObject(location).
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
    fn chunk(&mut self, cx: i32, cy: i32) -> Result<crate::world::chunk::HandleChunk> {
        let (bx, by) = ((vs::REGION >> 8) << 6, (vs::REGION & 0xff) << 6);
        let at = Location::new(bx + cx * 8, by + cy * 8, 0);
        self.live.walk.scene.chunk(&at).map_err(fail)
    }
    fn file(&self) -> Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| Error::Binding("a dialogue call outside the dialogue".into()))
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn locks_of(&mut self, node: usize) -> Result<(P, action_locks::ActionLocks)> {
        let p = self.p(node)?;
        let locks = self.live.inner.state.locks(&p.0).map_err(fail)?;
        Ok((p, locks))
    }
}

impl vs::Host for Sweeper<'_> {
    type P = usize;
    type N = usize;

    fn location(&mut self, p: &usize) -> Result<Loc> {
        if let Some(d) = self.departed(*p) {
            return d.at.ok_or(Error::Null);
        }
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| l.coordinates()).ok_or(Error::Null)
    }
    fn name(&mut self, p: &usize) -> Result<String> {
        if let Some(d) = self.departed(*p) {
            return Ok(d.name.clone());
        }
        let p = self.p(*p)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn attribute(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        if self.departed(*p).is_some() {
            // The departed Player's points: written to nothing here.
            return Ok(default);
        }
        match self.api(*p, |h, n| {
            api::state::get_attribute(h, n, key, api::Value::Int(default))
        })? {
            api::Value::Int(n) => Ok(n),
            _ => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        if self.departed(*p).is_some() {
            return Ok(());
        }
        self.api(*p, |h, n| {
            api::state::set_attribute(h, n, key, &api::Value::Int(value))
        })
    }
    fn set_varbit(&mut self, p: &usize, varbit: i32, value: i32) -> Result<()> {
        if self.departed(*p).is_some() {
            return Ok(());
        }
        // ContentAPI setVarbit(player, varbit, value) (save false).
        let p = self.p(*p)?;
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), varbit, value, false)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        set
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        // openOverlay(player, id): `interfaceManager.openOverlay(Component(id))`.
        let p = self.p(*p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        // `interfaceManager.closeOverlay()`.
        let p = self.p(*p)?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        // `interfaceManager.open(Component(id))`.
        let player = self.p(*p)?;
        let opened = crate::world::player_death::Host::open_component(self.live, &player.0, id)
            .map_err(fail);
        self.live.inner.drain(&player);
        opened
    }
    fn interface_config(&mut self, p: &usize, iface: i32, child: i32, hidden: bool) -> Result<()> {
        // `packetDispatch.sendInterfaceConfig(iface, child, hidden)`.
        let p = self.p(*p)?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hidden,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.live.inner.queue_native(&p, frame);
        self.live.inner.drain(&p);
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        if self.departed(*p).is_some() {
            return Ok(());
        }
        let p = self.p(*p)?;
        self.live.content_send_dialogue(&p, text).map_err(fail)
    }
    fn inventory_amount(&mut self, p: &usize, id: i32) -> Result<i32> {
        self.api(*p, |h, n| api::items::amount_in_inventory(h, n, id))
    }
    fn inventory_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.api(*p, |h, n| api::items::in_inventory(h, n, id, amount))
    }
    fn inventory_remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.api(*p, |h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn inventory_add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        if self.departed(*p).is_some() {
            // `inventory.add` on the departed Player: lost with it.
            return Ok(true);
        }
        self.api(*p, |h, n| {
            api::items::add_item(h, n, id, amount, api::Container::Inventory)
        })
    }
    fn ground_create(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        // GroundItemManager.create(Item(id, amount), player): at the
        // player's location, owned by them.
        let at = vs::Host::location(self, p)?;
        self.api(*p, |h, n| {
            let [x, y, z] = at;
            api::visuals::produce_ground_item_at(
                h,
                Some(n),
                id,
                amount,
                api::Location::new(x, y, z),
            )
            .map(|_| ())
        })
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.live
            .with_content_api(|h| api::visuals::get_item_name(h, id))
            .map_err(fail)
    }
    fn can_enter_entrana(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(*p)?;
        super::runecrafting::can_enter_entrana(self.live, &p).map_err(fail)
    }
    fn teleport(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        // ContentAPI teleport(player, loc) INSTANT.
        self.live
            .set_teleport_location_of(*p, [x, y, z])
            .map_err(Error::Binding)
    }
    fn visualize(&mut self, p: &usize, anim: i32, gfx: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(
                &p,
                Some(Animation::new(anim)),
                Some(Graphics::new(gfx, 0, 0)),
            )
            .map_err(fail)
    }
    fn animate(&mut self, p: &usize, anim: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, Some(Animation::new(anim)), None)
            .map_err(fail)
    }
    fn graphics(&mut self, p: &usize, gfx: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .entity_visualize(&p, None, Some(Graphics::new(gfx, 0, 0)))
            .map_err(fail)
    }
    fn face_location(&mut self, p: &usize, loc: Loc) -> Result<()> {
        let p = self.p(*p)?;
        self.live.content_face_location(&p, loc).map_err(fail)
    }
    fn lock(&mut self, p: &usize, ticks: Option<i32>) -> Result<()> {
        let (_, locks) = self.locks_of(*p)?;
        let state = &mut self.live.inner.state;
        match ticks {
            None => locks.lock_forever(state, &mut action_locks::Clock),
            Some(t) => locks.lock(t, state, &mut action_locks::Clock),
        }
        .map_err(fail)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let (_, locks) = self.locks_of(*p)?;
        locks.unlock();
        Ok(())
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        if let Some(d) = self.departed(*p) {
            return if skill == vs::FARMING {
                Ok(d.farming)
            } else {
                Err(Error::Binding(format!("a departed player's level {skill}")))
            };
        }
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        // skills.addExperience(skill, xp): playerMod false.
        let p = self.p(*p)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, &p, skill, xp, false)
                .map_err(fail);
        self.live.inner.drain(&p);
        added
    }
    fn timer_active(&mut self, p: &usize, name: &str) -> Result<bool> {
        // hasTimerActive(player, name): the player's timer manager (the
        // live ContentAPI does not bind TimerManager.getTimer).
        self.live.has_timer_of(*p, name).map_err(fail)
    }
    fn play_audio(&mut self, p: &usize, id: i32, delay: i32, loops: i32) -> Result<()> {
        // playAudio(player, id, delay, loops): no location, so the
        // AudioPacket to the player alone (the live ContentAPI does not
        // bind PacketRepository.send).
        let p = self.p(*p)?;
        self.live.inner.queue_native(
            &p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        self.live.inner.drain(&p);
        Ok(())
    }
    fn set_essence_teleporter(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.global.essence_teleporter = id)
            .map_err(fail)
    }
    fn set_teleport_location(&mut self, p: &usize, loc: Loc) -> Result<()> {
        self.live
            .set_teleport_location_of(*p, loc)
            .map_err(Error::Binding)
    }
    fn npc_dialogue_angry(&mut self, p: &usize, npc: i32, text: &str) -> Result<()> {
        // sendNPCDialogue(player, npc, msg, OLD_ANGRY1).
        let p = self.p(*p)?;
        self.live
            .content_send_npc_dialogue(&p, npc, d::FacialExpression::OldAngry1, false, text)
            .map_err(fail)
    }
    fn buy_x_prompt(&mut self, p: &usize, button: i32) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .vinesweeper_prompt(&p, None, VsScript::Buy(p.clone(), button))
            .map_err(fail)
    }
    fn open_dialogue(&mut self, p: &usize, file: Farmer, stage: i32, npc: &usize) -> Result<()> {
        // openDialogue(player, dialogue, npc), the file's stage set first.
        let player = self.p(*p)?;
        let npc = self.p(*npc)?;
        let file = File::new(FarmerFile(file));
        file.set_base_stage(stage);
        let dialogue = crate::world::dialogue_dsl::Dialogue::File(file);
        let opened = crate::world::dialogue_dsl::api::open_dialogue(
            self.live,
            &player.0,
            &dialogue,
            &[d::Arg::Npc(npc)],
        );
        self.live.inner.drain(&player);
        opened.map_err(fail)
    }
    fn submit(&mut self, pulse: vs::Pulse<usize, usize>) -> Result<()> {
        // GameWorld.Pulser.submit(pulse): `Pulse(delay, player)` checks the
        // player, the NPCs' `Pulse(3)` nothing.
        let checks = match &pulse {
            vs::Pulse::FlagMove { .. } => {
                return Err(Error::Binding(
                    "not ported in the live world: Vinesweeper's \"flag\" MovementPulse (a player standing on the hole)"
                        .into(),
                ));
            }
            vs::Pulse::PlantFlag { player, .. }
            | vs::Pulse::FeedRabbit { player, .. }
            | vs::Pulse::Teleport { player, .. } => vec![Some(*player)],
            vs::Pulse::Inspect { .. }
            | vs::Pulse::FarmerSeed { .. }
            | vs::Pulse::FarmerFlag { .. } => Vec::new(),
        };
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(checks)),
            pulses::Class::Other,
            pulse_class(&pulse).into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.walk.vinesweeper.pulses.push((handle, pulse));
        Ok(())
    }
    fn random(&mut self, a: i32, b: i32) -> Result<i32> {
        Ok(rf::random_range(&mut self.live.inner.generators, a, b))
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }

    fn load_region(&mut self) -> Result<()> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .load(vs::REGION, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn chunk_objects(&mut self, cx: i32, cy: i32) -> Result<Vec<(Loc, i32)>> {
        // `chunk.objects[x][y][i]` of plane 0: the objects shown there.
        let chunk = self.chunk(cx, cy)?;
        let objects = chunk.read().objects.clone();
        let objects = objects.read();
        let mut out = Vec::new();
        for column in objects.iter() {
            for tile in column.iter() {
                for o in tile.iter().flatten() {
                    let o = o.read();
                    if o.renderable {
                        out.push((o.location.coordinates(), o.id));
                    }
                }
            }
        }
        Ok(out)
    }
    fn scenery(&mut self, loc: Loc) -> Result<Option<i32>> {
        Ok(self.object(loc)?.map(|o| o.read().id))
    }
    fn static_objects(&mut self, [x, y, z]: Loc) -> Result<Vec<Option<i32>>> {
        // `chunk.getStatObjects(chunkOffsetX, chunkOffsetY)`.
        let chunk = self
            .live
            .walk
            .scene
            .chunk(&Location::new(x, y, z))
            .map_err(fail)?;
        let objects = chunk.read().static_objects.clone();
        let objects = objects.read();
        Ok(objects[(x & 7) as usize][(y & 7) as usize]
            .iter()
            .map(|o| o.as_ref().map(|o| o.read().id))
            .collect())
    }
    fn replace_scenery(&mut self, loc: Loc, old: i32, id: i32) -> Result<()> {
        // SceneryBuilder.replace(scenery, scenery.transform(id)): the
        // scenery found at its tile.
        let Some(object) = self.object(loc)? else {
            return Ok(());
        };
        if object.read().id != old {
            return Ok(());
        }
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::transform(
            &mut walk.scene.definitions,
            &object,
            id,
            None,
            None,
            None,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&object),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn shuffle(&mut self, list: &mut Vec<Loc>) -> Result<()> {
        // Collections.shuffle(list) on its own generator.
        rf::shuffle(&mut self.live.inner.generators, list);
        Ok(())
    }

    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(n)
            .map(|r| r.id)
            .ok_or(Error::Null)
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        vs::Host::location(self, n)
    }
    fn local_npcs(&mut self, p: &usize, ids: &[i32], distance: i32) -> Result<Vec<usize>> {
        // findLocalNPCs(player, ids, distance):
        // `RegionManager.getLocalNpcs(player, distance)` filtered by id.
        let [x, y, z] = vs::Host::location(self, p)?;
        let found = self
            .live
            .local(
                Location::new(x, y, z),
                distance,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(fail)?;
        let installed = self.live.walk.vinesweeper.npcs;
        let mut out = Vec::new();
        for n in found.into_iter().map(|h| h.node) {
            let id = self.live.inner.npcs.rows.get(&n).map(|r| r.id);
            if id.is_some_and(|id| ids.contains(&id))
                && installed
                && is_vinesweeper_npc(self.live, n)
            {
                out.push(n);
            }
        }
        Ok(out)
    }
    fn region_npcs(&mut self, n: &usize) -> Result<Vec<usize>> {
        let at = self
            .live
            .inner
            .state
            .node_location(*n)
            .map_err(fail)?
            .ok_or(Error::Null)?;
        let region = self
            .live
            .walk
            .scene
            .region(super::super::walk::region_id(&at));
        let list = crate::world::dynamic_region::assemble_npc_list(&region, 0).map_err(fail)?;
        let installed = self.live.walk.vinesweeper.npcs;
        Ok(list
            .into_iter()
            .flatten()
            .map(|h| h.node)
            .filter(|n| installed && is_vinesweeper_npc(self.live, *n))
            .collect())
    }
    fn local_players(&mut self, [x, y, z]: Loc) -> Result<Vec<usize>> {
        // RegionManager.getLocalPlayers(loc): within 15 tiles on the plane.
        let nodes: Vec<usize> = self.live.inner.players.keys().copied().collect();
        let mut out = Vec::new();
        for node in nodes {
            if !self.live.inner.node_active(node) {
                continue;
            }
            if let Some(at) = self.live.inner.state.node_location(node).map_err(fail)? {
                let [px, py, pz] = at.coordinates();
                if pz == z && (px - x).abs() <= 15 && (py - y).abs() <= 15 {
                    out.push(node);
                }
            }
        }
        Ok(out)
    }
    fn reset_walk(&mut self, n: &usize) -> Result<()> {
        // NPC.resetWalk(): `nextWalk = ticks - 1`, walkingQueue.reset().
        let ticks = self.live.inner.ticks;
        if let Some(row) = self.live.inner.npcs.rows.get(n) {
            row.brain.fields.write().next_walk = ticks.wrapping_sub(1);
        }
        let npc = self.p(*n)?;
        self.live.walk_reset(&npc).map_err(fail)
    }
    fn npc_invisible(&mut self, n: &usize) -> Result<bool> {
        // NPC.isInvisible.
        let ticks = self.live.inner.ticks;
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let respawn = row.brain.fields.read().respawn_tick;
        let invisible = self
            .live
            .inner
            .npcs
            .ai
            .get(n)
            .is_some_and(|ai| ai.invisible);
        Ok(!self.live.inner.node_active(*n) || respawn > ticks || invisible)
    }
    fn npc_dead(&mut self, n: &usize) -> Result<bool> {
        let npc = self.p(*n)?;
        crate::world::npc_behaviour::Host::is_dead(self.live, &npc).map_err(fail)
    }
    fn npc_dead_until(&mut self, n: &usize) -> Result<i32> {
        Ok(*self.live.walk.vinesweeper.dead.get(n).unwrap_or(&0))
    }
    fn set_npc_dead_until(&mut self, n: &usize, tick: i32) -> Result<()> {
        self.live.walk.vinesweeper.dead.insert(*n, tick);
        Ok(())
    }
    fn npc_locked(&mut self, n: &usize) -> Result<bool> {
        let (_, locks) = self.locks_of(*n)?;
        let state = &mut self.live.inner.state;
        Ok(locks
            .is_kind_locked(
                action_locks::Kind::Movement,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)?
            || locks
                .is_kind_locked(
                    action_locks::Kind::Interaction,
                    state,
                    &mut action_locks::Clock,
                )
                .map_err(fail)?)
    }
    fn npc_lock(&mut self, n: &usize, ticks: Option<i32>) -> Result<()> {
        vs::Host::lock(self, n, ticks)
    }
    fn npc_unlock(&mut self, n: &usize) -> Result<()> {
        vs::Host::unlock(self, n)
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        use crate::world::content::{Actor, Services};
        let npc = self.p(*n)?;
        Services::api_send_chat(self.live, Actor::Npc(&npc), text, -1).map_err(fail)
    }
    fn npc_animate(&mut self, n: &usize, anim: i32) -> Result<()> {
        self.live
            .npc_animate(*n, Some(Animation::new(anim)), None)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_graphics(&mut self, n: &usize, gfx: i32) -> Result<()> {
        self.live
            .npc_animate(*n, None, Some(Graphics::new(gfx, 0, 0)))
            .map(|_| ())
            .map_err(fail)
    }
    fn projectile(&mut self, n: &usize, p: &usize, gfx: i32) -> Result<()> {
        // Projectile.create(npc, player, gfx).send().
        // Projectile.create(source, victim, id): heights 40 and 36, delay
        // 41, speed (int) (46 + distance * 5) from the source's centre,
        // angle 5, distance size << 5.
        let npc = self.p(*n)?;
        let player = self.p(*p)?;
        let sent = self
            .live
            .projectile_speed_based(&npc, &player, gfx, 40, 36, 41, 5, 5.0)
            .map_err(fail)?;
        let out = self.live.projectile_send(sent).map_err(fail);
        self.live.inner.drain(&player);
        out
    }
    fn finalize_death(&mut self, n: &usize, p: &usize) -> Result<()> {
        let npc = self.p(*n)?;
        let killer = self.p(*p)?;
        super::super::subclasses::npc_finalize_death(self.live, &npc.0, &killer.0).map_err(fail)
    }
    fn npc_teleport_to_spawn(&mut self, n: &usize) -> Result<()> {
        // `properties.teleportLocation = properties.spawnLocation`.
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let spawn = row.brain.fields.read().spawn.clone();
        let actor = self.live.inner.state.actor(*n).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = spawn;
        Ok(())
    }
}

impl vs::Chat for Sweeper<'_> {
    fn npcl(&mut self, _: &usize, text: &str) -> Result<()> {
        let file = self.file()?;
        file.npcl_plain(self.live, Some(&d::text(text)))
            .map(|_| ())
            .map_err(fail)
    }
    fn playerl(&mut self, _: &usize, text: &str) -> Result<()> {
        let file = self.file()?;
        file.playerl_plain(self.live, Some(&d::text(text)))
            .map(|_| ())
            .map_err(fail)
    }
    fn options(&mut self, _: &usize, texts: &[&str]) -> Result<()> {
        let file = self.file()?;
        let lines = crate::world::content::java_plugin::lines(texts);
        file.options(self.live, &lines, None).map_err(fail)
    }
    fn end(&mut self, _: &usize) -> Result<()> {
        let file = self.file()?;
        file.end(self.live).map_err(fail)
    }
    fn roots_prompt(&mut self, p: &usize) -> Result<()> {
        let file = self.file()?;
        let p = self.p(*p)?;
        self.live
            .vinesweeper_prompt(
                &p,
                Some("Enter an amount:"),
                VsScript::Roots(p.clone(), file),
            )
            .map_err(fail)
    }
}

/// A rabbit or a farmer (`VinesweeperNPC.getIds()`).
fn is_vinesweeper_npc(live: &Live, node: usize) -> bool {
    live.inner
        .npcs
        .rows
        .get(&node)
        .is_some_and(|row| vs::RABBITS.contains(&row.id) || vs::FARMERS.contains(&row.id))
}

fn pulse_class(pulse: &vs::Pulse<usize, usize>) -> &'static str {
    match pulse {
        vs::Pulse::FlagMove { .. } => {
            "content.minigame.vinesweeper.Vinesweeper$defineListeners$5$1"
        }
        vs::Pulse::PlantFlag { .. } => {
            "content.minigame.vinesweeper.Vinesweeper$Companion$plantFlag$1"
        }
        vs::Pulse::Inspect { .. } => "content.minigame.vinesweeper.Vinesweeper$defineListeners$7$1",
        vs::Pulse::FeedRabbit { .. } => {
            "content.minigame.vinesweeper.Vinesweeper$Companion$feedRabbit$1"
        }
        vs::Pulse::Teleport { .. } => {
            "content.minigame.vinesweeper.Vinesweeper$Companion$VinesweeperTeleport$teleport$1"
        }
        vs::Pulse::FarmerSeed { .. } => {
            "content.minigame.vinesweeper.VinesweeperNPC$handleFarmerSeed$1"
        }
        vs::Pulse::FarmerFlag { .. } => {
            "content.minigame.vinesweeper.VinesweeperNPC$handleFarmerFlag$1"
        }
    }
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("{other:?}")),
    }
}

/// `BlinkinDialogue` or `WinkinDialogue`.
pub struct FarmerFile(pub Farmer);
impl FileBody<Live> for FarmerFile {
    fn class_name(&self) -> &str {
        match self.0 {
            Farmer::Blinkin => BLINKIN_CLASS,
            Farmer::Winkin => WINKIN_CLASS,
        }
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = this.player().ok_or(d::Error::Null)?;
        let stage = this.stage(host)?;
        let farmer = self.0;
        let next = host
            .with_sweeper(Some(this.clone()), |h, _| {
                vs::dialogue(h, &p.node, farmer, stage, button)
            })
            .map_err(dialogue_error)?;
        if next != stage {
            this.set_stage(host, next)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The MapZone ClassScanner makes for the MapArea.
pub struct FarmArea;
impl zones::Behavior<Live> for FarmArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        // `clazz.areaEnter(e)`, then `super.enter(e)`.
        if matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            host.vinesweeper_queue(entity.node, None)
                .map_err(|e| zones::Error::Binding(format!("{e:?}")))?;
        }
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        // `clazz.areaLeave(e, logout)`, then `super.leave` (true).
        if matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            host.vinesweeper_queue(entity.node, Some(logout))
                .map_err(|e| zones::Error::Binding(format!("{e:?}")))?;
        }
        Ok(true)
    }
}

/// The lambda names of `defineListeners`, in registration order.
fn lambda(n: usize) -> String {
    format!("{CLASS}$defineListeners${n}")
}

impl Live {
    /// Runs `f` with the statics out of the world, then the zone changes it
    /// set off.
    pub fn with_sweeper<T>(
        &mut self,
        file: Option<File<Live>>,
        f: impl FnOnce(&mut Sweeper<'_>, &mut Farm<usize, usize>) -> Result<T>,
    ) -> Result<T> {
        if self.walk.vinesweeper.busy {
            // A dialogue stage inside a listener holding the statics never
            // touches them.
            let mut empty = Farm::default();
            return f(&mut Sweeper { live: self, file }, &mut empty);
        }
        self.walk.vinesweeper.busy = true;
        let mut farm = std::mem::take(&mut self.walk.vinesweeper.farm);
        let out = f(&mut Sweeper { live: self, file }, &mut farm);
        self.walk.vinesweeper.farm = farm;
        self.walk.vinesweeper.busy = false;
        let after = self.vinesweeper_run_queued();
        let out = out?;
        after?;
        Ok(out)
    }

    /// A zone enter (`None`) or leave (its logout flag): now, or after the
    /// running call.
    fn vinesweeper_queue(&mut self, p: usize, leave: Option<bool>) -> Result<()> {
        self.walk.vinesweeper.queued.push((p, leave));
        if self.walk.vinesweeper.busy {
            return Ok(());
        }
        self.vinesweeper_run_queued()
    }

    fn vinesweeper_run_queued(&mut self) -> Result<()> {
        while !self.walk.vinesweeper.queued.is_empty() {
            let (p, leave) = self.walk.vinesweeper.queued.remove(0);
            if !self.inner.players.contains_key(&p) {
                continue;
            }
            match leave {
                None => self.with_sweeper(None, |h, _| vs::area_enter(h, &p))?,
                Some(logout) => self.with_sweeper(None, |h, _| vs::area_leave(h, &p, logout))?,
            }
        }
        Ok(())
    }

    /// Vinesweeper (its MapArea, `populateSeeds`, the listeners, `on(686)`)
    /// and VinesweeperNPC: each if the class scan names it.
    pub fn install_vinesweeper(&mut self) -> std::result::Result<(), String> {
        if crate::startup::scan::section("scan.initializable").contains(&NPC_CLASS) {
            self.walk.vinesweeper.npcs = true;
        }
        let content = crate::startup::scan::section("scan.contentInterfaces");
        if !content.contains(&CLASS) {
            return Ok(());
        }
        let err = |e: &dyn std::fmt::Debug| format!("{CLASS}: {e:?}");
        // defineListeners: populateSeeds() first.
        self.with_sweeper(None, |h, f| vs::populate_seeds(h, f))
            .map_err(|e| err(&e))?;
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        let npc = listeners::Kind::Npc.ordinal();
        let mut n = 0;
        for r in vs::registrations() {
            n += 1;
            match r {
                Registration::On(ids, is_scenery, option, handler) => {
                    let f = Function::new(FunctionKind::On, lambda(n), VsOn(handler));
                    let kind = if is_scenery { scenery } else { npc };
                    registry
                        .add_ids(&casing, &ids, kind, &[option.encode_utf16().collect()], f)
                        .map_err(|e| err(&e))?;
                }
                Registration::UseWith(is_scenery, used, with) => {
                    let which = match used {
                        vs::SPADE => VsUse::Spade,
                        vs::FLAG => VsUse::Flag,
                        _ => VsUse::Root,
                    };
                    let f = Function::new(FunctionKind::UseWith, lambda(n), which);
                    let kind = if is_scenery { scenery } else { npc };
                    for id in with {
                        registry
                            .add_use(used, id, kind, f.clone())
                            .map_err(|e| err(&e))?;
                    }
                }
            }
        }
        // defineInterfaceListeners: on(686).
        self.listeners
            .add(vs::IFACE, None, Callback::button(VsShop))
            .map_err(|e| err(&e))?;
        // The MapArea: its zone over region 6473.
        let map_zone = Zone::new(Some(ZONE), true, &[], FarmArea);
        let (bx, by) = ((vs::REGION >> 8) << 6, (vs::REGION & 0xff) << 6);
        map_zone
            .register(self, &Borders::new(bx, by, bx + 63, by + 63))
            .map_err(|e| err(&e))?;
        map_zone.configure(self).map_err(|e| err(&e))?;
        self.walk.vinesweeper.installed = true;
        Ok(())
    }

    /// A listener's `on` lambda at its arrival.
    pub fn vinesweeper_on(&mut self, on: VsOn, p: &Node, n: &Node) -> Result<bool> {
        let Node::Player(player) = p else {
            return Err(Error::Cast);
        };
        let target = match n {
            Node::Scenery(s) => {
                let s = s.read();
                Target::Scenery(s.location.coordinates(), s.id)
            }
            Node::Npc(npc) => Target::Npc(npc.node),
            _ => return Err(Error::Cast),
        };
        let node = player.node;
        let out = self.with_sweeper(None, |h, f| vs::handle(h, f, &node, on.0, &target));
        self.inner.drain(&P(player.clone()));
        out
    }

    /// An `onUseWith` lambda at its arrival.
    pub fn vinesweeper_use(&mut self, which: VsUse, p: &Node, with: &Node) -> Result<bool> {
        let Node::Player(player) = p else {
            return Err(Error::Cast);
        };
        let node = player.node;
        let out = match (which, with) {
            (VsUse::Spade, Node::Scenery(s)) => {
                let at = s.read().location.coordinates();
                self.with_sweeper(None, |h, f| vs::spade_on_hole(h, f, &node, at))
            }
            (VsUse::Flag, Node::Scenery(s)) => {
                let hole = {
                    let s = s.read();
                    (s.location.coordinates(), s.id)
                };
                self.with_sweeper(None, |h, _| vs::flag_on_hole(h, &node, hole))
            }
            (VsUse::Root, Node::Npc(npc)) => {
                let rabbit = npc.node;
                self.with_sweeper(None, |h, _| vs::root_on_rabbit(h, &node, &rabbit))
            }
            _ => Err(Error::Cast),
        };
        self.inner.drain(&P(player.clone()));
        out
    }

    /// The reward shop's buttons (`on(686)`), if the callback is this
    /// binding's.
    pub fn vinesweeper_button(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: crate::world::interface_listeners::Button,
    ) -> Option<Result<bool>> {
        callback.value::<VsShop>()?;
        let node = owner.node;
        let out = self.with_sweeper(None, |h, _| {
            vs::shop_button(h, &node, button.opcode, button.button)
        });
        self.inner.drain(&P(owner.clone()));
        Some(out)
    }

    /// An amount prompt answered.
    pub fn vinesweeper_amount(&mut self, script: &VsScript, value: Option<i32>) -> Result<()> {
        // The lambdas' `value as Int` / `amount: Int`.
        let amount = value.ok_or(Error::Cast)?;
        match script {
            VsScript::Buy(p, button) => {
                let node = p.node();
                let button = *button;
                self.with_sweeper(None, |h, _| vs::buy(h, &node, button, amount))
            }
            VsScript::Roots(p, file) => {
                let node = p.node();
                let file = file.clone();
                let stage = file.stage(self).map_err(fail)?;
                let next = self.with_sweeper(Some(file.clone()), |h, _| {
                    vs::roots_input(h, &node, stage, amount)
                })?;
                if next != stage {
                    file.set_stage(self, next).map_err(fail)?;
                }
                Ok(())
            }
        }
    }

    /// `VinesweeperTeleport.teleport(npc, player)`.
    pub fn vinesweeper_teleport(&mut self, p: &P, npc: usize) -> Result<()> {
        let node = p.node();
        let out = self.with_sweeper(None, |h, _| vs::teleport(h, &npc, &node));
        self.inner.drain(p);
        out
    }

    /// `VinesweeperNPC.handleTickActions()`'s own part of an NPC, if it is a
    /// rabbit or a farmer (right before the NPC tick kernel, whose own
    /// handleTickActions is the `super` call).
    pub fn vinesweeper_npc_tick(&mut self, node: usize) -> Option<std::result::Result<(), String>> {
        if !self.walk.vinesweeper.npcs || !is_vinesweeper_npc(self, node) {
            return None;
        }
        Some(
            self.with_sweeper(None, |h, f| vs::npc_tick(h, f, &node).map(|_| ()))
                .map_err(|e| format!("{NPC_CLASS}.handleTickActions: {e:?}")),
        )
    }

    /// A player's logout (`slot` just left the world).
    ///
    /// `Pulse(delay, player)` and `MovementPulse(player, ...)` stop once
    /// their player is inactive (`Pulse.hasInactiveNode`): the flag walk,
    /// the flag planting, the rabbit feeding and the teleport go. The
    /// farmers' and rabbits' destinations and the "inspect" pulse (no node
    /// check) keep the Player object in the original: they are renamed to a
    /// [`Departed`] stand-in.
    pub fn vinesweeper_logout(&mut self, node: usize, slot: &crate::world::live::inner::Slot) {
        use vs::Pulse as Vp;
        if !self.walk.vinesweeper.installed || self.walk.vinesweeper.busy {
            return;
        }
        let at = self
            .inner
            .state
            .node_location(node)
            .ok()
            .flatten()
            .map(|l| l.coordinates());
        let vsw = &mut self.walk.vinesweeper;
        vsw.queued.retain(|(p, _)| *p != node);
        vsw.pulses.retain(|(handle, body)| {
            let stops = matches!(body,
                Vp::FlagMove { player, .. }
                | Vp::PlantFlag { player, .. }
                | Vp::FeedRabbit { player, .. }
                | Vp::Teleport { player, .. } if *player == node);
            if stops {
                crate::pulses::stop_base(handle);
            }
            !stops
        });
        let named = vsw
            .farm
            .destinations
            .iter()
            .any(|(_, list)| list.iter().any(|d| d.player == node))
            || vsw.pulses.iter().any(|(_, body)| match body {
                Vp::Inspect { player, .. } => *player == node,
                Vp::FarmerSeed { dest, .. } | Vp::FarmerFlag { dest, .. } => dest.player == node,
                _ => false,
            });
        if named {
            let farming = slot
                .canonical
                .player
                .with_profile(|profile| {
                    usize::try_from(vs::FARMING)
                        .ok()
                        .and_then(|i| profile.skills.static_levels.get(i).copied())
                })
                .ok()
                .flatten()
                .unwrap_or(1);
            let ghost = DEPARTED_BASE + vsw.next_departed;
            vsw.next_departed += 1;
            for (_, list) in &mut vsw.farm.destinations {
                for d in list.iter_mut().filter(|d| d.player == node) {
                    d.player = ghost;
                }
            }
            for (_, body) in &mut vsw.pulses {
                match body {
                    Vp::Inspect { player, .. } if *player == node => *player = ghost,
                    Vp::FarmerSeed { dest, .. } | Vp::FarmerFlag { dest, .. }
                        if dest.player == node =>
                    {
                        dest.player = ghost
                    }
                    _ => {}
                }
            }
            vsw.departed.insert(
                ghost,
                Departed {
                    name: slot.name.clone(),
                    farming,
                    at,
                },
            );
        }
        self.vinesweeper_prune_departed();
    }

    /// Drops the stand-ins no destination or pulse names any more.
    fn vinesweeper_prune_departed(&mut self) {
        use vs::Pulse as Vp;
        let vsw = &mut self.walk.vinesweeper;
        if vsw.departed.is_empty() {
            return;
        }
        let mut named = std::collections::BTreeSet::new();
        for (_, list) in &vsw.farm.destinations {
            named.extend(list.iter().map(|d| d.player));
        }
        for (_, body) in &vsw.pulses {
            match body {
                Vp::Inspect { player, .. } => {
                    named.insert(*player);
                }
                Vp::FarmerSeed { dest, .. } | Vp::FarmerFlag { dest, .. } => {
                    named.insert(dest.player);
                }
                _ => {}
            }
        }
        vsw.departed.retain(|ghost, _| named.contains(ghost));
    }

    /// A pulse of this binding by identity: `Some` with whether it ended.
    pub fn vinesweeper_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.walk.vinesweeper.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut body) = pulses.remove(at);
        let result = self.with_sweeper(None, |h, f| vs::pulse(h, f, &mut body));
        match result {
            Ok(false) => self.walk.vinesweeper.pulses.push((handle, body)),
            _ => {
                pulses::stop_base(&handle);
                self.vinesweeper_prune_departed();
            }
        }
        let nodes: Vec<usize> = self.inner.players.keys().copied().collect();
        for node in nodes {
            if let Ok(p) = self.inner.state.retain_node(node) {
                self.inner.drain(&P(p));
            }
        }
        Some(result)
    }
}

/// `VinesweeperNPC.getMovementDestination()` of an NPC from the walking
/// host: `None` for `super`'s (not a rabbit or farmer, or no destination).
pub fn movement_destination(world: &mut VsWorld, id: i32, node: usize, at: Loc) -> Option<Loc> {
    if !world.npcs || !(vs::RABBITS.contains(&id) || vs::FARMERS.contains(&id)) {
        return None;
    }
    vs::destination_from(world.farm.destinations_of(&node), at)
}
