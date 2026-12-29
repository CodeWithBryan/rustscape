//! `world::content_api` (ContentAPI.kt, checked by content-api-oracle) bound
//! to the live world: [`LiveApi`] is its `Host` over the live world, so a
//! content port's ContentAPI call runs the ported body itself
//! (`content_api::items::add_item`, ...) and only the calls that body makes
//! on other classes are answered here, each through the live library that
//! owns it.
//!
//! Answered: `Item(id, amount, charge)`; the canonical player's containers
//! (`Container.add/remove/replace/contains/getAmount/toArray/get/freeSlots/hasSpaceFor`,
//! through their listeners); `GroundItemManager.create(item, player)`;
//! `Player.sendMessages`; `Entity.sendChat` of an NPC (its ForceChat mask);
//! `Animator.animate`/`forceAnimation` and `Entity.visualize` of a player or
//! an NPC; `Entity.get/set/removeAttribute` of a player (GameAttributes, with
//! `/save:`); `InterfaceManager.open/close` (the world's interface context);
//! `PacketDispatch.sendInterfaceConfig` of a player (setComponentVisibility, setTitle);
//! `Skills.addExperience`, `getStaticLevel`, `getLevel` of a player;
//! `Shop.openFor` of a `Shops.shopsByNpc` shop; `IronmanManager.isIronman` and
//! `getMode` of a player (its IronmanManager); `BankContainer.canAdd`,
//! `Container.update`, `InteractionListeners.run` of an equip or unequip
//! (the equipment handler's binding), `SlayerEquipmentFlags.isSlayerEq` and
//! `updateFlags` (dumpContainer's). The field reads ContentAPI
//! makes of those nodes are answered from the same state.
//!
//! Every other member is a named refusal (`content::refused`, "ContentAPI
//! member <name> (not bound live)"), which ends a content dialogue that
//! reaches it (docs/content-porting.md, "Dead ends"). The binding builds no
//! scripts, timers, pulses, familiars, offers or zones, so the field reads of
//! such nodes are never reached (they answer the empty value of their type).
use super::super::{P, host::Live};
use crate::{
    definitions::{item::Shared, property::Property},
    inventory::item::{Handle as ItemHandle, Item},
    player::attributes::AttributeValue,
    world::{
        animation::{Animation, Graphics, Priority as AnimPriority},
        content,
        content_api::{
            self as api, Arg, Error, ItemDef, Kind, Location, Member as M, Reply, Result, Value,
        },
        player_walk::NodeHandle,
        shops,
    },
};

/// A node the binding hands ContentAPI.
#[derive(Clone)]
pub enum Node {
    Player(P),
    Npc(P),
    Item(ItemHandle),
    /// `player.inventory`, `player.bank`, ...
    Container(P, api::Holder),
    Shop(shops::shop::Shop),
}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Player(a), Self::Player(b)) | (Self::Npc(a), Self::Npc(b)) => {
                a.node() == b.node()
            }
            (Self::Item(a), Self::Item(b)) => a.same(b),
            (Self::Container(a, x), Self::Container(b, y)) => a.node() == b.node() && x == y,
            (Self::Shop(a), Self::Shop(b)) => a.same(b),
            _ => false,
        }
    }
}
impl std::fmt::Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Player(p) => write!(f, "Player({})", p.node()),
            Self::Npc(p) => write!(f, "Npc({})", p.node()),
            Self::Item(i) => write!(f, "Item({})", i.read().id()),
            Self::Container(p, h) => write!(f, "Container({}, {h:?})", p.node()),
            Self::Shop(_) => write!(f, "Shop"),
        }
    }
}

/// ContentAPI's host over the live world.
pub struct LiveApi<'a> {
    pub live: &'a mut Live,
    /// `MapArea.zoneMaps` for this call (no map area is bound live).
    zones: Vec<(String, Node)>,
}

/// A content_api error as the dialogue library's (a refusal keeps its text,
/// so `Live::end_refused_dialogue` still recognises it).
pub fn to_dialogue(e: Error) -> crate::world::dialogue::Error {
    use crate::world::dialogue::Error as D;
    match e {
        Error::Null => D::Null,
        Error::Cast => D::Cast,
        Error::Index => D::Index,
        Error::Argument(m) => D::IllegalArgument(m),
        Error::Binding(Some(m)) => D::Binding(m),
        other => D::Binding(format!("{other:?}")),
    }
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(Some(format!("{e:?}")))
}
fn dialogue_error(e: crate::world::dialogue::Error) -> Error {
    use crate::world::dialogue::Error as D;
    match e {
        D::Binding(m) => Error::Binding(Some(m)),
        D::Null => Error::Null,
        D::Cast => Error::Cast,
        D::Index => Error::Index,
        other => Error::Binding(Some(format!("{other:?}"))),
    }
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(dialogue_error(content::refused(what)))
}

