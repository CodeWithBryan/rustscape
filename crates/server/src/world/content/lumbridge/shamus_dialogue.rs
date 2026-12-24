//! `ShamusDialogue` (content/region/misthalin/lumbridge/quest/lostcity/ShamusDialogue.kt).
//! Shamus the leprechaun (654), who shows himself when a player chops his
//! tree (`ShamusTreeListener`): at Lost City stage 10 the way to Zanaris and
//! the Dramen staff, his disappearance and stage 20; at any other stage a
//! jibe. The stage band is read on every Continue, not at the greeting.
//!
//! Checked against fixtures/shamus-dialogue (oracle/shamus-dialogue);
//! docs/lost-city.md has the scope. Its quest calls are ContentAPI
//! `getQuestStage`/`setQuestStage` through Rune Mysteries' quest service
//! (`rune_mysteries::Host::rune_quest`); [`Host`] has the listener's static
//! Shamus.
use crate::world::{
    content::{
        self,
        global::tool_leprechaun_dialogue::{npcl, playerl},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.SHAMUS_654`.
pub const SHAMUS: i32 = 654;
/// `Quests.LOST_CITY`.
const LOST_CITY: &str = "LOST_CITY";

/// The call ShamusDialogue.kt makes outside the dialogue library.
pub trait Host: content::Services {
    /// `ShamusTreeListener.disappearShamus()`: the listener's static Shamus
    /// NPC made invisible.
    fn disappear_shamus(&mut self) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.lostcity.ShamusDialogue",
    topic: "shamus-dialogue",
    live: true,
};

/// `ShamusDialogue`, the registered prototype (ClassScanner: `ShamusDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ShamusDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `end().also { ShamusTreeListener.disappearShamus() }`.
fn disappear<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    this.end(host)?;
    Host::disappear_shamus(host)
}

/// `ShamusDialogue`.
pub struct ShamusDialogue;
impl<H: content::Host> PluginBody<H> for ShamusDialogue {
    fn class_name(&self) -> &str {
        "ShamusDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SHAMUS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ShamusDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[d::Arg<H>]) -> Result<bool> {
        npcl(
            host,
            this,
            F::Annoyed,
            "Ay yer big elephant! Yer've caught me, to be sure! What would an elephant like yer be wanting wid ol' Shamus then?",
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = player_of(this)?;
        let band = quest_value(host, &p, LOST_CITY, QuestCall::ApiStage)?;
        // `when (stage++)`: the old stage picks the step.
        let step = this.stage();
        this.set_stage(step.wrapping_add(1));
        let n = |host: &mut H, x: F, m: &str| npcl(host, this, x, m);
        let me = |host: &mut H, x: F, m: &str| playerl(host, this, x, m);
        match band {
            0 => match step {
                0 => me(host, F::Thinking, "I'm not sure.")?,
                1 => n(
                    host,
                    F::Annoyed,
                    "Well you'll have to be catchin' me again when yer are, elephant!",
                )?,
                2 => disappear(host, this)?,
                _ => {}
            },
            10 => match step {
                0 => me(host, F::Neutral, "I want to find Zanaris.")?,
                1 => n(
                    host,
                    F::Neutral,
                    "Zanaris is it now? Well well well... Yer'll be needing to be going to that funny little shed out there in the swamp, so you will.",
                )?,
                2 => me(
                    host,
                    F::Thinking,
                    "...but... I thought... Zanaris was a city?",
                )?,
                3 => n(host, F::Happy, "Aye that it is!")?,
                4 => me(host, F::Thinking, "...How does it fit in a shed then?")?,
                5 => n(
                    host,
                    F::Laugh,
                    "Ah yer stupid elephant! The city isn't IN the shed! The doorway to the shed is being a portal to Zanaris, so it is.",
                )?,
                6 => me(
                    host,
                    F::HalfThinking,
                    "So I just walk into the shed and end up in Zanaris then?",
                )?,
                7 => n(
                    host,
                    F::Neutral,
                    "Oh, was I fergetting to say? Yer need to be carrying a Dramenwood staff to be getting there! Otherwise Yer'll just be ending up in the shed.",
                )?,
                8 => me(host, F::Asking, "So where would I get a staff?")?,
                9 => n(
                    host,
                    F::Neutral,
                    "Dramenwood staffs are crafted from branches of the Dramen tree, so they are. I hear there's a Dramen tree over on the island of Entrana in a cave.",
                )?,
                10 => n(
                    host,
                    F::HalfThinking,
                    "or some such. There would be probably be a good place for an elephant like yer to be starting looking I reckon.",
                )?,
                11 => n(
                    host,
                    F::Neutral,
                    "The monks are running a ship from Port Sarim to Entrana, I hear too. Now leave me alone yer elephant!",
                )?,
                12 => {
                    disappear(host, this)?;
                    let lines =
                        content::java_plugin::lines(&["The leprechaun magically disappears."]);
                    this.send_dialogue(host, Some(&lines))?;
                    quest_value(host, &p, LOST_CITY, QuestCall::ApiSetStage(20))?;
                }
                _ => {}
            },
            _ => match step {
                0 => me(host, F::Thinking, "I'm not sure.")?,
                1 => {
                    let pronoun = if d::Host::is_male(host, &p)? {
                        "he"
                    } else {
                        "she"
                    };
                    let m = format!(
                        "HA! Look at yer! Look at the stupid elephant who tries to go catching a leprechaun when {pronoun} don't even be knowing what {pronoun} wants!"
                    );
                    n(host, F::Annoyed, &m)?;
                }
                2 => disappear(host, this)?,
                _ => {}
            },
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
