//! `GardenerDialoguePlugin` (content/global/dialogue/GardenerDialoguePlugin.kt).
//! Talk-to on every farmer of `Farmers` (the allotment, tree, fruit tree,
//! hops, bush, spirit tree and calquat gardeners): the crop protection
//! (FarmerPayOptionDialogue for the patch, asking which of two allotments),
//! chopping a grown tree down for 200 coins, the farming advice (one of 18
//! lines, Kotlin's `Array.random()`) and six tools or supplies for sale.
//!
//! Checked against fixtures/gardener-dialogue-plugin
//! (oracle/gardener-dialogue-plugin); docs/gardener-dialogue-plugin.md has
//! the scope and the services. `Farmers`, `FarmingPatch` and `PatchType`
//! are world::farming's data; the patch state and the payment dialogue are
//! [`Host`] calls.
use crate::world::{
    content::{self, ApiContainer, ItemArg},
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, NodeHandle, Plugin, PluginBody,
        Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{self, Dialogue, api},
    farming::{
        FarmingPatch,
        data::PatchType,
        farmers::{FARMERS, farmer_patches},
    },
};

/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// `Farmers.ELSTAN.id`, `LYRA`, `DANTAERA`, `KRAGEN`: the two-allotment
/// gardeners.
pub const ELSTAN: i32 = 2323;
pub const LYRA: i32 = 2326;
pub const DANTAERA: i32 = 2324;
pub const KRAGEN: i32 = 2325;

/// The calls GardenerDialoguePlugin.kt makes outside the dialogue library
/// and the shared services: a player's farming patch and the payment
/// dialogue.
pub trait Host: content::Services {
    /// `fPatch.getPatchFor(player)` (addPatch true): the player's patch of
    /// `patch`, added to their patch map when absent. The members below read
    /// that patch.
    fn farming_patch_for(&mut self, player: &NodeHandle, patch: FarmingPatch) -> Result<()>;
    /// `patch.plantable != null`.
    fn patch_plantable(&mut self, player: &NodeHandle, patch: FarmingPatch) -> Result<bool>;
    /// `patch.isGrown()`.
    fn patch_is_grown(&mut self, player: &NodeHandle, patch: FarmingPatch) -> Result<bool>;
    /// `patch.clear()`.
    fn patch_clear(&mut self, player: &NodeHandle, patch: FarmingPatch) -> Result<()>;
    /// `FarmerPayOptionDialogue(patch)` (quickPay false), the file opened.
    fn farmer_pay_option_dialogue(
        &mut self,
        player: &NodeHandle,
        patch: FarmingPatch,
    ) -> Result<File<Self>>
    where
        Self: Sized;
    /// Kotlin's `Array.random()` over an array of `size`: the index drawn
    /// (Random.Default, not RandomFunction.RANDOM).
    fn kotlin_random(&mut self, size: i32) -> Result<i32>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.dialogue.GardenerDialoguePlugin",
    topic: "gardener-dialogue-plugin",
    live: true,
};

/// `GardenerDialoguePlugin`, the registered prototype (ClassScanner: `GardenerDialoguePlugin()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GardenerDialoguePlugin)
}

fn topic<H: d::Host>(expr: F, message: &str, stage: i32, skip_player: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: None,
    })
}

fn if_topic<H: d::Host>(expr: F, message: &str, stage: i32, show: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: Some(show),
    })
}

fn lines(lines: &[&str]) -> d::Lines {
    content::java_plugin::lines(lines)
}

/// `patch.patch.type == PatchType.TREE_PATCH && patch.plantable != null &&
/// patch.isGrown()`, evaluated in order.
fn tree_grown<H: content::Host>(host: &mut H, p: &NodeHandle, fp: FarmingPatch) -> Result<bool> {
    Ok(fp.patch_type() == PatchType::TreePatch
        && host.patch_plantable(p, fp)?
        && host.patch_is_grown(p, fp)?)
}

/// `openPayGardenerDialogue(player, fPatch)`: `end()`, then
/// `openDialogue(player, FarmerPayOptionDialogue(fPatch.getPatchFor(player)), npc)`.
fn open_pay<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    npc: &H::Npc,
    fp: FarmingPatch,
) -> Result<()> {
    this.end(host)?;
    host.farming_patch_for(p, fp)?;
    let file = host.farmer_pay_option_dialogue(p, fp)?;
    api::open_dialogue(host, p, &Dialogue::File(file), &[d::Arg::Npc(npc.clone())])
}