/// A `Requirement` argument (`Requirement::arg`) as the quest framework's.
fn quest_requirement(arg: &Arg<Node>) -> Result<crate::world::quests::requirements::Requirement> {
    use crate::world::quests::requirements::{Requirement as Q, position};
    let Arg::List(parts) = arg else {
        return Err(Error::Cast);
    };
    Ok(match text(parts, 0)?.as_str() {
        "SkillReq" => Q::Skill {
            skill: int(parts, 1)?,
            level: int(parts, 2)?,
            soft: matches!(parts.get(3), Some(Arg::Bool(true))),
        },
        "QuestReq" => Q::Quest {
            requirement: position(&text(parts, 1)?).ok_or(Error::Null)?,
            stage: int(parts, 2)?,
        },
        "QPReq" => Q::Qp(int(parts, 1)?),
        "QPCumulative" => Q::QpCumulative(int(parts, 1)?),
        _ => return Err(Error::Cast),
    })
}
/// The quest framework's `Requirement` as ContentAPI's.
fn api_requirement(req: &crate::world::quests::requirements::Requirement) -> api::Requirement {
    use crate::world::quests::requirements::{Requirement as Q, row};
    match *req {
        Q::Skill { skill, level, soft } => api::Requirement::Skill { skill, level, soft },
        Q::Quest { requirement, stage } => api::Requirement::Quest {
            requirement: row(requirement).0.to_owned(),
            stage,
        },
        Q::Qp(a) => api::Requirement::QpReq(a),
        Q::QpCumulative(a) => api::Requirement::QpCumulative(a),
    }
}

fn node(args: &[Arg<Node>], i: usize) -> Result<&Node> {
    match args.get(i) {
        Some(Arg::Node(n)) => Ok(n),
        Some(Arg::Null) | None => Err(Error::Null),
        Some(_) => Err(Error::Cast),
    }
}
fn int(args: &[Arg<Node>], i: usize) -> Result<i32> {
    match args.get(i) {
        Some(Arg::Int(v)) => Ok(*v),
        _ => Err(Error::Cast),
    }
}
fn text(args: &[Arg<Node>], i: usize) -> Result<String> {
    match args.get(i) {
        Some(Arg::Text(t)) => Ok(t.clone()),
        Some(Arg::Null) => Err(Error::Null),
        _ => Err(Error::Cast),
    }
}
fn item(args: &[Arg<Node>], i: usize) -> Result<ItemHandle> {
    match node(args, i)? {
        Node::Item(item) => Ok(item.clone()),
        _ => Err(Error::Cast),
    }
}
/// `Arg::anim`: ["anim", id, PRIORITY, object].
fn animation(args: &[Arg<Node>], i: usize) -> Result<Animation> {
    let Some(Arg::List(parts)) = args.get(i) else {
        return Err(Error::Cast);
    };
    let id = int(parts, 1)?;
    let priority = match parts.get(2) {
        Some(Arg::Enum("LOW")) => AnimPriority::Low,
        Some(Arg::Enum("MID")) => AnimPriority::Mid,
        Some(Arg::Enum("HIGH")) => AnimPriority::High,
        Some(Arg::Enum("VERY_HIGH")) => AnimPriority::VeryHigh,
        _ => return Err(Error::Cast),
    };
    if !matches!(parts.get(3), Some(Arg::Null) | None) {
        return refuse(
            "ContentAPI animate of a scenery object (Animation.setObject) (not bound live)",
        );
    }
    Ok(Animation::with(id, 0, Some(priority)))
}
/// `Arg::gfx`: ["gfx", id, height, delay].
fn graphics(args: &[Arg<Node>], i: usize) -> Result<Graphics> {
    let Some(Arg::List(parts)) = args.get(i) else {
        return Err(Error::Cast);
    };
    Ok(Graphics::new(
        int(parts, 1)?,
        int(parts, 2)?,
        int(parts, 3)?,
    ))
}
fn attribute_value(v: Option<AttributeValue>) -> Result<Option<Value<Node>>> {
    Ok(match v {
        None => None,
        Some(AttributeValue::Int(v)) => Some(Value::Int(v)),
        Some(AttributeValue::Long(v)) => Some(Value::Long(v)),
        Some(AttributeValue::Bool(v)) => Some(Value::Bool(v)),
        Some(AttributeValue::Text(v)) => Some(Value::Text(v)),
        Some(_) => return Err(Error::Cast),
    })
}
fn stored_value(arg: Option<&Arg<Node>>) -> Result<Option<AttributeValue>> {
    Ok(match arg {
        Some(Arg::Null) | None => None,
        Some(Arg::Int(v)) => Some(AttributeValue::Int(*v)),
        Some(Arg::Long(v)) => Some(AttributeValue::Long(*v)),
        Some(Arg::Bool(v)) => Some(AttributeValue::Bool(*v)),
        Some(Arg::Text(v)) => Some(AttributeValue::Text(v.clone())),
        Some(_) => {
            return refuse(
                "ContentAPI setAttribute of a value other than Int, Long, Boolean or String (not bound live)",
            );
        }
    })
}

