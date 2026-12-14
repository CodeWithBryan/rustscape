//! The guild doors in the live world (`world::guild_doors`, corpus
//! `fixtures/guild-doors`): the scenery handlers of MiningGuildPlugin,
//! FishingGuild, ChefGuildDoorPlugin, RangingGuildPlugin, WizardGuildPlugin,
//! WarriorsGuild and HeroGuildPlugin, each put on its definitions' keys at
//! boot when the class scan names the class, and ChampionsGuildDoor's
//! "open" listener on scenery 1805 (registered when scan.contentInterfaces
//! names it).
//!
//! `Guilder` is the library's `Host` over the live world: the player's
//! location, levels, worn items, interpreter (`sendDialogues`,
//! `sendDialogue`, `open` with an `NPC.create` NPC), quest points, quest
//! completion and `hasRequirement` (world::live::quests), the music unlock,
//! ContentAPI `handleAutowalkDoor` and `handleDoor` and
//! DoorActionHandler's `handleAutowalkDoorWithLocation` over the door
//! binding (super::doors), and ClimbActionHandler (world::global_handlers::climb).
//!
//! RangingGuildPlugin's targets and tower ladder reach the archery
//! competition, the pulse and WarningInterface of super::ranging_guild.
//! Refused by name (docs/guild-doors.md): a dialogue key with no ported
//! plugin. The classes' other members
//! (dialogues, NPC option handlers, JewelleryRechargePlugin) are not
//! installed. `getDestination` is run in the walk host (live/walk.rs),
//! where the movement pulse asks it. The binding has no JVM corpus.
use super::{super::host::Live, Ctx, Node as LNode, P, doors::Opener};
use crate::{
    definitions::option_handler,
    world::{
        combat_swing as cs, doors,
        guild_doors::{self as guild, Arg, Error, Guild, Host, Key, Node, Result},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
        player_walk,
    },
};

/// A guild class's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct GuildDoorPlugin(pub Guild);
impl option_handler::NativeOptionHandler for GuildDoorPlugin {}

/// ChampionsGuildDoor's `on(DOOR_1805, SCENERY, "open")` lambda.
pub struct ChampionsDoor;
impl crate::world::component_objects::NativeObject for ChampionsDoor {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "{}{what}",
        crate::world::content::REFUSED
    )))
}

/// `world::guild_doors`'s host over the live world, for the player and the
/// scenery of the option.
struct Guilder<'a> {
    live: &'a mut Live,
    p: P,
    door: doors::Handle,
}
impl Guilder<'_> {
    fn player(&self) -> LNode {
        LNode::Player(self.p.0.clone())
    }
    fn worn(&mut self, id: i32) -> Result<bool> {
        let node = self.player();
        let equipment = Ctx(self.live)
            .container(&node, Held::Equipment)
            .map_err(fail)?;
        Ok(equipment.amount_id(id, &self.live.inner.items) >= 1)
    }
    fn quest<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::live::quests::QuestHost<'_>,
            crate::world::quests::Player,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let p = self.p.clone();
        self.live.inner.quest_call(&p, f).map_err(fail)
    }
}

