//! `MalakDialogue` and the file it opens, `MalakDialogueFile`
//! (content/region/desert/quest/deserttreasure/MalakDialogue.kt). Malak
//! (1920), the vampyre in Canifis's bar: Desert Treasure's Diamond of Blood.
//! At stage 9 he bargains (the blood sub-stage 1, then 2 on agreeing), tells
//! of Dessous, fills the silver pot with the player's blood (a 5 hit), and
//! once Dessous is dead (sub-stage 3) hands over the diamond (100).
//!
//! Checked against fixtures/malak-dialogue (oracle/malak-dialogue), which
//! compiles the class with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit's overlay (with the port's own
//! ImpactHandler stand-in); docs/desert-treasure.md has the scope.
use super::{
    desert_treasure::ATTR_BLOOD_STAGE as BLOOD,
    dt::{self, Chain},
};
use crate::world::{
    content::{self, Actor, Anim, burthorpe::files as f},
    dialogue::{self as d, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// The call Malak makes that no shared service answers.
pub trait Host: content::Services {
    /// `player.impactHandler.manualHit(player, amount, HitsplatType.NORMAL)`.
    fn malak_manual_hit(&mut self, player: &NodeHandle, amount: i32) -> Result<()>;
}

/// `NPCs.MALAK_1920`.
pub const MALAK: i32 = 1920;
/// `Items.SILVER_POT_4658` .. `BLESSED_POT_4661`, `BLOOD_DIAMOND_4670`.
pub const SILVER_POT: i32 = 4658;
pub const BLESSED_POT: i32 = 4659;
pub const SILVER_POT_BLOOD: i32 = 4660;
pub const BLESSED_POT_BLOOD: i32 = 4661;
pub const BLOOD_DIAMOND: i32 = 4670;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.MalakDialogue",
    topic: "malak-dialogue",
    live: true,
};

/// `MalakDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MalakDialogue)
}

/// `MalakDialogue`.
pub struct MalakDialogue;
impl<H: content::Host> PluginBody<H> for MalakDialogue {
    fn class_name(&self) -> &str {
        "MalakDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MALAK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MalakDialogue).map(Some)
    }
    /// `openDialogue(player!!, MalakDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn where_dessous<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.pl("Where can I find this Dessous?")?
        .nl("He currently resides in a graveyard to the South-East of here. You will not be able to move the gravestone which he lies beneath however, you will need to find some way to")?
        .nl("lure him out from his tomb.")?
        .pl("And how exactly would I go about doing that?")
}

fn never_mind<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("Never mind, I will figure out all I need to know by myself.")?
        .nl("As you wish. Come and see me when you have managed to kill Dessous.")?
        .end()
}