/// One item for sale: the offer, the price, the item and whether the
/// player's "Yes" is HAPPY (the plant cure's).
struct Sale {
    offer: &'static [&'static str],
    price: i32,
    item: i32,
    happy: bool,
}

const SALES: [(i32, Sale); 6] = [
    (
        100,
        Sale {
            offer: &[
                "Plant cure, eh? I might have some put aside for myself.",
                "Tell you what. I'll sell you some plant cure for 25 gp if",
                "you like.",
            ],
            price: 25,
            item: 6036,
            happy: true,
        },
    ),
    (
        200,
        Sale {
            offer: &[
                "A bucket of compost, eh? I might have one spare...",
                "tell you what, I'll sell it to you for 35 gp if you like.",
            ],
            price: 35,
            item: 6032,
            happy: false,
        },
    ),
    (
        300,
        Sale {
            offer: &[
                "A rake, eh? I might have one spare...",
                "tell you what, I'll sell it to you for 15 gp if you like.",
            ],
            price: 15,
            item: 5341,
            happy: false,
        },
    ),
    (
        400,
        Sale {
            offer: &[
                "A watering can, eh? I might have one spare...",
                "tell you what, I'll sell it to you for 25 gp if you like.",
            ],
            price: 25,
            item: 5340,
            happy: false,
        },
    ),
    (
        500,
        Sale {
            offer: &[
                "A gardening trowel, eh? I might have one spare...",
                "tell you what, I'll sell it to you for 15 gp if you like.",
            ],
            price: 15,
            item: 5325,
            happy: false,
        },
    ),
    (
        600,
        Sale {
            offer: &[
                "A seed dibber, eh? I might have one spare...",
                "tell you what, I'll sell it to you for 15 gp if you like.",
            ],
            price: 15,
            item: 5343,
            happy: false,
        },
    ),
];

const YES: &str = "Yes, that sounds like a fair price.";
const NO: &str = "No thanks, I can get that much cheaper elsewhere.";

/// `removeItem(player, Item(Items.COINS_995, amount))`.
fn pay<H: content::Host>(host: &mut H, p: &NodeHandle, amount: i32) -> Result<bool> {
    let coins = dialogue_dsl::Host::new_item_amount(host, COINS, amount)?;
    host.api_remove_item(p, ItemArg::Item(&coins), ApiContainer::Inventory)
}

