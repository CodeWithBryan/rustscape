//! TrufitusHandler (`content/region/karamja/handlers/TrufitusHandler.kt`) and the file it opens,
//! TrufitusJunglePotionDialogueFile (`content/region/karamja/quest/junglepotion/TrufitusJPDialogue.kt`), with
//! JunglePotionListeners' companion `giveHerb`: Trufitus Shakaya (740) in Tai Bwo Wannai, a listener port
//! (docs/content-porting.md, "The listener kit"). Talk-to opens the DialogueLabeller conversation, whose first exec
//! jumps to the file's start label and the second to `jpot<stage>`: he starts Jungle Potion (stage 1), asks for each
//! of the five herbs in turn and takes each clean herb (stages 2 to 11), and finishes the quest. A herb used on him
//! opens the file at its check label, gives a few coins for one already handed over (`giveHerb`) or says he has no
//! use for it.
//!
//! Checked against fixtures/trufitus-handler (oracle/trufitus-handler, over the quest kit's overlay with JunglePotion
//! registered); docs/jungle-potion.md has the scope.
use super::jungle_potion::JUNGLE_POTION;
use crate::world::{
    content::{
        self, ApiContainer, ItemArg,
        listener::{self as l, Listener, ListenerHost, Node, On, Use},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, NodeHandle, Result},
    dialogue_dsl::{
        self as dsl, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.karamja.handlers.TrufitusHandler";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "trufitus-handler",
    live: false,
};

/// `NPCs.TRUFITUS_740`.
pub const TRUFITUS: i32 = 740;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// One herb of the quest: the clean and grimy ids, its name, and the file's labels for it.
pub struct Herb {
    pub clean: i32,
    pub grimy: i32,
    pub name: &'static str,
    /// The stage at or below which the herb is not yet picked (the check answers `fake`).
    pub picked_after: i32,
    pub fake: &'static str,
    pub success: &'static str,
    pub none: &'static str,
    /// The check label a clean herb used on Trufitus opens, and the stage range that opens it.
    pub check: &'static str,
    pub asks: (i32, i32),
    /// The herb's name in `giveHerb`'s message.
    pub given: &'static str,
}

/// The five herbs, in the quest's order (`Items.CLEAN_SNAKE_WEED_1526`, `GRIMY_SNAKE_WEED_1525`, ...). The Rogue's
/// Purse check answers "noardy" when none is held, as the original does.
pub const HERBS: [Herb; 5] = [
    Herb {
        clean: 1526,
        grimy: 1525,
        name: "Snake Weed",
        picked_after: 1,
        fake: "fakesnake",
        success: "snakeinmyboot",
        none: "nosnakes",
        check: "snakecheck",
        asks: (1, 2),
        given: "snake weed",
    },
    Herb {
        clean: 1528,
        grimy: 1527,
        name: "Ardrigal",
        picked_after: 3,
        fake: "fakeardy",
        success: "ardrigalsuccess",
        none: "noardy",
        check: "ardrigalcheck",
        asks: (3, 4),
        given: "adrigal",
    },
    Herb {
        clean: 1530,
        grimy: 1529,
        name: "Sito Foil",
        picked_after: 5,
        fake: "fakesito",
        success: "sitofoilsuccess",
        none: "nosito",
        check: "sitofoilcheck",
        asks: (5, 6),
        given: "sito foil",
    },
    Herb {
        clean: 1532,
        grimy: 1531,
        name: "Volencia Moss",
        picked_after: 7,
        fake: "fakevolly",
        success: "volenciamosssuccess",
        none: "novolenciamoss",
        check: "volenciamosscheck",
        asks: (7, 8),
        given: "volencia moss",
    },
    Herb {
        clean: 1534,
        grimy: 1533,
        name: "Rogue's Purse",
        picked_after: 9,
        fake: "fakerogue",
        success: "roguespursesuccess",
        none: "noardy",
        check: "roguespursecheck",
        asks: (9, 10),
        given: "rogue's purse",
    },
];

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        TRUFITUS,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    l::on_use_any_with(
        host,
        CLASS,
        l::NPC,
        &[TRUFITUS],
        Use::new("defineListeners$2", used::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, TrufitusJunglePotionDialogueFile(label), npc)`.
fn open<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    label: &str,
    npc: &H::Npc,
) -> Result<()> {
    let file = labeller::file(TrufitusJunglePotionDialogueFile::new(label));
    labeller::open(host, player, &Dialogue::File(file), npc)
}

/// Talk-to: the file from "start", then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let npc = node.as_npc()?.clone();
    open(host, player, "start", &npc)?;
    Ok(true)
}

/// `onUseAnyWith(NPC, TRUFITUS_740)`: the quest stage, then by the used item's id a clean herb's check label (while
/// he asks for it), `giveHerb` (once it is handed over), the dirty-herb answer for a grimy herb just picked, or
/// "sorrybwana"; then true.
fn used<H: ListenerHost>(
    host: &mut H,
    player: &NodeHandle,
    used: &Node<H>,
    with: &Node<H>,
) -> Result<bool> {
    let j_stage = stage(host, player)?;
    let item = used.as_item()?.clone();
    let id = d::Host::item_id(host, &item)?;
    let clean = HERBS.iter().find(|h| h.clean == id);
    let grimy = HERBS.iter().position(|h| h.grimy == id);
    if let Some(herb) = clean {
        let (from, to) = herb.asks;
        if (from..=to).contains(&j_stage) {
            let npc = with.as_npc()?.clone();
            open(host, player, herb.check, &npc)?;
        } else if ((to + 1)..=100).contains(&j_stage) {
            give_herb(host, player, &item)?;
        } else {
            let npc = with.as_npc()?.clone();
            open(host, player, "sorrybwana", &npc)?;
        }
    } else if let Some(n) = grimy {
        // After each herb is picked: stages 2, 4, 6, 8 and 10.
        let label = if j_stage == 2 * (n as i32 + 1) {
            "dirtyherb"
        } else {
            "sorrybwana"
        };
        let npc = with.as_npc()?.clone();
        open(host, player, label, &npc)?;
    } else {
        let npc = with.as_npc()?.clone();
        open(host, player, "sorrybwana", &npc)?;
    }
    Ok(true)
}

/// JunglePotionListeners' `giveHerb(player, item)`: the herb taken, one to five coins (`RandomFunction.random(1,
/// 5)`) added or dropped, Trufitus's thanks (`sendNPCDialogue`, NEUTRAL) and the message.
pub fn give_herb<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    item: &H::Item,
) -> Result<()> {
    if !host.api_remove_item(player, ItemArg::Item(item), ApiContainer::Inventory)? {
        return Ok(());
    }
    let amt = content::random_between(host, 1, 5)?;
    let coin = if amt == 1 {
        "a coin".to_string()
    } else {
        format!("{amt} coins")
    };
    let id = d::Host::item_id(host, item)?;
    let herb = HERBS
        .iter()
        .take(4)
        .find(|h| h.clean == id)
        .map_or("rogue's purse", |h| h.given);
    host.api_add_item_or_drop(player, COINS, amt)?;
    // sendNPCDialogue: player.dialogueInterpreter.sendDialogues(npc, expr, hide, *splitLines(msg)).
    let interpreter = d::Host::interpreter(host, player)?.ok_or(d::Error::Null)?;
    let message = "Many thanks for the herb, Bwana, but you've already given me one of these. I'll add it to my collection.";
    let lines = crate::world::plain_dialogue::split_lines(
        &message.encode_utf16().collect::<Vec<u16>>(),
        54,
    )
    .map_err(|e| d::Error::Binding(format!("splitLines: {e:?}")))?;
    let lines = d::Lines::new(lines.into_iter().map(Some).collect());
    interpreter.send_dialogues(
        host,
        TRUFITUS,
        ChatAnim::Neutral.animation_id(),
        false,
        &lines,
    )?;
    host.api_send_message(
        player,
        &format!("Trufitus gives you {coin} for the {herb}."),
    )
}

/// `getQuestStage(player, Quests.JUNGLE_POTION)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, JUNGLE_POTION, QuestCall::ApiStage)
}

/// `setQuestStage(player, Quests.JUNGLE_POTION, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest_value(host, p, JUNGLE_POTION, QuestCall::ApiSetStage(stage)).map(|_| ())
}

