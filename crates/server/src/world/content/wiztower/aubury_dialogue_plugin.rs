//! `WizardTowerPlugin.AuburyDialoguePlugin`
//! (content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java).
//! Aubury (553), Varrock's rune shop keeper: the shop (`npc.openShop`), the
//! Skillcape of Runecrafting for a master (`Skillcape.isMaster`,
//! `Skillcape.purchase`); Rune Mysteries' stages (30: the research package
//! taken, stage 40; 40: the notes given, stage 50; 50: the reminder, and
//! the notes again when lost); after the quest the essence mine teleport
//! (`EssenceTeleport.teleport`).
//!
//! The class is not scanned: WizardTowerPlugin's `newInstance` registers it
//! (`ClassScanner.definePlugin(new AuburyDialoguePlugin())`), so
//! [`DEFINED_BY`] names WizardTowerPlugin.
//!
//! Checked against fixtures/aubury-dialogue-plugin
//! (oracle/aubury-dialogue-plugin), which compiles WizardTowerPlugin with
//! the original Quest, QuestRepository and RuneMysteries under the quest
//! kit's overlay; docs/rune-mysteries.md has the scope.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{self as rm, QuestCall, RUNE_MYSTERIES, quest_value},
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `AuburyDialoguePlugin.NPC_IDS`: Aubury.
pub const AUBURY: i32 = 553;
/// The class's item fields.
pub const PACKAGE: i32 = 290;
pub const NOTES: i32 = 291;
/// `Skills.RUNECRAFTING`.
pub const RUNECRAFTING: i32 = 20;
/// The three-option interface (`case 230` in stage 1).
pub const OPTIONS_3: i32 = 230;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.wiztower.handlers.WizardTowerPlugin$AuburyDialoguePlugin",
    topic: "aubury-dialogue-plugin",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin).
pub const DEFINED_BY: &str = "content.region.misthalin.wiztower.handlers.WizardTowerPlugin";

/// `AuburyDialoguePlugin`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AuburyDialoguePlugin)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn tell<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn item<H: content::Host>(host: &mut H, id: i32) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, 1)
}
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container, id: i32) -> Result<bool> {
    let item = item(host, id)?;
    content::Services::container_contains_item(host, p, c, &item)
}
/// `if (!player.getInventory().add(item)) GroundItemManager.create(new
/// GroundItem(item, player.getLocation(), player))`.
fn give<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<()> {
    let item = item(host, id)?;
    if !content::Services::container_add(host, p, Container::Inventory, &item)? {
        let location = crate::world::dialogue_dsl::Host::location(host, p)?.ok_or(Error::Null)?;
        rm::Host::ground_create(host, p, &item, &location)?;
    }
    Ok(())
}
fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, RUNE_MYSTERIES, QuestCall::Stage)
}
/// `npc.openShop(player); end();`.
fn shop<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    let n = this.npc().ok_or(Error::Null)?;
    content::Services::open_shop(host, &n, p)?;
    this.end(host)
}

const THANKS: [&str; 4] = [
    "My gratitude to you adventurer for bringing me these",
    "research notes. I notice that you brought the head",
    "wizard a special talisman that was the key to our finally",
    "unlocking the puzzle.",
];

/// `AuburyDialoguePlugin`.
pub struct AuburyDialoguePlugin;