impl Host for Guilder<'_> {
    type Npc = P;
    fn location(&mut self) -> Result<[i32; 3]> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        cs::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        cs::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        cs::Host::static_level(self.live, &self.p, skill).map_err(fail)
    }
    fn dynamic_levels(&mut self, skill: i32) -> Result<i32> {
        cs::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn contains_at_least_one(&mut self, ids: &[i32]) -> Result<bool> {
        for id in ids {
            if self.worn(*id)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn equipment_contains(&mut self, id: i32) -> Result<bool> {
        self.worn(id)
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        let node = self.player();
        let equipment = Ctx(self.live)
            .container(&node, Held::Equipment)
            .map_err(fail)?;
        Ok(equipment.get(slot).map(|item| item.read().id()))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.inner.items.for_id(id).read().name.clone();
        name.ok_or(Error::Null)
    }
    fn send_dialogues(&mut self, npc: i32, lines: &[&str]) -> Result<()> {
        // sendDialogues(npcId, (FacialExpression) null, lines...).
        let p = self.p.clone();
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_dialogues(
            live,
            npc,
            crate::world::dialogue::FacialExpression::or_unset(None),
            false,
            &super::super::talk::lines(lines),
        );
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        let p = self.p.clone();
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(live, Some(&super::super::talk::lines(lines)));
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn npc_create(&mut self, id: i32, [x, y, z]: [i32; 3]) -> Result<P> {
        // NPC.create(id, location): an NPC of the id at the location, never
        // initialised; only the dialogue's handles keep it (the live
        // world's transient NPCs, world/live/runtime_npcs.rs).
        let npc = self
            .live
            .npc_new_transient(
                id,
                Some(crate::world::doors::Location::new(x, y, z)),
                Some(rs09_game_core::direction::Direction::South),
            )
            .map_err(fail)?;
        Ok(P(npc))
    }
    fn open_dialogue(&mut self, key: Key, args: &[Arg<P>]) -> Result<()> {
        use crate::world::dialogue::Arg as D;
        let mut converted = Vec::with_capacity(args.len());
        for arg in args {
            converted.push(match arg {
                Arg::Npc(npc) => D::Npc(npc.clone()),
                Arg::Int(v) => D::Int(*v),
                Arg::Bool(v) => D::Bool(*v),
                Arg::Text(v) => D::Text(crate::world::dialogue::text(v)),
                Arg::Scenery(_) => {
                    return refuse(
                        "a scenery as a dialogue argument (WarriorsGuild's NPC options)",
                    );
                }
            });
        }
        let p = self.p.clone();
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let opened = match key {
            Key::Id(id) => interpreter.open(live, id, &converted),
            Key::Name(name) => {
                let name: Vec<u16> = name.encode_utf16().collect();
                interpreter.open_named(live, Some(&name), &converted)
            }
        };
        live.inner.drain(&p);
        match opened {
            Ok(true) => Ok(()),
            Ok(false) => refuse(&format!("dialogue plugin {key:?} (no ported plugin)")),
            Err(e) => {
                live.end_refused_dialogue(&p, &format!("{e:?}"));
                Err(fail(e))
            }
        }
    }
    fn autowalk(&mut self, _: &Node) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &self.door).map_err(fail)?;
        doors::autowalk(&mut opener, player, &self.door, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn autowalk_with(&mut self, _: &Node, [x, y, z]: [i32; 3]) -> Result<()> {
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        doors::autowalk(
            &mut opener,
            player,
            &self.door,
            doors::Location::new(x, y, z),
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn handle_door(&mut self, _: &Node) -> Result<()> {
        // ContentAPI handleDoor: DoorActionHandler.handleDoor for a player.
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        doors::handle(&mut opener, player, &self.door).map_err(fail)
    }
    fn door_destination(&mut self, _: &Node) -> Result<[i32; 3]> {
        Err(Error::Binding(
            "the guild doors' getDestination is run in the walk host".into(),
        ))
    }
    fn has_action(&mut self, _: &Node, action: &str) -> Result<bool> {
        Ok(super::pick_doors::has_action(&self.door, action))
    }
    fn climb(&mut self, animation: Option<i32>, destination: [i32; 3]) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            animation,
            destination,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map_err(fail)
    }
    fn climb_ladder(&mut self, _: &Node, option: &str) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(self.door.clone())),
            Some(option),
        );
        self.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn music_unlock(&mut self, id: i32) -> Result<()> {
        // MusicPlayer.unlock(id): unlock(id, true).
        crate::world::zones::Host::music_unlock(self.live, &self.p.0, id, Some(true)).map_err(fail)
    }
    fn quest_points(&mut self) -> Result<i32> {
        self.quest(|h, me| crate::world::quests::api::get_quest_points(h, me))
    }
    fn is_quest_complete(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::api::is_quest_complete(h, me, ordinal))
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::api::has_requirement(h, me, ordinal, true))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn archery_targets(&mut self) -> Result<i32> {
        // Player.getArcheryTargets: the canonical profile's field
        // (super::ranging_guild).
        self.live
            .inner
            .with_profile(&self.p, |f| f.flags.archery_targets)
            .map_err(fail)
    }
    fn run_archery_pulse(&mut self, target: &Node) -> Result<()> {
        let p = self.p.clone();
        self.live
            .run_archery_pulse(&p, target.location)
            .map_err(fail)
    }
    fn set_ladder_attribute(&mut self, ladder: &Node) -> Result<()> {
        let p = self.p.clone();
        self.live.ranging_ladder_attribute(&p, ladder.id);
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        // getInterfaceManager().open(new Component(id)): WarningInterface's
        // 564 (super::ranging_guild).
        let p = self.p.clone();
        let opened = crate::world::player_death::Host::open_component(self.live, &p.0, id)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&p);
        opened
    }
}

