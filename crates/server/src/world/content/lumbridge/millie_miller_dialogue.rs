//! `MillieMillerDialogue`
//! (content/region/misthalin/lumbridge/quest/cooksassistant/MillieMillerDialogue.kt).
//! Millie Miller (3806) of Mill Lane Mill: a greeting, four options (who she
//! is, what the mill is, how to mill flour, the end) and the flour lesson the
//! first three lead to. It sits in the Cook's Assistant folder but reads no
//! quest; it gives nothing.
//!
//! Checked against fixtures/millie-miller-dialogue
//! (oracle/millie-miller-dialogue); docs/millie-miller-dialogue.md has the
//! scope. Its one call outside the dialogue library,
//! `ServerConstants.SERVER_NAME`, is the shared
//! [`content::Services::server_name`], so it has no `Host` of its own.
use crate::world::{
    content,
    dialogue::{
        Arg, FacialExpression as F, Lines, NodeHandle, Plugin, PluginBody, Result, Text, text,
    },
};

/// `MillieMillerDialogue.getIds()`: Millie Miller.
pub const MILLIE_MILLER: i32 = 3806;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.cooksassistant.MillieMillerDialogue",
    topic: "millie-miller-dialogue",
    live: true,
};

/// `MillieMillerDialogue`, the registered prototype (ClassScanner:
/// `MillieMillerDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MillieMillerDialogue)
}

/// A `String...` array of computed lines.
fn computed(values: Vec<Text>) -> Lines {
    Lines::new(values.into_iter().map(Some).collect())
}

/// A `String...` array of literal lines.
fn literal(values: &[&str]) -> Lines {
    computed(values.iter().map(|v| text(v)).collect())
}

/// `before + ServerConstants.SERVER_NAME + after`.
fn named<H: content::Host>(host: &mut H, before: &str, after: &str) -> Result<Text> {
    let mut line = text(before);
    line.extend(content::Services::server_name(host)?);
    line.extend(text(after));
    Ok(line)
}

/// `npc(expression, String...)`: the plugin never stores its NPC, so she
/// speaks as `getIds()[0]` (DialoguePlugin.npc).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, lines: &Lines) -> Result<()> {
    this.npc_expr(host, Some(e), lines).map(drop)
}

/// `player(expression, String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, lines: &[&str]) -> Result<()> {
    this.player_expr(host, Some(e), &literal(lines)).map(drop)
}

/// `MillieMillerDialogue`.
pub struct MillieMillerDialogue;
impl<H: content::Host> PluginBody<H> for MillieMillerDialogue {
    fn class_name(&self) -> &str {
        "MillieMillerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MILLIE_MILLER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MillieMillerDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let l = literal(&[
            "Hello Adventurer. Welcome to Mill Lane Mill. Can I",
            "help you?",
        ]);
        npc(host, this, F::Happy, &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                let options = literal(&[
                    "Who are you?",
                    "What is this place?",
                    "How do I mill flour?",
                    "I'm fine, thanks.",
                ]);
                this.options(host, &options)?;
                1
            }
            1 => match button {
                1 => {
                    player(host, this, F::Asking, &["Who are you?"])?;
                    10
                }
                2 => {
                    player(host, this, F::Asking, &["What is this place?"])?;
                    20
                }
                3 => {
                    player(host, this, F::Asking, &["How do I mill flour?"])?;
                    30
                }
                4 => {
                    player(host, this, F::Neutral, &["I'm fine, thanks."])?;
                    1000
                }
                _ => return Ok(true),
            },
            10 => {
                let l = literal(&[
                    "I'm Miss Millicent Miller the Miller of Mill Lane Mill.",
                    "Our family have been milling flour for generations.",
                ]);
                npc(host, this, F::Friendly, &l)?;
                11
            }
            11 => {
                let l = [
                    "It's a good business to be in. People will always need",
                    "flour.",
                ];
                player(host, this, F::Friendly, &l)?;
                12
            }
            12 | 22 => {
                player(host, this, F::Asking, &["How do I mill flour?"])?;
                30
            }
            20 => {
                let l = computed(vec![
                    text("This is Mill Lane Mill. Millers of the finest flour in"),
                    named(host, "", ", and home to the Miller family for many")?,
                    text("generations"),
                ]);
                npc(host, this, F::Suspicious, &l)?;
                21
            }
            21 => {
                let l = literal(&["We take grain from the field nearby and mill into flour."]);
                npc(host, this, F::Happy, &l)?;
                22
            }
            30 => {
                let l = computed(vec![
                    text("Making flour is pretty easy. First of all you need to"),
                    text("get some grain. You can pick some from wheat fields."),
                    text("There is one just outside the Mill, but there are many"),
                    named(
                        host,
                        "others scattered across ",
                        ". Feel free to pick wheat",
                    )?,
                ]);
                npc(host, this, F::Friendly, &l)?;
                31
            }
            31 => {
                let l = literal(&[
                    "from our field! There always seems to be plenty of",
                    "wheat there.",
                ]);
                npc(host, this, F::Friendly, &l)?;
                32
            }
            32 => {
                player(host, this, F::Asking, &["Then I bring my wheat here?"])?;
                33
            }
            33 => {
                let l = computed(vec![
                    named(
                        host,
                        "Yes, or one of the other mills in ",
                        ". They all work",
                    )?,
                    text("the same way. Just take your grain to the top floor of"),
                    text("the mill (up two ladders, there are three floors including"),
                    text("this one) and then place some grain in to the hopper."),
                ]);
                npc(host, this, F::Friendly, &l)?;
                34
            }
            34 => {
                let l = literal(&[
                    "Then you need to start the grinding process by pulling",
                    "the hopper lever. You can add more grain, but each",
                    "time you add grain you have to pul the hopper lever",
                    "again.",
                ]);
                npc(host, this, F::Happy, &l)?;
                35
            }
            35 => {
                player(host, this, F::Asking, &["So where does the flour go then?"])?;
                36
            }
            36 => {
                let l = literal(&[
                    "The flour appears in this room here, you'll need a pot",
                    "to put the flour into. One pot will hold the flour made",
                    "by one load of grain",
                ]);
                npc(host, this, F::Suspicious, &l)?;
                37
            }
            37 => {
                let l = literal(&[
                    "And that's it! You now have some pots of finely ground",
                    "flour of the highest quality. Ideal for making tasty cakes",
                    "or delicous bread. I'm not a cook so you'll have to ask a",
                    "cook to ind out how to bake things.",
                ]);
                npc(host, this, F::Happy, &l)?;
                38
            }
            38 => {
                player(host, this, F::Happy, &["Great! Thanks for your help."])?;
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
