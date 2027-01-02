//! Shield of Arrav's live answers (docs/shield-of-arrav.md): the rest of
//! `world::content::varrock::shield_arrav_plugin::Host` (ShieldArravPlugin,
//! CertificatePlugin). Nothing is kept per player.
//!
//! - CertificatePlugin is a use handler ([`CERTIFICATE_HANDLER`],
//!   dispatched by items::milking) over the Phoenix half (11173) on the
//!   Black Arm half (11174).
//! - A Phoenix crossbow's "take" (ShieldArravPlugin's ground item option,
//!   767) is dispatched by super::ground_items (`Deferred::ArravCrossbow`,
//!   [`Live::arrav_crossbow_option`]): the weapons master's guard, then
//!   `PickupHandler.take` of the crossbow.
//! - ShieldofArravBook: the book's "read" (757, an item listener dispatched
//!   by items::on as [`ArravBookLambda`]) opens BookInterface's fancy book
//!   49 with [`ArravBookCallback`] stored; the page turns are the listener
//!   on 49 super::witchs_house installs ([`super::witchs_house::DiaryBookPlugin`],
//!   shared: it runs the stored callback's display). The last page sets
//!   stage 10 to 20.
//! - JohnnyBeardNPC.finalizeDeath (645, the quest's plugin): super, then the
//!   intelligence report dropped for a Phoenix recruit at stage 60
//!   (subclasses::npc_finalize_death calls [`Live::johnny_beard_death`]).
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::world::{
    books,
    content::{
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::{arrav as a, shield_arrav_plugin as sap, shield_of_arrav as soa},
    },
    dialogue::{self as d, Error, NodeHandle, Result},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    packet_handlers::use_with::{HandlerData, ITEM_TYPE},
};

type R<T> = std::result::Result<T, String>;

/// ShieldofArravBook's class (scan.contentInterfaces).
pub const BOOK_CLASS: &str =
    "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArravBook";
/// `Items.BOOK_757`.
const BOOK: i32 = 757;
/// JohnnyBeardNPC's id.
pub const JONNY: i32 = 645;
/// `ShieldofArrav.INTEL_REPORT`.
const INTEL_REPORT: i32 = 761;

/// ShieldofArravBook.TITLE.
const BOOK_TITLE: &str = "The Shield of Arrav";
type BookPage = &'static [(&'static str, i32)];
/// ShieldofArravBook.CONTENTS: the lines and their children, page set by
/// page set.
const BOOK_PAGES: [[BookPage; 2]; 3] = [
    [
        &[
            ("The Shield of Arrav", 55),
            ("by A.R Wright", 57),
            ("Arrav is probably the best", 61),
            ("known hero of the 4th", 62),
            ("age. Many legends are", 63),
            ("told of his heroics. One", 64),
            ("surviving artefact from", 65),
        ],
        &[
            ("the 4th age is a fabulous", 66),
            ("shield.", 67),
            ("This shield is believed to", 69),
            ("have once belonged to", 70),
            ("Arrav and is now indeed", 71),
            ("known as the Shield of", 72),
            ("Arrav. For over 150", 73),
            ("years it was the prize", 74),
            ("piece in the royal", 75),
            ("museum of Varrock.", 76),
        ],
    ],
    [
        &[
            ("However, in the year 143", 55),
            ("of the fith age a gang of", 56),
            ("thieves called the Phoenix", 57),
            ("Gang broke into the", 58),
            ("museum and stole the", 59),
            ("shield in a daring raid. As", 60),
            ("a result, the current", 61),
            ("ruler, King Roald, put a", 62),
            ("1200 gold bounty (a", 63),
            ("massive sum of money in", 64),
            ("those days) on the return", 65),
        ],
        &[
            ("of the shield, hoping that", 66),
            ("one of the culprits would", 67),
            ("betray his fellows out of", 68),
            ("greed.", 69),
        ],
    ],
    [
        &[
            ("This tactic did not work", 55),
            ("however, and the thieves", 56),
            ("who stole the shield have", 57),
            ("since gone on to become", 58),
            ("the most powerful crime", 59),
            ("gang in Varrock, despite", 60),
            ("making an enemy of the", 61),
            ("Royal Family many", 62),
            ("years ago.", 63),
        ],
        &[
            ("The reward for the", 66),
            ("return of the shield still", 67),
            ("stands.", 68),
        ],
    ],
];