impl LiveApi<'_> {
    fn player(&self, n: &Node) -> Result<P> {
        match n {
            Node::Player(p) if self.live.inner.players.contains_key(&p.node()) => Ok(p.clone()),
            _ => Err(Error::Cast),
        }
    }
    /// The canonical container a `Container` node names.
    fn container<T>(
        &mut self,
        c: &Node,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let Node::Container(p, holder) = c else {
            return Err(Error::Cast);
        };
        let which = match holder {
            api::Holder::Inventory => content::Container::Inventory,
            api::Holder::Equipment => content::Container::Equipment,
            api::Holder::Bank => content::Container::Bank,
            api::Holder::BankPrimary => content::Container::BankPrimary,
            api::Holder::BankSecondary => content::Container::BankSecondary,
            api::Holder::PohProxy => {
                return refuse(
                    "ContentAPI's POH costume room container (construction is not ported)",
                );
            }
        };
        self.live
            .content_container(&p.0, which, f)
            .map_err(dialogue_error)
    }
    fn visualize(
        &mut self,
        n: &Node,
        anim: Option<Animation>,
        gfx: Option<Graphics>,
    ) -> Result<bool> {
        match n {
            Node::Npc(npc) => self.live.npc_animate(npc.node(), anim, gfx).map_err(bind),
            Node::Player(_) => {
                let p = self.player(n)?;
                let animator = self.live.inner.canonical(&p).animator.clone();
                animator
                    .animate(&mut self.live.walk.animations, anim, gfx)
                    .map_err(bind)
            }
            _ => Err(Error::Cast),
        }
    }
    fn force(&mut self, n: &Node, anim: Animation) -> Result<()> {
        match n {
            Node::Npc(npc) => self
                .live
                .npc_force_animation(npc.node(), Some(anim))
                .map_err(bind),
            Node::Player(_) => {
                let p = self.player(n)?;
                let animator = self.live.inner.canonical(&p).animator.clone();
                animator
                    .force_animation(&mut self.live.walk.animations, Some(anim))
                    .map_err(bind)
            }
            _ => Err(Error::Cast),
        }
    }
    fn answer(&mut self, member: M, a: &[Arg<Node>]) -> Result<Reply<Node>> {
        Ok(match member {
            M::NewItem => {
                let (id, amount, charge) = (int(a, 0)?, int(a, 1)?, int(a, 2)?);
                let item = Item::new(id, amount, charge, &self.live.inner.items);
                Reply::Node(Some(Node::Item(Shared::new(item))))
            }
            M::ContainerAdd => {
                let it = item(a, 1)?;
                Reply::Bool(self.container(node(a, 0)?, |c, defs, ctx| {
                    c.add(Some(&it), true, -1, defs, ctx)
                })?)
            }
            M::ContainerRemove => {
                let it = item(a, 1)?;
                Reply::Bool(self.container(node(a, 0)?, |c, defs, ctx| {
                    c.remove(Some(&it), None, true, defs, ctx)
                })?)
            }
            M::ContainerReplace => {
                // replace(item, slot[, fire]): Java's two-argument overload
                // fires; a null item clears the slot. The slot's old item.
                let it = match a.get(1) {
                    None | Some(Arg::Null) => None,
                    _ => Some(item(a, 1)?),
                };
                let slot = int(a, 2)?;
                let fire = !matches!(a.get(3), Some(Arg::Bool(false)));
                let old = self.container(node(a, 0)?, |c, defs, ctx| {
                    c.replace(it.as_ref(), slot, fire, defs, ctx)
                })?;
                Reply::Node(old.map(Node::Item))
            }
            M::ContainerContains => {
                let (id, amount) = (int(a, 1)?, int(a, 2)?);
                Reply::Bool(self.container(node(a, 0)?, |c, _, _| Ok(c.contains(id, amount)))?)
            }
            M::ContainerContainItems => {
                // containItems(vararg ids): every id held at least once.
                let Some(Arg::List(ids)) = a.get(1) else {
                    return Err(Error::Cast);
                };
                let ids = (0..ids.len())
                    .map(|i| int(ids, i))
                    .collect::<Result<Vec<i32>>>()?;
                Reply::Bool(self.container(node(a, 0)?, |c, _, _| {
                    Ok(ids.iter().all(|id| c.contains(*id, 1)))
                })?)
            }
            M::ContainerGetAmount => {
                let id = int(a, 1)?;
                Reply::Int(self.container(node(a, 0)?, |c, defs, _| Ok(c.amount_id(id, defs)))?)
            }
            M::ContainerToArray => {
                let items = self.container(node(a, 0)?, |c, _, _| Ok(c.items().read().clone()))?;
                Reply::Nodes(items.into_iter().map(|i| i.map(Node::Item)).collect())
            }
            M::ContainerGet => {
                let slot = int(a, 1)?;
                let got = self.container(node(a, 0)?, |c, _, _| Ok(c.get(slot)))?;
                Reply::Node(got.map(Node::Item))
            }
            M::ContainerFreeSlots => {
                Reply::Int(self.container(node(a, 0)?, |c, _, _| Ok(c.free_slots()))?)
            }
            M::ContainerHasSpaceFor => {
                let it = item(a, 1)?;
                Reply::Bool(self.container(node(a, 0)?, |c, _, _| c.has_space_for(Some(&it)))?)
            }
            M::GroundCreate => {
                let it = item(a, 0)?;
                let p = self.player(node(a, 1)?)?;
                self.live.content_drop(&it, &p.0).map_err(dialogue_error)?;
                // ContentAPI discards the ground item it answers.
                Reply::Node(Some(Node::Item(it)))
            }
            M::PlayerSendMessages => {
                let p = self.player(node(a, 0)?)?;
                let Some(Arg::List(lines)) = a.get(1) else {
                    return Err(Error::Cast);
                };
                for i in 0..lines.len() {
                    let line = text(lines, i)?;
                    self.live.inner.message(&p, &line).map_err(bind)?;
                }
                self.live.inner.drain(&p);
                Reply::Unit
            }
            M::EntitySendChat => match node(a, 0)? {
                Node::Npc(npc) => {
                    let said = self.live.npc_chat(npc.node(), text(a, 1)?).map_err(bind)?;
                    Reply::Bool(said)
                }
                // `entity.sendChat(text)`: the player's ForceChat mask.
                Node::Player(p) => {
                    let said = self
                        .live
                        .inner
                        .canonical(p)
                        .player
                        .masks()
                        .force_chat(&text(a, 1)?)
                        .map_err(bind)?;
                    Reply::Bool(said)
                }
                _ => return Err(Error::Cast),
            },
            M::AnimatorAnimate => {
                let anim = animation(a, 1)?;
                Reply::Bool(self.visualize(node(a, 0)?, Some(anim), None)?)
            }
            M::AnimatorForce => {
                let anim = animation(a, 1)?;
                self.force(node(a, 0)?, anim)?;
                Reply::Unit
            }
            M::EntityVisualize => {
                let (anim, gfx) = (animation(a, 1)?, graphics(a, 2)?);
                Reply::Bool(self.visualize(node(a, 0)?, Some(anim), Some(gfx))?)
            }
            M::EntityGetAttribute => {
                let p = self.player(node(a, 0)?)?;
                let key = text(a, 1)?;
                let stored = self.live.inner.canonical(&p).player.attributes().get(&key);
                Reply::Value(attribute_value(stored)?)
            }
            M::EntitySetAttribute => {
                let p = self.player(node(a, 0)?)?;
                let key = text(a, 1)?;
                let value = stored_value(a.get(2))?;
                self.live
                    .content_set_attribute_value(&p.0, &key, value)
                    .map_err(dialogue_error)?;
                Reply::Unit
            }
            M::EntityLock => {
                // Entity.lock(ticks): every action lock of a player or an NPC
                // (the native action locks).
                let handle = match node(a, 0)? {
                    Node::Player(e) | Node::Npc(e) => e.0.clone(),
                    _ => return Err(Error::Cast),
                };
                let ticks = int(a, 1)?;
                let state = &mut self.live.inner.state;
                state
                    .locks(&handle)
                    .map_err(bind)?
                    .lock(ticks, state, &mut crate::world::action_locks::Clock)
                    .map_err(bind)?;
                Reply::Unit
            }
            M::EntityRemoveAttribute => {
                let p = self.player(node(a, 0)?)?;
                let key = text(a, 1)?;
                self.live
                    .content_remove_attribute(&p.0, &key)
                    .map_err(dialogue_error)?;
                Reply::Unit
            }
            M::InterfaceOpen => {
                let p = self.player(node(a, 0)?)?;
                let Some(Arg::List(component)) = a.get(1) else {
                    return Err(Error::Cast);
                };
                let id = int(component, 1)?;
                self.live
                    .content_open_interface(&p.0, id)
                    .map_err(dialogue_error)?;
                Reply::Unit
            }
            M::SendInterfaceConfig => {
                // `player.packetDispatch.sendInterfaceConfig(iface, child, hide)`
                // (setComponentVisibility, setTitle).
                let p = self.player(node(a, 0)?)?;
                let (iface, child) = (int(a, 1)?, int(a, 2)?);
                let Some(Arg::Bool(hide)) = a.get(3) else {
                    return Err(Error::Cast);
                };
                crate::world::dialogue::Host::send_interface_config(
                    &mut *self.live,
                    p,
                    iface,
                    child,
                    *hide,
                )
                .map_err(dialogue_error)?;
                Reply::Unit
            }
            M::InterfaceClose => {
                let p = self.player(node(a, 0)?)?;
                let closed = self
                    .live
                    .content_close_interface(&p.0)
                    .map_err(dialogue_error)?;
                Reply::Bool(closed)
            }
            M::AddExperience => {
                let p = self.player(node(a, 0)?)?;
                let skill = int(a, 1)?;
                let Some(Arg::Double(amount)) = a.get(2) else {
                    return Err(Error::Cast);
                };
                self.live
                    .content_add_experience(&p.0, skill, *amount)
                    .map_err(dialogue_error)?;
                Reply::Unit
            }
            M::GetStaticLevel => {
                let p = self.player(node(a, 0)?)?;
                let skill = int(a, 1)?;
                let level = self
                    .live
                    .inner
                    .with_profile(&p, |profile| {
                        usize::try_from(skill)
                            .ok()
                            .and_then(|slot| profile.skills.static_levels.get(slot).copied())
                    })
                    .map_err(bind)?
                    .ok_or(Error::Index)?;
                Reply::Int(level)
            }
            M::GetLevel => {
                let p = self.player(node(a, 0)?)?;
                let level = crate::world::combat_swing::Host::level(self.live, &p, int(a, 1)?)
                    .map_err(bind)?;
                Reply::Int(level)
            }
            M::ShopOpen => {
                let Node::Shop(shop) = node(a, 0)?.clone() else {
                    return Err(Error::Cast);
                };
                let p = self.player(node(a, 1)?)?;
                self.live
                    .shop_call(None, |host| shops::shop::open_for(host, &shop, &p.0, None))
                    .map_err(bind)?;
                Reply::Unit
            }
            M::Evaluate => {
                // Requirement.evaluate(player) over the quest framework.
                let req = quest_requirement(a.first().ok_or(Error::Null)?)?;
                let p = self.player(node(a, 1)?)?;
                let (met, unmet) = super::super::quests::QuestHost::run(
                    &mut self.live.inner,
                    &p,
                    None,
                    |h, me| crate::world::quests::requirements::evaluate(h, me, &req),
                )
                .map_err(bind)?;
                let unmet = unmet.iter().map(api_requirement).collect();
                Reply::Evaluation(Some((met, unmet)))
            }
            M::QuestAvailablePoints => {
                let p = self.player(node(a, 0)?)?;
                Reply::Int(
                    super::super::quests::QuestHost::run(&mut self.live.inner, &p, None, |h, _| {
                        Ok(crate::world::quests::repository::available_points(h))
                    })
                    .map_err(bind)?,
                )
            }
            M::QuestPoints => {
                let p = self.player(node(a, 0)?)?;
                Reply::Int(
                    super::super::quests::QuestHost::run(
                        &mut self.live.inner,
                        &p,
                        None,
                        |h, me| crate::world::quests::repository::points(h, me),
                    )
                    .map_err(bind)?,
                )
            }
            M::ContainerCanAdd => {
                // BankContainer.canAdd (the item's "bankable"); only the bank
                // declares it.
                let Node::Container(
                    _,
                    api::Holder::Bank | api::Holder::BankPrimary | api::Holder::BankSecondary,
                ) = node(a, 0)?
                else {
                    return Err(Error::Cast);
                };
                let it = item(a, 1)?;
                Reply::Bool(crate::inventory::bank::can_add(Some(&it)).map_err(bind)?)
            }
            M::ContainerUpdate => {
                self.container(node(a, 0)?, |c, defs, ctx| c.update(None, defs, ctx))?;
                Reply::Unit
            }
            M::ListenersRun => {
                // InteractionListeners.run(id, player, node, isEquip): the
                // equipment handler's own binding (items.rs).
                use crate::world::packet_handlers::equip::Context as _;
                let id = int(a, 0)?;
                let p = self.player(node(a, 1)?)?;
                let it = item(a, 2)?;
                let Some(Arg::Bool(equip)) = a.get(3) else {
                    return Err(Error::Cast);
                };
                let equip = *equip;
                let mut ctx = super::super::items::Ctx(self.live);
                Reply::Bool(
                    ctx.equip_listeners(
                        id,
                        &super::super::items::Node::Player(p.0.clone()),
                        &super::super::items::Node::Item(it),
                        equip,
                    )
                    .map_err(bind)?,
                )
            }
            M::IsSlayerEq => Reply::Bool(crate::world::slayer::combat::is_slayer_equipment(int(
                a, 0,
            )?)),
            M::SlayerUpdateFlags => {
                let p = self.player(node(a, 0)?)?;
                self.live.slayer_update_flags(&p).map_err(bind)?;
                Reply::Unit
            }
            M::IronmanIs => {
                let p = self.player(node(a, 0)?)?;
                Reply::Bool(self.live.inner.canonical(&p).player.ironman().is_ironman())
            }
            M::IronmanMode => {
                let p = self.player(node(a, 0)?)?;
                let mode = self.live.inner.canonical(&p).player.ironman().mode();
                Reply::Enum(mode.map(|m| api::services::IRONMAN_MODES[m as usize].to_owned()))
            }
            other => {
                return refuse(&format!(
                    "ContentAPI member {} (not bound live)",
                    other.name()
                ));
            }
        })
    }
}

