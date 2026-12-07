//! The farmers' protection: `Farmers` (each farmer's NPC id and patches),
//! `FarmerPayOptionHandler` (the NPCs' "pay" options) and
//! `FarmerPayOptionDialogue` (a DialogueFile: the payment for a patch's
//! protection, and the 200 gp to have a grown tree removed), over [`Talk`].
//!
//! The dialogue holds the patch's `FarmingPatch` and looks the patch up
//! again in the player's `CropGrowth` map, where the original holds the
//! `Patch` object (the map never drops a patch).
use super::{Crops, Error, FarmingPatch, PatchType, Result, actions::Actions, leprechaun::Noting};

pub const HANDLER_CLASS: &str = "content.global.skill.farming.FarmerPayOptionHandler";
pub const DIALOGUE_CLASS: &str = "content.global.skill.farming.FarmerPayOptionDialogue";
/// `FarmerPayOptionDialogue`'s simple name.
pub const DIALOGUE_SIMPLE_NAME: &str = "FarmerPayOptionDialogue";
/// The handler's two `on(IntType.NPC, ...)` calls: their options and the
/// patch index each pays for.
pub const PAY_OPTIONS: [(&[&str], usize); 2] = [
    (&["pay", "pay (north)", "pay (north-west)"], 0),
    (&["pay (south)", "pay (south-east)"], 1),
];

/// `core.tools.END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;
const COINS: i32 = 995;
const COMPOST: i32 = 6032;

/// `Farmers`: each constant's NPC id and patches, in the enum's order.
pub const FARMERS: [(&str, i32, &[FarmingPatch]); 25] = [
    (
        "LYRA",
        2326,
        &[
            FarmingPatch::PORT_PHAS_ALLOTMENT_NW,
            FarmingPatch::PORT_PHAS_ALLOTMENT_SE,
        ],
    ),
    (
        "ELSTAN",
        2323,
        &[
            FarmingPatch::S_FALADOR_ALLOTMENT_NW,
            FarmingPatch::S_FALADOR_ALLOTMENT_SE,
        ],
    ),
    ("HESKEL", 2340, &[FarmingPatch::N_FALADOR_TREE]),
    ("ALAIN", 2339, &[FarmingPatch::TAVERLY_TREE]),
    (
        "DANTAERA",
        2324,
        &[
            FarmingPatch::CATHERBY_ALLOTMENT_N,
            FarmingPatch::CATHERBY_ALLOTMENT_S,
        ],
    ),
    ("ELLENA", 2331, &[FarmingPatch::CATHERBY_FRUIT_TREE]),
    ("GARTH", 2330, &[FarmingPatch::BRIMHAVEN_FRUIT_TREE]),
    (
        "GILETH",
        2344,
        &[FarmingPatch::TREE_GNOME_VILLAGE_FRUIT_TREE],
    ),
    ("AMAETHWR", 2860, &[FarmingPatch::LLETYA_FRUIT_TREE]),
    ("SELENA", 2332, &[FarmingPatch::YANILLE_HOPS]),
    (
        "KRAGEN",
        2325,
        &[
            FarmingPatch::ARDOUGNE_ALLOTMENT_N,
            FarmingPatch::ARDOUGNE_ALLOTMENT_S,
        ],
    ),
    (
        "BOLONGO",
        2343,
        &[FarmingPatch::GNOME_STRONGHOLD_FRUIT_TREE],
    ),
    (
        "PRISSY_SCILLA",
        1037,
        &[FarmingPatch::GNOME_STRONGHOLD_TREE],
    ),
    ("FAYETH", 2342, &[FarmingPatch::LUMBRIDGE_TREE]),
    ("TREZNOR", 2341, &[FarmingPatch::VARROCK_TREE]),
    ("VASQUEN", 2333, &[FarmingPatch::LUMBRIDGE_HOPS]),
    ("RHONEN", 2334, &[FarmingPatch::MCGRUBOR_HOPS]),
    ("FRANCIS", 2327, &[FarmingPatch::ENTRANA_HOPS]),
    ("DREVEN", 2335, &[FarmingPatch::CHAMPIONS_GUILD_BUSH]),
    ("TARIA", 2336, &[FarmingPatch::RIMMINGTON_BUSH]),
    ("TORRELL", 2338, &[FarmingPatch::ARDOUGNE_BUSH]),
    ("FRIZZY", 4560, &[FarmingPatch::PORT_SARIM_SPIRIT_TREE]),
    ("YULF", 4561, &[FarmingPatch::ETCETERIA_SPIRIT_TREE]),
    ("PRAISTAN", 4562, &[FarmingPatch::KARAMJA_SPIRIT_TREE]),
    ("IMIAGO", 8041, &[FarmingPatch::CALQUAT_TREE]),
];

