//! LarrissaDialogue and LarrissaDialogueFile (`content/region/fremennik/lighthouse/dialogue/LarrissaDialogue.kt`):
//! Larrissa (1336 outside the lighthouse, 1337 inside) in Horror from the Deep. Talk-to opens a DialogueLabeller
//! conversation whose first exec picks a label by the quest stage and the quest's varbits: she starts the quest
//! (stage 1), takes the fixed bridge and Gunnjorn's key (2), the lighthouse entered (3), and has lines at 3, 4, 5
//! and 100.
//!
//! Checked against fixtures/larrissa-dialogue (oracle/larrissa-dialogue, over the quest kit's overlay with
//! HorrorFromTheDeep registered); docs/larrissa-dialogue.md has the scope.
use super::horror_from_the_deep::{
    HFTD_BRIDGE_E, HFTD_BRIDGE_W, HFTD_LIGHTHOUSE_DOOR, HFTD_LIGHTHOUSE_KEY, HORROR_FROM_THE_DEEP,
};
use crate::world::{
    content::{
        self,
        listener::{self as l, Listener, ListenerHost, Node, On},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{NodeHandle, Result},
    dialogue_dsl::{
        self, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.fremennik.lighthouse.dialogue.LarrissaDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "larrissa-dialogue",
    live: true,
};

/// `NPCs.LARRISSA_1336`, `NPCs.LARRISSA_1337`.
pub const LARRISSA_OUTSIDE: i32 = 1336;
pub const LARRISSA_INSIDE: i32 = 1337;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on_ids(
        host,
        CLASS,
        &[LARRISSA_OUTSIDE, LARRISSA_INSIDE],
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, LarrissaDialogueFile(), node.asNpc())`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(LarrissaDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `DialogueOption(goto, option, expression = FRIENDLY)`.
fn friendly<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).expression(ChatAnim::Friendly))
}

/// `getVarbit(player, id) == 1`.
fn varbit<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    Ok(host.get_varbit(p, id)? == 1)
}

/// `setQuestStage(player, Quests.HORROR_FROM_THE_DEEP, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest_value(host, p, HORROR_FROM_THE_DEEP, QuestCall::ApiSetStage(stage)).map(|_| ())
}

/// `getQuestStage(player, Quests.HORROR_FROM_THE_DEEP)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, HORROR_FROM_THE_DEEP, QuestCall::ApiStage)
}

/// `LarrissaDialogueFile`.
pub struct LarrissaDialogueFile;

impl LarrissaDialogueFile {
    fn npc<H: content::Host>(c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]) -> Result<()> {
        c.npc_lines(host, x, &texts(l), false)
    }
    fn player<H: content::Host>(c: &Dsl<'_, H>, host: &mut H, l: &[&str]) -> Result<()> {
        c.player_lines(host, ChatAnim::Friendly, &texts(l), false)
    }
}

