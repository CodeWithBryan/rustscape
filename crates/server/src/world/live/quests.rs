//! The quest framework (`world::quests`) installed in the live world.
//!
//! The world registers the original's 67 quest classes at boot
//! ([`registry`]): every class is a `quests::NotPorted` object over its
//! constructor values except those in [`PORTED`] (Cook's Assistant, Rune
//! Mysteries). So a stage read, the points, `hasCompletedAll`, the
//! requirement checks and the quest tab's varps answer for every quest the
//! original has, from the player's persisted stages; a member a class
//! overrides without a native port is a refusal by name, except `getConfig`
//! and `updateVarps` while the tab is synchronised, which are named skips
//! (`syncronizeTab` runs at every login, and refusing it would refuse every
//! login).
//!
//! [`QuestHost`] is `quests::Host` over [`Inner`] for one acting player:
//! the player's QuestRepository is its persisted repository (a working copy
//! written back before any interface call and at the end, so a close event
//! that reaches the framework again reads the current state), packets and
//! varps through the session queue and the canonical variable store, the
//! interfaces through `Inner`'s interface context (nothing registers a
//! listener on 275 or 277), skills, attributes and the inventory of the
//! canonical player. `new Random()` is an unseeded `java.util.Random`
//! seeded from the OS, apart from the world's generators.
use super::{
    P,
    inner::{Inner, SkillsContext, placeholder_skills},
};
use crate::player::persisted::quests::Repository;
use crate::world::content::alkharid::prince_ali_rescue::{self, PrinceAliRescue};
use crate::world::content::ardougne::clock_tower::{self, ClockTower};
use crate::world::content::ardougne::fight_arena::{self, FightArena};
use crate::world::content::ardougne::hazeel_cult::{self, HazeelCult};
use crate::world::content::ardougne::monks_friend::{self, MonksFriend};
use crate::world::content::ardougne::plague_city::{self, PlagueCity};
use crate::world::content::ardougne::sheep_herder::{self, SheepHerder};
use crate::world::content::burthorpe::death_plateau::{self, DeathPlateau};
use crate::world::content::burthorpe::heroes_quest::{self, HeroesQuest};
use crate::world::content::burthorpe::troll_stronghold::{self, TrollStronghold};
use crate::world::content::desert::desert_treasure::{self, DesertTreasure};
use crate::world::content::digsite::the_dig_site::{self, TheDigSite};
use crate::world::content::dorgeshuun::lost_tribe::{self, LostTribe};
use crate::world::content::draynor::ernest_the_chicken::{self, ErnestTheChicken};
use crate::world::content::draynor::vampire_slayer::{self, VampireSlayer};
use crate::world::content::falador::black_knights_fortress::{self, BlackKnightsFortress};
use crate::world::content::falador::dorics_quest::{self, DoricsQuest};
use crate::world::content::falador::the_knights_sword::{self, TheKnightsSword};
use crate::world::content::goblinvillage::goblin_diplomacy::{self, GoblinDiplomacy};
use crate::world::content::kandarin::scorpion_catcher::{self, ScorpionCatcher};
use crate::world::content::kandarin::tree_gnome_village::{self, TreeGnomeVillage};
use crate::world::content::kandarin::waterfall_quest::{self, WaterfallQuest};
use crate::world::content::karamja::jungle_potion::{self, JunglePotion};
use crate::world::content::lighthouse::horror_from_the_deep::{self, HorrorFromTheDeep};
use crate::world::content::lumbridge::lost_city::{self, LostCity};
use crate::world::content::lumbridge::restless_ghost::{self, RestlessGhost};
use crate::world::content::lumbridge::sheep_shearer::{self, SheepShearer};
use crate::world::content::lumbridge::tears_of_guthix::{self, TearsOfGuthix};
use crate::world::content::lumbridge::{
    cooks_assistant::{self, CooksAssistant},
    rune_mysteries::{self, RuneMysteries},
};
use crate::world::content::misthalin::priest_in_peril::{self, PriestInPeril};
use crate::world::content::morytania::creature_of_fenkenstrain::{self, CreatureOfFenkenstrain};
use crate::world::content::morytania::haunted_mine::{self, HauntedMine};
use crate::world::content::morytania::nature_spirit::{self, NatureSpiritQuest};
use crate::world::content::portsarim::pirates_treasure::{self, PiratesTreasure};
use crate::world::content::rellekka::fremennik_trials::{self, FremennikTrials};
use crate::world::content::rimmington::witchs_potion::{self, WitchsPotion};
use crate::world::content::seers::merlin_crystal::{self, MerlinCrystal};
use crate::world::content::taverley::druidic_ritual::{self, DruidicRitual};
use crate::world::content::taverley::witchs_house::{self, WitchsHouse};
use crate::world::content::taverley::wolf_whistle::{self, WolfWhistle};
use crate::world::content::varrock::demon_slayer::{self, DemonSlayer};
use crate::world::content::varrock::dragon_slayer::{self, DragonSlayer};
use crate::world::content::varrock::family_crest::{self, FamilyCrest};
use crate::world::content::varrock::gertrudes_cat::{self, GertrudesCat};
use crate::world::content::varrock::romeo_juliet::{self, RomeoJuliet};
use crate::world::content::varrock::shield_of_arrav::{self, ShieldofArrav};
use crate::world::content::wiztower::imp_catcher::{self, ImpCatcher};
use crate::world::interfaces;
use crate::world::quests::{self, Error, Level, Player, Quest, Registry, Result, RewardClose};
use rs09_game_core::random::JavaRandom;
use rs09_protocol::game::updates;
use std::sync::Arc;

/// Makes the registered object of a ported quest class.
pub type MakeQuest = fn() -> Arc<dyn Quest>;

