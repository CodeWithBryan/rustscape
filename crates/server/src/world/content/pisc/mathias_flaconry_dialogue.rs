//! `MathiasFlaconryDialogue` (content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java).
//! Matthias (5093) at the Piscatoris falconry area: talk-to (the greeting,
//! what the place is, falconry), the falcon hire for 500 coins at Hunter 43
//! (the falcon, 10024, put on the equipment), quick-falconry
//! (FalconryPlugin's `open(5093, null, true)`: straight to the price), a new
//! falcon for a player wearing only the glove (10023), and the falcon
//! handed back.
//!
//! Checked against fixtures/mathias-flaconry-dialogue
//! (oracle/mathias-flaconry-dialogue); docs/mathias-flaconry-dialogue.md has
//! the scope and the services. Every call outside the dialogue library is
//! a required [`Host`] or [`content::Services`] service with no default.
use crate::world::{
    content::{
        self, Container,
        java_plugin::{self, lines},
        lumbridge::tutors,
    },
    dialogue::{
        self as d, Arg, FacialExpression as F, Lines, NodeHandle, Plugin, PluginBody, Result,
    },
    dialogue_dsl,
};
use std::sync::Mutex;

/// Matthias, the falconer.
pub const MATTHIAS: i32 = 5093;
/// `Items.FALCONERS_GLOVE_10023`.
pub const GLOVE: i32 = 10023;
/// `Items.FALCONERS_GLOVE_10024` (the glove with the falcon on it).
pub const FALCON: i32 = 10024;
/// `Skills.HUNTER`.
pub const HUNTER: i32 = 21;
/// `EquipmentContainer.SLOT_WEAPON`, `SLOT_SHIELD` and `SLOT_HANDS`.
pub const SLOT_WEAPON: i32 = 3;
pub const SLOT_SHIELD: i32 = 5;
pub const SLOT_HANDS: i32 = 9;

/// The calls MathiasFlaconryDialogue.java makes outside the dialogue library
/// that no other content shares.
pub trait Host: content::Services {
    /// `player.getEquipment().add(item, fire, fromInventory)`
    /// (EquipmentContainer's overload).
    fn equipment_add(
        &mut self,
        player: &NodeHandle,
        item: &Self::Item,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool>;
    /// `container.remove(item, fireListener)`.
    fn container_remove_fire(
        &mut self,
        player: &NodeHandle,
        container: Container,
        item: &Self::Item,
        fire: bool,
    ) -> Result<bool>;
    /// `container.update()`.
    fn container_update(&mut self, player: &NodeHandle, container: Container) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.pisc.dialogue.MathiasFlaconryDialogue",
    topic: "mathias-flaconry-dialogue",
    live: true,
};

/// `MathiasFlaconryDialogue`, the registered prototype (ClassScanner: `MathiasFlaconryDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MathiasFlaconryDialogue::<H::Item>::default())
}

/// `MathiasFlaconryDialogue`, with its instance field `FALCON = new Item(10024)`.
pub struct MathiasFlaconryDialogue<I> {
    falcon: Mutex<Option<I>>,
}
impl<I> Default for MathiasFlaconryDialogue<I> {
    fn default() -> Self {
        Self {
            falcon: Mutex::new(None),
        }
    }
}
impl<I: Clone> MathiasFlaconryDialogue<I> {
    fn falcon(&self) -> Result<I> {
        self.falcon.lock().unwrap().clone().ok_or(d::Error::Null)
    }
}

fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `interpreter.sendDialogues(5093, expression, messages...)`.
fn matthias<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    e: Option<F>,
    messages: &[&str],
) -> Result<()> {
    let interpreter = this.interpreter().ok_or(d::Error::Null)?;
    interpreter.send_dialogues(host, MATTHIAS, F::or_unset(e), false, &lines(messages))?;
    Ok(())
}

/// `interpreter.sendDialogues(player, expression, message)`.
fn says<H: d::Host>(host: &mut H, this: &Plugin<H>, e: Option<F>, message: &str) -> Result<()> {
    java_plugin::player(host, this, e, &lines(&[message]))
}