/// The sale's three stages (offer, options, answer) at `base`, `base + 1`
/// and `base + 2`.
fn sale<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    stage: i32,
    button: i32,
) -> Result<bool> {
    let Some((base, s)) = SALES
        .iter()
        .find(|(base, _)| (*base..*base + 3).contains(&stage))
    else {
        return Ok(false);
    };
    match stage - base {
        0 => {
            this.npc_lines(host, &lines(s.offer))?;
            this.increment();
        }
        1 => {
            this.options(host, &lines(&[YES, NO]))?;
            this.increment();
        }
        _ => match button {
            1 => {
                if s.happy {
                    this.player_expr(host, Some(F::Happy), &lines(&[YES]))?;
                } else {
                    this.player_lines(host, &lines(&[YES]))?;
                }
                this.set_stage(END_DIALOGUE);
                if pay(host, p, s.price)? {
                    host.api_add_item_or_drop(p, s.item, 1)?;
                } else {
                    let message = format!("You need {} gp to pay for that.", s.price);
                    host.api_send_message(p, &message)?;
                }
            }
            2 => {
                this.player_lines(host, &lines(&[NO]))?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        },
    }
    Ok(true)
}

/// The 18 advice lines, built whole on every visit (`player!!.isMale` read
/// for lines 8 and 15, in that order).
fn advice<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<Vec<String>> {
    let mut crafts = || -> Result<&'static str> {
        Ok(if d::Host::is_male(host, p)? {
            "craftsman"
        } else {
            "craftswoman"
        })
    };
    let pots = crafts()?;
    let looms = crafts()?;
    Ok(vec![
        "There are four main Farming areas - Elstan looks after an area south of Falador, Dantaera has one to the north of Catherby, Kragen has one near Ardougne, and Lyra looks after a place in north Morytania.".into(),
        "If you want to grow fruit trees you could try a few places: Catherby and Brimhaven have a couple of fruit tree patches, and I hear that the gnomes are big on that sort of thing.".into(),
        "Bittercap mushrooms can only be grown in a special patch in Morytania, near the Mort Myre swamp. There the ground is especially dank and suited to growing poisonous fungi.".into(),
        "There is a special patch for growing Belladonna - I believe it's somewhere near Draynor Manor, where the ground is a tad 'unblessed'.".into(),
        "Don't just throw away your weeds after you've raked a patch - put them in a compost bin and make some compost.".into(),
        "Applying compost to a patch will not only reduce the chance that your crops will get diseased, but you will also grow more crops to harvest.".into(),
        "Supercompost is far better than normal compost, but more expensive to make. You need to rot the right type of item; show me an item, and I'll tell you if it's super-compostable or not.".into(),
        "Tree seeds must be grown in a plantpot of soil into a sapling, and then transferred to a tree patch to continue growing to adulthood.".into(),
        format!("You don't have to buy all your plantpots you know, you can make them yourself on a pottery wheel. If you're a good enough {pots}, that is."),
        "You can fill plantpots with soil from Farming patches, if you have a gardening trowel.".into(),
        "Vegetables, hops and flowers are far more likely to grow healthily if you water them periodically.".into(),
        "The only way to cure a bush or tree of disease is to prune away the diseased leaves with a pair of secateurs. For all other crops I would just apply some plant-cure.".into(),
        "If you need to be rid of your fruit trees for any reason, all you have to do is chop them down and then dig up the stump.".into(),
        "You can put up to ten potatoes, cabbages or onions in vegetable sacks, although you can't have a mix in the same sack.".into(),
        "You can put up to five tomatoes, strawberries, apples, bananas or oranges into a fruit basket, although you can't have a mix in the same basket.".into(),
        format!("If you want to make your own sacks and baskets you'll need to use the loom that's near the Farming shop in Falador. If you're a good enough {looms}, that is."),
        "You can buy all the farming tools from farming shops, which can be found close to the allotments.".into(),
        "Hops are good for brewing ales. I believe there's a brewery up in Keldagrim somewhere, and I've heard rumours that a place called Phasmatys used to be good for that type of thing. 'Fore they all died, of course.".into(),
    ])
}

