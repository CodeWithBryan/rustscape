//! `PrayerTutorDialogue` (content/region/misthalin/lumbridge/dialogue/PrayerTutorDialogue.java).
//! The Lumbridge prayer tutor (4903): prayer tips (addressed to the player
//! by name) and a menu of bones, each leading back to its menu. It gives no
//! items.
//!
//! Checked against fixtures/prayer-tutor-dialogue (oracle/prayer-tutor-dialogue);
//! docs/lumbridge-tutors.md has the scope. Its one read outside the
//! dialogue library, `player.getUsername()`, is the dialogue host's
//! `username`.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{
        self as d, Arg, FacialExpression as F, Lines, NodeHandle, Plugin, PluginBody, Result, text,
    },
};

/// `NPCs.PRAYER_TUTOR_4903`.
pub const PRAYER_TUTOR: i32 = 4903;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.PrayerTutorDialogue",
    topic: "prayer-tutor-dialogue",
    live: true,
};

/// `PrayerTutorDialogue`, the registered prototype (ClassScanner: `PrayerTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PrayerTutorDialogue)
}

const MENU: [&str; 3] = [
    "I already know about the basic prayers, got any tips?",
    "Tell me about different bones.",
    "Goodbye.",
];

/// `PrayerTutorDialogue`.
pub struct PrayerTutorDialogue;
impl<H: content::Host> PluginBody<H> for PrayerTutorDialogue {
    fn class_name(&self) -> &str {
        "PrayerTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![PRAYER_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, PrayerTutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        j::options(host, this, "Select an Option", &MENU)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => match button {
                1 => {
                    let l = j::lines(&["I already know about the basic prayers, got any tips?"]);
                    j::player(host, this, Some(F::Asking), &l)?;
                    10
                }
                2 => {
                    let l = j::lines(&["Tell me about different bones."]);
                    j::player(host, this, Some(F::HalfAsking), &l)?;
                    20
                }
                3 => {
                    j::player(host, this, Some(F::Friendly), &j::lines(&["Goodbye."]))?;
                    30
                }
                _ => return Ok(true),
            },
            10 => {
                // `"For you " + player.getUsername() + "? Always. There are many"`:
                // the plugin's player field, read before the call; Java string
                // concatenation prints a null name as "null".
                let player = this.player().ok_or(d::Error::Null)?;
                let name = host.username(&player)?;
                let mut first = text("For you ");
                first.extend(name.unwrap_or_else(|| text("null")));
                first.extend(text("? Always. There are many"));
                let rest = [
                    "advantages to using the protection prayers when",
                    "fighting the more dangerous foes. You can protect",
                    "yourself from magic, melee or ranged attacks with these",
                ];
                let mut l = vec![Some(first)];
                l.extend(rest.iter().map(|v| Some(text(v))));
                j::npc(host, this, Some(F::Happy), &Lines::new(l))?;
                11
            }
            11 => {
                j::npc(host, this, Some(F::Happy), &j::lines(&["useful prayers."]))?;
                12
            }
            12 => {
                let l = j::lines(&[
                    "A good prayer to have when venturing into the",
                    "wilderness is protect item. This will protect one of your",
                    "items if you should die there.",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                13
            }
            13 => {
                let l = j::lines(&[
                    "Remember though that venturing into the wilderness is",
                    "a risky business, store your items in a bank before you",
                    "go there so that you don't lose them.",
                ]);
                j::npc(host, this, Some(F::Friendly), &l)?;
                14
            }
            14 => {
                j::options(host, this, "Select an Option", &MENU)?;
                0
            }
            20 => {
                let bones = ["Basic Bones", "Big Bones", "Babydragon Bones", "Goodbye."];
                j::options(host, this, "Select an Option", &bones)?;
                21
            }
            21 => match button {
                1 => {
                    j::item(
                        host,
                        this,
                        526,
                        "Basic bones are left by many creatures such as goblins, monkeys and that sort of thing. They won't get you much when you burry them, but if you do it every time you come across them, it all adds up!",
                    )?;
                    20
                }
                2 => {
                    j::item(
                        host,
                        this,
                        532,
                        "Big bones you can get by killing things like ogres and giants, them being big things and all. They're quite a good boost for your prayer if you are up to fighting the big boys.",
                    )?;
                    220
                }
                3 => {
                    j::item(
                        host,
                        this,
                        536,
                        "If you're feeling adventurous and up to tackling baby dragons, you can get these Baby Dragon bones which are even better than big bones.",
                    )?;
                    20
                }
                4 => {
                    j::player(host, this, Some(F::Friendly), &j::lines(&["Goodbye."]))?;
                    40
                }
                _ => return Ok(true),
            },
            220 => {
                j::item(
                    host,
                    this,
                    532,
                    "You can probably find them in caves and such dark dank places.",
                )?;
                20
            }
            40 | 30 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
