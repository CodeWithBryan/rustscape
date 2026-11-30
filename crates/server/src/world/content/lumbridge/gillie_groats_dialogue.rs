//! `GillieGroatsDialogue`
//! (content/region/misthalin/lumbridge/quest/cooksassistant/GillieGroatsDialogue.kt).
//! Gillie Groats (3807), the milkmaid in the cow field north of Lumbridge:
//! a greeting, three options (who she is, how to milk a cow, the end) and,
//! when CowMilkingPlugin opens her with two arguments
//! (`open(3807, true, true)`: a dairy cow milked without a bucket or a
//! pail), her laughing lesson instead. It sits in the Cook's Assistant
//! folder but reads no quest; it gives nothing.
//!
//! Checked against fixtures/gillie-groats-dialogue
//! (oracle/gillie-groats-dialogue); docs/gillie-groats-dialogue.md has the
//! scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own.
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `GillieGroatsDialogue.getIds()`: Gillie Groats.
pub const GILLIE_GROATS: i32 = 3807;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.cooksassistant.GillieGroatsDialogue",
    topic: "gillie-groats-dialogue",
    live: true,
};

/// `GillieGroatsDialogue`, the registered prototype (ClassScanner:
/// `GillieGroatsDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GillieGroatsDialogue)
}

/// `npc(expression, String...)`: the plugin never stores its NPC, so she
/// speaks as `getIds()[0]` (DialoguePlugin.npc).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, lines: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(e), &content::java_plugin::lines(lines))
        .map(drop)
}

/// `player(expression, String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, lines: &[&str]) -> Result<()> {
    this.player_expr(host, Some(e), &content::java_plugin::lines(lines))
        .map(drop)
}

/// `GillieGroatsDialogue`.
pub struct GillieGroatsDialogue;
impl<H: content::Host> PluginBody<H> for GillieGroatsDialogue {
    fn class_name(&self) -> &str {
        "GillieGroatsDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GILLIE_GROATS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GillieGroatsDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `if (args.size == 2) milk = true`: CowMilkingPlugin's
        // `open(3807, true, true)`; Talk-to passes one argument, the NPC.
        if args.len() == 2 {
            let l = ["Tee hee! You've never milked a cow before, have you?"];
            npc(host, this, F::Laugh, &l)?;
            this.set_stage(100);
            return Ok(true);
        }
        let l = ["Hello, I'm Gillie the Milkmaid. What can I do for you?"];
        npc(host, this, F::Happy, &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                let options = [
                    "Who are you?",
                    "Can you tell me how to milk a cow?",
                    "I'm fine, thanks.",
                ];
                this.options(host, &content::java_plugin::lines(&options))?;
                1
            }
            1 => match button {
                1 => {
                    let l = [
                        "My name's Gillie Groats. My father is a farmer and I",
                        "milk the cows for him.",
                    ];
                    npc(host, this, F::Happy, &l)?;
                    10
                }
                2 => {
                    let l = ["So how do you get milk from a cow then?"];
                    player(host, this, F::Asking, &l)?;
                    20
                }
                3 => {
                    player(host, this, F::Neutral, &["I'm fine, thanks."])?;
                    1000
                }
                _ => return Ok(true),
            },
            10 => {
                let l = ["Do you have any buckets of milk spare?"];
                player(host, this, F::Asking, &l)?;
                11
            }
            11 => {
                let l = [
                    "I'm afraid not. We need all of our milk to sell to",
                    "market, but you can milk the cow yourself if you need",
                    "milk.",
                ];
                npc(host, this, F::Suspicious, &l)?;
                12
            }
            12 => {
                player(host, this, F::Happy, &["Thanks."])?;
                1000
            }
            20 => {
                let l = [
                    "It's very easy. First you need an empty bucket to hold",
                    "the milk.",
                ];
                npc(host, this, F::Friendly, &l)?;
                21
            }
            21 => {
                let l = [
                    "Then find a dairy cow to milk - you can't milk just",
                    "any cow.",
                ];
                npc(host, this, F::Friendly, &l)?;
                22
            }
            22 => {
                player(host, this, F::Asking, &["How do I find a dairy cow?"])?;
                23
            }
            23 => {
                let l = [
                    "They are easy to spot - they are dark brown and",
                    "white, unlike beef cows, which are light brown and white.",
                    "We also tether them to a post to stop them wandering",
                    "around all over the place.",
                ];
                npc(host, this, F::Friendly, &l)?;
                24
            }
            24 => {
                let l = ["There are a couple very near, in this field."];
                npc(host, this, F::Friendly, &l)?;
                25
            }
            25 => {
                let l = [
                    "Then just milk the cow and your bucket will fill with",
                    "tasty, nutritious milk.",
                ];
                npc(host, this, F::Happy, &l)?;
                1000
            }
            100 => {
                let l = ["Erm... No. How could you tell?"];
                player(host, this, F::Asking, &l)?;
                101
            }
            101 => {
                let l = [
                    "Because you're spilling milk all over the floor. What a",
                    "waste ! You need something to hold the milk.",
                ];
                npc(host, this, F::Laugh, &l)?;
                102
            }
            102 => {
                let l = [
                    "Ah yes, I really should have guessed that one, shouldn't",
                    "I?",
                ];
                player(host, this, F::Neutral, &l)?;
                103
            }
            103 => {
                let l = [
                    "You're from the city, aren't you... Try it again with an",
                    "empty bucket.",
                ];
                npc(host, this, F::Laugh, &l)?;
                104
            }
            104 => {
                player(host, this, F::Neutral, &["Right, I'll do that."])?;
                1000
            }
            1000 => {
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