/// ShieldofArravBook's `on(BOOK_757, ITEM, "read")` lambda.
pub struct ArravBookLambda;
impl crate::world::component_objects::NativeObject for ArravBookLambda {}

/// The book's display callback (BookInterface's stored `::display`).
pub struct ArravBookCallback;
impl crate::player::attributes::AttributeObject for ArravBookCallback {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn java_string(&self) -> String {
        "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArravBook$defineListeners$1$1"
            .into()
    }
    fn function_arity(&self) -> Option<u8> {
        Some(3)
    }
}

fn bind<E: std::fmt::Debug>(e: E) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler id of CertificatePlugin (items::milking dispatches it).
pub const CERTIFICATE_HANDLER: usize = 98;

impl Live {
    /// ShieldofArravBook's listener (when scanned) and BookInterface's
    /// listener on 49 (shared with the Witches' Diary).
    pub fn install_shield_of_arrav(&mut self) -> R<()> {
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&BOOK_CLASS) {
            return Ok(());
        }
        let options = vec![d::text("read")];
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &super::global::RootCasing,
                &[BOOK],
                listeners::Kind::Item.ordinal(),
                &options,
                Function::new(FunctionKind::On, BOOK_CLASS, ArravBookLambda),
            )
            .map_err(|e| format!("{e:?}"))?;
        self.inner
            .registry
            .for_id(books::FANCY_BOOK_3_49)
            .write()
            .plugin = Some(crate::world::component_objects::Plugin::new(
            super::witchs_house::DiaryBookPlugin,
        ));
        Ok(())
    }

    /// The read lambda `(player, node)`: `BookInterface.openBook(player,
    /// FANCY_BOOK_3_49, ::display)` (the interface closed, the callback and
    /// page 0 stored, the book opened, then display), then
    /// `storeBookInHouse(player, node)`; true.
    pub fn arrav_book_on(&mut self, player: &super::items::Node) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("ShieldofArravBook: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.arrav_read_book(&p);
        self.inner.drain(&p);
        result.map_err(|e| format!("ShieldofArravBook read: {e:?}"))
    }

    fn arrav_read_book(&mut self, p: &P) -> Result<bool> {
        {
            let mut host = super::waterfall_quest::BookHost { live: self };
            books::Host::close_interface(&mut host, p).map_err(bind)?;
            books::Host::set_attribute(
                &mut host,
                p,
                books::CALLBACK_ATTRIBUTE,
                AttributeValue::Object(std::sync::Arc::new(ArravBookCallback)),
            )
            .map_err(bind)?;
            books::Host::set_attribute(
                &mut host,
                p,
                books::CURRENT_PAGE_ATTRIBUTE,
                AttributeValue::Int(0),
            )
            .map_err(bind)?;
            books::Host::open_interface(&mut host, p, books::FANCY_BOOK_3_49).map_err(bind)?;
        }
        self.arrav_book_display(p, 0)?;
        self.store_book(p, BOOK).map_err(bind)?;
        Ok(true)
    }

    /// `display(player, pageNum, buttonID)`: the page set up; on the last
    /// page, stage 10 becomes 20.
    pub(super) fn arrav_book_display(&mut self, p: &P, page: i32) -> Result<()> {
        let contents: Vec<books::PageSet> = BOOK_PAGES
            .iter()
            .map(|set| {
                set.iter()
                    .map(|page| {
                        page.iter()
                            .map(|(m, child)| books::BookLine {
                                message: (*m).to_owned(),
                                child: *child,
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        {
            let mut host = super::waterfall_quest::BookHost { live: self };
            books::page_setup(
                &mut host,
                p,
                books::FANCY_BOOK_3_49,
                BOOK_TITLE,
                &contents,
                true,
            )
            .map_err(bind)?;
        }
        if books::is_last_page(page, BOOK_PAGES.len() as i32)
            && quest_value(self, &p.0, soa::SHIELD_OF_ARRAV, QuestCall::ApiStage)? == 10
        {
            quest_value(self, &p.0, soa::SHIELD_OF_ARRAV, QuestCall::ApiSetStage(20))?;
        }
        Ok(())
    }

    /// Whether a stored book callback is the Shield of Arrav book's.
    pub(super) fn is_arrav_book_callback(callback: &Option<AttributeValue>) -> bool {
        matches!(
            callback,
            Some(AttributeValue::Object(o)) if o.as_any().downcast_ref::<ArravBookCallback>().is_some()
        )
    }

    /// JohnnyBeardNPC.finalizeDeath's own part (after super): a player
    /// killer at stage 60 on the Phoenix mission holding no report in the
    /// inventory or the bank gets `GroundItemManager.create(INTEL_REPORT,
    /// getLocation(), player)`.
    pub fn johnny_beard_death(&mut self, npc: &P, killer: &P) -> R<()> {
        if !self.inner.is_player_node(killer.node()) {
            return Ok(());
        }
        let result = self.johnny_beard_drop(npc, killer);
        self.inner.drain(killer);
        result.map_err(|e| format!("JohnnyBeardNPC.finalizeDeath: {e:?}"))
    }

    fn johnny_beard_drop(&mut self, npc: &P, p: &P) -> Result<()> {
        if quest_value(self, &p.0, soa::SHIELD_OF_ARRAV, QuestCall::Stage)? != 60
            || !a::is_phoenix_mission(self, &p.0)?
            || a::holds(self, &p.0, INTEL_REPORT, 1)?
            || a::banks(self, &p.0, INTEL_REPORT, 1)?
        {
            return Ok(());
        }
        let at = self.inner.state.node_location(npc.node()).map_err(bind)?;
        let item = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            INTEL_REPORT,
            1,
            1000,
            &self.inner.items,
        ));
        self.ground_create(item, at, Some(p.0.clone()))
            .map(drop)
            .map_err(bind)
    }

    /// ShieldArravPlugin.handle(player, node, option) of a Phoenix crossbow
    /// on the ground (the ground item option's dispatch).
    pub fn arrav_crossbow_option(
        &mut self,
        player: crate::world::player_walk::Node,
        item: crate::world::ground_item::Handle,
        option: &str,
    ) {
        let Some(p) = self.player_of(player) else {
            return;
        };
        let id = item.read().item.read().id();
        self.content.arrav_crossbow = Some(item);
        let result = sap::handle_item(self, &p.0, id, option);
        self.content.arrav_crossbow = None;
        if let Err(e) = result {
            self.inner.log_line(format!("{}: {e:?}", sap::CLASS));
        }
        self.inner.drain(&p);
    }

    /// CertificatePlugin.handle(event): the used and the base items' ids.
    pub fn arrav_certificate_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let (super::items::Node::Item(used), super::items::Node::Item(with)) =
            (&event.used, &event.with)
        else {
            return Err(Error::Binding(
                "CertificatePlugin: an event node that is not an item".into(),
            ));
        };
        let (used, with) = (used.read().id(), with.read().id());
        let handled = sap::certificate_handle(self, &player.0, used, with);
        self.inner.drain(player);
        handled
    }
}

impl sap::Host for Live {
    fn arrav_load_class(&mut self) -> Result<()> {
        // The static Component is a value made on each open here.
        Ok(())
    }
    fn arrav_npc_invisible(&mut self, npc: &P) -> Result<bool> {
        Ok(self.rg_invisible(npc))
    }
    fn arrav_open_report(&mut self, player: &NodeHandle) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, sap::REPORT_INTERFACE)
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
    fn arrav_take_crossbow(&mut self, player: &NodeHandle) -> Result<bool> {
        // PickupHandler.take(player, (GroundItem) node) of the crossbow the
        // option was chosen on.
        let ground = self.content.arrav_crossbow.clone().ok_or(Error::Null)?;
        let p = P(player.clone());
        let taken = super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            crate::world::pickup::take(w, &manager, Some(&p.0), Some(&ground))
        });
        self.inner.drain(&p);
        taken.map_err(bind)
    }
    fn arrav_add_certificate_handler(&mut self) -> Result<()> {
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: sap::CERTIFICATE_SIMPLE_NAME.into(),
            allowed_nodes: Some(vec![soa::PHOENIX_CERTIFICATE]),
            dynamic: false,
            handler: CERTIFICATE_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(soa::BLACKARM_CERTIFICATE, ITEM_TYPE, &handler);
        Ok(())
    }
}