/// The quest classes with a native port, by class name.
pub const PORTED: [(&str, MakeQuest); 48] = [
    (cooks_assistant::CLASS, || {
        Arc::new(CooksAssistant::default())
    }),
    (rune_mysteries::CLASS, || Arc::new(RuneMysteries::default())),
    (wolf_whistle::CLASS, || Arc::new(WolfWhistle::default())),
    (druidic_ritual::CLASS, || Arc::new(DruidicRitual::default())),
    (death_plateau::CLASS, || Arc::new(DeathPlateau::default())),
    (lost_city::CLASS, || Arc::new(LostCity::default())),
    (
        priest_in_peril::CLASS,
        || Arc::new(PriestInPeril::default()),
    ),
    (prince_ali_rescue::CLASS, || {
        Arc::new(PrinceAliRescue::default())
    }),
    (dragon_slayer::CLASS, || Arc::new(DragonSlayer::default())),
    (plague_city::CLASS, || Arc::new(PlagueCity::default())),
    (fremennik_trials::CLASS, || {
        Arc::new(FremennikTrials::default())
    }),
    (desert_treasure::CLASS, || {
        Arc::new(DesertTreasure::default())
    }),
    (lost_tribe::CLASS, || Arc::new(LostTribe::default())),
    (gertrudes_cat::CLASS, || Arc::new(GertrudesCat::default())),
    (horror_from_the_deep::CLASS, || {
        Arc::new(HorrorFromTheDeep::default())
    }),
    (sheep_shearer::CLASS, || Arc::new(SheepShearer::default())),
    (witchs_potion::CLASS, || Arc::new(WitchsPotion::default())),
    (tree_gnome_village::CLASS, || {
        Arc::new(TreeGnomeVillage::default())
    }),
    (clock_tower::CLASS, || Arc::new(ClockTower::default())),
    (monks_friend::CLASS, || Arc::new(MonksFriend::default())),
    (waterfall_quest::CLASS, || {
        Arc::new(WaterfallQuest::default())
    }),
    (dorics_quest::CLASS, || Arc::new(DoricsQuest::default())),
    (vampire_slayer::CLASS, || Arc::new(VampireSlayer::default())),
    (pirates_treasure::CLASS, || {
        Arc::new(PiratesTreasure::default())
    }),
    (restless_ghost::CLASS, || Arc::new(RestlessGhost::default())),
    (ernest_the_chicken::CLASS, || {
        Arc::new(ErnestTheChicken::default())
    }),
    (the_dig_site::CLASS, || Arc::new(TheDigSite::default())),
    (black_knights_fortress::CLASS, || {
        Arc::new(BlackKnightsFortress::default())
    }),
    (the_knights_sword::CLASS, || {
        Arc::new(TheKnightsSword::default())
    }),
    (romeo_juliet::CLASS, || Arc::new(RomeoJuliet::default())),
    (
        shield_of_arrav::CLASS,
        || Arc::new(ShieldofArrav::default()),
    ),
    (goblin_diplomacy::CLASS, || {
        Arc::new(GoblinDiplomacy::default())
    }),
    (imp_catcher::CLASS, || Arc::new(ImpCatcher::default())),
    (demon_slayer::CLASS, || Arc::new(DemonSlayer::default())),
    (nature_spirit::CLASS, || {
        Arc::new(NatureSpiritQuest::default())
    }),
    (creature_of_fenkenstrain::CLASS, || {
        Arc::new(CreatureOfFenkenstrain::default())
    }),
    (witchs_house::CLASS, || Arc::new(WitchsHouse::default())),
    (scorpion_catcher::CLASS, || {
        Arc::new(ScorpionCatcher::default())
    }),
    (jungle_potion::CLASS, || Arc::new(JunglePotion::default())),
    (haunted_mine::CLASS, || Arc::new(HauntedMine::default())),
    (
        tears_of_guthix::CLASS,
        || Arc::new(TearsOfGuthix::default()),
    ),
    (merlin_crystal::CLASS, || Arc::new(MerlinCrystal::default())),
    (hazeel_cult::CLASS, || Arc::new(HazeelCult::default())),
    (fight_arena::CLASS, || Arc::new(FightArena::default())),
    (sheep_herder::CLASS, || Arc::new(SheepHerder::default())),
    (heroes_quest::CLASS, || Arc::new(HeroesQuest::default())),
    (troll_stronghold::CLASS, || {
        Arc::new(TrollStronghold::default())
    }),
    (family_crest::CLASS, || Arc::new(FamilyCrest::default())),
];

/// `QuestRepository.QUESTS` as the class scan leaves it: the original's
/// registered classes ([`quests::table::ORIGINAL`]).
pub fn registry() -> Registry {
    quests::original_registry(&|class| {
        PORTED
            .iter()
            .find(|(name, _)| *name == class)
            .map(|(_, make)| make())
    })
}

/// `Quest.finish`'s close event on the reward component, kept by the
/// component (`component_objects::Close`).
pub struct QuestRewardClose(pub RewardClose);
impl crate::world::component_objects::NativeObject for QuestRewardClose {}

/// The named skip of a class's `getConfig` or `updateVarps` override: one
/// `'static` name per class and member, made once (there are 19 such classes).
fn skip_name(class: &str, member: &str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static NAMES: OnceLock<Mutex<HashMap<(String, String), &'static str>>> = OnceLock::new();
    let mut names = NAMES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    names
        .entry((class.to_string(), member.to_string()))
        .or_insert_with(|| {
            let simple = class.rsplit('.').next().unwrap_or(class);
            let what = if member == "getConfig" {
                format!("{simple}.getConfig (a quest class without a port: its varp is not sent)")
            } else {
                format!(
                    "{simple}.updateVarps (a quest class without a port: its varps are not set)"
                )
            };
            Box::leak(what.into_boxed_str())
        })
}

fn binding<E: std::fmt::Debug>(e: E) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `quests::Host` over the live world's inner state, acting for one player.
pub struct QuestHost<'a> {
    pub inner: &'a mut Inner,
    /// Player ids: the acting player is 0; others join through
    /// `player_by_name`.
    players: Vec<P>,
    /// Working copies of the players' repositories.
    copies: Vec<Option<Repository>>,
    /// `Repository.getPlayerByName` answered before the body runs (a pure
    /// read of the name map): the name and what it found.
    lookup: Option<(String, Option<P>)>,
    /// The world's scene, when the caller holds it (`run_in_world`): the
    /// scenery lookups of a quest class (ImpCatcher's table).
    walk: Option<&'a mut super::walk::Walk>,
}

