//! `WizardTowerPlugin.SedridorDialogue`
//! (content/region/misthalin/wiztower/handlers/WizardTowerPlugin.java).
//! Sedridor (300), the head wizard in the Wizards' Tower basement: his
//! greeting and options; Rune Mysteries' stages (10: the talisman handed
//! over, stage 20; 20: the research package, stage 30; 30: the reminder and
//! the lost package's retrieval; 50: the secret, the notes taken, the air
//! talisman returned and the quest finished); after the quest the essence
//! mine teleport (`EssenceTeleport.teleport`, then the Lumbridge diary task).
//!
//! The class is not scanned: WizardTowerPlugin's `newInstance` registers it
//! (`ClassScanner.definePlugin(new SedridorDialogue())`), so [`DEFINED_BY`]
//! names WizardTowerPlugin. The rest of WizardTowerPlugin (its option
//! handlers, the wizard NPC and the other dialogues) is not ported.
//!
//! Checked against fixtures/sedridor-dialogue (oracle/sedridor-dialogue),
//! which compiles WizardTowerPlugin with the original Quest,
//! QuestRepository and RuneMysteries under the quest kit's overlay;
//! docs/rune-mysteries.md has the scope.
use crate::world::{
    content::{
        self, Actor, Container, Gfx,
        lumbridge::rune_mysteries::{self as rm, QuestCall, RUNE_MYSTERIES, quest_value},
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `SedridorDialogue.getIds()`: Sedridor.
pub const SEDRIDOR: i32 = 300;
/// The class's item fields.
pub const TALISMAN: i32 = 1438;
pub const PACKAGE: i32 = 290;
pub const NOTES: i32 = 291;
/// `GRAPHIC`: `new Graphics(6)`.
pub const GRAPHIC: i32 = 6;
/// `DiaryType.LUMBRIDGE` (its index in the diary types).
pub const LUMBRIDGE_DIARY: usize = 2;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.wiztower.handlers.WizardTowerPlugin$SedridorDialogue",
    topic: "sedridor-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin).
pub const DEFINED_BY: &str = "content.region.misthalin.wiztower.handlers.WizardTowerPlugin";

/// `SedridorDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SedridorDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getUsername()` in a string concatenation (null reads "null").
fn username<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<String> {
    Ok(d::Host::username(host, p)?
        .map_or_else(|| "null".to_string(), |u| String::from_utf16_lossy(&u)))
}
/// A static `Item` field of the class.
fn item<H: content::Host>(host: &mut H, id: i32) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, 1)
}
/// `player.getInventory().containsItem(item)` (or the bank's).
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
/// `quest.getStage(player)` (`quest` read at the top of `handle`).
fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, RUNE_MYSTERIES, QuestCall::Stage)
}

/// `SedridorDialogue`.
pub struct SedridorDialogue;