/// A herb's check exec: not yet picked (the fake answer), else the clean herb taken (the message, the next stage
/// when at the picked stage, the success label), the dirty-herb answer for a grimy one held, or the herb's "no".
fn check<H: content::Host>(
    host: &mut H,
    c: &Dsl<'_, H>,
    p: &NodeHandle,
    herb: &Herb,
) -> Result<()> {
    if stage(host, p)? <= herb.picked_after {
        c.load_label(p, herb.fake);
    } else if host.api_remove_item(p, ItemArg::Id(herb.clean), ApiContainer::Inventory)? {
        host.api_send_message(p, &format!("You hand the {} over to Trufitus.", herb.name))?;
        let q_stage = stage(host, p)?;
        if q_stage == herb.picked_after + 1 {
            set_stage(host, p, herb.picked_after + 2)?;
        }
        c.load_label(p, herb.success);
    } else if host.api_in_inventory(p, herb.grimy, 1)? {
        c.load_label(p, "dirtyherb");
    } else {
        c.load_label(p, herb.none);
    }
    Ok(())
}

fn npc<H: content::Host>(c: &Dsl<'_, H>, host: &mut H, l: &[&str]) -> Result<()> {
    c.npc(host, &texts(l))
}
fn player<H: content::Host>(c: &Dsl<'_, H>, host: &mut H, l: &[&str]) -> Result<()> {
    c.player(host, &texts(l))
}