impl<'a> QuestHost<'a> {
    fn item_stackable(&mut self, player: Player, id: i32) -> Result<bool> {
        let p = self.p(player)?;
        let canonical = self.inner.canonical(&p).player.clone();
        let inner = &mut *self.inner;
        canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, _| crate::inventory::item::Item::new(id, 1, 0, defs).stackable(),
            )
            .map_err(binding)
    }
    /// Runs `f` for `p` (player 0), then writes the repositories back.
    pub fn run<T>(
        inner: &'a mut Inner,
        p: &P,
        lookup: Option<(String, Option<P>)>,
        f: impl FnOnce(&mut QuestHost<'_>, Player) -> Result<T>,
    ) -> Result<T> {
        Self::run_in_world(inner, None, p, lookup, f)
    }
    /// [`QuestHost::run`] with the world's scene for the scenery lookups.
    pub fn run_in_world<T>(
        inner: &'a mut Inner,
        walk: Option<&'a mut super::walk::Walk>,
        p: &P,
        lookup: Option<(String, Option<P>)>,
        f: impl FnOnce(&mut QuestHost<'_>, Player) -> Result<T>,
    ) -> Result<T> {
        let mut host = QuestHost {
            inner,
            players: vec![p.clone()],
            copies: vec![None],
            lookup,
            walk,
        };
        let result = f(&mut host, Player(0));
        let flushed = host.flush();
        host.inner.drain(p);
        let value = result?;
        flushed?;
        Ok(value)
    }
    fn p(&self, player: Player) -> Result<P> {
        self.players
            .get(player.0 as usize)
            .cloned()
            .ok_or_else(|| Error::Binding(format!("no player {}", player.0)))
    }
    /// Writes every working copy back to its profile.
    fn flush(&mut self) -> Result<()> {
        for i in 0..self.copies.len() {
            if let Some(repository) = self.copies[i].take() {
                let p = self.players[i].clone();
                self.inner
                    .with_profile(&p, |profile| profile.persisted.quests = repository)
                    .map_err(binding)?;
            }
        }
        Ok(())
    }
    fn manager(&mut self, p: &P) -> interfaces::Manager {
        self.inner.current = Some(p.clone());
        self.inner.canonical(p).player.manager()
    }
    fn message(&mut self, player: Player, text: &str) -> Result<()> {
        let p = self.p(player)?;
        self.inner.message(&p, text).map_err(binding)
    }
}

impl quests::Host for QuestHost<'_> {
    fn registry(&self) -> Arc<Registry> {
        self.inner.quests.clone()
    }
    fn repository(&mut self, player: Player) -> Result<&mut Repository> {
        let i = player.0 as usize;
        if self.copies[i].is_none() {
            let p = self.p(player)?;
            let copy = self
                .inner
                .with_profile(&p, |profile| profile.persisted.quests.clone())
                .map_err(binding)?;
            self.copies[i] = Some(copy);
        }
        Ok(self.copies[i].as_mut().expect("loaded above"))
    }
    fn name(&mut self, player: Player) -> Result<String> {
        let p = self.p(player)?;
        Ok(self.inner.slot(&p).name.clone())
    }
    fn username(&mut self, player: Player) -> Result<String> {
        self.name(player)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.inner
            .log_line(format!("[{origin}] {level:?}: {message}"));
        Ok(())
    }
    fn print_stack_trace(&mut self, error: &Error) -> Result<()> {
        self.inner
            .log_line(format!("ClassScanner (QUEST): {error:?}"));
        Ok(())
    }
    fn not_ported(&mut self, class: &str, member: &str) -> Result<()> {
        match member {
            "getConfig" | "updateVarps" => {
                // One name per class, so the counter tells them apart.
                self.inner.not_ported.skip(skip_name(class, member));
                Ok(())
            }
            _ => {
                // Logged as well: `::allquest` catches it as the original
                // catches whatever a quest's finish throws.
                let why = format!("not ported in the live world: {class}.{member} (quest content)");
                self.inner.log_line(format!("Refused: {why}"));
                Err(Error::Binding(why))
            }
        }
    }
    fn varp(&mut self, player: Player, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), id, value, save)
            })
            .map_err(binding)
    }
    fn varbit(&mut self, player: Player, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(binding)
    }
    fn send_string(
        &mut self,
        player: Player,
        text: &str,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        let p = self.p(player)?;
        self.inner.text(&p, text, interface, child).map_err(binding)
    }
    fn packet_message(&mut self, player: Player, text: &str) -> Result<()> {
        self.message(player, text)
    }
    fn player_message(&mut self, player: Player, text: &str) -> Result<()> {
        self.message(player, text)
    }
    fn api_message(&mut self, player: Player, text: &str) -> Result<()> {
        // ContentAPI.sendMessage: splitLines(message, 86), then each line.
        let lines = crate::world::content_api::ui::split_lines(text, 86).map_err(binding)?;
        for line in lines {
            self.message(player, &line)?;
        }
        Ok(())
    }
    fn run_script(&mut self, player: Player, id: i32, types: &str, args: &[i32]) -> Result<()> {
        let p = self.p(player)?;
        let objects: Vec<updates::ScriptArg> =
            args.iter().map(|a| updates::ScriptArg::Int(*a)).collect();
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame =
            updates::run_client_script(id, types.as_bytes(), &objects, counter).map_err(binding)?;
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn open_component(
        &mut self,
        player: Player,
        id: i32,
        close: Option<RewardClose>,
    ) -> Result<()> {
        self.flush()?;
        let p = self.p(player)?;
        let manager = self.manager(&p);
        let inner = &mut *self.inner;
        let component = interfaces::Context::component(inner, id).map_err(binding)?;
        if let Some(close) = close {
            component.write().close_event = Some(crate::world::component_objects::Close::new(
                QuestRewardClose(close),
            ));
        }
        let opened = interfaces::open(inner, &manager, Some(component)).map_err(binding);
        inner.drain(&p);
        opened.map(|_| ())
    }
    fn open_interface(&mut self, player: Player, id: i32) -> Result<()> {
        self.open_component(player, id, None)
    }
    fn close_interface(&mut self, player: Player) -> Result<()> {
        self.flush()?;
        let p = self.p(player)?;
        let manager = self.manager(&p);
        let closed = interfaces::close(&mut *self.inner, &manager).map_err(binding);
        self.inner.drain(&p);
        closed.map(|_| ())
    }
    fn interface_text(
        &mut self,
        player: Player,
        text: &str,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        self.send_string(player, text, interface, child)
    }
    fn jingle(&mut self, player: Player, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.p(player)?;
        self.inner
            .queue_native(&p, super::tabs::music_frame(id, true));
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let mut seed = [0u8; 8];
        getrandom::fill(&mut seed).map_err(binding)?;
        JavaRandom::new(i64::from_le_bytes(seed))
            .next_bound(bound)
            .ok_or_else(|| Error::Binding(format!("Random.nextInt({bound})")))
    }
    fn stat_level(&mut self, player: Player, skill: i32) -> Result<i32> {
        let p = self.p(player)?;
        let level = self
            .inner
            .with_profile(&p, |profile| {
                profile.skills.static_levels.get(skill as usize).copied()
            })
            .map_err(binding)?;
        level.ok_or_else(|| Error::Index(format!("Index {skill} out of bounds for length 24")))
    }
    fn player_by_name(&mut self, name: &str) -> Result<Option<Player>> {
        let found = match &self.lookup {
            Some((looked, found)) if looked == name => found.clone(),
            _ => {
                return Err(Error::Binding(format!(
                    "not ported in the live world: Repository.getPlayerByName({name}) from a quest call"
                )));
            }
        };
        Ok(found.map(|p| {
            self.players.push(p);
            self.copies.push(None);
            Player(self.players.len() as u32 - 1)
        }))
    }
    fn attribute_bool(&mut self, player: Player, key: &str, default: bool) -> Result<bool> {
        let p = self.p(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(|_| Error::Cast)
    }
    /// ContentAPI `getAttribute(player, key, default)` is the player's.
    fn api_attribute_int(&mut self, player: Player, key: &str, default: i32) -> Result<i32> {
        self.attribute_int(player, key, default)
    }
    fn attribute_int(&mut self, player: Player, key: &str, default: i32) -> Result<i32> {
        let p = self.p(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .integer(key, default)
            .map_err(|_| Error::Cast)
    }
    fn attribute_string(&mut self, player: Player, key: &str, default: &str) -> Result<String> {
        use crate::player::attributes::AttributeValue;
        let p = self.p(player)?;
        match self.inner.canonical(&p).player.attributes().get(key) {
            None => Ok(default.to_string()),
            Some(AttributeValue::Text(s)) => Ok(s),
            Some(_) => Err(Error::Cast),
        }
    }
    fn remove_attribute(&mut self, player: Player, key: &str) -> Result<()> {
        let p = self.p(player)?;
        self.inner.canonical(&p).player.attributes().remove(key);
        Ok(())
    }
    fn attribute_present(&mut self, player: Player, key: &str) -> Result<bool> {
        let p = self.p(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .attributes()
            .get(key)
            .is_some())
    }
    fn inventory_contains(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .inventory()
            .contains(id, amount))
    }
    fn item_zoom(
        &mut self,
        player: Player,
        item: i32,
        zoom: i32,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        // packetDispatch.sendItemZoomOnInterface: an interface item with the
        // manager's packet counter.
        let p = self.p(player)?;
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame =
            updates::interface_object(interface.wrapping_shl(16) | child, item, zoom, counter);
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn add_experience(&mut self, player: Player, skill: i32, experience: f64) -> Result<()> {
        // Skills.addExperience(slot, experience): playerMod false, the
        // level-up through the skills' context.
        let p = self.p(player)?;
        let mut skills = self
            .inner
            .with_profile(&p, |profile| {
                std::mem::replace(&mut profile.skills, placeholder_skills())
            })
            .map_err(binding)?;
        let result = skills.add_experience(
            skill,
            experience,
            false,
            &mut SkillsContext {
                inner: &mut *self.inner,
                p: p.clone(),
            },
        );
        self.inner
            .with_profile(&p, |profile| profile.skills = skills)
            .map_err(binding)?;
        self.inner.drain(&p);
        result.map_err(binding)
    }
    fn api_amount_in_inventory(&mut self, player: Player, id: i32) -> Result<i32> {
        // ContentAPI.amountInInventory: player.inventory.getAmount(id), the
        // amounts of every slot holding the id summed.
        let p = self.p(player)?;
        let canonical = self.inner.canonical(&p);
        let inventory = canonical.player.inventory();
        let items = inventory.items();
        let total = items.read().iter().flatten().fold(0i32, |count, item| {
            let item = item.read();
            if item.id() == id {
                count.wrapping_add(item.amount())
            } else {
                count
            }
        });
        Ok(total)
    }
    fn api_in_inventory(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI.inInventory: player.inventory.contains(id, amount).
        self.inventory_contains(player, id, amount)
    }
    fn get_varp(&mut self, player: Player, id: i32) -> Result<i32> {
        // ContentAPI.getVarp: player.varpMap[id] ?: 0.
        let p = self.p(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::get_varp(ctx, Some(owner), id)
            })
            .map_err(binding)
    }
    fn skill_level(&mut self, player: Player, skill: i32) -> Result<i32> {
        let p = self.p(player)?;
        let level = self
            .inner
            .with_profile(&p, |profile| {
                profile.skills.dynamic_levels.get(skill as usize).copied()
            })
            .map_err(binding)?;
        level.ok_or_else(|| Error::Index(format!("Index {skill} out of bounds for length 24")))
    }
    fn static_level(&mut self, player: Player, skill: i32) -> Result<i32> {
        self.stat_level(player, skill)
    }
    fn combat_level(&mut self, player: Player) -> Result<i32> {
        let p = self.p(player)?;
        self.inner
            .with_profile(&p, |profile| profile.properties.combat_level)
            .map_err(binding)
    }
    /// A quest class's `newInstance` runs only in the class scan, which the
    /// live world does not run (the quests of `PORTED` are registered
    /// directly): SheepHerder's NPCs are spawned by
    /// `Live::install_sheep_herder` instead, so these are never reached.
    fn npc_new(&mut self, _: &str, _: i32, _: [i32; 3]) -> Result<i32> {
        Err(Error::Binding(
            "a quest's newInstance NPCs (the live world spawns them at boot)".into(),
        ))
    }
    fn npc_set_walks(&mut self, _: i32, _: bool) -> Result<()> {
        Err(Error::Binding(
            "a quest's newInstance NPCs (the live world spawns them at boot)".into(),
        ))
    }
    fn npc_set_respawn(&mut self, _: i32, _: bool) -> Result<()> {
        Err(Error::Binding(
            "a quest's newInstance NPCs (the live world spawns them at boot)".into(),
        ))
    }
    fn npc_init(&mut self, _: i32) -> Result<()> {
        Err(Error::Binding(
            "a quest's newInstance NPCs (the live world spawns them at boot)".into(),
        ))
    }
    fn npc_set_direction(&mut self, _: i32, _: &str) -> Result<()> {
        Err(Error::Binding(
            "a quest's newInstance NPCs (the live world spawns them at boot)".into(),
        ))
    }
    fn static_levels(&mut self, player: Player) -> Result<Vec<i32>> {
        let p = self.p(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.static_levels.to_vec())
            .map_err(binding)
    }
    fn inventory_add(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // Container.add(item, player): add(item, true, -1), else
        // GroundItemManager.create(item, player).
        let p = self.p(player)?;
        let canonical = self.inner.canonical(&p).player.clone();
        let mut inventory = canonical.inventory();
        let inner = &mut *self.inner;
        let added = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| {
                    let item = crate::inventory::item::Handle::new(
                        crate::inventory::item::Item::new(id, amount, 0, defs),
                    );
                    inventory.add(Some(&item), true, -1, defs, ctx)
                },
            )
            .map_err(binding)?;
        inner.drain(&p);
        if added {
            return Ok(true);
        }
        // The quest host holds the world's Inner only; the ground item
        // manager is the walk state's.
        let why = format!(
            "not ported in the live world: GroundItemManager.create({id} x{amount}, player) \
             from a quest class (a full inventory)"
        );
        self.inner.log_line(format!("Refused: {why}"));
        Err(Error::Binding(why))
    }
    fn define_plugin(&mut self, _: &str) -> Result<()> {
        // ClassScanner.definePlugin of a quest class's newInstance: the live
        // world registers the defined classes it ports when the class scan
        // reaches the quest (`content::DEFINED_BY`, `Live::install_ported`;
        // the others stay unregistered, as every unported plugin is).
        Ok(())
    }
    fn item_zoom_amount(
        &mut self,
        player: Player,
        item: i32,
        amount: i32,
        zoom: i32,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        // DisplayModel's ITEM value: the amount when above 0, else the zoom.
        let value = if amount > 0 { amount } else { zoom };
        self.item_zoom(player, item, value, interface, child)
    }
    fn game_attribute_int(&mut self, player: Player, key: &str, default: i32) -> Result<i32> {
        let p = self.p(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .integer(key, default)
            .map_err(|_| Error::Cast)
    }
    /// ContentAPI `removeAttribute(entity, key)`: the Entity's
    /// `removeAttribute` of the key without its "/save:" prefix.
    fn api_remove_attribute(&mut self, player: Player, key: &str) -> Result<()> {
        self.remove_attribute(player, &key.replace("/save:", ""))
    }
    fn set_attribute_bool(&mut self, player: Player, key: &str, value: bool) -> Result<()> {
        let p = self.p(player)?;
        self.inner.canonical(&p).player.attributes().set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Bool(value)),
        );
        Ok(())
    }
    fn api_set_attribute_int(&mut self, player: Player, key: &str, value: i32) -> Result<()> {
        let p = self.p(player)?;
        self.inner.canonical(&p).player.attributes().set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Int(value)),
        );
        Ok(())
    }
    fn unlock(&mut self, player: Player) -> Result<()> {
        // Entity.unlock(): the action locks cleared.
        let p = self.p(player)?;
        self.inner
            .state
            .locks(&p.0)
            .map_err(|e| Error::Binding(format!("{e:?}")))?
            .unlock();
        Ok(())
    }
    fn game_remove_attribute(&mut self, player: Player, key: &str) -> Result<()> {
        // GameAttributes.removeAttribute: no AttributeRemoveEvent.
        let p = self.p(player)?;
        self.inner.canonical(&p).player.attributes().remove(key);
        Ok(())
    }
    fn inventory_add_constant(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // A constant's add is the same Container.add(item) live.
        self.inventory_add_item(player, id, amount)
    }
    fn api_add_item(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI addItem(player, id, amount): player.inventory.add(Item(id, amount)).
        self.inventory_add_item(player, id, amount)
    }
    fn inventory_add_item(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // Container.add(item): add(item, true, -1).
        let p = self.p(player)?;
        let canonical = self.inner.canonical(&p).player.clone();
        let mut inventory = canonical.inventory();
        let inner = &mut *self.inner;
        let added = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| {
                    let item = crate::inventory::item::Handle::new(
                        crate::inventory::item::Item::new(id, amount, 0, defs),
                    );
                    inventory.add(Some(&item), true, -1, defs, ctx)
                },
            )
            .map_err(binding)?;
        inner.drain(&p);
        Ok(added)
    }
    fn ground_create(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
        // The quest host holds the world's Inner only; the ground item
        // manager is the walk state's.
        let why = format!(
            "not ported in the live world: GroundItemManager.create({id} x{amount}, player) \
             from a quest class (a full inventory)"
        );
        self.inner.log_line(format!("Refused: {why}"));
        Err(Error::Binding(why))
    }
    fn ground_create_here(&mut self, _: Player, id: i32, amount: i32, _: bool) -> Result<()> {
        // The quest host holds the world's Inner only; the ground item
        // manager is the walk state's.
        let why = format!(
            "not ported in the live world: GroundItemManager.create({id} x{amount}, location, \
             player) from a quest class (a full inventory)"
        );
        self.inner.log_line(format!("Refused: {why}"));
        Err(Error::Binding(why))
    }
    fn open_info_bars(&mut self, player: Player) -> Result<()> {
        self.flush()?;
        let p = self.p(player)?;
        let manager = self.manager(&p);
        let opened = interfaces::open_info_bars(&mut *self.inner, &manager).map_err(binding);
        self.inner.drain(&p);
        opened
    }
    fn reward_xp(&mut self, player: Player, skill: i32, amount: f64) -> Result<()> {
        // ContentAPI rewardXP: `player.skills.addExperience(skill, amount)`.
        self.add_experience(player, skill, amount)
    }
    /// ContentAPI `addItemOrDrop`: with an amount of 1 (the only one a
    /// ported quest class passes) `player.inventory.add(item)`, else the
    /// ground drop, which the quest host refuses by name (as
    /// `inventory_add`). Larger amounts read the item definition's
    /// stackability, which this host does not hold: refused by name.
    fn api_add_item_or_drop(&mut self, player: Player, id: i32, amount: i32) -> Result<()> {
        // ContentAPI addItemOrDrop: one add of the stack when the amount is 1
        // or the item stacks, otherwise one add per item.
        if amount == 1 || self.item_stackable(player, id)? {
            return self.inventory_add(player, id, amount).map(|_| ());
        }
        for _ in 0..amount {
            self.inventory_add(player, id, 1)?;
        }
        Ok(())
    }
    fn close_chatbox(&mut self, player: Player) -> Result<()> {
        self.flush()?;
        let p = self.p(player)?;
        let manager = self.manager(&p);
        let closed = interfaces::close_chatbox(&mut *self.inner, &manager).map_err(binding);
        self.inner.drain(&p);
        closed
    }
    fn queue_script(
        &mut self,
        player: Player,
        delay: i32,
        strength: crate::scripts::Strength,
        persist: bool,
        script: quests::Queued,
    ) -> Result<()> {
        // The quest host holds the world's Inner only, and the player's
        // ScriptProcessor is queued through the walk host: the request waits
        // in `quest_scripts` until the tick starts (`Live::queue_quest_scripts`),
        // with the tick it was made at, so the script's next execution is the
        // original's (`getWorldTicks() + delay`).
        let p = self.p(player)?;
        let at = self.inner.ticks;
        self.inner
            .quest_scripts
            .push((p, at, delay, strength, persist, script));
        Ok(())
    }
    fn bank_contains(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // player.getBank(): the active bank.
        let p = self.p(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .bank()
            .container()
            .contains(id, amount))
    }
    fn api_in_bank(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI.inBank: getAmountInBank of each bank, the first slot
        // holding the id (a bank always stacks).
        let p = self.p(player)?;
        let player = &self.inner.canonical(&p).player;
        let first = |bank: crate::inventory::bank::Bank| {
            let items = bank.container().items();
            let items = items.read();
            items
                .iter()
                .flatten()
                .map(|item| item.read())
                .find(|item| item.id() == id)
                .map_or(0, |item| item.amount())
        };
        let held = first(player.bank_primary()).wrapping_add(first(player.bank_secondary()));
        Ok(held >= amount)
    }
    fn equipment_contains(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        let p = self.p(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .equipment()
            .contains(id, amount))
    }
    fn api_in_equipment(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI.inEquipment: amountInEquipment(player, id) >= amount, the
        // item read in its own slot. An item is only ever worn in its own slot,
        // so the container's count of the id is the same.
        let p = self.p(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .equipment()
            .contains(id, amount))
    }
    fn dragon_slayer_attribute(&mut self, player: Player, name: &str) -> Result<bool> {
        let p = self.p(player)?;
        self.inner
            .with_profile(&p, |profile| {
                profile
                    .saved
                    .quest
                    .dragon_slayer_attribute(crate::player::saved_data::QuestName::Literal(name))
            })
            .map_err(binding)
    }
    /// LostCity's `DramenTreeHook` (super::events::LiveHook::DramenTree).
    /// DragonSlayer's hooks only post a Discord alert
    /// (`Discord.sendToOpenRSC`, which returns at once while
    /// `DISCORD_OPENRSC_HOOK` is empty, the default) and unhook themselves.
    /// The live world has no Discord integration, so a hook would never do
    /// anything: adding and removing one is a named skip, logged.
    fn hook(&mut self, player: Player, hook: quests::Hook) -> Result<()> {
        match hook {
            quests::Hook::DramenTree => {
                let p = self.p(player)?;
                self.inner.hook_entity(
                    p.node(),
                    crate::world::entity_events::EventClass::Interaction,
                    super::events::LiveHook::DramenTree,
                )
            }
            quests::Hook::SpellCast | quests::Hook::PickedUp => {
                self.inner.log_line(format!(
                    "Skipped: player.hook({}, {}) (a Discord alert; no Discord integration)",
                    hook.event(),
                    hook.class()
                ));
            }
        }
        Ok(())
    }
    fn unhook(&mut self, player: Player, hook: quests::Hook) -> Result<()> {
        match hook {
            quests::Hook::DramenTree => {
                let p = self.p(player)?;
                self.inner
                    .unhook_entity(p.node(), &super::events::LiveHook::DramenTree)
            }
            quests::Hook::SpellCast | quests::Hook::PickedUp => {
                self.inner.log_line(format!(
                    "Skipped: player.unhook({}) (a Discord alert; no Discord integration)",
                    hook.class()
                ));
            }
        }
        Ok(())
    }
    fn random_function_next_int(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.RANDOM, the world's shared generator.
        self.inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Binding(format!("Random.nextInt({bound})")))
    }
    fn has_familiar(&mut self, player: Player) -> Result<bool> {
        let p = self.p(player)?;
        Ok(self
            .inner
            .familiars
            .managers
            .get(&p.node())
            .is_some_and(|m| m.has_familiar()))
    }
    /// The quest host holds the world's Inner only; the familiar manager
    /// spawns through the whole world, so the summon waits in
    /// `Inner::quest_summons` for `Live::summon_quest_pets`, which runs it
    /// as soon as the quest call returns (the dialogue's host) or, at the
    /// latest, as the next tick starts.
    fn summon_pet(&mut self, player: Player, id: i32, pet: bool, delete_item: bool) -> Result<()> {
        let p = self.p(player)?;
        self.inner.quest_summons.push((p, id, pet, delete_item));
        Ok(())
    }
    /// ContentAPI `addItemOrBank`: the inventory's `add(item)`; a full
    /// inventory (the bank or the ground) is refused by name: the quest
    /// host holds neither the bank's item definitions nor the ground item
    /// manager.
    /// `player.getLocation()`: the player's node location.
    fn location(&mut self, player: Player) -> Result<[i32; 3]> {
        let p = self.p(player)?;
        let at = self
            .inner
            .state
            .node_location(p.node())
            .map_err(binding)?
            .ok_or_else(|| Error::Binding("the player has no location".into()))?;
        Ok(at.coordinates())
    }
    fn api_get_varbit(&mut self, player: Player, id: i32) -> Result<i32> {
        let p = self.p(player)?;
        self.inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::get_varbit(ctx, Some(owner), id)
            })
            .map_err(binding)
    }
    /// ContentAPI `getAttribute(player, key, default)` is the player's.
    fn api_attribute_bool(&mut self, player: Player, key: &str, default: bool) -> Result<bool> {
        self.attribute_bool(player, key, default)
    }
    fn api_add_item_or_bank(&mut self, player: Player, id: i32, amount: i32) -> Result<()> {
        if self.inventory_add_item(player, id, amount)? {
            return Ok(());
        }
        let why = format!(
            "not ported in the live world: addItemOrBank({id} x{amount}) from a quest class \
             with a full inventory (the bank or the ground)"
        );
        self.inner.log_line(format!("Refused: {why}"));
        Err(Error::Binding(why))
    }
    fn model_on_interface(
        &mut self,
        player: Player,
        model: i32,
        interface: i32,
        child: i32,
        _zoom: i32,
    ) -> Result<()> {
        // packetDispatch.sendModelOnInterface: DisplayModel's MODEL packet
        // (the zoom is not written).
        let p = self.p(player)?;
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame = updates::interface_model(interface.wrapping_shl(16) | child, model, counter);
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn angle_on_interface(
        &mut self,
        player: Player,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> Result<()> {
        let p = self.p(player)?;
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame = updates::interface_angle(
            interface.wrapping_shl(16) | child,
            pitch,
            yaw,
            zoom,
            counter,
        );
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn scenery_at(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<i32>> {
        let Some(walk) = self.walk.as_deref_mut() else {
            let why = format!(
                "not ported in the live world: RegionManager.getObject({x}, {y}, {z}) from a \
                 quest call that holds no scene"
            );
            self.inner.log_line(format!("Refused: {why}"));
            return Err(Error::Binding(why));
        };
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map_err(binding)?;
        Ok(object.map(|o| o.read().id))
    }
    /// SceneryBuilder.replace needs the world's restore pulse: the request
    /// waits in `Inner::quest_scenery` for `Live::replace_quest_scenery`,
    /// run as soon as the quest call returns (the dialogue's host) or as the
    /// next tick starts.
    fn scenery_replace(&mut self, location: [i32; 3], _: i32, id: i32, ticks: i32) -> Result<()> {
        self.inner.quest_scenery.push((location, id, ticks));
        Ok(())
    }
    fn current_time_millis(&mut self) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(binding)?;
        Ok(now.as_millis() as i64)
    }
    fn total_xp(&mut self, player: Player) -> Result<i32> {
        let p = self.p(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.total_xp())
            .map_err(binding)
    }
    fn api_attribute_long(&mut self, player: Player, key: &str, default: i64) -> Result<i64> {
        use crate::player::attributes::AttributeValue;
        let p = self.p(player)?;
        match self.inner.canonical(&p).player.attributes().get(key) {
            None => Ok(default),
            Some(AttributeValue::Long(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
}

impl Inner {
    /// `CloseEvent.close` of `Quest.finish`'s reward component; `None` for
    /// another kind. The player is the closing player.
    pub fn quest_reward_close_event(
        &mut self,
        event: &interfaces::CloseEvent,
        component: &interfaces::Handle,
    ) -> Option<interfaces::Result<bool>> {
        let close = event.value::<QuestRewardClose>()?;
        let id = component.read().id;
        Some((|| {
            let p = self.current.clone().ok_or(interfaces::Error::Null)?;
            QuestHost::run(self, &p, None, |h, me| {
                quests::close_reward(h, &close.0, me, id)
            })
            .map_err(|e| interfaces::Error::Binding(format!("{e:?}")))
        })())
    }

    /// The test probe of `boot::Options::quest_probe` (never set by
    /// `rs09-server`): `::questprobe start|finish <QUESTS_CONSTANT>` runs
    /// ContentAPI `startQuest`/`finishQuest` for the sender, the calls the
    /// quests' content makes, so a test reaches them before any quest
    /// dialogue is ported. The outcome is told to the player.
    pub fn quest_probe_command(&mut self, p: &P, line: &str) -> Option<Result<()>> {
        if !self.quest_probe {
            return None;
        }
        let mut words = line.strip_prefix("questprobe ")?.split(' ');
        let (what, constant) = (words.next()?, words.next()?.to_uppercase());
        let Some(quest) = quests::quest_ordinal(&constant) else {
            return Some(Err(Error::Binding(format!("no Quests.{constant}"))));
        };
        let outcome = QuestHost::run(self, p, None, |h, me| match what {
            "start" => quests::api::start_quest(h, me, quest).map(|s| s.to_string()),
            "finish" => quests::api::finish_quest(h, me, quest).map(|_| "done".to_string()),
            other => Err(Error::Binding(format!("questprobe {other}"))),
        });
        let text = format!("[questprobe] {what} {constant}: {outcome:?}");
        Some(self.message(p, &text).map_err(binding))
    }
}

/// A `Quests` constant by its name or its display name (the libraries name
/// quests either way).
pub fn ordinal(name: &str) -> Result<i32> {
    quests::quest_ordinal(name)
        .or_else(|| {
            quests::table::QUESTS
                .iter()
                .position(|(_, display)| *display == name)
                .map(|i| i as i32)
        })
        .ok_or_else(|| Error::Binding(format!("no Quests constant {name}")))
}

impl Inner {
    /// A call into the quest framework for `p` (player 0).
    pub fn quest_call<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut QuestHost<'_>, Player) -> Result<T>,
    ) -> Result<T> {
        QuestHost::run(self, p, None, f)
    }
}

/// The lambda of `DruidicRitual.questCloseEvent`'s `queueScript`.
pub const DRUIDIC_RITUAL_LAMBDA: &str =
    "content.region.asgarnia.taverley.quest.DruidicRitual$questCloseEvent$1";

impl super::host::Live {
    /// Runs the familiar summons a quest class asked the quest host for
    /// (`Inner::quest_summons`): `familiarManager.summon(item, pet,
    /// deleteItem)` for each player still in the world.
    pub fn replace_quest_scenery(&mut self) {
        let pending = std::mem::take(&mut self.inner.quest_scenery);
        for ([x, y, z], id, ticks) in pending {
            let walk = &mut self.walk;
            let object = walk.scene.context(&mut walk.maps).object(
                crate::world::doors::Location::new(x, y, z),
                -1,
                -1,
            );
            let done = match object {
                Ok(Some(object)) => crate::world::content::listener::ListenerHost::replace_scenery(
                    self, &object, id, ticks, None,
                )
                .map_err(|e| format!("{e:?}")),
                Ok(None) => Err("no scenery".into()),
                Err(e) => Err(format!("{e:?}")),
            };
            if let Err(error) = done {
                self.inner.log_line(format!(
                    "SceneryBuilder.replace at ({x}, {y}, {z}) to {id} failed: {error}"
                ));
            }
        }
    }
    /// Runs the familiar summons a quest class asked the quest host for
    /// (`Inner::quest_summons`): `familiarManager.summon(item, pet,
    /// deleteItem)` for each player still in the world.
    pub fn summon_quest_pets(&mut self) {
        let pending = std::mem::take(&mut self.inner.quest_summons);
        for (p, id, pet, delete_item) in pending {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let item = crate::world::familiars::Item::one(id);
            if let Err(error) = self.summon_dropped(&p, item, pet, delete_item) {
                self.inner
                    .log_line(format!("familiarManager.summon({id}) failed: {error:?}"));
            }
        }
    }
    /// Queues the scripts the quest host was asked to queue
    /// (`Inner::quest_scripts`) on their players' ScriptProcessors as of the
    /// tick each was asked for (`ScriptCall::QueueFrom`), so it runs at the
    /// original's `max(getWorldTicks() + 1, getWorldTicks() + delay)`, not a
    /// tick later. Called as the tick starts.
    pub fn queue_quest_scripts(&mut self) {
        let pending = std::mem::take(&mut self.inner.quest_scripts);
        for (p, at, delay, strength, persist, script) in pending {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let lambda = match script {
                quests::Queued::DruidicRitualLesson => DRUIDIC_RITUAL_LAMBDA,
            };
            let function = crate::world::interaction_listeners::Function::new(
                crate::world::interaction_listeners::FunctionKind::Void,
                lambda,
                super::scripts::Queued::Quest(script),
            );
            let call =
                super::scripts::ScriptCall::QueueFrom(at, function, delay, strength, persist);
            if let Err(e) = self.script_call(&p, call) {
                self.inner
                    .log_line(format!("queueScript of a quest class: {e:?}"));
            }
        }
    }

    /// A quest class's queued script ([`quests::Queued`]).
    pub fn quest_queued(&mut self, p: &P, script: quests::Queued) -> crate::scripts::Result<bool> {
        match script {
            quests::Queued::DruidicRitualLesson => {
                let mut host = Lesson { live: self, p };
                druidic_ritual::close_script(&mut host)
            }
        }
    }
}

/// `DruidicRitual.questCloseEvent`'s script over the live world: the
/// player's location, `NPC.create` (a new NPC, not added to the world, as
/// the original's), ContentAPI `openDialogue` (the interpreter closed, then
/// Kaqemeex's dialogue opened with the NPC and `true`) and `stopExecuting`.
struct Lesson<'a> {
    live: &'a mut super::host::Live,
    p: &'a P,
}

fn script_error(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("DruidicRitual.questCloseEvent: {e:?}"))
}

impl druidic_ritual::ScriptHost for Lesson<'_> {
    type Npc = crate::world::dialogue::NodeHandle;
    type Error = crate::scripts::Error;
    fn location(&mut self) -> crate::scripts::Result<[i32; 3]> {
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(script_error)?
            .ok_or(crate::scripts::Error::Null)?;
        Ok(at.coordinates())
    }
    fn npc_create(&mut self, id: i32, [x, y, z]: [i32; 3]) -> crate::scripts::Result<Self::Npc> {
        self.live
            .npc_construct(id, Some(crate::world::doors::Location::new(x, y, z)), None)
            .map_err(script_error)
    }
    fn open_dialogue(
        &mut self,
        dialogue: i32,
        npc: Self::Npc,
        flag: bool,
    ) -> crate::scripts::Result<()> {
        use crate::world::dialogue::Arg;
        crate::world::dialogue_dsl::api::open_dialogue(
            self.live,
            &self.p.0,
            &crate::world::dialogue_dsl::Dialogue::Key(dialogue),
            &[Arg::Npc(P(npc)), Arg::Bool(flag)],
        )
        .map_err(script_error)
    }
    fn stop_executing(&mut self) -> crate::scripts::Result<bool> {
        let p = self.p.clone();
        self.live.script_call(&p, super::scripts::ScriptCall::Stop)
    }
}
