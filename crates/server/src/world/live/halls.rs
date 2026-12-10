//! The quest and skill halls in the live world
//! (`world::construction::halls`): MountedGlory's five options (the
//! teleports' SOFT script is the workshop's queued script,
//! `workshop::Script::Glory`; "Rub" is refused by name, its
//! EnchantedJewelleryDialogueFile being world::global_items', which the
//! live world does not install) and
//! MountedCockatriceHead's "talk-to" (its two DialogueFiles as native
//! files of the player's interpreter).
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
    items::Node,
};
use crate::world::{
    construction::{
        Error, Result,
        halls::{self, CockatriceFile, Halls},
        visit::House,
    },
    dialogue::{self as d, FacialExpression, File, FileBody},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

/// The two listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HallsListener {
    /// The glory's `on` of this option (an index of
    /// `halls::registrations`' glory rows: the four places, then "Rub").
    Glory(usize),
    Cockatrice,
}
impl crate::world::component_objects::NativeObject for HallsListener {}

impl Halls for Visitor<'_> {
    fn zone_teleport(&mut self, player: &P, kind: i32, _item: i32) -> Result<bool> {
        // zoneMonitor.teleport(type, Item(id)): the item is read only by
        // the tele-blocked jewellery check, which this world refuses.
        let monitor = self.live.monitor(&player.0);
        monitor.teleport(self.live, kind, None).map_err(fail)
    }
    fn rub_glory(&mut self, _: &P) -> Result<()> {
        // EnchantedJewelleryDialogueFile is world::global_items', which the
        // live world does not install (docs/global-items.md): refused.
        Err(Error::Service(
            "not ported in the live world: EnchantedJewelleryDialogueFile (MountedGlory's \"Rub\")"
                .into(),
        ))
    }
    fn open_cockatrice(&mut self, player: &P, owner: Option<String>) -> Result<()> {
        let file = File::new(CockatriceBody(owner));
        let dialogue = crate::world::dialogue_dsl::Dialogue::File(file);
        let opened =
            crate::world::dialogue_dsl::api::open_dialogue(self.live, &player.0, &dialogue, &[]);
        self.live.inner.drain(player);
        opened.map_err(fail)
    }
    fn owner_username(&mut self, house: &House) -> Result<Option<String>> {
        // Repository.players: the owner only while logged in.
        let Some(owner) = self.live.house_owner(house) else {
            return Ok(None);
        };
        Ok(self.live.inner.players.get(&owner).map(|s| s.name.clone()))
    }
}

/// MountedCockatriceHeadOwnerDialogue, or the guest's of the owner's name.
pub struct CockatriceBody(pub Option<String>);

impl FileBody<Live> for CockatriceBody {
    fn class_name(&self) -> &str {
        match self.0 {
            None => halls::OWNER_DIALOGUE_CLASS,
            Some(_) => halls::GUEST_DIALOGUE_CLASS,
        }
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut file = Cockatrice {
            live: host,
            file: this.clone(),
        };
        let out = match &self.0 {
            None => halls::owner_handle(&mut file, button),
            Some(owner) => halls::guest_handle(&mut file, owner),
        };
        host.inner.drain(&p);
        out.map_err(|e| d::Error::Binding(format!("MountedCockatriceHead: {e:?}")))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The open cockatrice dialogue's file.
struct Cockatrice<'a> {
    live: &'a mut Live,
    file: File<Live>,
}

fn expression(name: &str) -> Result<Option<FacialExpression>> {
    FacialExpression::value_of(name)
        .map(Some)
        .ok_or(Error::IllegalArgument)
}

impl CockatriceFile for Cockatrice<'_> {
    fn stage(&mut self) -> Result<i32> {
        self.file.stage(self.live).map_err(fail)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file.set_stage(self.live, stage).map_err(fail)
    }
    fn npcl(&mut self, expr: &str, message: &str) -> Result<()> {
        let expr = expression(expr)?;
        self.file
            .npcl_id(self.live, halls::COCKATRICE, expr, Some(&d::text(message)))
            .map(|_| ())
            .map_err(fail)
    }
    fn playerl(&mut self, expr: &str, message: &str) -> Result<()> {
        let expr = expression(expr)?;
        self.file
            .playerl(self.live, expr, Some(&d::text(message)))
            .map(|_| ())
            .map_err(fail)
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        let lines = d::Lines::new(options.iter().map(|o| Some(d::text(o))).collect());
        self.file.options(self.live, &lines, None).map_err(fail)
    }
}

impl Live {
    /// MountedGlory's and MountedCockatriceHead's `defineListeners`, each
    /// if the class scan names it.
    pub fn install_halls(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let scenery = listeners::Kind::Scenery.ordinal();
        let registry = self.item_actions.listeners.clone();
        for (index, (class, id, option)) in halls::registrations().into_iter().enumerate() {
            if !scanned.contains(&class) {
                continue;
            }
            let (lambda, which) = if class == halls::GLORY_CLASS {
                (GLORY_LAMBDAS[index], HallsListener::Glory(index))
            } else {
                (COCKATRICE_LAMBDA, HallsListener::Cockatrice)
            };
            let f = Function::new(FunctionKind::On, lambda, which);
            registry
                .add_ids(
                    &casing,
                    &[id],
                    scenery,
                    &[option.encode_utf16().collect()],
                    f,
                )
                .map_err(|e| format!("{class}: {e:?}"))?;
        }
        Ok(())
    }

    /// The glory's options or the cockatrice head's "talk-to".
    pub fn halls_on(
        &mut self,
        which: HallsListener,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let (Node::Player(handle), Node::Scenery(object)) = (player, node) else {
            return Err("ClassCastException: the halls' nodes".into());
        };
        let p = P(handle.clone());
        let mut visitor = Visitor { live: self };
        let out = match which {
            HallsListener::Glory(index) => {
                let option = halls::GLORY_OPTIONS.get(index).copied().unwrap_or("Rub");
                halls::glory(&mut visitor, &p, object, option)
            }
            HallsListener::Cockatrice => halls::talk_to(&mut visitor, &p),
        };
        self.inner.drain(&p);
        out.map_err(|e| format!("the halls' listener: {e:?}"))
    }
}

/// The lambdas: each glory option is its own `on`.
const GLORY_LAMBDAS: [&str; 5] = [
    "content.global.skill.construction.decoration.questhall.MountedGlory$defineListeners$1",
    "content.global.skill.construction.decoration.questhall.MountedGlory$defineListeners$2",
    "content.global.skill.construction.decoration.questhall.MountedGlory$defineListeners$3",
    "content.global.skill.construction.decoration.questhall.MountedGlory$defineListeners$4",
    "content.global.skill.construction.decoration.questhall.MountedGlory$defineListeners$5",
];
const COCKATRICE_LAMBDA: &str = "content.global.skill.construction.decoration.skillhall.MountedCockatriceHead$defineListeners$1";