/// `GardenerDialoguePlugin`.
pub struct GardenerDialoguePlugin;
impl<H: content::Host> PluginBody<H> for GardenerDialoguePlugin {
    fn class_name(&self) -> &str {
        "GardenerDialoguePlugin"
    }
    /// `Farmers.values().map(Farmers::id)`.
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(FARMERS.iter().map(|f| f.1).collect())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // The class does not override newInstance: DialoguePlugin's reflective
        // one prints a failed construction (InvocationTargetException) and
        // answers null.
        match Plugin::new(host, player, GardenerDialoguePlugin) {
            Ok(plugin) => Ok(Some(plugin)),
            Err(_) => {
                let wrapped = d::Error::Binding(content::INVOCATION_TARGET.into());
                d::Host::stack_trace(host, &wrapped)?;
                Ok(None)
            }
        }
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // `Farmers.forId(npc.id)!!.patches`, on every call.
        let npc = this.npc().ok_or(d::Error::Null)?;
        let patches = farmer_patches(host.npc_id(&npc)?).ok_or(d::Error::Null)?;
        let p = this.player().ok_or(d::Error::Null)?;
        let stage = this.stage();
        match stage {
            START_DIALOGUE => {
                let fp = patches[0];
                host.farming_patch_for(&p, fp)?;
                let chop = tree_grown(host, &p, fp)?;
                let look = !tree_grown(host, &p, fp)?;
                let topics = [
                    if_topic(F::Asking, "Would you chop my tree down for me?", 1000, chop),
                    if_topic(F::Asking, "Would you look after my crops for me?", 10, look),
                    topic(
                        F::Asking,
                        "Can you give me any farming advice?",
                        2000,
                        false,
                    ),
                    topic(F::Asking, "Can you sell me something?", 30, false),
                    topic(F::Neutral, "That's all, thanks.", END_DIALOGUE, false),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => {
                if patches.len() > 1 {
                    let ask = lines(&["I might. Which one were you thinking of?"]);
                    this.npc_lines(host, &ask)?;
                    this.set_stage(20);
                } else {
                    open_pay(host, this, &p, &npc, patches[0])?;
                }
            }
            20 => {
                let names = match host.npc_id(&npc)? {
                    ELSTAN | LYRA => Some((
                        "The north-western allotment.",
                        "The south-eastern allotment.",
                    )),
                    DANTAERA | KRAGEN => {
                        Some(("The northern allotment.", "The southern allotment."))
                    }
                    _ => None,
                };
                if let Some((first, second)) = names {
                    let topics = [
                        topic(F::Neutral, first, 21, false),
                        topic(F::Neutral, second, 22, false),
                    ];
                    this.show_topics(host, &topics)?;
                }
            }
            21 => open_pay(host, this, &p, &npc, patches[0])?,
            22 => {
                let fp = *patches.get(1).ok_or(d::Error::Index)?;
                open_pay(host, this, &p, &npc, fp)?;
            }
            30 => {
                let ask = lines(&[
                    "That depends on whether I have it to sell. What is it",
                    "that you're looking for?",
                ]);
                this.npc_expr(host, Some(F::Neutral), &ask)?;
                this.increment();
            }
            31 => {
                let topics = [
                    topic(F::Neutral, "Some plant cure.", 100, false),
                    topic(F::Neutral, "A bucket of compost.", 200, false),
                    topic(F::Neutral, "A rake.", 300, false),
                    topic(F::Asking, "(See more items)", 32, true),
                ];
                this.show_topics(host, &topics)?;
            }
            32 => {
                let topics = [
                    topic(F::Neutral, "A watering can.", 400, false),
                    topic(F::Neutral, "A gardening trowel.", 500, false),
                    topic(F::Neutral, "A seed dibber.", 600, false),
                    topic(F::Asking, "(See previous items)", 31, true),
                    topic(F::Neutral, "Forget it.", 40, true),
                ];
                this.show_topics(host, &topics)?;
            }
            40 => {
                let forget = lines(&["Forget it, you don't have anything I need."]);
                this.player_lines(host, &forget)?;
                this.set_stage(END_DIALOGUE);
            }
            1000 => {
                let why = lines(&["Why? You look like you could chop it down yourself!"]);
                this.npc_expr(host, Some(F::Thinking), &why)?;
                this.increment();
            }
            1001 => {
                let topics = [
                    topic(
                        F::Neutral,
                        "Yes, you're right - I'll do it myself.",
                        END_DIALOGUE,
                        false,
                    ),
                    topic(
                        F::Neutral,
                        "I can't be bothered - I'd rather pay you to do it.",
                        1020,
                        false,
                    ),
                ];
                this.show_topics(host, &topics)?;
            }
            1020 => {
                let price = lines(&[
                    "Well, it's a lot of hard work - if you pay me 200 GP",
                    "I'll chop it down for you.",
                ]);
                this.npc_expr(host, Some(F::Neutral), &price)?;
                this.increment();
            }
            1021 => {
                if host.api_in_inventory(&p, COINS, 200)? {
                    let topics = [
                        topic(
                            F::Neutral,
                            "Here's 200GP - chop my tree down please.",
                            1022,
                            false,
                        ),
                        topic(
                            F::Neutral,
                            "I don't want to pay that much, sorry.",
                            END_DIALOGUE,
                            false,
                        ),
                    ];
                    this.show_topics(host, &topics)?;
                } else {
                    let poor = lines(&["I don't have that much money on me."]);
                    this.player_lines(host, &poor)?;
                    this.set_stage(END_DIALOGUE);
                }
            }
            1022 => {
                this.end(host)?;
                if pay(host, &p, 200)? {
                    let fp = patches[0];
                    host.farming_patch_for(&p, fp)?;
                    host.patch_clear(&p, fp)?;
                }
            }
            2000 => {
                let advice = advice(host, &p)?;
                let index = host.kotlin_random(advice.len() as i32)?;
                let line = usize::try_from(index)
                    .ok()
                    .and_then(|i| advice.get(i))
                    .ok_or(d::Error::Index)?;
                this.npcl(host, Some(F::Neutral), Some(&text(line)))?;
                this.set_stage(START_DIALOGUE);
            }
            _ => {
                sale(host, this, &p, stage, button)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
