//! The Werewolf agility course (`world::agility_werewolf`) over the live
//! world: AgilityCourse's listeners (`InteractionListener`), its stepping
//! stones' destination override, its queued scripts and its MapArea (the
//! death slide's area: a player logging out on it lands at its end).
//!
//! The skullball course (SkullballCourse, SkullballBehavior) is not bound:
//! its ball is made only by `SkullballCourse.startBall`, which only
//! SkullballBossDialogue's labeller calls, and that dialogue (with the
//! course's other dialogues: AgilityBossDialogue, SkullballTrainerDialogue,
//! WerewolfGuardDialogue and AgilityTrainerDialogue's "give-stick") has no
//! live port. Its services answer a named refusal.
use super::{
    super::{
        super::{host::Live, ported::content_api::Node as ApiNode},
        woodcutting::{Bound, bind},
    },
    Agile, P, fail, unbound,
};
use crate::world::{
    agility::{Error, Result, Scenery},
    agility_grapples::Listen,
    agility_werewolf::{self as ww, Attr, HintTarget, Script},
    content_api as api, doors,
    force_movement::{self as fm, Direction, Node},
};

/// An AgilityCourse handler in the InteractionListeners registry.
pub struct WerewolfFn {
    pub handler: ww::Handler,
}
impl crate::world::component_objects::NativeObject for WerewolfFn {}

/// AgilityCourse's MapArea zone (`AgilityCourseMapArea`).
pub struct CourseArea;
impl crate::world::zones::Behavior<Live> for CourseArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn leave(
        &self,
        _: &crate::world::zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        logout: bool,
    ) -> crate::world::zones::Result<bool> {
        // `clazz.areaLeave(e, logout)`, then `super.leave`: true.
        if host.inner.players.contains_key(&entity.node) {
            let p = P(entity.clone());
            let mut h = Agile::new(host, Some(p.clone()));
            let node = p.node();
            let result = ww::course_area_leave(&mut h, node, logout);
            host.inner.drain(&p);
            result.map_err(|e| crate::world::zones::Error::Binding(format!("{e:?}")))?;
        }
        Ok(true)
    }
}

/// The skullball's services: unreachable until its dialogue is ported.
fn skullball<T>(what: &str) -> Result<T> {
    unbound(&format!(
        "{what} (the skullball course: SkullballBossDialogue is not ported)"
    ))
}

fn api_err(e: crate::world::dialogue::Error) -> Error {
    fail(e)
}

impl Agile<'_> {
    fn api_player(&mut self) -> Result<ApiNode> {
        let p = self.p()?;
        self.live.content_api_player(&p.0).map_err(api_err)
    }
}

impl Agile<'_> {
    /// `entity_regions::local`'s NPC walk over only the chunks that hold an
    /// NPC (see `local_npcs`).
    fn sparse_local_npcs(
        &mut self,
        location: doors::Location,
        distance: i32,
    ) -> Result<Vec<crate::world::player_walk::NodeHandle>> {
        use crate::world::entity_regions::Context as _;
        let [x, y, z] = location.coordinates();
        let radius = (distance / 8).wrapping_add(1);
        let (minx, maxx) = ((x >> 3) - radius, (x >> 3) + radius);
        let (miny, maxy) = ((y >> 3) - radius, (y >> 3) + radius);
        let rows: Vec<Node> = self.live.inner.npcs.rows.keys().copied().collect();
        let mut chunks = std::collections::BTreeSet::new();
        for node in rows {
            let handle = self.npc_handle(node)?.0;
            if let Some(at) = self.live.location(&handle).map_err(fail)? {
                let [nx, ny, nz] = at.coordinates();
                let (cx, cy) = (nx >> 3, ny >> 3);
                if nz == z && (minx..=maxx).contains(&cx) && (miny..=maxy).contains(&cy) {
                    chunks.insert((cx, cy));
                }
            }
        }
        let mut entities = Vec::new();
        for (cx, cy) in chunks {
            let chunk = self
                .live
                .chunk(doors::Location::new(cx << 3, cy << 3, z))
                .map_err(fail)?;
            let list = chunk.read().npcs.values();
            entities.extend(list.into_iter().flatten());
        }
        let mut result = Vec::new();
        for node in entities {
            let [nx, ny, _] = self
                .live
                .location(&node)
                .map_err(fail)?
                .ok_or(Error::Null)?
                .coordinates();
            if (x - distance..=x + distance).contains(&nx)
                && (y - distance..=y + distance).contains(&ny)
            {
                result.push(node);
            }
        }
        Ok(result)
    }
}