impl api::Host for LiveApi<'_> {
    type Node = Node;

    fn call(&mut self, member: M, args: Vec<Arg<Node>>) -> Result<Reply<Node>> {
        self.answer(member, &args)
    }
    fn submit_pulse(&mut self, _: api::PulseTarget<'_, Node>, _: api::Pulse<Node>) -> Result<Node> {
        refuse("ContentAPI's pulses (submitIndividualPulse, runTask, ...) (not bound live)")
    }
    fn add_to_queue(&mut self, _: &Node, _: api::QueuedScript<Node>) -> Result<()> {
        refuse("ContentAPI's queued scripts (queueScript, sendChat with a delay) (not bound live)")
    }
    fn open_skill_dialogue(&mut self, _: api::SkillHandler<Node>, _: &'static str) -> Result<()> {
        refuse("ContentAPI sendSkillDialogue (not bound live)")
    }
    fn print_stack_trace(&mut self, error: &Error) -> Result<()> {
        self.live
            .inner
            .log_line(format!("printStackTrace ContentAPI: {error:?}"));
        Ok(())
    }
    fn exception_to_string(&mut self, message: &str) -> String {
        format!("java.lang.Exception: {message}")
    }
    fn kind(&self, node: &Node) -> Kind {
        match node {
            Node::Player(_) => Kind::Player,
            Node::Npc(_) => Kind::Npc,
            Node::Item(_) => Kind::Item,
            Node::Container(..) | Node::Shop(_) => Kind::Other,
        }
    }
    fn id(&self, node: &Node) -> i32 {
        match node {
            Node::Item(item) => item.read().id(),
            Node::Npc(npc) => self
                .live
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .map_or(-1, |row| row.id),
            _ => 0,
        }
    }
    fn name(&self, node: &Node) -> Option<String> {
        match node {
            Node::Item(item) => {
                let id = item.read().id();
                self.live.inner.items.for_id(id).read().name.clone()
            }
            Node::Npc(npc) => self
                .live
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .and_then(|row| row.definition.read().name.clone()),
            Node::Player(p) => Some(self.live.inner.slot(p).name.clone()),
            _ => None,
        }
    }
    fn location(&self, node: &Node) -> Option<Location> {
        let n = match node {
            Node::Player(p) | Node::Npc(p) => p.node(),
            _ => return None,
        };
        let at = self.live.inner.state.node_location(n).ok()??;
        let [x, y, z] = at.coordinates();
        Some(Location::new(x, y, z))
    }
    fn size(&self, _: &Node) -> i32 {
        1
    }
    fn item_amount(&self, item: &Node) -> i32 {
        match item {
            Node::Item(item) => item.read().amount(),
            _ => 0,
        }
    }
    fn item_charge(&self, node: &Node) -> i32 {
        match node {
            Node::Item(item) => item.read().charge(),
            _ => 0,
        }
    }
    fn rotation(&self, _: &Node) -> i32 {
        0
    }
    fn item_slot(&self, item: &Node) -> i32 {
        match item {
            Node::Item(item) => item.read().index,
            _ => -1,
        }
    }
    fn item_definition(&self, id: i32) -> Option<ItemDef<Node>> {
        let definition = self.live.inner.items.for_id(id);
        let d = definition.read();
        let config = |key: &str| {
            d.handlers.get(key).map(|p| match p {
                Property::Int(v) => Value::Int(*v),
                Property::Bool(v) => Value::Bool(*v),
                Property::Long(v) => Value::Long(*v),
                Property::Text(v) => Value::Text(v.clone()),
                Property::Null => Value::Null,
                // Another stored class: the reads' Int/Boolean casts fail.
                _ => Value::Enum("object"),
            })
        };
        Some(ItemDef {
            name: d.name.clone(),
            stackable: d.is_stackable(),
            unnoted: d.unnoted,
            note_id: d.note_id,
            equip_slot: config("equipment_slot"),
            rare: config("rare_item"),
        })
    }
    fn container(&self, player: &Node, which: api::Holder) -> Node {
        match player {
            Node::Player(p) => Node::Container(p.clone(), which),
            other => other.clone(),
        }
    }
    fn burden_container(&self, beast: &Node) -> Node {
        beast.clone()
    }
    fn is_equipment_container(&self, container: &Node) -> bool {
        matches!(container, Node::Container(_, api::Holder::Equipment))
    }
    fn is_male(&self, player: &Node) -> bool {
        match player {
            Node::Player(p) => self.live.inner.canonical(p).player.appearance().is_male(),
            _ => false,
        }
    }
    fn username(&self, player: &Node) -> String {
        // Player.getUsername(): StringUtils.formatDisplayName(getName()).
        match player {
            Node::Player(p) => crate::world::grand_exchange::guide_price::format_display_name(
                &self.live.inner.slot(p).name,
            ),
            _ => String::new(),
        }
    }
    fn use_secondary_bank(&self, player: &Node) -> bool {
        match player {
            Node::Player(p) => self.live.inner.canonical(p).player.use_secondary_bank(),
            _ => false,
        }
    }
    fn set_use_secondary_bank(&mut self, _: &Node, _: bool) {
        // Only the bank account functions write it; they are refused above.
    }
    fn clock(&self, _: &Node, _: i32) -> Result<i32> {
        refuse("ContentAPI's entity clocks (not bound live)")
    }
    fn set_clock(&mut self, _: &Node, _: i32, _: i32) -> Result<()> {
        refuse("ContentAPI's entity clocks (not bound live)")
    }
    fn ticks(&self) -> i32 {
        self.live.inner.ticks
    }
    // No bound member reads dev mode: no settings answer it here (the
    // functions that read it are refused by their calls).
    fn dev_mode(&self) -> Option<bool> {
        None
    }
    fn max_pathfind_distance(&self) -> i32 {
        // ServerConstants.MAX_PATHFIND_DISTANCE, from the configuration.
        self.live.inner.max_pathfind_distance
    }
    // The binding builds no scripts, timers, offers or zones: these field
    // reads are never reached (no such node exists).
    fn script_persist(&self, _: &Node) -> bool {
        false
    }
    fn script_state(&self, _: &Node) -> i32 {
        0
    }
    fn set_script_next_execution(&mut self, _: &Node, _: i32) {}
    fn set_script_state(&mut self, _: &Node, _: i32) {}
    fn script_class(&self, _: &Node) -> String {
        String::new()
    }
    fn poison_severity(&self, _: &Node) -> i32 {
        0
    }
    fn set_poison_source(&mut self, _: &Node, _: &Node) {}
    fn timer_class(&self, _: &Node) -> String {
        String::new()
    }
    fn set_logout_listener(&mut self, _: &Node, _: &str, _: Option<Node>) {}
    fn shop_by_npc(&self, npc: i32) -> Option<Node> {
        self.live
            .inner
            .shops
            .world
            .as_ref()?
            .shop_by_npc(npc)
            .map(Node::Shop)
    }
    fn offer_records(&self, _: &Node) -> Result<Vec<Option<Node>>> {
        refuse("ContentAPI's Grand Exchange records (not bound live)")
    }
    fn offer_has_withdraw(&self, _: &Node) -> bool {
        false
    }
    fn toml_data(&self) -> Option<Node> {
        None
    }
    fn potion_ids(&self, _: &Node) -> Option<Vec<i32>> {
        None
    }
    fn identity_hash(&self, _: &Node) -> i32 {
        0
    }
    fn diary_level_names(&self, diary: &str) -> Vec<String> {
        // DiaryType.levelNames: the ported diary table.
        crate::world::player_managers::diary_data::TYPES
            .iter()
            .find(|t| t.constant == diary)
            .map_or_else(Vec::new, |t| {
                t.level_names.iter().map(|n| (*n).to_owned()).collect()
            })
    }
    fn kotlin_random_int(&mut self, _: i32) -> i32 {
        // Never reached: no bound member's body draws Kotlin's random (the
        // functions that do call members the binding refuses first).
        0
    }
    fn zone_maps(&mut self) -> &mut Vec<(String, Node)> {
        &mut self.zones
    }
    fn quest_name(&self, quest: &str) -> String {
        // `Quests.toString()`: its questName.
        crate::world::quests::table::QUESTS
            .iter()
            .find(|(constant, _)| *constant == quest)
            .map_or_else(|| quest.to_owned(), |(_, name)| (*name).to_owned())
    }
    fn master_npc(&self, master: &str) -> i32 {
        // `Master.npc` (world::slayer).
        crate::world::slayer::Master::by_name(master).map_or(-1, |m| m.row().npc)
    }
}

