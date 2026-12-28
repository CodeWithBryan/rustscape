//! `EblisDialogue` and the file it opens, `EblisDialogueFile`
//! (content/region/desert/quest/deserttreasure/EblisDialogue.kt). Eblis
//! (1923) of the Bandit Camp: from Desert Treasure stage 6 he tells of the
//! four diamonds and asks for the scrying glasses' ingredients (stage 7);
//! once every ingredient is handed over (EblisCollectionsListeners, the
//! `eblis-collections-listeners` port) he goes to set up the mirrors
//! (stage 8).
//!
//! Checked against fixtures/eblis-dialogue (oracle/eblis-dialogue), which
//! compiles the file with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit's overlay; docs/desert-treasure.md has
//! the scope.
use super::{
    desert_treasure as q,
    dt::{self, Chain},
};
use crate::world::{
    content,
    dialogue::{self as d, FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::{
        builder::{self, Builder},
        lines, texts,
    },
};

/// `NPCs.EBLIS_1923`.
pub const EBLIS: i32 = 1923;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.EblisDialogue",
    topic: "eblis-dialogue",
    live: true,
};

/// `EblisDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EblisDialogue)
}

/// `EblisDialogue`.
pub struct EblisDialogue;
impl<H: content::Host> PluginBody<H> for EblisDialogue {
    fn class_name(&self) -> &str {
        "EblisDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![EBLIS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EblisDialogue).map(Some)
    }
    /// `openDialogue(player!!, EblisDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The ingredients, each with the count `checkAllGiven` wants, in its order.
pub const INGREDIENTS: [(&str, i32); 7] = [
    (q::ATTR_MAGIC_LOGS, 12),
    (q::ATTR_STEEL_BARS, 6),
    (q::ATTR_MOLTEN_GLASS, 6),
    (q::ATTR_BONES, 1),
    (q::ATTR_ASHES, 1),
    (q::ATTR_CHARCOAL, 1),
    (q::ATTR_BLOOD_RUNE, 1),
];

/// `EblisDialogueFile.checkAllGiven(player)`: each count at least its need
/// (`&&` stops at the first short).
pub fn check_all_given<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    for (attribute, need) in INGREDIENTS {
        if dt::sub_stage(host, p, attribute)? < need {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `df.interpreter!!.sendDialogues(npc!!.id, FacialExpression.NEUTRAL, ...)`
/// of the remaining counts: `need - getAttribute(player, attribute, 0)`
/// with each line's words around it, read in order.
fn remaining<H: content::Host>(
    host: &mut H,
    df: &File<H>,
    p: &NodeHandle,
    parts: &[(&str, &str, i32, &str)],
) -> Result<()> {
    let interpreter = df.interpreter().ok_or(d::Error::Null)?;
    let npc = df.npc().ok_or(d::Error::Null)?;
    let id = d::Host::npc_id(host, &npc)?;
    let mut said = Vec::new();
    for (before, attribute, need, after) in parts {
        let left = need.wrapping_sub(dt::sub_stage(host, p, attribute)?);
        said.push(format!("{before}{left}{after}"));
    }
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let neutral = F::or_unset(Some(F::Neutral));
    interpreter.send_dialogues(host, id, neutral, false, &lines(&texts(&said)))?;
    Ok(())
}

fn to_seven<H: content::Host>(host: &mut H, _: &File<H>, player: &NodeHandle) -> Result<()> {
    dt::advance(host, player, 6, 7)
}

/// `EblisDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("EblisDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[0, 1, 2, 3, 4])
            .nl("Leave us to our fate. We care nothing for the world that betrayed us, or those that come from it.")?
            .end()?;

        let menu = dt::on_stages(b, &[5, 6])
            .pl("Hello. I represent the Museum of Varrock, and I have reason to believe there may be some kinds of artefacts of historical significance in the nearby area...")?
            .nl("Ah yes. The only time people care about our existence is when they think they have something to gain from us.")?
            .nl("I have nothing to say to you. You and your kind are not welcome here.")?
            .pl("Please, if I can just have a few minutes of your time to ask some questions...?")?
            .nl("(sigh) I suppose I can spare you that. What do you wish to know about?")?
            .options()?;
        let story = menu
            .option("Why is this village so hostile?")?
            .pl("Why are all of the people here so hostile? You would think I was asking you for money instead of just for answers to a few questions...")?
            .nl("It is a long story, and I doubt you have much interest in hearing it. Your sort never are, you just take what you can of ours, and then abandon us once more to the desert.")?
            .options()?;
        story
            .option("No, I want to hear this story.")?
            .pl("Actually, I'd be quite interested to hear what it is you have to say to excuse the attitude everybody in this village seems to have.")?
            .nl("Ah, it all begun many generations ago, when our ancestors were the proud rulers of these lands...")?
            .nl("My ancestors lived far to the North of here, and our lands stretched from the sea in the East to the river Lum, and the mountain of ice. From coast to coast, North to South, our domain was absolute.")?
            .nl("Our god was kind to us, and blessed us with prosperity and happiness, and in return we were merciless to his enemies wherever we found them.")?
            .nl("Then came the betrayal.")?
            .nl("Our god was banished, leaving us helpless to our fates.")?
            .nl("Without his protection, we were forced to fend for ourselves once more, against the enemies that sought to destroy us through their petty jealousies.")?
            .nl("But we did not succumb without fighting! The spiteful Saradomin and pathetic Zamorak warred with each other, but the hatred they had for each other was as nothing to the hatred they held towards us!")?
            .nl("With each battle they waged, we lost more and more land, unable to fight on all fronts, and were pushed further and further South into this gods-forsaken desert.")?
            .nl("Our greatest hero, Azzanadra, was finally trapped in a strange stone structure to the South of here, and bound within by terrible powers...")?
            .nl("And with that our lands, our homes, our very lives were stolen from us! Too weak to reclaim what was rightfully ours, we made our homes here, knowing that someday Azzanadra will")?
            .nl("return with his magnificent power, and bring us back to our former glory...")?
            .pl("So you're upset because of something that happened hundreds of years ago?")?
            .pl("Seems to me like maybe you should find some closure, and let the past go...")?
            .nl("The insults heaped upon my race will never be forgotten, will never be forgiven and will never again be overlooked.")?
            .nl("Someday, a harsh wind will blow upon this land, uncovering the wrongs of the past, and we will get back what is rightfully ours. Until such a day we will bide our time here, and will")?
            .nl("always be ready with our blades for our righteous vengeance.")?
            .end()?;
        story
            .option("I don't care about your story.")?
            .pl("I don't really care what your story is to be honest, there is no excuse for such rudeness or hostility.")?
            .pl("I have done nothing wrong to you, but everybody here treats me like I have committed some great crime against the village.")?
            .nl("That is because, from our point of view, you have.")?
            .pl("What? Just because I entered your village?")?
            .nl("You have no right to be here! You have no right to the life you have, for it was taken at our expense!")?
            .pl("Whatever... No wonder all you loonies live out here in the desert by yourselves.")?
            .end()?;
        menu.option("Do you know anything about treasure near here?")?
            .pl("I was wondering if you knew anything about some treasure somewhere around here?")?
            .pl("I have some evidence that there might be some kind of treasure hidden very close to this village...")?
            .nl("If I knew of any treasure I would not choose to spend my life in this gods-forsaken desert.")?
            .end()?;
        menu.option("Do you know anything about a fortress near here?")?
            .pl("Do you know anything about some kind of fortress nearby? I have reason to believe there is, or at least used to be, some kind of fortress very close to here...")?
            .nl("Nobody would build anything in this wasteland unless they were forced to, to survive.")?
            .nl("I know of no fortress, I know of no reason why anyone would ever bother doing anything out here in the desert.")?
            .end()?;
        let willing = menu
            .option_if("Tell me of the four diamonds of Azzanadra.", |host, player| {
                Ok(dt::stage(host, player)? == 6)
            })?
            .pl("So tell me... Did you ever hear of something called the Diamonds of Azzanadra?")?
            .nl("This is the treasure which you seek???")?
            .nl("Please accept my apologies noble @g[sir,madam]! I thought you were but some opportunistic thief, looking to steal what heritage we have left! Now I see that you are in fact a brave adventurer,")?
            .nl("looking to restore our glories back upon us!")?
            .pl("Uh... yeah... So anyway, you have heard of them?")?
            .nl("Heard of them? Of course I have heard of them! They are the legacy of the great Mahjarrat hero, Azzanadra!")?
            .pl("So... do you have any idea where they might be? I have a feeling they will be very valuable.")?
            .pl("Uh, valuable as historical artefacts I mean, obviously.")?
            .nl("They were stolen by warriors of the false god Zamorak generations ago. When you find the warriors, you will find the diamonds.")?
            .nl("I suspect they will not willingly part with such objects of power however.")?
            .n(&["Beware too, for these warriors are very powerful;", "they have taken the powers of the diamonds into themselves!"])?
            .pl("How do you mean?")?
            .nl("Each diamond has an elemental quality...")?
            .nl("There is the Diamond of Blood, the Diamond of Ice, the Diamond of Smoke and the Diamond of Shadow.")?
            .nl("You should expect the warriors to have taken some aspect of these diamonds as their own...")?
            .pl("Do you have any idea how I could track down these warriors somehow, then?")?
            .nl("There is an ancient spell I know of that may spy upon such power... But it will require a few ingredients for it to work.")?
            .nl("Should you be willing to get these ingredients for me, I will be able to locate the rough area where each of these warriors has taken refuge. The spell is imprecise, but it should help you get on the")?
            .nl("right track in your search.")?
            .nl("Is your desire for our freedom strong enough? Will you gather the ingredients for this spell for me?")?
            .options()?;
        let understood = willing
            .option("Yes")?
            .pl("Sure, what do you need?")?
            .nl("For this spell, I will need to make some scrying glasses. I will need enough so that we can view the realm in its entirety.")?
            .nl("When enchanted, the scrying glass will be able to let us view any area that has been influenced by the presence of the Diamonds of Azzanadra.")?
            .pl("Okay, but what exactly do you need for this spell?")?
            .nl("Well, six scrying glasses should be sufficient. For each scrying glass, I will need two magic logs, a steel bar and some molten glass. This makes a total of 12 magic logs, 6 pieces of molten")?
            .nl("glass, and 6 steel bars.")?
            .nl("In addition, for the actual spell to enchant the glasses, I will require one set of normal bones, some ash, some charcoal and a single blood rune.")?
            .nl("Do you understand me, adventurer?")?
            .pl("Quick question; what kind of bones do you need?")?
            .nl("Standard bones. Other types of bones are of no use to me in this spell.")?
            .options()?;
        understood
            .option("Yes, I will go get those for you.")?
            .pl("It's a slightly odd collection of ingredients, but I shouldn't have too much trouble getting those for you.")?
            .end_with(to_seven)?;
        understood
            .option("No, please repeat those ingredients.")?
            .nl("Before I can complete the spell I will still need the following items;")?
            .n(&["12 magic logs", "6 steel bars", "6 molten glass"])?
            .n(&["1 bones,", "1 ashes,", "1 charcoal", "and 1 blood rune."])?
            .end_with(to_seven)?;
        willing
            .option("No")?
            .pl("Actually I don't feel like going on a shopping trip for you right now.")?
            .nl("As you wish. I should have known not to get my hopes up that our long cursed life may soon be at an end...")?
            .end()?;
        menu.option("Nothing thanks.")?
            .pl("Actually, there was nothing I really wanted to ask you about.")?
            .nl("Yes, it is exactly like your sort to waste my time in such a way.")?
            .end()?;

        let branch = dt::on_stages(b, &[7])
            .branch(|host, player| Ok(i32::from(check_all_given(host, player)?)))?;
        branch
            .on_value(1)?
            .nl("Excellent! Those are all the ingredients I need to create the scrying glasses.")?
            .nl("I will find a suitable spot in the desert to the East of here, and set them up. When you are ready to begin your search, please come and find me there, I will show you how to utilise the")?
            .nl("mirrors to find the diamonds.")?
            .end_with(|host, _, player| dt::advance(host, player, 7, 8))?;
        branch
            .on_value(0)?
            .nl("Before I can complete the spell I will still need the following items;")?
            .manual_stage(|host, df, player, _, _| {
                remaining(
                    host,
                    df,
                    player,
                    &[
                        ("", q::ATTR_MAGIC_LOGS, 12, " magic logs"),
                        ("", q::ATTR_STEEL_BARS, 6, " steel bars"),
                        ("", q::ATTR_MOLTEN_GLASS, 6, " molten glass"),
                    ],
                )
            })?
            .manual_stage(|host, df, player, _, _| {
                remaining(
                    host,
                    df,
                    player,
                    &[
                        ("", q::ATTR_BONES, 1, " bones,"),
                        ("", q::ATTR_ASHES, 1, " ashes,"),
                        ("", q::ATTR_CHARCOAL, 1, " charcoal"),
                        ("and ", q::ATTR_BLOOD_RUNE, 1, " blood rune."),
                    ],
                )
            })?
            .end()?;

        dt::on_stages(b, &[8, 9, 10])
            .nl("Meet me again in the desert East of here, I will use these ingredients to create a scrying glass for you.")?
            .end()?;
        dt::on_stages(b, &[100])
            .nl("Meet me again in the desert East of here.")?
            .end()?;
        Ok(())
    })
}
