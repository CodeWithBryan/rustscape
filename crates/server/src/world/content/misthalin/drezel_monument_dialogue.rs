//! `DrezelMonumentDialogue` (content/region/misthalin/quest/priestinperil/DrezelMonumentDialogue.java).
//! Drezel at the monument below the Paterdomus temple (7707), and the Priest
//! in Peril stages he drives there: the damage to the Salve explained (stage
//! 17 to 18), the fifty essence counted in (`priest-in-peril:rune`) and the
//! quest finished with the Wolfbane dagger (18), the warning about Morytania
//! (100, once: the saved `talkedDrezel`), then the Nature Spirit greeting.
//!
//! Checked against fixtures/drezel-monument-dialogue
//! (oracle/drezel-monument-dialogue compiles it unchanged with the
//! PriestInPeril quest class under the quest kit's overlay;
//! docs/priest-in-peril.md). Quest calls are the quest framework's
//! (`rune_mysteries::Host::rune_quest`); the attributes and the saved flag
//! are `priest_in_peril_option_plugin::Host`. Nature Spirit's stages 6 to 99
//! and the greeting's second option open Nature Spirit's NSDrezelDialogue
//! (world::content::morytania::nature_spirit_files, its own corpus).
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::{
            priest_in_peril::PRIEST_IN_PERIL, priest_in_peril_option_plugin::Host as Names,
        },
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl as dsl,
};

/// `getIds()`: `NPCs.DREZEL_7707`.
pub const DREZEL: i32 = 7707;
/// `ITEMS`: rune essence and pure essence.
pub const PLAIN: i32 = 1436;
pub const PURE: i32 = 7936;
/// The essence still needed (a game attribute, 50 when unset).
pub const RUNE: &str = "priest-in-peril:rune";
/// Nature Spirit's Quests constant.
pub const NATURE_SPIRIT: &str = "NATURE_SPIRIT";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.quest.priestinperil.DrezelMonumentDialogue",
    topic: "drezel-monument-dialogue",
    live: true,
};

/// `DrezelMonumentDialogue`, the registered prototype (ClassScanner: `DrezelMonumentDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DrezelMonumentDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, x, &lines(l))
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

/// `DrezelMonumentDialogue`.
pub struct DrezelMonumentDialogue;