impl<H: content::Host> Conversation<H> for LarrissaDialogueFile {
    fn class_name(&self) -> &str {
        "LarrissaDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        use crate::world::dialogue::FacialExpression::{Friendly, HalfGuilty};
        let npc = Self::npc::<H>;
        let player = Self::player::<H>;
        c.exec(host, |host, p, _| {
            let quest_stage = stage(host, p)?;
            let key = varbit(host, p, HFTD_LIGHTHOUSE_KEY)?;
            let bridge_west = varbit(host, p, HFTD_BRIDGE_W)?;
            let bridge_east = varbit(host, p, HFTD_BRIDGE_E)?;
            let bridge = bridge_east && bridge_west;
            let entered = varbit(host, p, HFTD_LIGHTHOUSE_DOOR)?;
            let label = match quest_stage {
                0 => "s0",
                1 => match (key, bridge) {
                    (true, true) => "s1_complete",
                    (false, true) => "s1_bridge_only",
                    (true, false) => "s1_key_only",
                    (false, false) => "s1_neither",
                },
                2 if entered => "s2_inside",
                2 => "s2_go_inside",
                3 => "s3",
                4 => "s4",
                5 => "s5",
                100 => "s100",
                _ => "end",
            };
            c.load_label(p, label);
            Ok(())
        })?;

        // STAGE 0 STARTING QUEST
        c.label(&["s0"]);
        player(c, host, &["Hello there."])?;
        npc(
            c,
            host,
            HalfGuilty,
            &["Oh, thank Armadyl! I am in such a worry... please help me!"],
        )?;
        let options = [
            friendly("s0_with_what", "With what?"),
            friendly("end", "Sorry, just passing through"),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_with_what"]);
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Oh... it is terrible... horrible... My boyfriend lives here in this lighthouse, but I haven't seen him the last few days! I think something terrible has happened!",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Look, you can see for yourself that the light has gone out, and the front door is locked up tight! He would NEVER do that!",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "With the light off this coastline is terribly dangerous to ships! And to lock the front door so that nobody can turn the light back on?",
            ],
        )?;
        player(
            c,
            host,
            &[
                "Maybe he just went on holiday or something? Must be pretty boring living in a lighthouse.",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "That is terribly irresponsible! He is far too thoughtful for that! He would never leave it unattended! He would also never leave without telling me!",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Please, I know something terrible has happened to him... I can sense it! Please... please help me adventurer!",
            ],
        )?;
        let options = [
            friendly("s0_how_help", "But how can I help?"),
            friendly("end", "Sorry, just passing through."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_how_help"]);
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Well, we have to do something to get the lighthouse working again! Also, as you may have noticed, the storm that knocked the bridge out",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "has trapped me on this causeway! You seem to have got here okay somehow, so if you could go and visit my cousin and get the spare key I left him,",
            ],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "as well as fix the bridge enough so that I can go and speak to my family in Rellekka and tell them whats happened, I will be eternally grateful!",
            ],
        )?;
        let options = [
            friendly("s0_okay_help", "Okay, I'll help!"),
            friendly("end", "Sorry, just passing through."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_okay_help"]);
        npc(
            c,
            host,
            Friendly,
            &[
                "OH! THANK YOU SO MUCH! I know my darling",
                "would never have left with the lighthouse lights off",
                "and without even telling me where he's gone!",
            ],
        )?;
        c.exec(host, |host, p, _| set_stage(host, p, 1))?;
        c.goto("s0_main_menu");

        c.label(&["s0_main_menu"]);
        let options = [
            friendly("s0_where_cousin", "Where is your cousin?"),
            friendly("s0_fix_bridge", "How can I fix the bridge?"),
            friendly("s0_see_what", "I'll see what I can do."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_cousin_menu"]);
        let options = [
            friendly("s0_fix_bridge", "How can I fix the bridge?"),
            friendly("s0_see_what", "I'll see what I can do."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_bridge_menu"]);
        let options = [
            friendly("s0_where_cousin", "Where is your cousin?"),
            friendly("s0_see_what", "I'll see what I can do."),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["s0_where_cousin"]);
        npc(
            c,
            host,
            Friendly,
            &[
                "My cousin was always interested in agility. He left our home in Rellekka many moons ago, so that he could pursue this interest.",
            ],
        )?;
        npc(
            c,
            host,
            Friendly,
            &[
                "I don't exactly know where he has gone, but I am sure he went somewhere to practise his agility. If you see him, his name is Gunnjorn. Mention my name, he will recognise it.",
            ],
        )?;
        c.goto("s0_cousin_menu");

        c.label(&["s0_fix_bridge"]);
        npc(
            c,
            host,
            Friendly,
            &[
                "Well, I am not just some helpless girl! I have pretty good agility, so you will only need to use two planks to make a ledge that I can balance along.",
            ],
        )?;
        npc(
            c,
            host,
            Friendly,
            &[
                "Just use a plank on each side of the bridge. You will need a hammer, and thirty steel nails for each plank you use as well. I believe there are some planks near here...",
            ],
        )?;
        c.goto("s0_bridge_menu");

        c.label(&["s0_see_what"]);
        npc(c, host, Friendly, &["Thank you so much!"])?;
        c.goto("end");

        // STAGE 1 FIXING BRIDGE AND GETTING KEY
        c.label(&["s1_complete"]);
        player(
            c,
            host,
            &["I've fixed the bridge for you, and I've got your key!"],
        )?;
        npc(c, host, HalfGuilty, &["Oh, thank you so much!"])?;
        c.exec(host, |host, p, _| set_stage(host, p, 2))?;
        npc(
            c,
            host,
            HalfGuilty,
            &["Quickly, we must go inside and find out what has happened to my beloved Jossik!"],
        )?;
        c.goto("end");

        c.label(&["s1_bridge_only"]);
        player(c, host, &["I've fixed the bridge for you!"])?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Oh, thank you so much! Please find the key to the lighthouse for me though! I cannot bear to think that something bad may have happened to my darling Jossik...",
            ],
        )?;
        c.goto("end");

        c.label(&["s1_key_only"]);
        player(c, host, &["I've got your key for you!"])?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Thank you adventurer, but I need you to fix the bridge for me. The key to the lighthouse is of little comfort while I am trapped here on this causeway!",
            ],
        )?;
        c.goto("end");

        c.label(&["s1_neither"]);
        player(c, host, &["Hello again."])?;
        npc(
            c,
            host,
            HalfGuilty,
            &["Oh, please find my darling! I just know something horrible has happened!"],
        )?;
        c.goto("end");

        // STAGE 2 GO INSIDE
        c.label(&["s2_go_inside"]);
        npc(
            c,
            host,
            HalfGuilty,
            &["Quickly, we must go inside and find out what has happened to my beloved Jossik!"],
        )?;
        c.goto("end");

        c.label(&["s2_inside"]);
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "This is terrible... What could have happened here? Please, you must fix the light, we cannot let my darling Jossik take the blame for any shipwrecks!",
            ],
        )?;
        player(c, host, &["Okay, I will see what I can do."])?;
        c.exec(host, |host, p, _| set_stage(host, p, 3))?;
        c.goto("end");

        // STAGE 3 ENTERED LIGHTHOUSE AND FIXING LIGHT
        c.label(&["s3"]);
        player(c, host, &["What am I supposed to be doing again?"])?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "You MUST find a way to fix the lighthouse! The ships are in terrible danger as long as the light is not working properly!",
            ],
        )?;
        player(c, host, &["Okay, I will see what I can do."])?;
        npc(
            c,
            host,
            HalfGuilty,
            &["I'm sorry adventurer, I do not know anything about lighthouses."],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &["I'm sure there must be some kind of user's guide around here somewhere though."],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "My darling Jossik knew nothing about Lighthouses when he first came here, so the council must have left him some kind of manual or something.",
            ],
        )?;
        c.goto("end");

        // STAGE 4 FIXED THE LIGHT
        c.label(&["s4"]);
        player(c, host, &["I have managed to fix the light!"])?;
        npc(c, host, HalfGuilty, &["Excellent work, adventurer!"])?;
        npc(
            c,
            host,
            HalfGuilty,
            &[
                "Now you can devote all of your energies to finding out what has happened to my darling Jossik!",
            ],
        )?;
        c.goto("end");

        // STAGE 5 DAG FIGHT
        c.label(&["s5"]);
        player(
            c,
            host,
            &["I found Jossik! He's in a cavern underground..."],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &["That is wonderful news! But why does he not come up out of there?"],
        )?;
        player(
            c,
            host,
            &["Um... well, there's a big monster down there with him stopping him leaving."],
        )?;
        npc(
            c,
            host,
            HalfGuilty,
            &["What?!?! You MUST save him! I beseech you, please! Do something!"],
        )?;
        player(c, host, &["Okay, okay, sheesh, keep your hair on..."])?;
        c.goto("end");

        // STAGE 100 COMPLETED QUEST
        c.label(&["s100"]);
        npc(
            c,
            host,
            Friendly,
            &[
                "Oh! Thank you so much for all of your help in rescuing my darling Jossik! I do not know what would have happened to him had you not chanced along this path!",
            ],
        )?;
        player(c, host, &["Don't worry about it, I was glad to help out."])?;
        c.goto("end");
        Ok(())
    }
}