/// `Farmers.forId(id)`: the farmer's patches.
pub fn farmer_patches(id: i32) -> Option<&'static [FarmingPatch]> {
    FARMERS.iter().find(|f| f.1 == id).map(|f| f.2)
}

/// The facial expressions the dialogue names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    Neutral,
    Happy,
    Asking,
}
impl Expression {
    pub fn animation_id(self) -> i32 {
        match self {
            Self::Neutral => 9808,
            Self::Happy => 9847,
            Self::Asking => 9827,
        }
    }
}

/// A `Topic(expr, text, toStage, skipPlayer)` of `showTopics`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    pub expression: Expression,
    pub text: &'static str,
    pub stage: i32,
    pub skip_player: bool,
}
fn topic(text: &'static str, stage: i32, skip_player: bool) -> Topic {
    // `Topic(text, toStage, skipPlayer)`: ASKING.
    Topic {
        expression: Expression::Asking,
        text,
        stage,
        skip_player,
    }
}

/// The calls the handler and the dialogue make outside farming, besides
/// the handlers' services.
pub trait Talk: Actions {
    /// The DialogueFile's `stage`.
    fn stage(&mut self) -> Result<i32>;
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `npc(vararg)` (`None`: the NPC's default expression, silent without
    /// an NPC) or `npc(expression, vararg)`.
    fn npc(&mut self, expression: Option<Expression>, lines: &[&str]) -> Result<()>;
    /// `player(vararg)` (`None`) or `player(expression, vararg)`.
    fn player(&mut self, expression: Option<Expression>, lines: &[&str]) -> Result<()>;
    /// `showTopics(vararg topics, title)`.
    fn show_topics(&mut self, topics: &[Topic], title: &str) -> Result<bool>;
    /// DialogueFile `dialogue(vararg)`.
    fn plain_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// An item's definition: `isUnnoted` and `noteId` (ContentAPI `note`).
    fn noting(&mut self, id: i32) -> Result<Noting>;
    /// `getQuestStage(player, Quests.JUNGLE_POTION)`.
    fn jungle_potion_stage(&mut self) -> Result<i32>;
    /// `player.isMale`.
    fn is_male(&mut self) -> Result<bool>;
    /// `openDialogue(player, dialogue, npc)`.
    fn open_pay_dialogue(&mut self, dialogue: PayDialogue, npc: i32) -> Result<()>;
}

/// `FarmerPayOptionHandler.attemptPay`'s patch: `None` when the NPC is not
/// a farmer (the handler answers false); an index past the farmer's
/// patches is the array's IndexOutOfBounds.
pub fn pay_target(npc: i32, index: usize) -> Result<Option<FarmingPatch>> {
    let Some(patches) = farmer_patches(npc) else {
        return Ok(None);
    };
    patches.get(index).copied().map(Some).ok_or(Error::Index)
}

/// `attemptPay` once [`pay_target`] named the patch: `getPatchFor(player)`
/// and the quick-pay dialogue.
pub fn attempt_pay(
    h: &mut impl Talk,
    crops: &mut Crops,
    fp: FarmingPatch,
    npc: i32,
) -> Result<bool> {
    crops.get_patch(fp, true);
    h.open_pay_dialogue(PayDialogue::new(fp, true), npc)?;
    Ok(true)
}

/// `FarmerPayOptionDialogue(patch, quickPay)`: its fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayDialogue {
    pub patch: FarmingPatch,
    pub quick_pay: bool,
    pub item: Option<(i32, i32)>,
    pub item_secondary: Option<(i32, i32)>,
    pub item_tertiary: Option<(i32, i32)>,
}

/// ContentAPI `note(item)`.
fn note(h: &mut impl Talk, item: (i32, i32)) -> Result<(i32, i32)> {
    let n = h.noting(item.0)?;
    if !n.unnoted || n.note_id < 0 {
        return Ok(item);
    }
    Ok((n.note_id, item.1))
}

/// `inInventory(item) || inInventory(note(item))` of a held item (`!!`).
fn holds(h: &mut impl Talk, item: Option<(i32, i32)>) -> Result<bool> {
    let item = item.ok_or(Error::Null)?;
    if h.in_inventory(item.0, item.1)? {
        return Ok(true);
    }
    let noted = note(h, item)?;
    h.in_inventory(noted.0, noted.1)
}

/// `removeItem(player, item)`: false for a null item.
fn remove(h: &mut impl Talk, item: Option<(i32, i32)>) -> Result<bool> {
    match item {
        Some((id, amount)) => h.remove_item(id, amount),
        None => Ok(false),
    }
}

/// `removeItem(player, item) || removeItem(player, note(item!!))`.
fn remove_or_note(h: &mut impl Talk, item: Option<(i32, i32)>) -> Result<bool> {
    if remove(h, item)? {
        return Ok(true);
    }
    let noted = note(h, item.ok_or(Error::Null)?)?;
    h.remove_item(noted.0, noted.1)
}