impl SedridorDialogue {
    /// Stage 0: the branch for the quest's stage.
    fn first<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        if stage(host, p)? == 100 {
            say(host, this, &["Hello there."])?;
            this.set_stage(400);
            return Ok(());
        }
        if stage(host, p)? == 10 {
            let l = [
                "Nothing thanks, I'm just looking around.",
                "What are you doing down here?",
                "I'm looking for the head wizard.",
            ];
            options(host, this, &l)?;
            this.set_stage(1000);
            return Ok(());
        }
        if stage(host, p)? == 20 {
            npc(host, this, &["Wow! This is... incredible!"])?;
            this.set_stage(52);
            return Ok(());
        }
        for (at, next) in [(30, 800), (50, 900)] {
            if stage(host, p)? == at {
                let first = format!("Ah, {}. How goes your quest? Have you", username(host, p)?);
                let l = [
                    first.as_str(),
                    "delivered the research notes to my friend Aubury yet?",
                ];
                npc(host, this, &l)?;
                this.set_stage(next);
                return Ok(());
            }
        }
        let l = [
            "Nothing thanks, I'm just looking around.",
            "What are you doing down here?",
        ];
        options(host, this, &l)?;
        this.set_stage(1);
        Ok(())
    }

    /// The secret (stages 905 to 927): one NPC or player line each.
    fn secret<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, at: i32) -> Result<bool> {
        let (player, l): (bool, &[&str]) = match at {
            905 => (
                false,
                &[
                    "Well, before you hand them over to me, as you",
                    "have been nothing but truthful with me to this point,",
                    "and I admire that in an adventurer, I will let you",
                    "into the secret of our research.",
                ],
            ),
            906 => (
                false,
                &[
                    "Now as you may or may not know, many",
                    "centuries ago, the wizards at this Tower",
                    "learnt the secret of creating Rune Stones, which",
                    "allowed us to cast Magic very easily.",
                ],
            ),
            907 => (
                false,
                &[
                    "When this Tower was burnt down the secret of",
                    "creating runes was lost to us for all time... except it",
                    "wasn't. Some months ago, while searching these ruins",
                    "for information from the old days,",
                ],
            ),
            908 => (
                false,
                &[
                    "I came upon a scroll, almost destroyed, that detailed a",
                    "magical rock deep in the icefields of the North, closed",
                    "off from access by anything other than magical means.",
                ],
            ),
            909 => (
                false,
                &[
                    "This rock was called the 'Rune Essence' by the",
                    "magicians who studied its power. Apparently, by simply",
                    "breaking a chunk from it, a Rune Stone could be",
                    "fashioned very quickly and easily at certain",
                ],
            ),
            910 => (
                false,
                &[
                    "elemental altars that were scattered across the land",
                    "back then. Now, this is an interesting little piece of",
                    "history, but not much use to us as modern wizards",
                    "without access to the Rune Essence,",
                ],
            ),
            911 => (
                false,
                &[
                    "or these elemental altars. This is where you and",
                    "Aubury come into this story. A few weeks back,",
                    "Aubury discovered in a standard delivery of runes",
                    "to his store, a parchment detailing a",
                ],
            ),
            912 => (
                false,
                &[
                    "teleportation spell that he had never come across",
                    "before. To his shock, when cast it took him to a",
                    "strange rock he had never encountered before...",
                    "yet that he felt strangely famliar...",
                ],
            ),
            913 => (
                false,
                &[
                    "As I'm sure you have now guessed, he had discovered a",
                    "portal leading to the mythical Rune Essence. As soon as",
                    "he told me of this spell, I saw the importance of his find,",
                ],
            ),
            914 => (
                false,
                &[
                    "for it we could but find the elemental altars spoken",
                    "of in the ancient texts, we would once more be able",
                    "to create runes as our ancestors had done! It would",
                    "be the saviour of the wizards' art!",
                ],
            ),
            915 => (
                true,
                &[
                    "I'm still not sure how I fit into",
                    "this little story of yours...",
                ],
            ),
            916 => (
                false,
                &[
                    "You haven't guessed? This talisman you brought me...",
                    "it is the key to the elemental altar of air! When",
                    "you hold it next, it will direct you towards",
                ],
            ),
            917 => (
                false,
                &[
                    "the entrance to the long forgotten Air Altar! By",
                    "bringing pieces of the Rune Essence to the Air Temple,",
                    "you will be able to fashion your own Air Runes!",
                ],
            ),
            918 => (
                false,
                &[
                    "And this is not all! By finding other talismans similar",
                    "to this one, you will eventually be able to craft every",
                    "rune that is available on this world! Just",
                ],
            ),
            919 => (
                false,
                &[
                    "as our ancestors did! I cannot stress enough what a",
                    "find this is! Now, due to the risks involved of letting",
                    "this mighty power fall into the wrong hands",
                ],
            ),
            920 => (
                false,
                &[
                    "I will keep the teleport skill to the Rune Essence",
                    "a closely guarded secret, shared only by myself",
                    "and those Magic users around the world",
                    "whom I trust enough to keep it.",
                ],
            ),
            921 => (
                false,
                &[
                    "This means that if any evil power should discover",
                    "the talismans required to enter the elemental",
                    "temples, we will be able to prevent their access",
                    "to the Rune Essence and prevent",
                ],
            ),
            922 => (
                false,
                &[
                    "tragedy befalling this world. I know not where the",
                    "temples are located, nor do I know where the talismans",
                    "have been scattered to in this land, but I now",
                ],
            ),
            923 => (
                false,
                &[
                    "return your Air Talisman to you. Find the Air",
                    "Temple, and you will be able to charge your Rune",
                    "Essences to become Air Runes at will. Any time",
                ],
            ),
            924 => (
                false,
                &[
                    "you wish to visit the Rune Essence, speak to me",
                    "or Aubury and we will open a portal to that",
                    "mystical place for you to visit.",
                ],
            ),
            925 => (
                true,
                &[
                    "So only you and Aubury know the teleport",
                    "spell to the Rune Essence?",
                ],
            ),
            926 => (
                false,
                &[
                    "No... there are others... whom I will tell of your",
                    "authorisation to visit that place. When you speak",
                    "to them, they will know you, and grant you",
                    "access to that place when asked.",
                ],
            ),
            927 => (
                false,
                &[
                    "Use the Air Talisman to locate the air temple,",
                    "and use any further talismans you find to locate",
                    "the other missing elemental temples.",
                    "Now... my research notes please?",
                ],
            ),
            _ => return Ok(false),
        };
        if player {
            say(host, this, l)?;
        } else {
            npc(host, this, l)?;
        }
        this.set_stage(at + 1);
        Ok(true)
    }

    /// The talisman's story (stages 52 to 75).
    fn research<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        at: i32,
        button: i32,
    ) -> Result<bool> {
        let next = match at {
            52 => {
                let l = [
                    "Th-this talisman you brought me...! It is the last piece",
                    "of the puzzle, I think! Finally! The legacy of our",
                    "ancestors... it will return to us once more!",
                ];
                npc(host, this, &l)?;
                53
            }
            53 => {
                let first = format!(
                    "I need time to study this, {}. Can you please",
                    username(host, p)?
                );
                let l = [
                    first.as_str(),
                    "do me this task while I study this talisman you have",
                    "brought me? In the mighty town of Varrock, which",
                ];
                npc(host, this, &l)?;
                54
            }
            54 => {
                let l = [
                    "is located North East of here, there is a certain shop",
                    "that sells magical runes. I have in this package all of the",
                    "research I have done relating to the Rune Stones, and",
                ];
                npc(host, this, &l)?;
                55
            }
            55 => {
                let l = [
                    "require somebody to take them to the shopkeeper so that",
                    "he may share my research and offer me his insights.",
                    "Do this thing for me, and bring back what he gives you,",
                ];
                npc(host, this, &l)?;
                56
            }
            56 => {
                let l = [
                    "and if my suspicions are correct, I will let you into the",
                    "knowledge of one of the greatest secrets this world has",
                    "ever known! A secret so powerful that it destroyed the",
                ];
                npc(host, this, &l)?;
                57
            }
            57 => {
                let l = [
                    "original Wizards' Tower all of those centuries",
                    "ago! My research, combined with this mysterious",
                    "talisman... I cannot believe the answer",
                    "the mysteries is so close now!",
                ];
                npc(host, this, &l)?;
                58
            }
            58 => {
                let first = format!(
                    "Do this thing for me {}. Be rewarded in a",
                    username(host, p)?
                );
                let l = [first.as_str(), "way you can never imagine."];
                npc(host, this, &l)?;
                59
            }
            59 => {
                options(host, this, &["Yes, certainly.", "No, I'm busy."])?;
                60
            }
            60 => match button {
                1 => {
                    say(host, this, &["Yes, certainly."])?;
                    70
                }
                2 => {
                    say(host, this, &["No, I'm busy."])?;
                    61
                }
                _ => return Ok(true),
            },
            70 => {
                let l = [
                    "Take this package, and head directly North",
                    "from here, through Draynor village, until you reach",
                    "the Barbarian Village. Then head East from there",
                    "until you reach Varrock.",
                ];
                npc(host, this, &l)?;
                71
            }
            71 => {
                let l = [
                    "Once in Varrock, take this package to the owner of the",
                    "rune shop. His name is Aubury. You may find it",
                    "helpful to ask one of Varrock's citizens for directions,",
                ];
                npc(host, this, &l)?;
                72
            }
            72 => {
                let l = [
                    "as Varrock can be a confusing place for the first time",
                    "visitor. He will give you a special item - bring it back to",
                    "me, and I shall show you the mystery of the runes...",
                ];
                npc(host, this, &l)?;
                73
            }
            73 => {
                this.send_dialogue(
                    host,
                    Some(&lines(&["The head wizard gives you a package."])),
                )?;
                74
            }
            74 => {
                quest_value(host, p, RUNE_MYSTERIES, QuestCall::SetStage(30))?;
                let line = format!("Best of luck with your quest, {}.", username(host, p)?);
                npc(host, this, &[&line])?;
                give(host, p, PACKAGE)?;
                75
            }
            61 => {
                let l = [
                    "As you wish adventurer. I will continue to study this",
                    "talisman you have brought me. Return here if you find",
                    "yourself with some spare time to help me.",
                ];
                npc(host, this, &l)?;
                62
            }
            75 | 62 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(false),
        };
        this.set_stage(next);
        Ok(true)
    }

    /// Stages 10 to 99 before the research, the options after the quest and
    /// the reminders (800s), returning false for a stage it does not know.
    fn rest<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        at: i32,
        button: i32,
    ) -> Result<()> {
        let next = match at {
            400 => {
                let line = format!("Hello again {}. What can I do for you?", username(host, p)?);
                npc(host, this, &[&line])?;
                401
            }
            401 => {
                let l = [
                    "Nothing thanks, I'm just looking around.",
                    "Can you teleport me to the Rune Essence?",
                ];
                options(host, this, &l)?;
                402
            }
            402 => match button {
                1 => {
                    say(host, this, &["Nothing thanks, I'm just looking around."])?;
                    403
                }
                2 => {
                    say(host, this, &["Can you teleport me to the Rune Essence?"])?;
                    405
                }
                _ => return Ok(()),
            },
            403 => {
                let l = [
                    "Well, take care adventurer. You stand on the",
                    "ruins of the old destroyed Wizards' Tower.",
                    "Strange and powerful magicks lurk here,",
                ];
                npc(host, this, &l)?;
                404
            }
            405 => {
                this.end(host)?;
                let n = this.npc().ok_or(Error::Null)?;
                rm::Host::essence_teleport(host, &n, p)?;
                content::lumbridge::lumbridge_guide_dialogue::Host::finish_diary_task(
                    host,
                    p,
                    LUMBRIDGE_DIARY,
                    1,
                    14,
                )?;
                return Ok(());
            }
            900 => {
                let l = [
                    "Yes, I have. He gave me some research notes",
                    "to pass on to you.",
                ];
                say(host, this, &l)?;
                901
            }
            901 => {
                npc(host, this, &["May I have his notes then?"])?;
                902
            }
            902 => {
                if !holds(host, p, Container::Inventory, NOTES)? {
                    say(host, this, &["Uh... I kind of... lost them..."])?;
                    903
                } else {
                    say(host, this, &["Sure. I have them here."])?;
                    905
                }
            }
            928 => {
                let l = [
                    "You hand the head wizard the research notes.",
                    "He hands you back the Air Talisman.",
                ];
                this.send_dialogue(host, Some(&lines(&l)))?;
                929
            }
            929 => {
                let notes = item(host, NOTES)?;
                if content::Services::container_remove(host, p, Container::Inventory, &notes)? {
                    give(host, p, TALISMAN)?;
                    quest_value(host, p, RUNE_MYSTERIES, QuestCall::Finish)?;
                    quest_value(host, p, RUNE_MYSTERIES, QuestCall::SyncTab)?;
                }
                this.end(host)?;
                return Ok(());
            }
            903 => {
                let l = [
                    "You did? You are extremely careless aren't you? I",
                    "suggest you go and speak to Aubury once more, with",
                    "luck he will have made copies of his research.",
                ];
                npc(host, this, &l)?;
                904
            }
            800 => {
                say(host, this, &["Not yet..."])?;
                801
            }
            801 => {
                if !holds(host, p, Container::Inventory, PACKAGE)?
                    && !holds(host, p, Container::Bank, PACKAGE)?
                {
                    say(host, this, &["...I lost the package you gave me."])?;
                    804
                } else {
                    let l = [
                        "Well, please do so as soon as possible. Remember: to get",
                        "to Varrock, head due North, through Draynor Village,",
                        "around Draynor Manor, and then head East when",
                    ];
                    npc(host, this, &l)?;
                    802
                }
            }
            802 => {
                let l = [
                    "you get to the Barbarian village. The man you seek",
                    "is named Aubury, and he owns the rune shop there.",
                    "It is vital he receives this package.",
                ];
                npc(host, this, &l)?;
                803
            }
            804 => {
                npc(host, this, &["You WHAT?"])?;
                805
            }
            805 => {
                let l = [
                    "Tch, that was really very careless of you. Luckily as",
                    "head wizard I have great powers, and will be able to",
                    "teleport it back here without too much effort.",
                ];
                npc(host, this, &l)?;
                806
            }
            806 => {
                this.close(host)?;
                let n = this.npc().ok_or(Error::Null)?;
                content::Services::graphics(host, Actor::Npc(&n), Gfx::new(GRAPHIC))?;
                rm::Host::lock_player(host, p, 3)?;
                rm::Host::submit_retrieval_pulse(host, p, 2)?;
                return Ok(());
            }
            807 => {
                give(host, p, PACKAGE)?;
                this.end(host)?;
                return Ok(());
            }
            1000 => match button {
                1 => {
                    say(host, this, &["Nothing thanks, I'm just looking around."])?;
                    10
                }
                2 => {
                    say(host, this, &["What are you doing down here?"])?;
                    20
                }
                3 => {
                    say(host, this, &["I'm looking for the head wizard."])?;
                    30
                }
                _ => return Ok(()),
            },
            30 => {
                let l = [
                    "Oh, you are, are you?",
                    "And just why would you be doing that?",
                ];
                npc(host, this, &l)?;
                31
            }
            31 => {
                let l = [
                    "The Duke of Lumbridge sent me to find him. I have",
                    "this weird talisman he found. He said the head wizard",
                    "would be very interested in it.",
                ];
                say(host, this, &l)?;
                32
            }
            32 => {
                let l = [
                    "Did he now? HmmmMMMMMmmmmm.",
                    "Well that IS interesting. Hand it over then adventurer,",
                    "let me see what all the hubbub about it is.",
                    "Just come amulet I'll wager.",
                ];
                npc(host, this, &l)?;
                33
            }
            33 | 41 => {
                let l = [
                    "Ok, here you are.",
                    "No, I'll only give it to the head wizard.",
                ];
                options(host, this, &l)?;
                34
            }
            34 => match button {
                1 => {
                    say(host, this, &["Ok, here you are."])?;
                    50
                }
                2 => {
                    say(host, this, &["No, I'll only give it to the head wizard."])?;
                    40
                }
                _ => return Ok(()),
            },
            50 => {
                if !holds(host, p, Container::Inventory, TALISMAN)? {
                    say(host, this, &["...except I don't have it with me..."])?;
                    99
                } else {
                    let l = lines(&["You hand the Talisman to the wizard."]);
                    this.send_dialogue(host, Some(&l))?;
                    51
                }
            }
            51 => {
                let talisman = item(host, TALISMAN)?;
                if content::Services::container_remove(host, p, Container::Inventory, &talisman)? {
                    quest_value(host, p, RUNE_MYSTERIES, QuestCall::SetStage(20))?;
                    npc(host, this, &["Wow! This is... incredible!"])?;
                    52
                } else {
                    return Ok(());
                }
            }
            40 => {
                let l = [
                    "HA HA HA HA HA! I can tell you are new to this",
                    "land, for I AM the head wizard! Hand it over and",
                    "let me have a proper look at it, hmmm?",
                ];
                npc(host, this, &l)?;
                41
            }
            1 => match button {
                1 => {
                    say(host, this, &["Nothing thanks, I'm just looking around."])?;
                    10
                }
                2 => {
                    say(host, this, &["What are you doing down here?"])?;
                    20
                }
                _ => return Ok(()),
            },
            10 => {
                let l = [
                    "Well, take care adventurer. You stand on the",
                    "ruins of the destroyed Wizards' Tower.",
                    "Strange and powerful magicks lurk here.",
                ];
                npc(host, this, &l)?;
                11
            }
            20 => {
                let l = [
                    "That is indeed a good question. Here in the cellar",
                    "of the Wizards' Tower you find the remains of",
                    "the old Wizards' Tower, destroyed by fire",
                ];
                npc(host, this, &l)?;
                21
            }
            21 => {
                let l = [
                    "many years past by the treachery of the Zamorakians.",
                    "Many mytseries were lost, which we try to find once",
                    "more. By building this tower on the remains of the old,",
                ];
                npc(host, this, &l)?;
                22
            }
            22 => {
                let l = [
                    "we sought to show the world of our dedication to",
                    "learning the mysteries of Magic. I am here searching",
                    "through these fragments for knowledge from",
                    "the artefacts from our past.",
                ];
                npc(host, this, &l)?;
                23
            }
            23 => {
                say(host, this, &["And have you found anything useful?"])?;
                24
            }
            24 => {
                let l = [
                    "Aaah... that would be telling adventurer. Anything I",
                    "have found I cannot speak freely of, for fear the",
                    "treachery of the past might be repeated.",
                ];
                npc(host, this, &l)?;
                25
            }
            25 => {
                say(host, this, &["Ok, well I'll leave you to it."])?;
                26
            }
            26 => {
                let line = format!("Perhaphs I will see you later {}.", username(host, p)?);
                npc(host, this, &[&line])?;
                27
            }
            27 => {
                say(host, this, &["How did you know my name???"])?;
                28
            }
            28 => {
                npc(host, this, &["Well, I AM the head wizard here..."])?;
                29
            }
            404 | 904 | 803 | 99 | 11 | 29 => {
                this.end(host)?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for SedridorDialogue {
    fn class_name(&self) -> &str {
        "SedridorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SEDRIDOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SedridorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let l = [
            "Welcome adventurer, to the world renowned",
            "Wizards' Tower. How may I help you?",
        ];
        npc(host, this, &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // `final Quest quest = player.getQuestRepository().getQuest(...)`:
        // a null player fails here; the quest object is read where used.
        let p = player_of(this)?;
        let at = this.stage();
        if at == 0 {
            self.first(host, this, &p)?;
        } else if !self.secret(host, this, at)? && !self.research(host, this, &p, at, button)? {
            self.rest(host, this, &p, at, button)?;
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