impl Live {
    /// Runs `f` with ContentAPI's host over this world, converting its error
    /// to the dialogue library's (a refusal keeps its text).
    pub fn with_content_api<T>(
        &mut self,
        f: impl FnOnce(&mut LiveApi<'_>) -> Result<T>,
    ) -> crate::world::dialogue::Result<T> {
        f(&mut LiveApi {
            live: self,
            zones: Vec::new(),
        })
        .map_err(to_dialogue)
    }
    /// ContentAPI `anyInEquipment(player, ids...)` for the world's other
    /// hosts (the global handlers' LoginValidationPlugin quest point check).
    pub fn content_api_any_in_equipment(
        &mut self,
        player: &NodeHandle,
        ids: &[i32],
    ) -> crate::world::dialogue::Result<bool> {
        let node = self.content_api_player(player)?;
        self.with_content_api(|h| api::items::any_in_equipment(h, &node, ids))
    }
    /// The content_api node of a player of this world.
    pub fn content_api_player(&self, player: &NodeHandle) -> crate::world::dialogue::Result<Node> {
        self.content_player(player).map(Node::Player)
    }
    /// The content_api node of an entity of this world.
    pub fn content_api_actor(
        &self,
        entity: content::Actor<'_, P>,
    ) -> crate::world::dialogue::Result<Node> {
        match entity {
            content::Actor::Player(p) => self.content_api_player(p),
            content::Actor::Npc(npc) if self.inner.is_npc_node(npc.node()) => {
                Ok(Node::Npc(npc.clone()))
            }
            content::Actor::Npc(_) => Err(crate::world::dialogue::Error::Cast),
        }
    }
}
