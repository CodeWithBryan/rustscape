//! `GertrudeDialogue` (content/region/misthalin/varrock/dialogue/GertrudeDialogue.java).
//! Gertrude (780), west of Varrock: she starts Gertrude's Cat (stage 0 to
//! 10), asks after Shilop and her cat while it runs, finishes it when Fluffs
//! is home (60: a kitten and some food, `finish`), and afterwards sells
//! another kitten for 100 coins to a player raising none.
//!
//! Checked against fixtures/gertrude-dialogue (oracle/gertrude-dialogue),
//! which compiles the class under the quest kit's overlay;
//! docs/gertrudes-cat.md has the scope. Quest calls are Rune Mysteries'
//! shared service (`rune_mysteries::Host::rune_quest`); the familiar manager
//! and `npc.face(player)` are this module's [`Host`].
use super::gc::{
    self, dispatch_message, item, message, new_item, npc, player_of, quest, say, select,
};
use crate::world::{
    content::{self, Container, lumbridge::rune_mysteries::QuestCall},
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// What `player.getFamiliarManager().getFamiliar()` holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follower {
    None,
    /// A familiar that is not a `Pet`.
    Familiar,
    Pet,
}

/// The calls Gertrude makes that no shared service answers.
pub trait Host: content::Services {
    /// `player.getFamiliarManager().hasFamiliar()`.
    fn has_familiar(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getFamiliarManager().hasPet()`.
    fn has_pet(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getFamiliarManager().getFamiliar()`: what it holds.
    fn get_familiar(&mut self, player: &NodeHandle) -> Result<Follower>;
    /// `pet.getItemId()` of the player's pet.
    fn pet_item_id(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.getFamiliarManager().summon(item, pet, deleteItem)`.
    fn summon(
        &mut self,
        player: &NodeHandle,
        item: i32,
        pet: bool,
        delete_item: bool,
    ) -> Result<()>;
    /// `npc.face(entity)`.
    fn npc_face(&mut self, npc: &Self::Npc, entity: &NodeHandle) -> Result<()>;
}

/// `getIds()`: Gertrude.
pub const GERTRUDE: i32 = 780;
/// `COINS`: 100 coins.
pub const COINS: i32 = 995;
/// The kittens stage 503 looks for (the six kittens and the hell kitten).
pub const KITTENS: [i32; 7] = [1555, 1556, 1557, 1558, 1559, 1560, 7583];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.GertrudeDialogue",
    topic: "gertrude-dialogue",
    live: true,
};

/// `GertrudeDialogue`, the registered prototype (ClassScanner: `GertrudeDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GertrudeDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);
const HA: Option<F> = Some(F::HalfAsking);

/// `getKitten()`: `new Item(RandomFunction.random(1555, 1561))`.
fn kitten<H: content::Host>(host: &mut H) -> Result<H::Item> {
    let id = content::random_between(host, 1555, 1561)?;
    new_item(host, id)
}

/// `GertrudeDialogue`.
pub struct GertrudeDialogue;
impl<H: content::Host> PluginBody<H> for GertrudeDialogue {
    fn class_name(&self) -> &str {
        "GertrudeDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GERTRUDE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GertrudeDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        // `getQuestStage(player, Quests.GERTRUDES_CAT)` (ContentAPI).
        match quest(host, &p, QuestCall::ApiStage)? {
            0 => say(host, this, HG, &["Hello, are you OK?"])?,
            10 => {
                say(host, this, HG, &["Hello, Gertrude."])?;
                this.set_stage(210);
            }
            20 => {
                say(host, this, HG, &["Hello, Gertrude."])?;
                this.set_stage(230);
            }
            30 => {
                say(host, this, HG, &["Hello again."])?;
                this.set_stage(236);
            }
            50 => {
                npc(
                    host,
                    this,
                    Some(F::HalfWorried),
                    &["Please bring me my cat back!"],
                )?;
                this.set_stage(235);
            }
            40 => {
                say(host, this, HG, &["Hello Gertrude."])?;
                this.set_stage(300);
            }
            60 => {
                let l = ["Hello Gertrude. Fluffs ran off with her kitten."];
                say(host, this, HG, &l)?;
                this.set_stage(320);
            }
            100 => {
                say(host, this, Some(F::Neutral), &["Hello again."])?;
                this.set_stage(500);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let next = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let l = ["Do I look OK? Those kids drive me crazy."];
                npc(host, this, HG, &l)?;
                next(1);
            }
            1 => {
                npc(
                    host,
                    this,
                    HG,
                    &["I'm sorry. It's just that I've lost her."],
                )?;
                next(2);
            }
            2 => {
                say(host, this, HG, &["Lost who?"])?;
                next(3);
            }
            3 => {
                let l = ["Fluffs, poor Fluffs. She never hurt anyone."];
                npc(host, this, HG, &l)?;
                next(4);
            }
            4 => {
                say(host, this, HG, &["Who's Fluffs?"])?;
                next(5);
            }
            5 => {
                let l = [
                    "My beloved feline friends Fluffs. She's been purring by",
                    "my side for almost a decade. Please, could you go",
                    "search for her while I look over the kids?",
                ];
                npc(host, this, HG, &l)?;
                next(6);
            }
            6 => {
                let l = [
                    "Well, I suppose I could.",
                    "Sorry, I'm too busy to play pet rescue.",
                ];
                select(host, this, &l)?;
                next(7);
            }
            7 => match button {
                1 => {
                    say(host, this, HG, &["Well, I suppose I could."])?;
                    next(100);
                }
                2 => {
                    say(host, this, HG, &["Sorry, I'm to busy too play pet rescue."])?;
                    next(200);
                }
                _ => {}
            },
            100 => {
                let l = [
                    "Really? Thank you so much! I really have no idea",
                    "where she could be!",
                ];
                npc(host, this, HG, &l)?;
                next(101);
            }
            101 => {
                let l = [
                    "I think my sons, Shilop and Wilough, saw the cat last.",
                    "They'll be out in the market place.",
                ];
                npc(host, this, HG, &l)?;
                next(102);
            }
            102 => {
                say(host, this, HG, &["Alright then, I'll see what I can do."])?;
                next(103);
            }
            103 => {
                quest(host, &p, QuestCall::Start)?;
                quest(host, &p, QuestCall::SyncTab)?;
                this.end(host)?;
            }
            200 | 215 | 235 | 304 | 1001 | 906 | 505 | 99 => this.end(host)?,
            210 => {
                npc(host, this, HG, &["Have you seen my poor Fluffs?"])?;
                next(211);
            }
            211 => {
                say(host, this, HG, &["I'm afraid not."])?;
                next(212);
            }
            212 => {
                npc(host, this, HA, &["What about Shilop?"])?;
                next(213);
            }
            213 => {
                say(host, this, HG, &["No sign of him either."])?;
                next(214);
            }
            214 => {
                let l = ["Hmmm...strange, he should be at the market."];
                npc(host, this, HG, &l)?;
                next(215);
            }
            230 => {
                let l = [
                    "Hello again, did you manage to find Shilop? I can't keep",
                    "an eye on him for the life of me.",
                ];
                npc(host, this, HG, &l)?;
                next(231);
            }
            231 => {
                say(host, this, HG, &["He does seem quite a handful."])?;
                next(232);
            }
            232 => {
                npc(host, this, HG, &["You have no idea! Did he help at all?"])?;
                next(233);
            }
            233 => {
                let l = ["I think so, I'm just going to look now."];
                say(host, this, Some(F::OldNormal), &l)?;
                next(234);
            }
            234 => {
                npc(host, this, Some(F::Happy), &["Thanks again adventurer!"])?;
                next(235);
            }
            236 => {
                npc(host, this, HA, &["Hello. How's it going? Any luck?"])?;
                next(237);
            }
            237 => {
                say(host, this, Some(F::Neutral), &["Yes, I've found Fluffs!"])?;
                next(238);
            }
            238 => {
                let l = ["Well well, you are clever!", "Did you bring her back?"];
                npc(host, this, HA, &l)?;
                next(239);
            }
            239 => {
                let l = ["Well, that's the thing, she refuses to leave."];
                say(host, this, Some(F::HalfWorried), &l)?;
                next(240);
            }
            240 => {
                let l = [
                    "Oh dear, oh dear! Maybe she's just hungry.",
                    "She loves doogle sardines but I'm all out.",
                ];
                npc(host, this, HG, &l)?;
                next(241);
            }
            241 => {
                say(host, this, HA, &["Doogle sardines?"])?;
                next(242);
            }
            242 => {
                let l = [
                    "Yes, raw sardines seasoned with doogle leaves.",
                    "Unfortunately I've used all my doogle leaves,",
                    "but you may find some in the woods out back.",
                ];
                npc(host, this, HA, &l)?;
                next(304);
            }
            300 => {
                npc(host, this, HG, &["Hi! Did you find fluffs?"])?;
                next(301);
            }
            301 => {
                say(host, this, HG, &["Yes! But she won't follow me."])?;
                next(302);
            }
            302 => {
                let l = [
                    "You should try tempting her with a",
                    "seasoned sardine! Those are her favourite snacks.",
                ];
                npc(host, this, HG, &l)?;
                next(303);
            }
            303 => {
                say(host, this, HG, &["Thanks for the advice!"])?;
                next(304);
            }
            320 => {
                let l = [
                    "You're back! Thank you! Thank you! Fluffs just came",
                    "back! I think she was just upset as she couldn't find her",
                    "kitten.",
                ];
                npc(host, this, HG, &l)?;
                next(321);
            }
            321 => {
                message(host, this, &["Gertrude gives you a hug."])?;
                let n = this.npc().ok_or(Error::Null)?;
                Host::npc_face(host, &n, &p)?;
                next(322);
            }
            322 => {
                let l = [
                    "If you hadn't found her kitten it would have died out",
                    "there!",
                ];
                npc(host, this, HG, &l)?;
                next(323);
            }
            323 => {
                say(host, this, HG, &["That's OK, I like to do my bit."])?;
                next(324);
            }
            324 => {
                let l = [
                    "I don't know how to thank you. I have no real material",
                    "possesions. I do have kittens! I can only really look",
                    "after one.",
                ];
                npc(host, this, HG, &l)?;
                next(325);
            }
            325 => {
                say(host, this, HG, &["Well, if it needs a home."])?;
                next(326);
            }
            326 => {
                let l = [
                    "I would sell it to my cousin in West Ardougne. I hear",
                    "there's a rat epidemic there. But it's too far.",
                ];
                npc(host, this, HG, &l)?;
                next(327);
            }
            327 => {
                if content::Services::container_free_slots(host, &p, Container::Inventory)? == 0 {
                    let l = ["I don't seem to have enough inventory space."];
                    say(host, this, HG, &l)?;
                    next(1000);
                } else {
                    let l = ["Here you go, look after her and thank you again!"];
                    npc(host, this, HG, &l)?;
                    next(328);
                }
            }
            328 => {
                let l = [
                    "Oh by the way, the kitten can live in your backpack,",
                    "but to make it grow you must take it out and feed and",
                    "stroke it often.",
                ];
                npc(host, this, HG, &l)?;
                next(329);
            }
            329 => {
                message(host, this, &["Gertrude gives you a kitten."])?;
                next(330);
            }
            330 => {
                dispatch_message(host, &p, "...and some food!")?;
                this.end(host)?;
                quest(host, &p, QuestCall::Finish)?;
                quest(host, &p, QuestCall::SyncTab)?;
            }
            1000 => {
                npc(host, this, HG, &["Good good, See you again."])?;
                next(1001);
            }
            500 => {
                npc(host, this, HA, &["Hello my dear. How's things?"])?;
                next(501);
            }
            501 => {
                let l = ["I'm fine, thanks.", "Do you have any more kittens?"];
                select(host, this, &l)?;
                next(502);
            }
            502 => match button {
                1 => {
                    say(host, this, HG, &["I'm fine, thanks."])?;
                    next(1000);
                }
                2 => {
                    say(host, this, HA, &["Do you have any more kittens?"])?;
                    next(503);
                }
                _ => {}
            },
            503 => {
                let mut has = false;
                if Host::has_familiar(host, &p)? && Host::has_pet(host, &p)? {
                    // `(Pet) getFamiliar()`: a null passes the cast and fails
                    // at getItemId; another familiar fails the cast.
                    match Host::get_familiar(host, &p)? {
                        Follower::Pet => {}
                        Follower::Familiar => return Err(Error::Cast),
                        Follower::None => return Err(Error::Null),
                    }
                    for id in KITTENS {
                        if Host::pet_item_id(host, &p)? == id {
                            has = true;
                            break;
                        }
                    }
                }
                // `containsAtLeastOneItem(kittens)` of the inventory, then
                // the bank: getAmount of each until one is held.
                'search: for c in [Container::Inventory, Container::Bank] {
                    for id in KITTENS {
                        if content::Services::container_amount(host, &p, c, id)? > 0 {
                            has = true;
                            break 'search;
                        }
                    }
                }
                if has {
                    let l = [
                        "Aren't you still raising that other kitten? Only once it's",
                        "fully grown and it no longer needs your attention will",
                        "I let you have another kitten.",
                    ];
                    npc(host, this, None, &l)?;
                    next(505);
                } else {
                    let l = [
                        "Indeed I have. They are 100 coins each, do you want",
                        "one?",
                    ];
                    npc(host, this, None, &l)?;
                    next(900);
                }
            }
            900 => {
                select(host, this, &["Yes please.", "No thanks."])?;
                next(901);
            }
            901 => match button {
                1 => {
                    if !content::Services::api_in_inventory(host, &p, COINS, 100)? {
                        dispatch_message(host, &p, "You need 100 coins to buy a kitten.")?;
                        this.end(host)?;
                    } else {
                        let extra = content::Services::api_in_inventory(host, &p, COINS, 101)?;
                        let space = content::Services::api_free_slots(host, &p)? > 0 || !extra;
                        if Host::has_familiar(host, &p)? && !space {
                            dispatch_message(host, &p, "You don't have enough inventory space.")?;
                            this.end(host)?;
                        } else {
                            say(host, this, None, &["Yes please."])?;
                            next(903);
                        }
                    }
                }
                2 => this.end(host)?,
                _ => {}
            },
            903 => {
                npc(host, this, None, &["OK then, here you go."])?;
                next(904);
            }
            904 => {
                say(host, this, None, &["Thanks."])?;
                next(905);
            }
            905 => {
                let coins = item(host, COINS, 100)?;
                if gc::remove(host, &p, &coins)? {
                    message(host, this, &["Gertrude gives you another kitten."])?;
                    next(906);
                    let kitten = kitten(host)?;
                    if Host::has_familiar(host, &p)? {
                        gc::add(host, &p, &kitten)?;
                    } else {
                        let id = host.item_id(&kitten)?;
                        Host::summon(host, &p, id, true, false)?;
                    }
                }
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
