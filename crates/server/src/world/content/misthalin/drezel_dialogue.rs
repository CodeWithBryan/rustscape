//! `DrezelDialogue` (content/region/misthalin/quest/priestinperil/DrezelDialogue.java).
//! Drezel (7690), the priest locked in the Paterdomus temple's cell, and the
//! Priest in Peril stages he drives: the temple's story and the plea for help
//! (stage 13 to 14), the key still missing (14), the murky water blessed
//! (15) and the escape once the vampire is sealed (16 to 17). `open` names
//! the NPC and its definition "Drezel" first.
//!
//! Checked against fixtures/drezel-dialogue (oracle/drezel-dialogue compiles
//! it unchanged with the PriestInPeril quest class under the quest kit's
//! overlay; docs/priest-in-peril.md). Quest calls are the quest framework's
//! (`rune_mysteries::Host::rune_quest`); the containers are the shared
//! services, the names `priest_in_peril_use_listener::Host::pip_npc_set_name`
//! and `priest_in_peril_option_plugin::Host::pip_npc_definition_set_name`.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::{
            priest_in_peril::PRIEST_IN_PERIL, priest_in_peril_option_plugin::Host as Names,
            priest_in_peril_use_listener::Host as NpcNames,
        },
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl as dsl,
};

/// `getIds()`: Drezel in his cell.
pub const DREZEL: i32 = 7690;
/// `ITEMS`: the murky water and the blessed water.
pub const MURKY: i32 = 2953;
pub const BLESSED: i32 = 2954;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.quest.priestinperil.DrezelDialogue",
    topic: "drezel-dialogue",
    live: true,
};

/// `DrezelDialogue`, the registered prototype (ClassScanner: `DrezelDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DrezelDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(player, expression, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, x, &lines(l))
}
/// `interpreter.sendOptions("Select an Option", ...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::options(host, this, "Select an Option", l)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getUsername()` in a string concatenation (null reads "null").
fn username<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<String> {
    Ok(d::Host::username(host, p)?
        .map_or_else(|| "null".to_string(), |u| String::from_utf16_lossy(&u)))
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, PRIEST_IN_PERIL, call)
}
/// An item of the static `ITEMS` array.
fn constant<H: content::Host>(host: &mut H, id: i32) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, 1)
}

/// `DrezelDialogue`.
pub struct DrezelDialogue;