impl<H: content::Host> PluginBody<H> for DrezelMonumentDialogue {
    fn class_name(&self) -> &str {
        "DrezelMonumentDialogue"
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
        Plugin::new(host, player, DrezelMonumentDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if quest(host, &p, QuestCall::Stage)? == 17 {
            let first = format!(
                "Ah, {}. I see you finally made it down here.",
                username(host, &p)?
            );
            let l = [
                first.as_str(),
                "Things are worse than I feared. I'm not sure if I will",
                "be able to repair the damage.",
            ];
            npc(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(900);
            return Ok(true);
        }
        if quest(host, &p, QuestCall::Stage)? == 18 {
            let inv = Container::Inventory;
            if content::Services::container_contains(host, &p, inv, PLAIN, 1)?
                || content::Services::container_contains(host, &p, inv, PURE, 1)?
            {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["I brought you some Rune Essence."],
                )?;
                this.set_stage(100);
            } else {
                let l = ["How many more essence do I need to bring you?"];
                say(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(120);
            }
            return Ok(true);
        }
        if quest(host, &p, QuestCall::Stage)? == 100 && !Names::pip_talked_drezel(host, &p)? {
            let l = ["So can I pass through that barrier now?"];
            say(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(400);
            return Ok(true);
        }
        let nature = quest_value(host, &p, NATURE_SPIRIT, QuestCall::Stage)?;
        if nature <= 5 {
            let l = [
                "Greetings again adventurer, How go your travels in",
                "Morytania? Is it as evil as I have heard?",
            ];
            npc(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(420);
        } else if quest_value(host, &p, NATURE_SPIRIT, QuestCall::Stage)? < 100 {
            // openDialogue(player, new NSDrezelDialogue(), npc).
            let npc = this.npc().ok_or(Error::Null)?;
            let file = content::morytania::nature_spirit_files::drezel();
            dsl::api::open_dialogue(host, &p, &dsl::Dialogue::File(file), &[d::Arg::Npc(npc)])?;
        } else {
            let line = d::text("I heard you finished your quest with Filliman! Great work!");
            this.npcl(host, Some(F::Neutral), Some(&line))?;
            this.set_stage(d::END_DIALOGUE);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // final Quest quest = getQuest(PRIEST_IN_PERIL): the player read first.
        let p = player_of(this)?;
        match this.stage() {
            400 => {
                let first = format!(
                    "Ah, {}. For all the assistance you have given",
                    username(host, &p)?
                );
                let l = [
                    first.as_str(),
                    "both myself and Misthalin in your actions, I cannot let",
                    "you pass without warning you.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(401);
            }
            401 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Morytania is an evil land, filled with creatures and",
                        "monsters more terrifying than any you have yet",
                        "encountered. Although I will pray for you",
                    ],
                )?;
                this.set_stage(402);
            }
            402 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "you should take some basic precautions before heading",
                        "over the Salve into it. The first place you will come",
                        "across is the Werewolf trading post.",
                    ],
                )?;
                this.set_stage(403);
            }
            403 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "In many ways Werewolves are like you and me, except",
                        "never forget that they are evil vicious beasts at heart.",
                        "The dagger I have given you is named 'Wolfbane'",
                    ],
                )?;
                this.set_stage(404);
            }
            404 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "and it is a holy relic that prevents the werewolf people from",
                        "changing form, I suggest if you battle with them",
                        "that you keep it always equipped, for their",
                    ],
                )?;
                this.set_stage(405);
            }
            405 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "wolf form is incredibly powerful, and would savage you",
                        "very quickly. Please adventurer, promise me this: I",
                        "should hate for you to die foolishly.",
                    ],
                )?;
                this.set_stage(406);
            }
            406 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Okay, I will keep it equipped whenever I fight",
                        "werwolves.",
                    ],
                )?;
                this.set_stage(407);
            }
            407 => {
                Names::pip_set_talked_drezel(host, &p, true)?;
                this.end(host)?;
            }
            420 => {
                let l = [
                    "Well, I'm going to look around a bit more.",
                    "Is there anything else interesting to do around here?",
                ];
                this.options(host, &lines(&l))?;
                this.set_stage(421);
            }
            421 => match button {
                1 => {
                    let line = d::text("Well, I'm going to look around a bit more.");
                    this.playerl(host, Some(F::Friendly), Some(&line))?;
                    this.set_stage(422);
                }
                2 => {
                    let line = d::text("Is there anything else interesting to do around here?");
                    this.playerl(host, Some(F::HalfThinking), Some(&line))?;
                    this.set_stage(425);
                }
                _ => {}
            },
            422 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, that sounds like a good idea. Don't get into any",
                        "trouble though!",
                    ],
                )?;
                this.set_stage(423);
            }
            423 => {
                this.end(host)?;
            }
            425 => {
                let line = d::text(
                    "Well, not a great deal... but there is something you can do for me if you're interested. Though it is quite dangerous.",
                );
                this.npcl(host, Some(F::HalfThinking), Some(&line))?;
                this.set_stage(426);
            }
            426 => {
                this.end(host)?;
                // player.getDialogueInterpreter().open(new NSDrezelDialogue(), npc), then handle(0, 0).
                let npc = this.npc().ok_or(Error::Null)?;
                let interpreter = d::Host::interpreter(host, &p)?.ok_or(Error::Null)?;
                let file = content::morytania::nature_spirit_files::drezel();
                interpreter.open_file(host, Some(&file), &[d::Arg::Npc(npc)])?;
                let interpreter = d::Host::interpreter(host, &p)?.ok_or(Error::Null)?;
                interpreter.handle(host, 0, 0)?;
            }
            120 => {
                let runes = Names::pip_game_attribute_int(host, &p, RUNE, 50)?;
                let line = format!("I need {runes} more.");
                npc(host, this, Some(F::HalfGuilty), &[&line])?;
                this.set_stage(121);
            }
            121 => {
                this.end(host)?;
            }
            100 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["Quickly, give it to me!"],
                )?;
                this.set_stage(101);
            }
            101 => {
                let plain = constant(host, PLAIN)?;
                let pure = constant(host, PURE)?;
                let mut amt = if content::Services::container_contains(
                    host,
                    &p,
                    Container::Inventory,
                    PLAIN,
                    1,
                )? {
                    dsl::Host::inventory_amount(host, &p, &plain)?
                } else {
                    dsl::Host::inventory_amount(host, &p, &pure)?
                };
                let id = if content::Services::container_contains(
                    host,
                    &p,
                    Container::Inventory,
                    PLAIN,
                    1,
                )? {
                    PLAIN
                } else {
                    PURE
                };
                let given = dsl::Host::new_item_amount(host, id, amt)?;
                content::Services::container_remove(host, &p, Container::Inventory, &given)?;
                let runes = Names::pip_game_attribute_int(host, &p, RUNE, 50)?;
                if runes > amt {
                    amt = runes.wrapping_sub(amt);
                }
                if amt > runes {
                    amt = 0;
                }
                if amt == runes {
                    amt = amt.wrapping_sub(runes);
                }
                if amt < 0 {
                    amt = 0;
                }
                Names::pip_game_set_attribute_int(host, &p, "/save:priest-in-peril:rune", amt)?;
                if Names::pip_game_attribute_int(host, &p, RUNE, 50)? <= 0 {
                    let l = [
                        "Excellent! That should do it! I will bless these stones",
                        "and place them within the well, and Misthalin should be",
                        "protected once more!",
                    ];
                    npc(host, this, Some(F::Happy), &l)?;
                    this.set_stage(152);
                } else {
                    this.end(host)?;
                }
            }
            152 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Please take this dagger; it has been handed down within",
                        "my family for generations and is filled with the power of",
                        "Saradomin. You will find that",
                    ],
                )?;
                this.set_stage(153);
            }
            153 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "it has the power to prevent werewolves from adopting",
                        "their wolf form in combat as long as you have it",
                        "equipped.",
                    ],
                )?;
                this.set_stage(154);
            }
            154 => {
                quest(host, &p, QuestCall::Finish)?;
                this.end(host)?;
            }
            900 => {
                say(host, this, Some(F::HalfGuilty), &["Why, what happened?"])?;
                this.set_stage(901);
            }
            901 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "From what I can tell, after you killed the guard dog",
                        "who protected the entrance to the monuments, those",
                        "Zamorakians forced the door into the main chamber",
                    ],
                )?;
                this.set_stage(902);
            }
            902 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "and have used some kind of evil potion upon the well",
                        "which leads to the source of the river Salve. As they",
                        "have done this at the very mouth of the river",
                    ],
                )?;
                this.set_stage(903);
            }
            903 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "it will spread along the entire river, disrupting the",
                        "blessing placed upon it and allowing the evil creatures of",
                        "Morytania to invade at their leisure.",
                    ],
                )?;
                this.set_stage(904);
            }
            904 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &["What can we do to prevent that?"],
                )?;
                this.set_stage(905);
            }
            905 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, as you can see, I have placed a holy barrier on",
                        "the entrance to this room from the South, but it is not",
                        "very powerful and required me to remain",
                    ],
                )?;
                this.set_stage(906);
            }
            906 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "here focussing upon it to keep it intact. Should an",
                        "attack come, they would be able to breach this defence",
                        "very quickly indeed. What we need to do is",
                    ],
                )?;
                this.set_stage(907);
            }
            907 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "find some kind of way of removing or counteracting the",
                        "evil magic that has been put into the river source at the",
                        "well, so that the river will flow pure once again.",
                    ],
                )?;
                this.set_stage(908);
            }
            908 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Couldn't you bless the river to purify it? Like you did",
                        "with the water I took from the well?",
                    ],
                )?;
                this.set_stage(909);
            }
            909 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "No, that would not work, the power I have from",
                        "Saradomin is not great enough to cleanse an entire",
                        "river of this foul Zamorakian pollutant.",
                    ],
                )?;
                this.set_stage(910);
            }
            910 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "I have only one idea how we could possibly cleanse the",
                        "river.",
                    ],
                )?;
                this.set_stage(911);
            }
            911 => {
                say(host, this, Some(F::HalfGuilty), &["What's that?"])?;
                this.set_stage(912);
            }
            912 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "I have heard rumours recently that Mages have found",
                        "some secret ore that absorbs magic into it and allows",
                        "them to create runes.",
                    ],
                )?;
                this.set_stage(913);
            }
            913 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Should you be able to collect enough of this ore, it is",
                        "possible it will soak up the evil potion that has been",
                        "poured into the river, and purify it.",
                    ],
                )?;
                this.set_stage(914);
            }
            914 => {
                say(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Kind of like a filter? Okay, I guess it's worth a try.",
                        "How many should I get?",
                    ],
                )?;
                this.set_stage(915);
            }
            915 => {
                npc(
                    host,
                    this,
                    Some(F::HalfGuilty),
                    &[
                        "Well, I have no knowledge of these ores other than",
                        "speculation and gossip, but if the things I hear are true",
                        "around fifty should be sufficient for the task.",
                    ],
                )?;
                this.set_stage(916);
            }
            916 => {
                quest(host, &p, QuestCall::SetStage(18))?;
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