fn amount_text(amount: i32) -> String {
    if amount == 1 {
        "one".into()
    } else {
        amount.to_string()
    }
}

impl PayDialogue {
    pub fn new(patch: FarmingPatch, quick_pay: bool) -> Self {
        Self {
            patch,
            quick_pay,
            item: None,
            item_secondary: None,
            item_tertiary: None,
        }
    }

    fn has_all_items(&self, h: &mut impl Talk) -> Result<bool> {
        Ok(holds(h, self.item)? && holds(h, self.item_secondary)? && holds(h, self.item_tertiary)?)
    }

    /// The `when (item?.id)` text of the protection payment.
    fn protection_text(&self, h: &mut impl Talk) -> Result<Option<String>> {
        let Some((id, amount)) = self.item else {
            return Ok(None);
        };
        let one = amount == 1;
        let pick = |single: &str, plural: &str| Some(if one { single } else { plural }.to_string());
        Ok(match id {
            COMPOST => pick("bucket of compost", "buckets of compost"),
            5438 => pick("sack of potatoes", "sacks of potatoes"),
            5458 => pick("sack of onions", "sacks of onions"),
            5478 => pick("sack of cabbages", "sacks of cabbages"),
            5931 => Some("jute fibres".into()),
            5386 => pick("basket of apples", "baskets of apples"),
            6010 => Some("harvest of marigold".into()),
            5968 => pick("basket of tomatoes", "baskets of tomatoes"),
            5396 => pick("basket of oranges", "baskets of oranges"),
            5974 => Some("coconuts".into()),
            6016 => Some("cactus spines".into()),
            5406 => pick("basket of strawberries", "baskets of strawberries"),
            5416 => pick("basket of bananas", "baskets of bananas"),
            // `item?.name?.lowercase()`.
            _ => Some(h.item_name(id)?.to_lowercase()),
        })
    }