impl<H: content::Host> PluginBody<H> for DrezelDialogue {
    fn class_name(&self) -> &str {
        "DrezelDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DREZEL])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DrezelDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let drezel = this.npc().ok_or(Error::Null)?;
        NpcNames::pip_npc_set_name(host, &drezel, "Drezel")?;
        Names::pip_npc_definition_set_name(host, DREZEL, "Drezel")?;
        let p = player_of(this)?;
        if quest(host, &p, QuestCall::Stage)? == 13 {
            npc(host, this, Some(F::HalfGuilty), &["Hello."])?;
            this.set_stage(0);
        } else if quest(host, &p, QuestCall::Stage)? == 14 {
            let l = [
                "How does it adventurer? Any luck in finding the key to",
                "the cell or a way of stopping the vampire yet?",
            ];
            npc(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(600);
        } else if quest(host, &p, QuestCall::Stage)? == 15 {
            let l = ["The key fitted the lock! You're free to leave now!"];
            say(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(701);
        } else if quest(host, &p, QuestCall::Stage)? == 16 {
            let l = [
                "I poured the blessed water over the vampires coffin. I",
                "think that should trap him in there long enough for you",
                "to escape.",
            ];
            say(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(800);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // final Quest quest = getQuest(PRIEST_IN_PERIL): unrecorded.
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Oh! You do not appear to be on of those Zamorakians",
                        "who imprisoned me here! Who are you and why are",
                        "you here?",
                    ],
                )?;
                this.set_stage(1);
            }
            1 => {
                let p = player_of(this)?;
                let first = format!(
                    "My name's {}. King Roald sent me to find",
                    username(host, &p)?
                );
                let l = [
                    first.as_str(),
                    "out what was going on at the temple. I take it you are",
                    "Drezel?",
                ];
                say(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(2);
            }
            2 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "That is right! Oh, praise be to Saradomin! All is not yet",
                        "lost! I feared that when those Zamorakians attacked this",
                        "place and imprisoned",
                    ],
                )?;
                this.set_stage(3);
            }
            3 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "me up here, Misthalin would be doomed! If they should",
                        "manage to desecrate the holy river Salve we would be",
                        "defenceless against Morytania!",
                    ],
                )?;
                this.set_stage(4);
            }
            4 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["How is a river a good defence then?"],
                )?;
                this.set_stage(5);
            }
            5 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["Well, it is a long tale, and I am not sure we have time!"],
                )?;
                this.set_stage(6);
            }
            6 => {
                options(host, this, &["Tell me anyway.", "You're right, we don't."])?;
                this.set_stage(7);
            }
            7 => match button {
                1 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &[
                            "Tell me anyway. I'd like to know the full facts before",
                            "acting any further.",
                        ],
                    )?;
                    this.set_stage(8);
                }
                2 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &["You're right, we don't."],
                    )?;
                    this.set_stage(500);
                }
                _ => {}
            },
            8 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Ah, Saradomin has granted you wisdom I see. Well, the",
                        "story of the river Salve and of how it protects Misthalin",
                        "is the story of this temple,",
                    ],
                )?;
                this.set_stage(9);
            }
            9 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "and of the seven warrior priests who died here long ago,",
                        "from whom I am descended. Once long ago Misthalin",
                        "did not have the borders that",
                    ],
                )?;
                this.set_stage(10);
            }
            10 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "it currently does. This entire area, as far West as",
                        "Varrock itself was under the control of an evil god.",
                        "There was frequent skirmishing",
                    ],
                )?;
                this.set_stage(11);
            }
            11 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "along the borders, as the brave heroes of Varrock",
                        "fought to keep the evil creatures that now are trapped",
                        "on the eastern side of the River Salve from over",
                        "running",
                    ],
                )?;
                this.set_stage(12);
            }
            12 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "the human encampments, who worshipped Saradomin.",
                        "Then one day, Saradomin himself appeared to one of",
                        "our mighty heroes, whose name has been forgotten by",
                        "history,",
                    ],
                )?;
                this.set_stage(13);
            }
            13 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "and told him that should we be able to take the pass that",
                        "this temple now stands in, Saradomin would use his",
                        "power to bless this river, and make it",
                    ],
                )?;
                this.set_stage(14);
            }
            14 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "impassable to all creatures with evil in their hearts. This",
                        "unknown hero grouped together all of the mightiest",
                        "fighters whose hearts were pure",
                    ],
                )?;
                this.set_stage(15);
            }
            15 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "that he could find, and the seven of them rode here to",
                        "make a final stand. The enemies swarmed across the",
                        "Salve but they did not yield.",
                    ],
                )?;
                this.set_stage(16);
            }
            16 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "For ten days and nights they fought, never sleeping,",
                        "never eating, fuelled by their desire to make the world a",
                        "better place for humans to live.",
                    ],
                )?;
                this.set_stage(17);
            }
            17 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "On the eleventh day they were to be joined by",
                        "reinforcements from a neighbouring encampment, but",
                        "then those reinforcements arrived all they found",
                    ],
                )?;
                this.set_stage(18);
            }
            18 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "were the bodies of these seven brave but unknown",
                        "heroes, surrounded by the piles of the dead creatures of",
                        "evil that had tried to defeat them.",
                    ],
                )?;
                this.set_stage(19);
            }
            19 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "The men were saddened at the loss of such pure and",
                        "mighty warriors, yet their sacrifice had not been in",
                        "vain; for the water of the Salve",
                    ],
                )?;
                this.set_stage(20);
            }
            20 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "had indeed been filled with the power of Saradomin, and",
                        "the evil creatures of Morytania were trapped beyond",
                        "the river banks forever, by their own evil.",
                    ],
                )?;
                this.set_stage(21);
            }
            21 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "In memory of this brave sacrifice my ancestors built",
                        "this temple so that the land would always be free of the",
                        "evil creatures",
                    ],
                )?;
                this.set_stage(22);
            }
            22 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "who wish to destroy it, and laid the bodies of those brave",
                        "warriors in tombs of honour below this temple with",
                        "golden gifts on the tombs as marks of respect.",
                    ],
                )?;
                this.set_stage(23);
            }
            23 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "They also built a statue on the river mouth so that all",
                        "who mighty try and cross into Misthalin from Morytania",
                        "would know that these lands are protected",
                    ],
                )?;
                this.set_stage(24);
            }
            24 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "by the glory of Saradomin and that good will always",
                        "defeat evil, no matter how the odds are stacked against",
                        "them.",
                    ],
                )?;
                this.set_stage(25);
            }
            25 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Ok, I can see how the river protects the border, but I",
                        "can't see how anything could affect that from this",
                        "temple.",
                    ],
                )?;
                this.set_stage(26);
            }
            26 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, as much as it saddens me to say so adventurer,",
                        "Lord Saradomin's presence has not been felt on the",
                        "land for many years now, and even",
                    ],
                )?;
                this.set_stage(27);
            }
            27 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "though all true Saradominists know that he watches over",
                        "us, his power upon the land is not as strong as it once",
                        "was.",
                    ],
                )?;
                this.set_stage(28);
            }
            28 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "I fear that should those Zamorakians somehow pollute",
                        "the Salve and desecrate his blessing, his power might not",
                        "be able to stop",
                    ],
                )?;
                this.set_stage(29);
            }
            29 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "the army of evil that lurks to the east, longing for the",
                        "opportunity to invade and destroy us all!",
                    ],
                )?;
                this.set_stage(30);
            }
            30 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "So what do you say adventurer? Will you aid me and",
                        "all of Misthalin in foiling this Zamorakian plot?",
                    ],
                )?;
                this.set_stage(31);
            }
            31 => {
                options(host, this, &["Yes.", "No."])?;
                this.set_stage(503);
            }
            500 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, let's just say if we cannot undo whatever damage",
                        "has been done here the entire land is in grave peril!",
                    ],
                )?;
                this.set_stage(501);
            }
            501 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "So what do you say adventurer? Will you aid me and",
                        "all of Misthalin in foiling this Zamorakian plot?",
                    ],
                )?;
                this.set_stage(31);
            }
            503 => match button {
                1 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &[
                            "Yes, of course. Any threat to Misthalin must be",
                            "neutralised immediately. So what can I do to help?",
                        ],
                    )?;
                    this.set_stage(506);
                }
                2 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &[
                            "HA! NO! You can rot in there for all I care you",
                            "stupid priest! All hail mighty Zamorak! Death to puny",
                            "Misthalin!",
                        ],
                    )?;
                    this.set_stage(504);
                }
                _ => {}
            },
            504 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Oooooh... I knew it was too good to be true... then",
                        "leave me to my fate villain, there's no need to taunt me",
                        "as well as keeping me imprisoned.",
                    ],
                )?;
                this.set_stage(505);
            }
            505 => {
                this.end(host)?;
            }
            506 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, the immediate problem is that I am trapped in this",
                        "cell. I know that the key to free me is nearby, for none",
                        "of the Zamorakians",
                    ],
                )?;
                this.set_stage(507);
            }
            507 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "who imprisoned me here were ever gone for long",
                        "periods of time. Should you find the key however, as",
                        "you may have noticed,",
                    ],
                )?;
                this.set_stage(508);
            }
            508 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "there is a vampire in that coffin over there. I do not",
                        "know how they managed to find it, but it is one of the",
                        "ones that somehow",
                    ],
                )?;
                this.set_stage(509);
            }
            509 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "survived the battle here all those years ago, and is by",
                        "now quite, quite, mad. It has been trapped on this side",
                        "of the river for centuries,",
                    ],
                )?;
                this.set_stage(510);
            }
            510 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "and as those fiendish Zamorakians pointed out to me",
                        "with delight, as a descendant of one of those who",
                        "trapped it here, it will recognise",
                    ],
                )?;
                this.set_stage(511);
            }
            511 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "the smell of my blood should I come anywhere near it.",
                        "It will of course then wake up and kill me, very",
                        "probably slowly and painfully.",
                    ],
                )?;
                this.set_stage(512);
            }
            512 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["Maybe I could kill it somehow then while it is asleep?"],
                )?;
                this.set_stage(513);
            }
            513 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "No adventurer, I do not think it would be wise for you",
                        "to wake it at all. As I say, it is little more than a wild",
                        "animal, and must",
                    ],
                )?;
                this.set_stage(514);
            }
            514 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "be extremely powerful to have survived until today. I",
                        "suspect your best chance would be to incapacitate it",
                        "somehow.",
                    ],
                )?;
                this.set_stage(515);
            }
            515 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Okay, find the key to your cell, and do something about",
                        "the vampire.",
                    ],
                )?;
                this.set_stage(516);
            }
            516 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "When you have done both of those I will be able to",
                        "inspect the damage which those Zamorakians have done",
                        "to the purity of the Salve.",
                    ],
                )?;
                this.set_stage(517);
            }
            517 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Depending on the severity of the damage, I may",
                        "require further assistance from you in restoring its",
                        "purity.",
                    ],
                )?;
                this.set_stage(518);
            }
            518 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["Okay, well first thing's first; let's get you out of here."],
                )?;
                this.set_stage(519);
            }
            519 => {
                let p = player_of(this)?;
                quest(host, &p, QuestCall::SetStage(14))?;
                this.end(host)?;
            }
            600 => {
                say(host, this, Some(F::HalfGuilty), &["No, not yet..."])?;
                this.set_stage(601);
            }
            601 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well don't give up adventurer! That key MUST be",
                        "around here somewhere! I know none of those",
                        "Zamorakians ever got very far from this building!",
                    ],
                )?;
                this.set_stage(602);
            }
            602 => {
                say(host, this, Some(F::HalfGuilty), &["How do you know that?"])?;
                this.set_stage(603);
            }
            603 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "I could hear them laughing about some gullible fool that",
                        "they tricked into killing the guard dog at the",
                        "monument.",
                    ],
                )?;
                this.set_stage(604);
            }
            604 => {
                say(host, this, Some(F::HalfGuilty), &["Oh."])?;
                this.set_stage(605);
            }
            605 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Honestly, what kind of idiot would go around killing",
                        "things just because a stranger told them to? What kind",
                        "of oafish, numb-skulled, dim-witted,",
                    ],
                )?;
                this.set_stage(606);
            }
            606 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["Okay, OKAY, I get the picture!"],
                )?;
                this.set_stage(607);
            }
            607 => {
                this.end(host)?;
            }
            701 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well excellent work adventurer! Unfortunately, as you",
                        "know, I cannot risk waking that vampire in the coffin.",
                    ],
                )?;
                this.set_stage(702);
            }
            702 => {
                let p = player_of(this)?;
                if content::Services::container_contains(host, &p, Container::Inventory, MURKY, 1)?
                {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &[
                            "I have some water from the Salve. It seems to have",
                            "been desecrated though. Do you think you could bless",
                            "it for me?",
                        ],
                    )?;
                    this.set_stage(703);
                } else {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &["Do you have any idea about dealing with vampire?"],
                    )?;
                    this.set_stage(730);
                }
            }
            703 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Yes, good thinking adventurer! Give it to me, I will bless",
                        "it!",
                    ],
                )?;
                this.set_stage(704);
            }
            704 => {
                let p = player_of(this)?;
                let murky = constant(host, MURKY)?;
                if !content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &murky,
                )? {
                    this.end(host)?;
                    return Ok(true);
                }
                if content::Services::container_remove(host, &p, Container::Inventory, &murky)? {
                    let blessed = constant(host, BLESSED)?;
                    content::Services::container_add(host, &p, Container::Inventory, &blessed)?;
                }
                this.end(host)?;
                let dispatch = d::Host::dispatch(host, &p)?;
                dsl::Host::dispatch_message(
                    host,
                    dispatch,
                    d::text("The priest blesses the water for you."),
                )?;
            }
            730 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "well, the water of the salve should still have enough",
                        "power to work against the vampire despite what those",
                        "Zamorakians might have done to it...",
                    ],
                )?;
                this.set_stage(731);
            }
            731 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Maybe you should try and get hold of some from",
                        "somewhere?",
                    ],
                )?;
                this.set_stage(732);
            }
            732 => {
                this.end(host)?;
            }
            800 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Excellent work adventurer! I am free at last! Let me",
                        "ensure that evil vampire is trapped for good. I will",
                        "meet you down by the monument.",
                    ],
                )?;
                this.set_stage(801);
            }
            801 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Look for me down there, I need to assess what damage",
                        "has been done to our holy barrier by those evil",
                        "Zamorakians!",
                    ],
                )?;
                this.set_stage(802);
            }
            802 => {
                let p = player_of(this)?;
                quest(host, &p, QuestCall::SetStage(17))?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