/// `interpreter.sendDialogue(messages...)`.
fn plain<H: d::Host>(host: &mut H, this: &Plugin<H>, messages: &[&str]) -> Result<()> {
    let interpreter = this.interpreter().ok_or(d::Error::Null)?;
    let messages: Lines = lines(messages);
    interpreter.send_dialogue(host, Some(&messages))?;
    Ok(())
}

/// `Container.remove(Item... items)`: each `remove(item, false)`, then
/// `update()`.
fn remove_all<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    container: Container,
    items: &[H::Item],
) -> Result<bool> {
    let mut removed_all = true;
    for item in items {
        if !Host::container_remove_fire(host, player, container, item, false)? {
            removed_all = false;
        }
    }
    Host::container_update(host, player, container)?;
    Ok(removed_all)
}

const GLOVE_LINES: [&str; 2] = [
    "The falconer gives you a large leather glove and brings one of the",
    "smaller birds over to land on it.",
];

impl<H: content::Host> PluginBody<H> for MathiasFlaconryDialogue<H::Item> {
    fn class_name(&self) -> &str {
        "MathiasFlaconryDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // The prototype's field initialiser: ClassScanner's construction,
        // which init() (the only caller of getIds) follows directly.
        let mut falcon = self.falcon.lock().unwrap();
        if falcon.is_none() {
            *falcon = Some(d::Host::new_item(host, FALCON)?);
        }
        Ok(vec![MATTHIAS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // super(player), then the field initialiser.
        let body = MathiasFlaconryDialogue::<H::Item>::default();
        let plugin = Plugin::new(host, player, body)?;
        let falcon = d::Host::new_item(host, FALCON)?;
        let mine = plugin
            .body::<MathiasFlaconryDialogue<H::Item>>()
            .ok_or(d::Error::Null)?;
        *mine.falcon.lock().unwrap() = Some(falcon);
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if content::Services::container_contains(host, &p, Container::Equipment, GLOVE, 1)? {
            matthias(
                host,
                this,
                None,
                &[
                    "Oh, it looks like you've lost your falcon.",
                    "Would you like a new one?",
                ],
            )?;
            this.set_stage(900);
            return Ok(true);
        }
        if content::Services::container_contains(host, &p, Container::Equipment, FALCON, 1)?
            || content::Services::container_contains(host, &p, Container::Inventory, FALCON, 1)?
        {
            says(host, this, Some(F::HalfGuilty), "Hello again.")?;
            this.set_stage(1000);
            return Ok(true);
        }
        if args.len() == 2 {
            matthias(
                host,
                this,
                Some(F::HalfGuilty),
                &[
                    "If you wish to try falconry, I request a small fee. How",
                    "does 500 gold coins sound?",
                ],
            )?;
            this.set_stage(90);
            return Ok(true);
        }
        says(host, this, Some(F::HalfGuilty), "Hello there.")?;
        this.set_stage(500);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let (hg, n, a) = (Some(F::HalfGuilty), Some(F::Neutral), Some(F::Asking));
        let options = |host: &mut H, values: &[&str]| -> Result<()> {
            java_plugin::options(host, this, "Select an Option", values)
        };
        match this.stage() {
            90 => {
                options(
                    host,
                    &[
                        "Ok, that seems reasonable.",
                        "I'm not interested then, thanks.",
                    ],
                )?;
                this.set_stage(91);
            }
            91 => match button {
                1 => {
                    says(host, this, hg, "Ok, that seems reasonable.")?;
                    this.set_stage(95);
                }
                2 => {
                    says(host, this, hg, "I'm not interested then, thanks.")?;
                    this.set_stage(323);
                }
                _ => {}
            },
            323 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "Well, you're welcome to come back if you change",
                        "your mind.",
                    ],
                )?;
                this.set_stage(967);
            }
            95 => {
                let p = player_of(this)?;
                let falcon = self.falcon()?;
                let has =
                    content::Services::container_contains_item(host, &p, Container::Bank, &falcon)?
                        || content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Equipment,
                            &falcon,
                        )?
                        || content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Inventory,
                            &falcon,
                        )?;
                if has {
                    matthias(host, this, hg, &["You already have a falcon!"])?;
                    this.set_stage(99);
                    return Ok(true);
                }
                let mut worn = false;
                for slot in [SLOT_HANDS, SLOT_SHIELD, SLOT_WEAPON] {
                    if content::Services::container_get(host, &p, Container::Equipment, slot)?
                        .is_some()
                    {
                        worn = true;
                        break;
                    }
                }
                if worn {
                    matthias(
                        host,
                        this,
                        hg,
                        &[
                            "Sorry, you really need both hands free for falconry. I'd",
                            "suggest that you put away your weapons and gloves before",
                            "we start.",
                        ],
                    )?;
                    this.set_stage(99);
                    return Ok(true);
                }
                if content::Services::container_contains(host, &p, Container::Inventory, 995, 500)?
                {
                    let coins = dialogue_dsl::Host::new_item_amount(host, 995, 500)?;
                    content::Services::container_remove(host, &p, Container::Inventory, &coins)?;
                    let falcon = d::Host::new_item(host, FALCON)?;
                    Host::equipment_add(host, &p, &falcon, true, false)?;
                    plain(host, this, &GLOVE_LINES)?;
                    this.set_stage(97);
                } else {
                    this.end(host)?;
                    tutors::dispatch_message(host, &p, "You need 500 gold coins.")?;
                }
            }
            97 => {
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "Don't worry; I'll keep an eye on you to make sure",
                        "you don't upset it too much.",
                    ],
                )?;
                this.set_stage(99);
            }
            99 | 967 => this.end(host)?,
            500 => {
                matthias(host, this, hg, &["Greetings. Can I help you at all?"])?;
                this.set_stage(501);
            }
            501 => {
                options(
                    host,
                    &[
                        "Do you have any quests I could do?",
                        "What is this place?",
                        "Could I have a go with your bird?",
                    ],
                )?;
                this.set_stage(502);
            }
            502 => match button {
                1 => {
                    says(host, this, a, "Do you have any quests I could do?")?;
                    this.set_stage(600);
                }
                2 => {
                    says(host, this, a, "What is this place?")?;
                    this.set_stage(700);
                }
                3 => {
                    says(host, this, a, "Could I have a go with your bird?")?;
                    this.set_stage(800);
                }
                _ => {}
            },
            600 => {
                matthias(
                    host,
                    this,
                    a,
                    &[
                        "A quest? What a strange notion. Do you normally go",
                        "around asking complete strangers for quests?",
                    ],
                )?;
                this.set_stage(601);
            }
            601 => {
                says(host, this, hg, "Er, yes, now you come to mention it.")?;
                this.set_stage(602);
            }
            602 => {
                matthias(host, this, hg, &["Oh, ok then. Well, no, I don't; sorry."])?;
                this.set_stage(967);
            }
            700 => {
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "A good question; straight and to the point. My name is ",
                        "Matthias, I am a falconer, and this is where I train",
                        "my birds.",
                    ],
                )?;
                this.set_stage(701);
            }
            701 => {
                options(
                    host,
                    &[
                        "Do you have any quests I could do?",
                        "That sounds like fun; could I have a go?",
                        "That doesn't sound like my sort of thing.",
                        "What's this falconry thing all about then?",
                    ],
                )?;
                this.set_stage(702);
            }
            702 => match button {
                1 => {
                    says(host, this, a, "Do you have any quests I could do?")?;
                    this.set_stage(600);
                }
                2 => {
                    says(host, this, a, "That sounds like fun; could I have a go?")?;
                    this.set_stage(800);
                }
                3 => {
                    says(host, this, hg, "That doesn't sound like my sort of thing.")?;
                    this.set_stage(720);
                }
                4 => {
                    says(host, this, hg, "What's this falconry thing all about then?")?;
                    this.set_stage(750);
                }
                _ => {}
            },
            720 => {
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "Fair enough; it does require a great deal of patience and",
                        "skill, so I can understand if you might feel intimidated.",
                    ],
                )?;
                this.set_stage(967);
            }
            750 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "Well, some people see it as a sport, although such a term",
                        "does not really convey the amount of patience and",
                        "dedication required to be proficient at the task.",
                    ],
                )?;
                this.set_stage(751);
            }
            751 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "Putting it simply, it is the training and use of birds of",
                        "prey in hunting quarry.",
                    ],
                )?;
                this.set_stage(752);
            }
            752 => {
                says(host, this, a, "So it's like keeping a pet then?")?;
                this.set_stage(753);
            }
            753 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "Not exactly, no. Such a bird can never really be",
                        "considered tame in the same way that a dog can.",
                    ],
                )?;
                this.set_stage(754);
            }
            754 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "They can be trained to associate people or places with",
                        "food though, and, as such, a good falconer can get a",
                        "trained bird to do as he wishes.",
                    ],
                )?;
                this.set_stage(701);
            }
            800 => {
                let p = player_of(this)?;
                if tutors::Host::skill_level(host, &p, HUNTER)? < 43 {
                    this.npc_lines(
                        host,
                        &lines(&[
                            "Try coming back when you're more experienced",
                            "I wouldn't want my birds being injured.",
                        ]),
                    )?;
                    this.set_stage(967);
                    return Ok(true);
                }
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "Training falcons is a lot of work and I doubt you're up",
                        "to the task. However, I suppose I could let you try",
                        "hunting with one.",
                    ],
                )?;
                this.set_stage(801);
            }
            801 => {
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "I have some tamer birds that I occasionally lend to rich",
                        "noblemen who consider it a sufficiently refined sport for",
                        "their tastes, and you look like the kind who might",
                        "appreciate a good hunt.",
                    ],
                )?;
                this.set_stage(802);
            }
            802 => {
                matthias(
                    host,
                    this,
                    n,
                    &[
                        "I'd have to request a small fee, mind you; how does",
                        "500 gold pieces sound?",
                    ],
                )?;
                this.set_stage(90);
            }
            900 => {
                options(host, &["Yes, please.", "No thank you."])?;
                this.set_stage(901);
            }
            901 => match button {
                1 => {
                    says(host, this, None, "Yes, please.")?;
                    this.set_stage(920);
                }
                2 => this.end(host)?,
                _ => {}
            },
            920 => {
                let p = player_of(this)?;
                let falcon = self.falcon()?;
                let glove = d::Host::new_item(host, GLOVE)?;
                remove_all(host, &p, Container::Bank, &[falcon.clone(), glove])?;
                let glove = d::Host::new_item(host, GLOVE)?;
                remove_all(host, &p, Container::Inventory, &[glove, falcon.clone()])?;
                Host::equipment_add(host, &p, &falcon, true, false)?;
                plain(host, this, &GLOVE_LINES)?;
                this.set_stage(97);
            }
            1000 => {
                matthias(
                    host,
                    this,
                    hg,
                    &["Ah, you're back. How are you getting along with her then?"],
                )?;
                this.set_stage(1001);
            }
            1001 => {
                says(host, this, hg, "It's certainly harder than it looks.")?;
                this.set_stage(1002);
            }
            1002 => {
                matthias(
                    host,
                    this,
                    hg,
                    &[
                        "Sorry, but I was talking to the falcon, not you. But yes it",
                        "is. Have you had enough yet?",
                    ],
                )?;
                this.set_stage(1003);
            }
            1003 => {
                options(
                    host,
                    &[
                        "Actually, I'd like to keep trying a little longer.",
                        "I think I'll leave it for now.",
                    ],
                )?;
                this.set_stage(1004);
            }
            1004 => match button {
                1 => {
                    says(
                        host,
                        this,
                        a,
                        "Actually, I'd like to keep trying a little longer.",
                    )?;
                    this.set_stage(1010);
                }
                2 => {
                    says(host, this, hg, "I think I'll leave it for now.")?;
                    this.set_stage(1020);
                }
                _ => {}
            },
            1010 => {
                matthias(
                    host,
                    this,
                    n,
                    &["Ok then, just come talk to me when you're done."],
                )?;
                this.set_stage(967);
            }
            1020 => {
                let p = player_of(this)?;
                let falcon = self.falcon()?;
                content::Services::container_remove(host, &p, Container::Inventory, &falcon)?;
                Host::container_remove_fire(host, &p, Container::Equipment, &falcon, true)?;
                plain(
                    host,
                    this,
                    &["You give the falcon and glove back to Matthias."],
                )?;
                this.set_stage(967);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
