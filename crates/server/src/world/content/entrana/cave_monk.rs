//! `CaveMonk` (content/region/misc/entrana/dialogue/CaveMonk.java).
//! The monk (656) at the ladder down to the Entrana dungeon: before Lost
//! City is past stage 10 he sends the player away; after, he warns of the
//! caves below and, if the player takes the risk, drains their prayer to 2
//! (when the Prayer level and the points are above 2) and sends them down
//! (`player.getProperties().setTeleportLocation(DUNGEON)`).
//!
//! Checked against fixtures/cave-monk (oracle/cave-monk); docs/lost-city.md
//! has the scope. Its quest call is `getQuest(LOST_CITY).getStage(player)`
//! through Rune Mysteries' quest service (`rune_mysteries::Host::rune_quest`);
//! the level is the tutors' `getLevel`; [`Host`] has the prayer points and
//! the teleport.
use crate::world::{
    content::{
        self,
        java_plugin::{lines, npc_arg},
        lumbridge::{
            rune_mysteries::{QuestCall, quest_value},
            tutors,
        },
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// The monk's NPC id.
pub const CAVE_MONK: i32 = 656;
/// `Skills.PRAYER`.
pub const PRAYER: i32 = 5;
/// `DUNGEON`: the foot of the ladder.
pub const DUNGEON: [i32; 3] = [2822, 9774, 0];

/// The calls CaveMonk.java makes outside the dialogue library that no
/// shared service answers.
pub trait Host: content::Services {
    /// `player.getSkills().getPrayerPoints()`.
    fn prayer_points(&mut self, player: &NodeHandle) -> Result<f64>;
    /// `player.getSkills().decrementPrayerPoints(amount)`.
    fn decrement_prayer_points(&mut self, player: &NodeHandle, amount: f64) -> Result<()>;
    /// `player.getProperties().setTeleportLocation(location)`.
    fn set_teleport_location(&mut self, player: &NodeHandle, at: [i32; 3]) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misc.entrana.dialogue.CaveMonk",
    topic: "cave-monk",
    live: true,
};

/// `CaveMonk`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CaveMonk)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, x, &lines(l))
}

/// `CaveMonk`.
pub struct CaveMonk;
impl<H: content::Host> PluginBody<H> for CaveMonk {
    fn class_name(&self) -> &str {
        "CaveMonk"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CAVE_MONK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CaveMonk).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        npc_arg(this, args)?;
        let p = player_of(this)?;
        // `quest = getQuest(LOST_CITY)`, then `quest.getStage(player)`.
        match quest_value(host, &p, "LOST_CITY", QuestCall::Stage)? {
            0 | 10 => {
                this.player_lines(host, &lines(&["Hello, what are you doing here?"]))?;
                this.set_stage(100);
            }
            _ => {
                let l = [
                    "Be careful going in there! You are unarmed, and there",
                    "is much evilness lurking down there! The evilness seems",
                    "to block off our contact with our gods,",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button_id: i32) -> Result<bool> {
        let x = Some(F::HalfGuilty);
        match this.stage() {
            100 => {
                // `npc(messages)`: FRIENDLY (OLD_NORMAL past 8591).
                this.npc_lines(host, &lines(&["None of your business."]))?;
                this.set_stage(101);
            }
            101 | 10 => this.end(host)?,
            0 => {
                let l = [
                    "so our prayers seem to have less effect down there. Oh,",
                    "also, you won't be able to come back this way - This",
                    "ladder only goes one way!",
                ];
                npc(host, this, x, &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "The only exit from the caves below is a portal which",
                    "leads only to the deepest wilderness!",
                ];
                npc(host, this, x, &l)?;
                this.set_stage(2);
            }
            2 => {
                let options = [
                    "I don't think I'm strong enough to enter then.",
                    "Well that is a risk I will have to take.",
                ];
                content::java_plugin::options(host, this, "Select an Option", &options)?;
                this.set_stage(3);
            }
            3 => match button_id {
                1 => {
                    say(
                        host,
                        this,
                        x,
                        &["I don't think I'm strong enough to enter then."],
                    )?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, x, &["Well that is a risk I will have to take."])?;
                    this.set_stage(20);
                }
                _ => {}
            },
            20 => {
                let p = player_of(this)?;
                if tutors::Host::skill_level(host, &p, PRAYER)? > 2
                    && Host::prayer_points(host, &p)? > 2.0
                {
                    let level = tutors::Host::skill_level(host, &p, PRAYER)?;
                    Host::decrement_prayer_points(host, &p, f64::from(level - 2))?;
                }
                Host::set_teleport_location(host, &p, DUNGEON)?;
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