/// `TrufitusJunglePotionDialogueFile(label = "start")`.
pub struct TrufitusJunglePotionDialogueFile {
    start_point: String,
}

impl TrufitusJunglePotionDialogueFile {
    pub fn new(label: &str) -> Self {
        Self {
            start_point: label.into(),
        }
    }
}

impl<H: content::Host> Conversation<H> for TrufitusJunglePotionDialogueFile {
    fn class_name(&self) -> &str {
        "TrufitusJunglePotionDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        // runs at the very start so I can pass custom start points into the dialogue
        c.exec(host, |_, p, _| {
            c.load_label(p, &self.start_point);
            Ok(())
        })?;
        // selects the start point based on the quest stage. it's labeled as start but I guess it's really not
        c.label(&["start"]);
        c.exec(host, |host, p, _| {
            let stage = stage(host, p)?;
            c.load_label(p, &format!("jpot{stage}"));
            Ok(())
        })?;
        // ----------------- QUEST NOT STARTED ----------------- //
        c.label(&["jpot0"]);
        npc(
            c,
            host,
            &[
                "Greetings Bwana! I am Trufitus Shakaya of the Tai",
                "Bwo Wannai village.",
            ],
        )?;
        npc(c, host, &["Welcome to our humble village."])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("bwana", "What does Bwana mean?")),
                Arc::new(DialogueOption::new(
                    "bwo",
                    "Tai Bwo Wannai? What does that mean?",
                )),
                Arc::new(DialogueOption::new(
                    "nice",
                    "It's a nice village, but where is everyone?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["bwana"]);
        npc(
            c,
            host,
            &[
                "Gracious @g[sir,lady], it means friend. And friends come in",
                "peace. I assume that you come in peace?",
            ],
        )?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("peace", "Yes, of course I do.")),
                Arc::new(DialogueOption::new(
                    "edgy",
                    "What does a warrior like me know about peace?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["peace"]);
        npc(
            c,
            host,
            &[
                "Well, that is good news, as I have a proposition for",
                "you.",
            ],
        )?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new(
                    "prop",
                    "A proposition eh? Sounds interesting!",
                )),
                Arc::new(DialogueOption::new(
                    "busy",
                    "I am sorry, but I am very busy.",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["busy"]);
        npc(
            c,
            host,
            &["Very well then, may your journeys bring you much joy."],
        )?;
        npc(
            c,
            host,
            &["Maybe you will pass this way again and you then take up my proposal?"],
        )?;
        npc(c, host, &["But for now, fare thee well."])?;
        c.goto("end");
        c.label(&["edgy"]);
        npc(
            c,
            host,
            &[
                "When you grow weary of violence and seek a more enlightened path, please pay me a visit",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "as I may have a proposition for you. Now I need to attend to the plight of my people. Please excuse me...",
            ],
        )?;
        c.goto("end");
        c.label(&["bwo"]);
        npc(
            c,
            host,
            &["It means 'small clearing in the jungle' but it is now the name of our village."],
        )?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("bwana", "What does Bwana mean?")),
                Arc::new(DialogueOption::new(
                    "nice",
                    "It's a nice village, but where is everyone?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["nice"]);
        npc(
            c,
            host,
            &[
                "My people are afraid to stay in the village. They have returned to the jungle. I need to commune with the gods to see what fate befalls us.",
            ],
        )?;
        npc(c, host, &["You may be able to help with this."])?;
        c.goto("helpoptions");
        c.label(&["prop"]);
        npc(
            c,
            host,
            &[
                "I hoped you would think so. My people are afraid to",
                "stay in the village.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "They have returned to the jungle and I need to",
                "commune with the gods",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "to see what fate befalls us. You can help me by",
                "collecting some herbs that I need.",
            ],
        )?;
        c.goto("helpoptions");
        c.label(&["helpoptions"]);
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("yeshelp", "Me? How Can I help?")),
                Arc::new(DialogueOption::new(
                    "notime",
                    "I am very sorry, but I don't have time for that.",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["notime"]);
        npc(
            c,
            host,
            &["Very well then, may your journeys bring you much joy."],
        )?;
        npc(
            c,
            host,
            &["Maybe you will pass this way again and you then take up my proposal?"],
        )?;
        npc(c, host, &["But for now, fare thee well."])?;
        c.goto("end");
        c.label(&["yeshelp"]);
        npc(
            c,
            host,
            &[
                "I need to make a special brew! A potion that helps",
                "to commune with the gods. For this potion, I need",
                "special herbs, that are only found deep in the jungle.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "I can only guide you so far as the herbs are not easy",
                "to find. With some luck, you will find each herb in turn",
                "and bring it to me. I will then give you details of where",
                "to find the next herb.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "In return for this great favour I will give you training",
                "in Herblore.",
            ],
        )?;
        c.options(
            host,
            &[Arc::new(DialogueOption::new("notready", "Hmmm, sounds difficult, I don't know if I am ready for the challenge.")), Arc::new(DialogueOption::new("challengeaccepted", "It sounds like just the challenge for me.").spoken("It sounds like just the challenge for me. And it would make a nice break from killing things!"))],
            "Select an Option",
            false,
        )?;
        c.label(&["notready"]);
        npc(
            c,
            host,
            &[
                "Very well then Bwana, maybe you will return to me invigorated and ready to take up the challenge one day?",
            ],
        )?;
        c.goto("end");
        c.label(&["challengeaccepted"]);
        c.exec(host, |host, p, _| set_stage(host, p, 1))?;
        npc(
            c,
            host,
            &[
                "That is excellent Bwana! The first herb that you need",
                "to gather is called",
            ],
        )?;
        npc(c, host, &["Snake Weed."])?;
        npc(
            c,
            host,
            &["It grows near vines in an area to the south west where"],
        )?;
        npc(
            c,
            host,
            &["the ground turns soft and the water kisses your feet."],
        )?;
        c.goto("end");
        // ----------------- QUEST STARTED ----------------- //
        // ----------------- SNAKE WEED ----------------- //
        // need to pick snakeweed
        c.label(&["jpot1"]);
        npc(c, host, &["Hello Bwana, do you have the Snake Weed?"])?;
        c.exec(host, |host, p, _| {
            let label = if host.api_in_inventory(p, 1526, 1)? {
                "snakelie"
            } else {
                "nopicksnake"
            };
            c.load_label(p, label);
            Ok(())
        })?;
        c.label(&["snakelie"]);
        player(c, host, &["Of course!"])?;
        c.goto("fakesnake");
        c.label(&["fakesnake"]);
        npc(
            c,
            host,
            &[
                "That's not fresh Snake Weed, did you pick it yourself? Go get me some fresh Snake Weed and remember to pick it yourself.",
            ],
        )?;
        c.goto("end");
        c.label(&["nopicksnake"]);
        player(c, host, &["Not yet, sorry, what's the clue again?"])?;
        c.goto("snakeclue");
        // picked snakeweed
        c.label(&["jpot2"]);
        npc(c, host, &["Hello Bwana, do you have the Snake Weed?"])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("snakecheck", "Of course!")),
                Arc::new(DialogueOption::new(
                    "snakeclue",
                    "Not yet, sorry, what's the clue again?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["snakecheck"]);
        c.exec(host, |host, p, _| check(host, c, p, &HERBS[0]))?;
        c.label(&["snakeclue"]);
        npc(
            c,
            host,
            &[
                "It grows near vines in an area to the south west where the ground turns soft and the water kisses your feet.",
            ],
        )?;
        npc(
            c,
            host,
            &["I really need that Snake Weed if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["nosnakes"]);
        npc(c, host, &["Please don't try to deceive me."])?;
        npc(
            c,
            host,
            &["I really need that Snake Weed if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["snakeinmyboot"]);
        let item = dsl::Host::new_item_amount(host, 1526, 1)?;
        c.item(
            host,
            &item,
            &texts(&["You give the Snake Weed to Trufitus."]),
            &[],
            false,
        )?;
        npc(
            c,
            host,
            &[
                "Great, you have the Snake Weed! Many thanks. Ok,",
                "the next herb is called Ardrigal. It is related to the palm",
                "and grows to the east in its brother's shady profusion.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "To the east you will find a small peninsula, it is just",
                "after the cliffs come down to meet the sands, here is",
                "where you should search for it.",
            ],
        )?;
        c.goto("end");
        // ----------------- ARDRIGAL ----------------- //
        // given snakeweed, need to pick ardrigal
        c.label(&["jpot3"]);
        npc(c, host, &["Hello Bwana, do you have the Ardrigal?"])?;
        c.exec(host, |host, p, _| {
            let label = if host.api_in_inventory(p, 1528, 1)? {
                "ardylie"
            } else {
                "nopickardy"
            };
            c.load_label(p, label);
            Ok(())
        })?;
        c.label(&["ardylie"]);
        player(c, host, &["Of course!"])?;
        c.goto("fakeardy");
        c.label(&["fakeardy"]);
        npc(
            c,
            host,
            &[
                "That's not fresh Ardrigal, did you pick it yourself? Go get me some fresh Ardrigal and remember to pick it yourself.",
            ],
        )?;
        c.goto("end");
        c.label(&["nopickardy"]);
        player(c, host, &["Not yet, sorry, what's the clue again?"])?;
        c.goto("ardrigalclue");
        // picked ardrigal
        c.label(&["jpot4"]);
        npc(c, host, &["Hello Bwana, do you have the Ardrigal?"])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("ardrigalcheck", "Of course!")),
                Arc::new(DialogueOption::new(
                    "ardrigalclue",
                    "Not yet, sorry, what's the clue again?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["ardrigalcheck"]);
        c.exec(host, |host, p, _| check(host, c, p, &HERBS[1]))?;
        c.label(&["ardrigalclue"]);
        npc(
            c,
            host,
            &[
                "You are looking for Ardrigal. It is related to the palm",
                "and grows in its brothers shady profusion.",
            ],
        )?;
        npc(
            c,
            host,
            &["I really need that Ardrigal if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["noardy"]);
        npc(c, host, &["Please don't try to deceive me."])?;
        npc(
            c,
            host,
            &["I really need that Ardrigal if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["ardrigalsuccess"]);
        let item = dsl::Host::new_item_amount(host, 1528, 1)?;
        c.item(
            host,
            &item,
            &texts(&["You give the Ardrigal to Trufitus."]),
            &[],
            false,
        )?;
        npc(c, host, &["Great, you have the Ardrigal! Many thanks."])?;
        npc(
            c,
            host,
            &[
                "You are doing well Bwana. The next herb is called Sito",
                "Foil, and it grows best where the ground has been",
                "blackened by the living flame.",
            ],
        )?;
        c.goto("end");
        // ----------------- SITO FOIL ----------------- //
        // given ardrigal, need to pick sito foil
        c.label(&["jpot5"]);
        npc(c, host, &["Hello Bwana, do you have the Sito Foil?"])?;
        c.exec(host, |host, p, _| {
            let label = if host.api_in_inventory(p, 1530, 1)? {
                "sitolie"
            } else {
                "nopicksito"
            };
            c.load_label(p, label);
            Ok(())
        })?;
        c.label(&["sitolie"]);
        player(c, host, &["Of course!"])?;
        c.goto("fakesito");
        c.label(&["fakesito"]);
        npc(
            c,
            host,
            &[
                "That's not fresh Sito Foil, did you pick it yourself? Go get me some fresh Sito Foil and remember to pick it yourself.",
            ],
        )?;
        c.goto("end");
        c.label(&["nopicksito"]);
        player(c, host, &["Not yet, sorry, what's the clue again?"])?;
        c.goto("sitofoilclue");
        // picked sito foil
        c.label(&["jpot6"]);
        npc(c, host, &["Hello Bwana, do you have the Sito Foil?"])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("sitofoilcheck", "Of course!")),
                Arc::new(DialogueOption::new(
                    "sitofoilclue",
                    "Not yet, sorry, what's the clue again?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["sitofoilcheck"]);
        c.exec(host, |host, p, _| check(host, c, p, &HERBS[2]))?;
        c.label(&["sitofoilclue"]);
        npc(
            c,
            host,
            &[
                "You are looking for Sito Foil, and it grows best where the ground has been blackened by the living flame.",
            ],
        )?;
        npc(
            c,
            host,
            &["I really need that Sito Foil if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["nosito"]);
        npc(c, host, &["Please don't try to deceive me."])?;
        npc(
            c,
            host,
            &["I really need that Sito Foil if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["sitofoilsuccess"]);
        let item = dsl::Host::new_item_amount(host, 1530, 1)?;
        c.item(
            host,
            &item,
            &texts(&["You give the Sito Foil to Trufitus."]),
            &[],
            false,
        )?;
        npc(
            c,
            host,
            &["Well done Bwana, just two more herbs to collect."],
        )?;
        npc(
            c,
            host,
            &[
                "The next herb is called Volencia Moss. It clings to",
                "rocks for its existence. It is difficult to see, so you",
                "must search for it well.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "It prefers rocks of high metal content and a frequently",
                "disturbed environment. There is some, I believe to the",
                "south east of this village.",
            ],
        )?;
        c.goto("end");
        // ----------------- VOLENCIA MOSS ----------------- //
        // given sito foil, need to pick volencia moss
        c.label(&["jpot7"]);
        npc(c, host, &["Hello Bwana, do you have the Volencia Moss?"])?;
        c.exec(host, |host, p, _| {
            let label = if host.api_in_inventory(p, 1532, 1)? {
                "vollylie"
            } else {
                "nopickvolly"
            };
            c.load_label(p, label);
            Ok(())
        })?;
        c.label(&["vollylie"]);
        player(c, host, &["Of course!"])?;
        c.goto("fakevolly");
        c.label(&["fakevolly"]);
        npc(
            c,
            host,
            &[
                "That's not fresh Volencia Moss, did you pick it yourself? Go get me some fresh Volencia Moss and remember to pick it yourself.",
            ],
        )?;
        c.goto("end");
        c.label(&["nopickvolly"]);
        player(c, host, &["Not yet, sorry, what's the clue again?"])?;
        c.goto("volenciamossclue");
        // picked valencia moss
        c.label(&["jpot8"]);
        npc(c, host, &["Hello Bwana, do you have the Volencia Moss?"])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("volenciamosscheck", "Of course!")),
                Arc::new(DialogueOption::new(
                    "volenciamossclue",
                    "Not yet, sorry, what's the clue again?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["volenciamosscheck"]);
        c.exec(host, |host, p, _| check(host, c, p, &HERBS[3]))?;
        c.label(&["volenciamossclue"]);
        npc(
            c,
            host,
            &[
                "You are looking for Volencia Moss. It clings to rocks for its existence. It is difficult to see, so you must search for it well",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "It prefers rocks of high metal content and a frequently disturbed environment. There is some, I believe to the south east of this village.",
            ],
        )?;
        npc(
            c,
            host,
            &["I really need that Volencia Moss if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["novolenciamoss"]);
        npc(c, host, &["Please don't try to deceive me."])?;
        npc(
            c,
            host,
            &["I really need that Volencia Moss if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["volenciamosssuccess"]);
        let item = dsl::Host::new_item_amount(host, 1532, 1)?;
        c.item(
            host,
            &item,
            &texts(&["You give the Volencia Moss to Trufitus."]),
            &[],
            false,
        )?;
        npc(
            c,
            host,
            &[
                "Ah Volencia Moss, beautiful. One final herb and the",
                "potion will be complete.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "This is the most difficult to find as it is inhabits the",
                "darkness of the underground. It is called Rogue's",
                "Purse, and is only to be found in pothole caverns",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "in the northern part of this island. A secret entrance to",
                "the pothole caverns is set into the northern cliffs of this land.",
                "Take care Bwana as it may be dangerous.",
            ],
        )?;
        c.goto("end");
        // ----------------- ROGUE'S PURSE ----------------- //
        // given valencia moss, need to pick rogue's purse
        c.label(&["jpot9"]);
        npc(c, host, &["Hello Bwana, do you have the Rogue's Purse?"])?;
        c.exec(host, |host, p, _| {
            let label = if host.api_in_inventory(p, 1534, 1)? {
                "roguelie"
            } else {
                "nopickrogue"
            };
            c.load_label(p, label);
            Ok(())
        })?;
        c.label(&["roguelie"]);
        player(c, host, &["Of course!"])?;
        c.goto("fakerogue");
        c.label(&["fakerogue"]);
        npc(
            c,
            host,
            &[
                "That's not fresh Rogue's Purse, did you pick it yourself? Go get me some fresh Rogue's Purse and remember to pick it yourself.",
            ],
        )?;
        c.goto("end");
        c.label(&["nopickrogue"]);
        player(c, host, &["Not yet, sorry, what's the clue again?"])?;
        c.goto("roguespurseclue");
        // picked rogue's purse
        c.label(&["jpot10"]);
        npc(c, host, &["Hello Bwana, do you have the Rogue's Purse?"])?;
        c.options(
            host,
            &[
                Arc::new(DialogueOption::new("roguespursecheck", "Of course!")),
                Arc::new(DialogueOption::new(
                    "roguespurseclue",
                    "Not yet, sorry, what's the clue again?",
                )),
            ],
            "Select an Option",
            false,
        )?;
        c.label(&["roguespursecheck"]);
        c.exec(host, |host, p, _| check(host, c, p, &HERBS[4]))?;
        c.label(&["roguespurseclue"]);
        npc(c, host, &["You are looking for Rogue's Purse."])?;
        npc(
            c,
            host,
            &[
                "It inhabits the darkness of the underground, and grows in caverns to the north. A secret entrance to the caverns is set into the northern cliffs, be careful Bwana.",
            ],
        )?;
        npc(
            c,
            host,
            &["I really need that Rogue's Purse if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["noroguespurse"]);
        npc(c, host, &["Please don't try to deceive me."])?;
        npc(
            c,
            host,
            &["I really need that Rogue's Purse if I am to make this potion."],
        )?;
        c.goto("end");
        c.label(&["roguespursesuccess"]);
        let item = dsl::Host::new_item_amount(host, 1534, 1)?;
        c.item(
            host,
            &item,
            &texts(&["You give the Rogue's Purse to Trufitus."]),
            &[],
            false,
        )?;
        c.goto("jpot11");
        // given rogue's purse, quest complete!
        c.label(&["jpot11"]);
        npc(
            c,
            host,
            &[
                "Most excellent Bwana! You have returned all the herbs",
                "to me and, I can finish the preparations for the potion,",
                "and at last divine with the gods.",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "Many blessings on you! I must now prepare, please",
                "excuse me while I make the arrangements.",
            ],
        )?;
        c.line(
            host,
            &texts(&[
                "Trufitus shows you some techniques in Herblore. You gain some",
                "experience in Herblore.",
            ]),
            false,
        )?;
        c.exec(host, |host, p, _| {
            quest_value(host, p, JUNGLE_POTION, QuestCall::ApiFinish).map(|_| ())
        })?;
        c.goto("end");
        // ----------------- OTHER ----------------- //
        // after the quest
        c.label(&["jpot100"]);
        npc(
            c,
            host,
            &[
                "My greatest respect Bwana, I have communed with",
                "my gods and the future",
            ],
        )?;
        npc(
            c,
            host,
            &[
                "looks good for my people. We are happy now that the",
                "gods are not angry with us.",
            ],
        )?;
        npc(c, host, &["With some blessings we will be safe here."])?;
        npc(
            c,
            host,
            &[
                "You should deliver the good news to Bwana Timfraku,",
                "Chief of Tai Bwo Wannai. He lives in a raised hut not",
                "far from here.",
            ],
        )?;
        c.goto("end");
        // if you try and turn in a dirty herb
        c.label(&["dirtyherb"]);
        npc(
            c,
            host,
            &[
                "Sorry, Bwana, that herb is so dirty that I can't even tell whether it is fresh. Please clean it first.",
            ],
        )?;
        c.goto("end");
        // if you turn in random shit to him
        c.label(&["sorrybwana"]);
        npc(
            c,
            host,
            &["I'm sorry Bwana but I just don't have a use for that!"],
        )?;
        c.goto("end");
        Ok(())
    }
}