impl AuburyDialoguePlugin {
    /// Stage 0: the branch for the quest's stage.
    fn first<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        if stage(host, p)? == 30 {
            let l = [
                "Yes please!",
                "Oh, it's a rune shop. No thank you, then.",
                "I have been sent here with a package for you.",
            ];
            options(host, this, &l)?;
            this.set_stage(800);
            return Ok(());
        }
        if stage(host, p)? == 40 {
            // The handle's copy spells "speical".
            let l = [
                THANKS[0],
                THANKS[1],
                "wizard a speical talisman that was the key to our finally",
                THANKS[3],
            ];
            npc(host, this, &l)?;
            this.set_stage(900);
            return Ok(());
        }
        if stage(host, p)? == 50 {
            let l = [
                "I suggest you take those research notes of mine back",
                "to the head wizard at the Wizards' Tower.",
            ];
            npc(host, this, &l)?;
            this.set_stage(950);
            return Ok(());
        }
        if quest_value(host, p, RUNE_MYSTERIES, QuestCall::RepositoryIsComplete)? == 0 {
            options(
                host,
                this,
                &["Yes please!", "Oh, it's a rune shop. No thank you, then."],
            )?;
            this.set_stage(100);
        } else {
            let l = [
                "Yes, please.",
                "No thanks.",
                "Can you teleport me to the rune essence?",
            ];
            options(host, this, &l)?;
            this.set_stage(1);
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for AuburyDialoguePlugin {
    fn class_name(&self) -> &str {
        "AuburyDialoguePlugin"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![AUBURY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AuburyDialoguePlugin).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if stage(host, &p)? == 40 {
            npc(host, this, &THANKS)?;
            this.set_stage(900);
            return Ok(true);
        }
        if rm::Host::skillcape_master(host, &p, RUNECRAFTING)? {
            options(
                host,
                this,
                &["Can I buy a Skillcape of Runecrafting?", "Something else"],
            )?;
            this.set_stage(450);
        } else {
            npc(host, this, &["Do you want to buy some runes?"])?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, interface: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let next = match this.stage() {
            0 => {
                self.first(host, this, &p)?;
                return Ok(true);
            }
            900 => {
                let l = [
                    "Combined with the information I had already collated",
                    "regarding the Rune Essence, I think we have finally",
                    "unlocked the power to",
                ];
                npc(host, this, &l)?;
                901
            }
            901 => {
                let l = [
                    "...no. I am getting ahead of myself. Please take this",
                    "summary of my research back to the head wizard at",
                    "the Wizards' Tower. I trust his judgement on whether",
                    "to let you in on our little secret or not.",
                ];
                npc(host, this, &l)?;
                902
            }
            902 => {
                quest_value(host, &p, RUNE_MYSTERIES, QuestCall::SetStage(50))?;
                give(host, &p, NOTES)?;
                tell(host, this, &["Aubury gives you his research notes."])?;
                903
            }
            950 => {
                if !holds(host, &p, Container::Bank, NOTES)?
                    && !holds(host, &p, Container::Inventory, NOTES)?
                {
                    say(host, this, &["I can't... I lost them..."])?;
                    this.set_stage(955);
                    return Ok(true);
                }
                say(host, this, &["Ok then, I will do that."])?;
                951
            }
            951 => {
                let l = [
                    "Unless you were talking to me because you wished to",
                    "buy some runes?",
                ];
                npc(host, this, &l)?;
                952
            }
            952 => {
                options(
                    host,
                    this,
                    &["Yes please!", "Oh, it's a rune shop. No thank you, then."],
                )?;
                100
            }
            955 => {
                let l = [
                    "Well, luckily I have duplicates. It's a good thing they",
                    "are written in code, I would not want the wrong kind",
                    "of person to get access to the information contained",
                    "within.",
                ];
                npc(host, this, &l)?;
                956
            }
            956 => {
                give(host, &p, NOTES)?;
                tell(host, this, &["Aubury gives you his research notes."])?;
                957
            }
            800 => match button {
                1 => {
                    shop(host, this, &p)?;
                    return Ok(true);
                }
                2 => {
                    say(host, this, &["Oh, it's a rune shop. No thank you, then."])?;
                    105
                }
                3 => {
                    let l = [
                        "I have been sent here with a package for you. It's from ",
                        "the head wizard at the Wizards' Tower.",
                    ];
                    say(host, this, &l)?;
                    801
                }
                _ => return Ok(true),
            },
            801 => {
                let l = [
                    "I have been sent here with a package for you. It's from ",
                    "the head wizard at the Wizards' Tower.",
                ];
                say(host, this, &l)?;
                802
            }
            802 => {
                let l = [
                    "Really? But... surely he can't  have..? Please, let me",
                    "have it, it must be extremely important for him to have",
                    "sent a stranger.",
                ];
                npc(host, this, &l)?;
                803
            }
            803 => {
                if !holds(host, &p, Container::Inventory, PACKAGE)? {
                    let l = [
                        "Uh... yeah... about that... I kind of don't have it with",
                        "me...",
                    ];
                    say(host, this, &l)?;
                    this.set_stage(804);
                    return Ok(true);
                }
                tell(host, this, &["You hand Aubury the research package."])?;
                807
            }
            804 => {
                let l = [
                    "What kind of person tells me theyhave a delivery for",
                    "me, but not with them? Honestly.",
                ];
                npc(host, this, &l)?;
                805
            }
            805 => {
                npc(host, this, &["Come back when you do."])?;
                806
            }
            807 => {
                let package = item(host, PACKAGE)?;
                if !content::Services::container_remove(host, &p, Container::Inventory, &package)? {
                    return Ok(true);
                }
                quest_value(host, &p, RUNE_MYSTERIES, QuestCall::SetStage(40))?;
                let l = [
                    "This... this is incredible. Please, give me a few moments",
                    "to quickly look over this, and then talk to me again.",
                ];
                npc(host, this, &l)?;
                808
            }
            1 => {
                if interface != OPTIONS_3 {
                    return Ok(true);
                }
                match button {
                    1 => {
                        shop(host, this, &p)?;
                        return Ok(true);
                    }
                    2 => {
                        say(host, this, &["No thanks."])?;
                        10
                    }
                    3 => {
                        say(host, this, &["Can you teleport me to the rune essence?"])?;
                        11
                    }
                    _ => return Ok(true),
                }
            }
            100 => match button {
                1 => {
                    shop(host, this, &p)?;
                    return Ok(true);
                }
                2 => {
                    say(host, this, &["Oh, it's a rune shop. No thank you, then."])?;
                    105
                }
                _ => return Ok(true),
            },
            11 => {
                // `EssenceTeleport.teleport(npc, player)` with the field as
                // it is (open's cast of args[0]).
                let n = this.npc().ok_or(Error::Null)?;
                rm::Host::essence_teleport(host, &n, &p)?;
                this.end(host)?;
                return Ok(true);
            }
            450 => match button {
                1 => {
                    say(host, this, &["Can I buy a Skillcape of Runecrafting?"])?;
                    2
                }
                2 => {
                    npc(host, this, &["Do you want to buy some runes?"])?;
                    0
                }
                _ => return Ok(true),
            },
            2 => {
                npc(
                    host,
                    this,
                    &["Certainly! Right when you give me 99000 coins."],
                )?;
                3
            }
            3 => {
                options(host, this, &["Okay, here you go.", "No"])?;
                4
            }
            4 => match button {
                1 => {
                    say(host, this, &["Okay, here you go."])?;
                    5
                }
                2 => {
                    this.end(host)?;
                    return Ok(true);
                }
                _ => return Ok(true),
            },
            5 => {
                if content::lumbridge::tutors::Host::skillcape_purchase(host, &p, RUNECRAFTING)? {
                    npc(host, this, &["There you go! Enjoy."])?;
                }
                6
            }
            903 | 957 | 806 | 808 | 105 | 106 | 10 | 6 => {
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