    /// `handle(componentID, buttonID)`.
    pub fn handle(&mut self, h: &mut impl Talk, crops: &mut Crops) -> Result<()> {
        let i = crops.get_patch(self.patch, true).expect("an added patch");
        let kind = self.patch.patch_type();
        match h.stage()? {
            0 => {
                let p = &crops.patches[i].1;
                let (plantable, grown) = (p.plantable, p.is_grown());
                if kind == PatchType::TreePatch && plantable.is_some() && grown {
                    // The right-click "Pay" of a grown tree.
                    h.show_topics(
                        &[
                            topic("Yes, get rid of the tree.", 300, true),
                            topic("No thanks.", END_DIALOGUE, true),
                        ],
                        "Pay 200 gp to have the tree chopped down?",
                    )?;
                    return Ok(());
                }
                if p.protection_paid {
                    h.npc(
                        None,
                        &[
                            "I don't know what you're talking about - I'm already",
                            "looking after that patch for you.",
                        ],
                    )?;
                    return h.set_stage(100);
                }
                if p.is_dead {
                    h.npc(
                        None,
                        &[
                            "That patch is dead - it's too late for me to do",
                            "anything about it now.",
                        ],
                    )?;
                    return h.set_stage(END_DIALOGUE);
                }
                if p.is_diseased {
                    h.npc(
                        None,
                        &[
                            "That patch is diseased - I can't look after it",
                            "until it has been cured.",
                        ],
                    )?;
                    return h.set_stage(END_DIALOGUE);
                }
                let p = crops.patches[i].1.clone();
                if p.is_weedy(h)? || p.is_empty_and_weeded(h)? {
                    h.npc(
                        Some(Expression::Neutral),
                        &[
                            "You don't have anything planted in that patch. Plant",
                            "something and I might agree to look after it for you.",
                        ],
                    )?;
                    return h.set_stage(END_DIALOGUE);
                }
                if grown {
                    h.npc(
                        None,
                        &[
                            "That patch is already fully grown!",
                            "I don't know what you want me to do with it!",
                        ],
                    )?;
                    return h.set_stage(END_DIALOGUE);
                }
                let row = plantable.map(|p| p.row());
                self.item = row.and_then(|r| r.protection_item);
                self.item_secondary = row.and_then(|r| r.protection_item_secondary);
                self.item_tertiary = row.and_then(|r| r.protection_item_tertiary);
                let text = self.protection_text(h)?.unwrap_or_else(|| "null".into());
                let amount = self
                    .item
                    .map(|i| amount_text(i.1))
                    .unwrap_or_else(|| "null".into());
                if self.item.is_none() {
                    h.npc(None, &["Sorry, I won't protect that."])?;
                    h.set_stage(END_DIALOGUE)
                } else if kind == PatchType::SpiritTreePatch
                    && self.quick_pay
                    && !self.has_all_items(h)?
                {
                    h.npc(
                        Some(Expression::Happy),
                        &[
                            &format!("I want {amount} {text}, one monkey bar,"),
                            "and one ground tooth for that.",
                        ],
                    )?;
                    h.set_stage(200)
                } else if kind == PatchType::CalquatTreePatch && h.jungle_potion_stage()? < 100 {
                    h.npc(None, &["Sorry, I won't protect that."])?;
                    h.set_stage(END_DIALOGUE)
                } else if self.quick_pay && !holds(h, self.item)? {
                    h.npc(
                        Some(Expression::Happy),
                        &[&format!("I want {amount} {text} for that.")],
                    )?;
                    h.set_stage(200)
                } else if kind == PatchType::SpiritTreePatch && self.quick_pay {
                    h.show_topics(
                        &[topic("Yes", 20, true), topic("No", END_DIALOGUE, true)],
                        "Pay the gnome?",
                    )?;
                    Ok(())
                } else if self.quick_pay {
                    h.show_topics(
                        &[topic("Yes", 20, true), topic("No", END_DIALOGUE, true)],
                        &format!("Pay {amount} {text}?"),
                    )?;
                    Ok(())
                } else if kind == PatchType::SpiritTreePatch {
                    h.npc(
                        None,
                        &[
                            &format!("If you like, but I want {amount} {text},"),
                            "one monkey bar, and one ground tooth for that.",
                        ],
                    )?;
                    let stage = h.stage()?;
                    h.set_stage(stage.wrapping_add(1))
                } else {
                    h.npc(
                        None,
                        &[&format!(
                            "If you like, but I want {amount} {text} for that."
                        )],
                    )?;
                    let stage = h.stage()?;
                    h.set_stage(stage.wrapping_add(1))
                }
            }
            1 => {
                let lacking = if kind == PatchType::SpiritTreePatch && !self.has_all_items(h)? {
                    true
                } else {
                    !holds(h, self.item)?
                };
                if lacking {
                    h.player(
                        None,
                        &["I'm afraid I don't have any of those at the moment."],
                    )?;
                    return h.set_stage(10);
                }
                h.show_topics(
                    &[
                        Topic {
                            expression: Expression::Neutral,
                            text: "Okay, it's a deal.",
                            stage: 20,
                            skip_player: false,
                        },
                        Topic {
                            expression: Expression::Neutral,
                            text: "No, that's too much.",
                            stage: 10,
                            skip_player: false,
                        },
                    ],
                    "Select an Option",
                )?;
                Ok(())
            }
            10 => {
                h.npc(None, &["Well, I'm not wasting my time for free."])?;
                h.set_stage(END_DIALOGUE)
            }
            20 => {
                let spirit = kind == PatchType::SpiritTreePatch
                    && remove_or_note(h, self.item)?
                    && remove_or_note(h, self.item_secondary)?
                    && remove_or_note(h, self.item_tertiary)?;
                if spirit {
                    crops.patches[i].1.protection_paid = true;
                    let title = if h.is_male()? { "sir" } else { "madam" };
                    h.npc(
                        None,
                        &[
                            &format!(
                                "That'll do nicely, {title}. Leave it with me - I'll make sure"
                            ),
                            "that tree grows up good and strong.",
                        ],
                    )?;
                    return h.set_stage(END_DIALOGUE);
                }
                // `type != SPIRIT && removeItem(item) || removeItem(note(item!!))`.
                let paid = (kind != PatchType::SpiritTreePatch && remove(h, self.item)?) || {
                    let noted = note(h, self.item.ok_or(Error::Null)?)?;
                    h.remove_item(noted.0, noted.1)?
                };
                if paid {
                    crops.patches[i].1.protection_paid = true;
                    let title = if h.is_male()? { "sir" } else { "madam" };
                    h.npc(
                        None,
                        &[
                            &format!(
                                "That'll do nicely, {title}. Leave it with me - I'll make sure"
                            ),
                            "those crops grow for you.",
                        ],
                    )?;
                } else {
                    h.npc(None, &["This shouldn't be happening. Please report this."])?;
                }
                h.set_stage(END_DIALOGUE)
            }
            100 => {
                h.player(None, &["Oh sorry, I forgot."])?;
                h.set_stage(END_DIALOGUE)
            }
            200 => {
                h.player(Some(Expression::Neutral), &["Thanks, maybe another time."])?;
                h.set_stage(END_DIALOGUE)
            }
            300 => {
                if h.remove_item(COINS, 200)? {
                    crops.patches[i].1.clear(h)?;
                    h.plain_dialogue(&["The gardener obligingly removes your tree."])?;
                } else {
                    h.plain_dialogue(&["You need 200 gp to pay for that."])?;
                }
                h.set_stage(END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}