/// The getDestination host of the walk: the player's location, the
/// definition's actions and DoorActionHandler's side.
pub struct Destination<'a, 'b, 'c> {
    pub side: super::doors::Side<'a, 'b>,
    pub mover: doors::Entity,
    pub object: &'c doors::Handle,
}
macro_rules! not_asked {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        $(fn $name(&mut self, $($arg: $ty),*) -> Result<$ret> {
            Err(Error::Binding(concat!(
                "the guild doors' getDestination does not reach ",
                stringify!($name)
            ).into()))
        })*
    };
}
impl Host for Destination<'_, '_, '_> {
    type Npc = ();
    fn location(&mut self) -> Result<[i32; 3]> {
        let at = self
            .side
            .state
            .node_location(self.mover)
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
    fn door_destination(&mut self, _: &Node) -> Result<[i32; 3]> {
        doors::destination(&mut self.side, self.mover, self.object)
            .map(|at| at.coordinates())
            .map_err(fail)
    }
    fn has_action(&mut self, _: &Node, action: &str) -> Result<bool> {
        Ok(super::pick_doors::has_action(self.object, action))
    }
    not_asked! {
        dyn_level(_s: i32) -> i32;
        level(_s: i32) -> i32;
        static_level(_s: i32) -> i32;
        dynamic_levels(_s: i32) -> i32;
        contains_at_least_one(_i: &[i32]) -> bool;
        equipment_contains(_i: i32) -> bool;
        equipment_get(_s: i32) -> Option<i32>;
        item_name(_i: i32) -> String;
        send_dialogues(_n: i32, _l: &[&str]) -> ();
        send_dialogue(_l: &[&str]) -> ();
        npc_create(_i: i32, _l: [i32; 3]) -> ();
        open_dialogue(_k: Key, _a: &[Arg<()>]) -> ();
        autowalk(_d: &Node) -> ();
        autowalk_with(_d: &Node, _e: [i32; 3]) -> ();
        handle_door(_d: &Node) -> ();
        climb(_a: Option<i32>, _d: [i32; 3]) -> ();
        climb_ladder(_d: &Node, _o: &str) -> ();
        music_unlock(_i: i32) -> ();
        quest_points() -> i32;
        is_quest_complete(_q: &str) -> bool;
        has_requirement(_q: &str) -> bool;
        message(_t: &str) -> ();
        archery_targets() -> i32;
        run_archery_pulse(_d: &Node) -> ();
        set_ladder_attribute(_d: &Node) -> ();
        open_interface(_i: i32) -> ();
    }
}

/// `guild_doors::destination` over the walk host.
pub fn destination(
    side: super::doors::Side<'_, '_>,
    guild: Guild,
    mover: doors::Entity,
    object: &doors::Handle,
) -> player_walk::Result<Option<doors::Location>> {
    let node = {
        let o = object.read();
        Node {
            id: o.id,
            location: o.location.coordinates(),
        }
    };
    let mut host = Destination {
        side,
        mover,
        object,
    };
    guild::destination(&mut host, guild, &node)
        .map(|at| at.map(|[x, y, z]| doors::Location::new(x, y, z)))
        .map_err(|e| player_walk::Error::Binding(format!("{e:?}")))
}

fn node_of(door: &doors::Handle) -> Node {
    let o = door.read();
    Node {
        id: o.id,
        location: o.location.coordinates(),
    }
}

impl Live {
    /// Each guild class's `newInstance(null)` (only its scenery handler
    /// lines), if the class scan names it.
    pub fn install_guild_doors(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for guild in Guild::ALL {
            if !scanned.contains(&guild.class()) {
                continue;
            }
            let plugin = option_handler::Handler::new(guild.class(), GuildDoorPlugin(guild));
            for (id, key) in guild.keys() {
                let definition = self.walk.scene.definitions.for_id(*id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    (*key).to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
        }
        Ok(())
    }

    /// ChampionsGuildDoor's `defineListeners`, if the scan names the class.
    pub fn define_champions_guild_door(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&guild::CHAMPIONS_CLASS) {
            return Ok(());
        }
        let registry = self.item_actions.listeners.clone();
        let open: Vec<Vec<u16>> = vec!["open".encode_utf16().collect()];
        registry
            .add(
                &super::super::global::RootCasing,
                guild::CHAMPIONS_DOOR,
                listeners::Kind::Scenery.ordinal(),
                &open,
                Function::new(FunctionKind::On, guild::CHAMPIONS_LAMBDA, ChampionsDoor),
            )
            .map_err(|e| format!("{}: {e:?}", guild::CHAMPIONS_CLASS))
    }

    /// The class's `handle(player, node, option)`.
    pub fn guild_door_handle(
        &mut self,
        player: &P,
        guild: Guild,
        door: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let node = node_of(door);
        let mut host = Guilder {
            live: self,
            p: player.clone(),
            door: door.clone(),
        };
        let handled = guild::handle(&mut host, guild, &node, option);
        self.inner.drain(player);
        handled
    }

    /// ChampionsGuildDoor's handler on the door.
    pub fn champions_guild_door(&mut self, player: &P, door: &doors::Handle) -> Result<bool> {
        let node = node_of(door);
        let mut host = Guilder {
            live: self,
            p: player.clone(),
            door: door.clone(),
        };
        let handled = guild::champions(&mut host, &node);
        self.inner.drain(player);
        handled
    }
}
