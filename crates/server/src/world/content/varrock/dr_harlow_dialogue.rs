//! `DrHarlowDialogue` (content/region/misthalin/varrock/dialogue/DrHarlowDialogue.java).
//! Dr Harlow (756), in the Blue Moon Inn: asked about Morgan at Vampire
//! Slayer's stage 10 (to 20), he takes a beer at 20 or 30 (to 30) and hands
//! over a stake, or gives one again at 30 when none is held or banked.
//!
//! Checked against fixtures/dr-harlow-dialogue (oracle/dr-harlow-dialogue),
//! which compiles the class with VampireSlayer under the quest kit's
//! overlay; docs/vampire-slayer.md has the scope. Quest calls are Rune
//! Mysteries' shared service (`rune_mysteries::Host::rune_quest`); the
//! stake dropped when the pack is full is its `ground_create`, at the NPC's
//! location (this module's [`Host`]).
use crate::world::{
    content::{
        self, Container,
        draynor::vampire_slayer::{STAKE, VAMPIRE_SLAYER},
        lumbridge::rune_mysteries::{self as rm, QuestCall, quest_value},
        varrock::gc::{lines, npc, say, select},
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// The call Dr Harlow makes that no shared service answers.
pub trait Host: content::Services {
    /// `npc.getLocation()` of the dialogue's NPC.
    fn harlow_npc_location(&mut self, npc: &Self::Npc) -> Result<Self::Location>;
}

/// `getIds()`: Dr Harlow.
pub const DR_HARLOW: i32 = 756;
/// `ITEMS[1]`: a beer.
pub const BEER: i32 = 1917;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.DrHarlowDialogue",
    topic: "dr-harlow-dialogue",
    live: true,
};

/// `DrHarlowDialogue`, the registered prototype (ClassScanner: `DrHarlowDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DrHarlowDialogue)
}

/// `player.getQuestRepository().getQuest(Quests.VAMPIRE_SLAYER).<call>`.
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, VAMPIRE_SLAYER, call)
}

/// `interpreter.sendItemMessage(id, message)`.
fn item_message<H: content::Host>(host: &mut H, this: &Plugin<H>, id: i32, m: &str) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_item_message_id(host, id, &lines(&[m]))?;
    Ok(())
}

/// `if (!player.getInventory().add(ITEMS[0])) GroundItemManager.create(new
/// GroundItem(ITEMS[0], npc.getLocation(), player))`, then "Dr Harlow hands
/// you a stake." and stage 27.
fn hand_stake<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    let stake = host.constant_item(STAKE, 1)?;
    if !content::Services::container_add(host, p, Container::Inventory, &stake)? {
        let n = this.npc().ok_or(Error::Null)?;
        let at = Host::harlow_npc_location(host, &n)?;
        rm::Host::ground_create(host, p, &stake, &at)?;
    }
    item_message(host, this, STAKE, "Dr Harlow hands you a stake.")?;
    this.set_stage(27);
    Ok(())
}

/// `player.getInventory().contains(1917, 1)`: "Here you go." (20) or "I'll
/// just go and buy one." (2).
fn beer_or_buy<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    if content::Services::container_contains(host, p, Container::Inventory, BEER, 1)? {
        say(host, this, None, &["Here you go."])?;
        this.set_stage(20);
    } else {
        say(host, this, None, &["I'll just go and buy one."])?;
        this.set_stage(2);
    }
    Ok(())
}

/// `DrHarlowDialogue`.
pub struct DrHarlowDialogue;
impl<H: content::Host> PluginBody<H> for DrHarlowDialogue {
    fn class_name(&self) -> &str {
        "DrHarlowDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![DR_HARLOW])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DrHarlowDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        npc(
            host,
            this,
            Some(d::FacialExpression::HalfGuilty),
            &["Buy me a drrink pleassh."],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                if quest(host, &p, QuestCall::Stage)? == 10 {
                    select(
                        host,
                        this,
                        &["No, you've had enough.", "Morgan needs your help!"],
                    )?;
                    to(1);
                } else if quest(host, &p, QuestCall::Stage)? == 20 {
                    beer_or_buy(host, this, &p)?;
                } else if quest(host, &p, QuestCall::Stage)? == 30 {
                    let banked =
                        content::Services::container_contains(host, &p, Container::Bank, STAKE, 1)?;
                    if !banked
                        && !content::Services::container_contains(
                            host,
                            &p,
                            Container::Inventory,
                            STAKE,
                            1,
                        )?
                    {
                        hand_stake(host, this, &p)?;
                        return Ok(true);
                    }
                    beer_or_buy(host, this, &p)?;
                } else {
                    say(host, this, None, &["No, you've had enough."])?;
                    to(2);
                }
            }
            1 => match button {
                1 => {
                    say(host, this, None, &["No, you've had enough."])?;
                    to(2);
                }
                2 => {
                    say(host, this, None, &["Morgan needs your help!"])?;
                    to(5);
                }
                _ => {}
            },
            5 => {
                npc(host, this, None, &["Morgan you shhay..?"])?;
                to(6);
            }
            6 => {
                let l = [
                    "His village is being terrorised by a vampire! He told me",
                    "to ask you about how I can stop it.",
                ];
                say(host, this, None, &l)?;
                to(7);
            }
            7 => {
                let l = [
                    "Buy me a beer... then I'll teash you what you need to",
                    "know...",
                ];
                npc(host, this, None, &l)?;
                to(8);
            }
            8 => {
                let l = ["But this is your friend Morgan we're talking about!"];
                say(host, this, None, &l)?;
                to(9);
            }
            9 => {
                npc(host, this, None, &["Buy ush a drink anyway..."])?;
                to(10);
            }
            10 => {
                quest(host, &p, QuestCall::SetStage(20))?;
                this.end(host)?;
            }
            2 | 30 => this.end(host)?,
            20 => {
                let beer = host.constant_item(BEER, 1)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &beer)? {
                    item_message(host, this, BEER, "You give a beer to Dr Harlow.")?;
                    quest(host, &p, QuestCall::SetStage(30))?;
                    to(21);
                }
            }
            21 => {
                npc(host, this, None, &["Cheersh matey..."])?;
                to(22);
            }
            22 => {
                say(host, this, None, &["So tell me how to kill vampires then."])?;
                to(23);
            }
            23 => {
                let l = [
                    "Yesh Yesh vampires, I was very good at",
                    "killing em once...",
                ];
                npc(host, this, None, &l)?;
                to(24);
            }
            24 => {
                this.send_dialogue(
                    host,
                    Some(&lines(&["Dr Harlow appears to sober up slightly."])),
                )?;
                to(25);
            }
            25 => {
                let l = [
                    "Well you're gonna to need a stake, otherwise he'll just",
                    "regenerate. Yes, you must have a stake to finish it off..",
                    "I just happen to have one with me.",
                ];
                npc(host, this, None, &l)?;
                to(26);
            }
            26 => hand_stake(host, this, &p)?,
            27 => {
                let l = [
                    "You'll need a hammer as well, to drive it in properly,",
                    "your everyday general store hammer will do. One last",
                    "thing... It's wise to carry garlic with you, vampires are",
                    "somewhat weakend if they can smell garlic. Morgan",
                ];
                npc(host, this, None, &l)?;
                to(28);
            }
            28 => {
                let l = [
                    "alwys liked garlic, you should try his house. But",
                    "remember, a vampire is still a dangerous foe!",
                ];
                npc(host, this, None, &l)?;
                to(29);
            }
            29 => {
                say(host, this, None, &["Thank you very much!"])?;
                to(30);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