impl ww::Host for Agile<'_> {
    fn ww_listen(
        &mut self,
        kind: Listen,
        class: ww::Class,
        ids: &[i32],
        options: &[&str],
        handler: ww::Handler,
    ) -> Result<()> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let lambda = format!("{}{}", class.name(), handler.lambda());
        let texts: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let registry = self.live.item_actions.listeners.clone();
        let kind_id = match class {
            ww::Class::Course => Kind::Scenery.ordinal(),
            ww::Class::Skullball => Kind::Npc.ordinal(),
        };
        let ctx = super::super::Ctx(self.live);
        match kind {
            Listen::DestIds => {
                let function =
                    Function::new(FunctionKind::Destination, lambda, WerewolfFn { handler });
                registry.add_destinations(&ctx, kind_id, Some(ids), &texts, function)
            }
            _ => {
                let function = Function::new(FunctionKind::On, lambda, WerewolfFn { handler });
                registry.add_ids(&ctx, ids, kind_id, &texts, function)
            }
        }
        .map_err(fail)
    }
    fn npc_dialogue(
        &mut self,
        npc: i32,
        message: &str,
        expression: &str,
        hide: bool,
    ) -> Result<()> {
        // ContentAPI sendNPCDialogue: `dialogueInterpreter.sendDialogues(npc,
        // expr, hide, *splitLines(msg, 54))`.
        let expr = match crate::world::dialogue::FacialExpression::value_of(expression) {
            Some(e) => e.animation_id(),
            None => return unbound(&format!("sendNPCDialogue with the expression {expression}")),
        };
        let split = api::ui::split_lines(message, 54).map_err(fail)?;
        let split: Vec<&str> = split.iter().map(String::as_str).collect();
        let lines = crate::world::content::java_plugin::lines(&split);
        let p = self.p()?;
        let interpreter = self.live.interpreter_of(&p);
        let shown = interpreter
            .send_dialogues(self.live, npc, expr, hide, &lines)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&p);
        shown
    }
    fn local_npcs(&mut self, at: fm::Location, distance: i32) -> Result<Vec<Node>> {
        // RegionManager.getLocalNpcs(location, distance).
        let [x, y, z] = at;
        let location = doors::Location::new(x, y, z);
        let select = crate::world::entity_regions::Select::Npcs;
        let radius = (distance / 8).wrapping_add(1);
        let span = i64::from(radius) * 2 + 1;
        let nodes = if span * span <= 65_536 {
            self.live.local(location, distance, select).map_err(fail)?
        } else {
            // `findLocalNPCs(location, 1663)` (the trainer's id passed as the
            // distance) walks every chunk of a 417 by 417 square; the live
            // query refuses that many, so the chunks holding an NPC are
            // walked instead, in the same order (by x, then y), with the same
            // distance filter. The empty chunks the original visits (loading
            // their regions) are skipped.
            self.sparse_local_npcs(location, distance)?
        };
        Ok(nodes.into_iter().map(|n| n.node).collect())
    }
    fn local_npcs_ids(&mut self, _: Node, _: &[i32]) -> Result<Vec<Node>> {
        skullball("findLocalNPCs(entity, ids)")
    }
    fn local_npc(&mut self, entity: Node, id: i32) -> Result<Option<Node>> {
        // `RegionManager.getLocalNPCs(entity.location)` (MapDistance
        // RENDERING, 15), the first of the id.
        let at = ww::Host::entity_location(self, entity)?;
        for npc in ww::Host::local_npcs(self, at, 15)? {
            if self.live.inner.npcs.rows.get(&npc).map(|r| r.id) == Some(id) {
                return Ok(Some(npc));
            }
        }
        Ok(None)
    }
    fn entity_location(&mut self, entity: Node) -> Result<fm::Location> {
        fm::Host::location(self, entity)
            .map_err(fail)?
            .ok_or(Error::Null)
    }
    fn npc_id(&mut self, _: Node) -> Result<i32> {
        skullball("npc.id")
    }
    fn api_chat(&mut self, entity: Node, message: &str, delay: i32) -> Result<()> {
        // sendChat(entity, message, -1): `entity.sendChat(message)` (the
        // ForceChat mask); this course never passes a delay.
        if delay > -1 {
            return unbound("sendChat with a delay (a queued SOFT script)");
        }
        if self.live.inner.is_npc_node(entity) {
            return self
                .live
                .npc_chat(entity, message.into())
                .map(|_| ())
                .map_err(fail);
        }
        let p = self.p()?;
        if entity != p.node() {
            return Err(Error::Binding(format!("sendChat of node {entity}")));
        }
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .force_chat(message)
            .map(|_| ())
            .map_err(fail)
    }
    fn entity_face(&mut self, entity: Node, at: fm::Location) -> Result<()> {
        // face(entity, location): `entity.faceLocation(location)`.
        if self.live.inner.is_npc_node(entity) {
            let [x, y, z] = at;
            return self
                .live
                .npc_face_location(entity, Some(doors::Location::new(x, y, z)))
                .map(|_| ())
                .map_err(fail);
        }
        crate::world::agility::Host::face_location(self, at)
    }
    fn entity_animate(&mut self, entity: Node, id: i32) -> Result<()> {
        // animate(entity, id): `entity.animate(Animation(id))`.
        let p = if self.live.inner.is_npc_node(entity) {
            self.npc_handle(entity)?
        } else {
            self.p()?
        };
        self.live
            .entity_visualize(&p, Some(crate::world::animation::Animation::new(id)), None)
            .map(|_| ())
            .map_err(fail)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        // inInventory(player, id, amount): `inventory.contains(id, amount)`.
        let p = self.p()?;
        let item = self.item(id, 1);
        let held = self
            .live
            .inner
            .canonical(&p)
            .player
            .inventory()
            .amount(Some(&item));
        Ok(held >= amount)
    }
    fn remove_item(&mut self, _: i32) -> Result<bool> {
        skullball("removeItem")
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        let p = self.api_player()?;
        self.live
            .with_content_api(|h| api::services::reward_xp(h, &p, skill, xp))
            .map_err(api_err)
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        let p = self.api_player()?;
        self.live
            .with_content_api(|h| api::services::get_dyn_level(h, &p, skill))
            .map_err(api_err)
    }
    fn weight(&mut self) -> Result<f64> {
        // `player.settings.weight`.
        let p = self.p()?;
        let settings = self.live.inner.canonical(&p).player.settings();
        let weight = settings.fields.read().weight;
        Ok(weight)
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        // RandomFunction.random(double, double): `min + (max - min) *
        // RANDOM.nextDouble()`.
        let (min, max) = (a.min(b), a.max(b));
        Ok(min + (max - min) * self.live.inner.generators.shared_next_double())
    }
    fn kotlin_next_int(&mut self, until: i32) -> Result<i32> {
        // Kotlin `Random.Default` is ThreadLocalRandom on the JVM.
        self.live
            .inner
            .generators
            .thread_local_next_int(until)
            .ok_or_else(|| Error::Binding("Random.nextInt of a bound below 1".into()))
    }
    fn kotlin_next_int_range(&mut self, from: i32, until: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .thread_local_next_int_range(from, until)
            .ok_or_else(|| Error::Binding("Random.nextInt of an empty range".into()))
    }
    fn ground_item(&mut self, id: i32, amount: i32, at: fm::Location) -> Result<()> {
        // produceGroundItem(player, id, amount, location):
        // `GroundItemManager.create(Item(id, amount), location, player)`.
        crate::world::agility_brimhaven::BrimHost::ground_item(self, id, amount, at)
    }
    fn projectile_at(
        &mut self,
        from: fm::Location,
        to: fm::Location,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
        angle: i32,
    ) -> Result<()> {
        // ContentAPI spawnProjectile: `Projectile.create(source, dest, ...,
        // source.getDistance(dest).toInt()).send()`.
        let (dx, dy) = (f64::from(from[0] - to[0]), f64::from(from[1] - to[1]));
        let distance = (dx * dx + dy * dy).sqrt() as i32;
        crate::world::agility_brimhaven::BrimHost::projectile(
            self,
            from,
            to,
            [id, start_height, end_height, delay, speed, angle, distance],
        )
    }
    fn queue_ww_script(&mut self, delay: i32, script: Script) -> Result<()> {
        let lambda = script.lambda();
        self.queue_queued(
            delay,
            lambda,
            super::super::super::scripts::Queued::Werewolf(script),
        )
    }
    fn npc_new(&mut self, _: i32) -> Result<Node> {
        skullball("new NPC(SKULLBALL)")
    }
    fn npc_respawn(&mut self, _: Node, _: bool) -> Result<()> {
        skullball("npc.isRespawn")
    }
    fn npc_walks(&mut self, _: Node, _: bool) -> Result<()> {
        skullball("npc.isWalks")
    }
    fn npc_set_location(&mut self, _: Node, _: fm::Location) -> Result<()> {
        skullball("npc.setLocation")
    }
    fn npc_set_direction(&mut self, _: Node, _: Direction) -> Result<()> {
        skullball("npc.setDirection")
    }
    fn npc_walk_radius(&mut self, _: Node, _: i32) -> Result<()> {
        skullball("npc.setWalkRadius")
    }
    fn npc_init(&mut self, _: Node) -> Result<()> {
        skullball("npc.init")
    }
    fn npc_lock(&mut self, _: Node, _: i32) -> Result<()> {
        skullball("npc.lock")
    }
    fn npc_walk_reset(&mut self, _: Node) -> Result<()> {
        skullball("npc.walkingQueue.reset")
    }
    fn npc_add_path(&mut self, _: Node, _: i32, _: i32) -> Result<()> {
        skullball("npc.walkingQueue.addPath")
    }
    fn npc_clear(&mut self, _: Node) -> Result<()> {
        skullball("npc.clear")
    }
    fn hint_icon(&mut self, _: HintTarget) -> Result<()> {
        skullball("registerHintIcon(player, node)")
    }
    fn hint_icon_at(&mut self, _: fm::Location, _: i32) -> Result<()> {
        skullball("registerHintIcon(player, location, height)")
    }
    fn clear_hint_icon(&mut self) -> Result<()> {
        skullball("clearHintIcon")
    }
    fn api_attribute(&mut self, _: Node, _: &str) -> Result<Option<Attr>> {
        skullball("getAttribute(skullball-*)")
    }
    fn api_set_attribute(&mut self, _: Node, _: &str, _: Attr) -> Result<()> {
        skullball("setAttribute(skullball-*)")
    }
    fn api_remove_attribute(&mut self, _: Node, _: &str) -> Result<()> {
        skullball("removeAttribute(skullball-*)")
    }
    fn animate_scenery(&mut self, _: Scenery, _: i32) -> Result<()> {
        skullball("animateScenery (the goals)")
    }
    fn interface_text(&mut self, _: &str, _: i32, _: i32) -> Result<()> {
        skullball("setInterfaceText (the skullball's finish)")
    }
    fn open_interface(&mut self, _: i32) -> Result<()> {
        skullball("openInterface (the skullball's finish)")
    }
    fn is_male(&mut self) -> Result<bool> {
        skullball("player.isMale")
    }
    fn username(&mut self, _: Node) -> Result<String> {
        skullball("player.getUsername")
    }
    fn teleport_permitted(&mut self, _: fm::Location) -> Result<bool> {
        skullball("RegionManager.isTeleportPermitted")
    }
    fn now_millis(&mut self) -> Result<i64> {
        skullball("System.currentTimeMillis")
    }
    fn animation_definition_duration(&mut self, _: i32) -> Result<i32> {
        skullball("AnimationDefinition.forId(1605).getDuration")
    }
}