/// `MalakDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("MalakDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[0, 1, 2, 3, 4, 5, 6, 7, 8])
            .n(&[
                "Away from me, dog.",
                "I have business to discuss with the barkeeper.",
            ])?
            .end()?;

        let branch = dt::on_stages(b, &[9]).branch(|host, player| {
            if dt::sub_stage(host, player, BLOOD)? == 1 {
                return Ok(0);
            }
            dt::sub_stage(host, player, BLOOD)
        })?;
        let builder = branch
            .on_value(0)?
            .nl("A human, eh? Give me one good reason why I should not just take you to Lord Drakan now.")?
            .nl("You had better make it a good one too, or you will not survive the night, I'll wager.")?;
        let return_join = b.placeholder()?;
        builder.goto(&return_join)?;
        let menu = return_join.builder()?.options()?;
        let continue_path = b.placeholder()?;
        menu.option("I am here to worship Zamorak")?
            .pl("I am here to worship the almighty Zamorak! Yay! Go Zamorak!")?
            .nl("I see. You are a moron. You have probably settled right in with the rest of the idiots in this pathetic excuse for a village.")?
            .nl("Unfortunately for you, that is not a good enough reason to explain your presence here.")?
            .nl("Now tell me the reason for your coming here, or I will ensure you suffer a horrible fate indeed.")?
            .goto(&return_join)?;
        menu.option("I am here to praise Lord Drakan")?
            .pl("I am here only to serve the mighty Drakan. Yup, Drakan, he's the man.")?
            .nl("I see. I would perhaps be more inclined to believe you if I could not smell the death blood of his brother Draynor upon you.")?
            .nl("What are you real intentions here?")?
            .goto(&return_join)?;
        menu.option("I am here to worship you, oh mighty Malak")?
            .pl("I am here only to serve the mighty Drakan.")?
            .pl("I came here looking for you, oh mighty Malak, so that I might serve your glory.")?
            .nl("Please. Do not think that I am so vain and foolish as to allow you to avoid my question with such obvious sycophancy.")?
            .nl("Now tell me the reason behind your being here, or I will ensure that you suffer.")?
            .goto(&return_join)?;
        menu.option("I am here to kill Lord Drakan")?
            .pl("I am here to kill Lord Drakan, and every stinking one of his vampyre brood!")?
            .nl("Hah! Most entertaining, human!")?
            .nl("Now tell me the reason you are here, or we shall soon see who will be killing whom.")?
            .goto(&return_join)?;
        let agree = menu
            .option("I am looking for a special Diamond...")?
            .pl("I am here looking for a special diamond... I have reason to believe it is somewhere in this vicinity, and it is probably in the possession of a warrior of Zamorak.")?
            .pl("I'm fairly sure it will have some kind of magical aura or something too. I don't suppose you've seen it, or know where it might be?")?
            .nl("Interesting... Well perhaps we can come to a little... arrangement, human.")?
            .nl("I may have information that may assist you, but you in turn will have to do something for me. What do you say? Do you think we could come to some form of")?
            .nl("agreement?")?
            .pl("Well, what kind of something? No offence, but you're not exactly the trustworthy type...")?
            .nl("Ah, you have a healthy sense of paranoia, I see. It is not a particularly unfair request on my part...")?
            .nl("All I ask is that you ensure that the current owner of the diamond is killed. For my part, I will let you know his whereabouts, and how exactly to kill him.")?
            .nl("When he is dead, you may take the diamond from his corpse and do with it what you will. I have no interest in such baubles.")?
            .nl("So what say you? A life for a diamond. As a mark of good faith, I will give you some information free:")?
            .nl("The current owner of this diamond is named Dessous.")?
            .between_stage(|host, _, player, _, _| {
                if dt::sub_stage(host, player, BLOOD)? == 0 {
                    dt::set_sub_stage(host, player, BLOOD, 1)?;
                }
                Ok(())
            })?
            .options_titled("Agree to this arrangement?")?;
        agree
            .option("Yes")?
            .between_stage(|host, _, player, _, _| {
                if dt::sub_stage(host, player, BLOOD)? == 1 {
                    dt::set_sub_stage(host, player, BLOOD, 2)?;
                }
                Ok(())
            })?
            .pl("Well... I can't see any drawback. Okay, I accept your offer. Now tell me what you know.")?
            .goto(&continue_path)?;
        agree
            .option("No")?
            .pl("I don't trust you, or anything you say. I'm afraid I have to decline.")?
            .nl("As you wish human. I doubt anybody near here knows of the diamond you seek, however.")?
            .nl("If you wish to claim it as your own, you have little choice but to accept my bargain. I will wait here until such time as you change your mind.")?
            .end()?;
        let builder = continue_path
            .builder()?
            .nl("What I know? Hah! After you have been alive for as long as I, the things I know are enough to fill a library.")?
            .nl("I'm afraid you will need to be a little more specific.")?;
        let return_join = b.placeholder()?;
        builder.goto(&return_join)?;
        let menu = return_join.builder()?.options()?;
        menu.option("Why do you want Dessous dead?")?
            .pl("I don't see exactly how this bargain benefits you... Why exactly do you want Dessous killed anyway?")?
            .nl("That is an impertinent question to demand from myself.")?
            .nl("However, if it will help seal our deal, I will let you know some of the details.")?
            .nl("As you may or may not know, myself and my blood kin are the rulers of this land, all serving under Lord Drakan. However, we tend not to die of old age or similar")?
            .nl("natural causes, which means that to gain another Lords tithe or land, there often need to be...")?
            .nl("Unnatural causes of death involved. Let us just say, that Dessous is in control of some land that I myself would like some say in, and that it is not in my interest to be seen to be responsible for the")?
            .nl("death of a fellow Lord.")?
            .nl("It would however be extremely advantageous to myself should some random human adventurer take it upon themself to remove this rival for me... Do you understand?")?
            .pl("Yes... I think so...")?
            .nl("Good, we understand each other then. We will both benefit from the death of Dessous.")?
            .goto(&return_join)?;
        where_dessous(menu.option("Where can I find Dessous?")?)?
            .nl("Well, he is a vampyre, so fresh blood would almost certainly entice him out.")?
            .nl("However, even though he is a frail and decrepit example of our species, he will be able to kill a weakling human such as yourself extremely easily. Having him in a bloodlust as he does so, will not make")?
            .nl("your job any easier.")?
            .goto(&return_join)?;
        menu.option("How can I kill Dessous?")?
            .pl("So what advice can you give me on killing Dessous?")?
            .nl("As ancient and weak as Dessous is, he is still more than a match for the likes of you.")?
            .nl("That is, assuming you were to fight him fairly.")?
            .nl("My proposal would be for you to even the odds up a little bit...")?
            .pl("How would I go about doing that?")?
            .nl("Well, my plan would be as follows. First, take a silver bar to the man living in the sewers in Draynor. He was an assistant to Count Draynor in some of his...")?
            .nl("more interesting experiments many years past. Tell him you need a sacrificial offering pot. He will know what you speak of, it is a unique type of container used in various ancient vampyric ceremonies.")?
            .nl("Then take the pot to Entrana and get it blessed by the Head Monk. This will lend the pot some holy power.")?
            .nl("If you then bring that silver pot back to me, I will provide you with some fresh blood, to put into it. To that pot of blood, you will add some crushed garlic, and some spice to disguise the smell.")?
            .nl("Use that pot of blood upon Dessous' tomb, and he will be unable to resist rising and drinking from it.")?
            .nl("The combination of garlic, silver, and blessings from Saradomin will act upon him as a poison, and allow you to kill him.")?
            .nl("This is just my suggestion of course, you may ignore it if you wish, although I offer no guarantees of your ability to defeat him otherwise.")?
            .nl("Was there anything else you wanted?")?
            .goto(&return_join)?;
        never_mind(menu.option("Actually, I don't need to know anything.")?)?;

        let pots = branch.on_value(2)?.branch(|host, player| {
            let held =
                f::held(host, player, BLESSED_POT, 1)? || f::held(host, player, SILVER_POT, 1)?;
            Ok(i32::from(held))
        })?;
        pots.on_value(1)?
            .p(&[
                "I found Ruantun in Draynors sewers.",
                "He made me this pot, now where can I get some fresh",
                "blood to fill it with?",
            ])?
            .between_stage(|host, df, player, _, _| {
                host.api_send_message(
                    player,
                    "Malak cuts you and pours some of your blood into the pot.",
                )?;
                if remove(host, player, SILVER_POT)? {
                    f::give(host, player, SILVER_POT_BLOOD, 1)?;
                } else if remove(host, player, BLESSED_POT)? {
                    f::give(host, player, BLESSED_POT_BLOOD, 1)?;
                }
                let npc = df.npc().ok_or(d::Error::Null)?;
                host.api_animate(Actor::Npc(&npc), Anim::new(1264), false)?;
                H::malak_manual_hit(host, player, 5)
            })?
            .linel("Malak cuts you and pours some of your blood into the pot.")?
            .pl("Ow!")?
            .nl("There you go. As fresh as it gets.")?
            .pl("Thanks for nothing.")?
            .nl("Come and speak to me again when you have managed to kill Dessous.")?
            .end()?;
        let menu = pots
            .on_value(0)?
            .nl("Why are you still here? I notice Dessous still lives.")?
            .options()?;
        where_dessous(menu.option("Where can I find Dessous?")?)?
            .nl("Come and see my when you have prepared a silver ritual pot in the manner I have told you.")?
            .nl("I will ensure that you get some fresh blood that you may taint with garlic and spices, to lure our Dessous.")?
            .end()?;
        menu.option("How do I kill Dessous again?")?
            .pl("How am I supposed to kill Dessous again?")?
            .nl("Take a silver bar to the man in the Draynor sewers. He will fashion a ritualistic pot for you, which you should then take to Entrana and get blessed.")?
            .nl("When you have done that, come back here and speak to me, I will provide you with some fresh blood which you will then crush some garlic into, and then add some spices to hide the garlic.")?
            .nl("In this way, you will be able to lure him from his tomb and he should be sufficiently weakened to be vulnerable to your attacks.")?
            .end()?;
        never_mind(menu.option("Actually, I don't need to know anything.")?)?;

        branch
            .on_value(3)?
            .nl("Ah, the wandering hero returns! I take it you have dispatched poor old Dessous for me?")?
            .pl("Quit playing games with me, Malak. I want that diamond, and I want it now!")?
            .between_stage(|host, _, player, _, _| {
                if dt::sub_stage(host, player, BLOOD)? == 3 {
                    f::give(host, player, BLOOD_DIAMOND, 1)?;
                    dt::set_sub_stage(host, player, BLOOD, 100)?;
                }
                Ok(())
            })?
            .nl("Do not take that tone of voice with me, meat. You should be thankful I have allowed you your life.")?
            .nl("Here, take your precious little bauble.")?
            .nl("I will take that silver pot from you as well, humans are not meant to possess such artefacts. Now get out of my sight, our deal is complete, and if I see you here again I will not hesistate to take you to")?
            .nl("Lord Drakan.")?
            .nl("He will be extremely pleased to meet the murderer of poor Dessous, I suspect.")?
            .end()?;

        let lost = branch
            .on_value(100)?
            .branch(|host, player| Ok(i32::from(!f::held(host, player, BLOOD_DIAMOND, 1)?)))?;
        lost.on_value(1)?
            .pl("Where is the Diamond of Blood? I know you have it!")?
            .between_stage(|host, _, player, _, _| f::give(host, player, BLOOD_DIAMOND, 1))?
            .nl("Do not take that tone of voice with me, meat. Here, take your bauble. I have no use for it.")?
            .end()?;
        lost.on_value(0)?
            .nl("Be lucky I have let you live, meat. Our deal is done, I wish no further dealing with you.")?
            .end()?;

        dt::on_stages(b, &[10, 11, 12, 13, 100])
            .nl("Be lucky I have let you live, meat. Our deal is done, I wish no further dealing with you.")?
            .end()?;
        Ok(())
    })
}

/// ContentAPI `removeItem(player, id)` from the inventory.
fn remove<H: content::Host>(host: &mut H, player: &NodeHandle, id: i32) -> Result<bool> {
    host.api_remove_item(
        player,
        content::ItemArg::Id(id),
        content::ApiContainer::Inventory,
    )
}