impl Live {
    /// AgilityCourse's construction, `defineListeners`,
    /// `defineDestinationOverrides` and MapArea zone (ClassScanner).
    pub(super) fn install_werewolf_course(&mut self) -> Result<()> {
        let mut host = Agile::new(self, None);
        ww::define_listeners(&mut host, ww::Class::Course)?;
        ww::define_destination_overrides(&mut host)?;
        let name = "AgilityCourseMapArea";
        let zone = crate::world::zones::Zone::new(Some(name), true, &[], CourseArea);
        for [a, b, c, d] in ww::course_borders() {
            zone.register(self, &crate::world::zones::Borders::new(a, b, c, d))
                .map_err(fail)?;
        }
        // ZoneBuilder.configure: `setUid(name.hashCode())`.
        zone.set_uid(crate::world::zones::string_hash(name));
        Ok(())
    }

    /// An AgilityCourse handler at its arrival.
    pub fn werewolf_on(
        &mut self,
        f: &WerewolfFn,
        player: &P,
        object: &doors::Handle,
    ) -> Bound<bool> {
        let scenery = {
            let o = object.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        // The handlers' `node as Scenery` is the clicked object itself.
        self.round
            .agility
            .listener_objects
            .insert((scenery.id, scenery.location), object.clone());
        let mut host = Agile::new(self, Some(player.clone()));
        host.object = Some(object.clone());
        let result = ww::handle(&mut host, f.handler, Some(scenery), None);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// The stepping stones' destination override.
    pub fn werewolf_dest(&mut self, object: &doors::Handle) -> Bound<[i32; 3]> {
        let at = object.read().location.coordinates();
        ww::stone_destination(at).map_err(bind)
    }

    /// An AgilityCourse queued script at `stage`.
    pub fn werewolf_queued(
        &mut self,
        p: &P,
        script: &Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = ww::script(&mut host, script, stage);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("werewolf agility: {e:?}")))
    }
}
