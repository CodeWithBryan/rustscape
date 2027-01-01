//! `DrFenkenstrainDialogue` and the file it opens, `DrFenkenstrainDialogueFile`
//! (content/region/morytania/quest/creatureoffenkenstrain/DrFenkenstrainDialogue.kt).
//!
//! Dr Fenkenstrain (1670; the plugin also claims 1668 and 1669) interviews the player from stage 1 (two
//! recorded answers, the fourth of each, take the job: stage 2), takes the four body parts (stage 3), the needle
//! and five threads (varp 399 at 3, stage 4), sends the player to the lightning conductor, then hands over the
//! tower key (stage 6). The helpers here (`stage`, `advance`, `on_stages`) serve Creature of Fenkenstrain's other
//! dialogues too.
//!
//! Checked against fixtures/fenkenstrain-dialogue (oracle/fenkenstrain-dialogue), which compiles the class
//! with CreatureOfFenkenstrain under the quest kit's overlay; docs/creature-of-fenkenstrain.md has the scope.
//! The DialogueBuilderFiles are built with the dialogue library's builder (`dialogue_dsl::builder`); the quest
//! calls go through Rune Mysteries' quest service.
use super::creature_of_fenkenstrain::{
    ATTRIBUTE_ARMS, ATTRIBUTE_HEAD, ATTRIBUTE_LEGS, ATTRIBUTE_NEEDLE, ATTRIBUTE_THREAD,
    ATTRIBUTE_TORSO, CREATURE_OF_FENKENSTRAIN, FENKENSTRAIN_VARP,
};
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
        everyday::{ApiContainer, Attr, ItemArg},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.WEREWOLF_1668`, `NPCs.WEREWOLF_1669`, `NPCs.DR_FENKENSTRAIN_1670`.
pub const FENKENSTRAIN_IDS: [i32; 3] = [1668, 1669, 1670];
/// The parts, the needle and the thread.
pub const ARMS: i32 = 4195;
pub const LEGS: i32 = 4196;
pub const TORSO: i32 = 4194;
pub const HEAD: i32 = 4198;
pub const NEEDLE: i32 = 1733;
pub const THREAD: i32 = 1734;
/// `Items.TOWER_KEY_4185`.
pub const TOWER_KEY: i32 = 4185;
/// The interview's recorded answers.
pub const FIRST_QUESTION: &str = "creature-of-fenkenstrain:first-question";
pub const SECOND_QUESTION: &str = "creature-of-fenkenstrain:second-question";

/// This module's entries in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.quest.creatureoffenkenstrain.DrFenkenstrainDialogue",
    topic: "fenkenstrain-dialogue",
    live: true,
};

/// `DrFenkenstrainDialogue()`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DrFenkenstrainDialogue)
}

/// ContentAPI `getQuestStage(player, Quests.CREATURE_OF_FENKENSTRAIN)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, CREATURE_OF_FENKENSTRAIN, QuestCall::ApiStage)
}
/// `if (getQuestStage(player, quest) == from) setQuestStage(player, quest, to)`.
pub fn advance<H: content::Host>(host: &mut H, p: &NodeHandle, from: i32, to: i32) -> Result<()> {
    if stage(host, p)? == from {
        quest_value(
            host,
            p,
            CREATURE_OF_FENKENSTRAIN,
            QuestCall::ApiSetStage(to),
        )?;
    }
    Ok(())
}
/// `b.onQuestStages(Quests.CREATURE_OF_FENKENSTRAIN, *stages)`: the repository's stage (as `dt::on_stages`).
pub fn on_stages<H: content::Host>(b: &mut Builder<H>, stages: &'static [i32]) -> Builder<H> {
    b.on_predicate(move |host, player| {
        let stage = quest_value(
            host,
            player,
            CREATURE_OF_FENKENSTRAIN,
            QuestCall::RepositoryStage,
        )?;
        Ok(stages.contains(&stage))
    })
}
/// ContentAPI `getAttribute(player, key, false)`.
fn attr<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    dt::attr_bool(host, p, key, false)
}
/// `player.getAttribute(key, -1)` compared as an Int.
fn answer<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<i32> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(-1),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
    }
}

/// `allPartsSubmitted(player)`: the four attributes, `&&` stopping at the first unset.
fn all_parts<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    for key in [
        ATTRIBUTE_ARMS,
        ATTRIBUTE_LEGS,
        ATTRIBUTE_TORSO,
        ATTRIBUTE_HEAD,
    ] {
        if !attr(host, p, key)? {
            return Ok(false);
        }
    }
    Ok(true)
}
/// `reqArms` and its siblings: the part not yet given and one held.
fn req<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str, id: i32) -> Result<bool> {
    Ok(!attr(host, p, key)? && content::Services::api_in_inventory(host, p, id, 1)?)
}
/// The body-parts option's predicate (and, negated, the where-to-find one's).
fn any_part<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    Ok(all_parts(host, p)?
        || req(host, p, ATTRIBUTE_ARMS, ARMS)?
        || req(host, p, ATTRIBUTE_LEGS, LEGS)?
        || req(host, p, ATTRIBUTE_TORSO, TORSO)?
        || req(host, p, ATTRIBUTE_HEAD, HEAD)?)
}

/// `hasPart(b, item, attributeToSet, successMsg)`: a branch on the part not given and held; 1 sets the attribute,
/// removes the item and thanks the player; both rejoin after.
fn has_part<H: content::Host>(
    b: Builder<H>,
    (item, id, amount): (H::Item, i32, i32),
    key: &'static str,
    success: &str,
) -> Result<Builder<H>>
where
    H::Item: Clone + Send + Sync + 'static,
{
    let root = b.clone();
    let branch = b.branch(move |host, player| {
        let ok = !attr(host, player, key)?
            && content::Services::api_in_inventory(host, player, id, amount)?;
        Ok(i32::from(ok))
    })?;
    let join = root.placeholder()?;
    branch.on_value(0)?.goto(&join)?;
    branch
        .on_value(1)?
        .between_stage(move |host, _, player, _, _| {
            content::Services::api_set_attribute(host, player, key, Attr::Bool(true))?;
            content::Services::api_remove_item(
                host,
                player,
                ItemArg::Item(&item),
                ApiContainer::Inventory,
            )?;
            Ok(())
        })?
        .nl(success)?
        .goto(&join)?;
    join.builder()
}

/// `DrFenkenstrainDialogue`.
pub struct DrFenkenstrainDialogue;
impl<H: content::Host> PluginBody<H> for DrFenkenstrainDialogue {
    fn class_name(&self) -> &str {
        "DrFenkenstrainDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(FENKENSTRAIN_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DrFenkenstrainDialogue).map(Some)
    }
    /// `openDialogue(player, DrFenkenstrainDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = fenkenstrain_file(host)?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DrFenkenstrainDialogueFile()`: `create(DialogueBuilder(this))`, its six `Item`s made in the order `create`
/// makes them (the four parts, the needle, the five threads).
pub fn fenkenstrain_file<H: content::Host>(host: &mut H) -> Result<File<H>>
where
    H::Item: Clone + Send + Sync + 'static,
{
    let arms = (host.new_item_amount(ARMS, 1)?, ARMS, 1);
    let legs = (host.new_item_amount(LEGS, 1)?, LEGS, 1);
    let torso = (host.new_item_amount(TORSO, 1)?, TORSO, 1);
    let head = (host.new_item_amount(HEAD, 1)?, HEAD, 1);
    let needle = (host.new_item_amount(NEEDLE, 1)?, NEEDLE, 1);
    let thread = (host.new_item_amount(THREAD, 5)?, THREAD, 5);
    builder::file("DrFenkenstrainDialogueFile", move |b| {
        on_stages(b, &[0])
            .nl("Have you come to apply for the job?")?
            .plx(F::Thinking, "What job?")?
            .nl("I've posted a note on the signpost in Canifis about it. Go take a look at it first.")?
            .end()?;

        let menu = on_stages(b, &[1])
            .nl("Have you come to apply for the job?")?
            .options()?;
        let apply = b.placeholder()?;
        menu.option("Yes")?
            .pl("Yes, if it pays well.")?
            .goto(&apply)?;
        menu.option_playerl("No.")?.end()?;
        let first = apply
            .builder()?
            .nl("I'll have to ask you some questions first.")?
            .pl("Okay...")?
            .nl("How would you describe yourself in one word?")?
            .options()?;
        let asked = b.placeholder()?;
        let first = first.record_attribute(FIRST_QUESTION);
        for answer in ["Stunning.", "Awe-inspiring.", "Breathtaking.", "Braindead."] {
            first.option_playerl(answer)?.goto(&asked)?;
        }
        let second = asked
            .builder()?
            .nl("Mmmm, I see.")?
            .nl("Just one more question. What would you say is your greatest skill?")?
            .options()?;
        let skilled = b.placeholder()?;
        let second = second.record_attribute(SECOND_QUESTION);
        for answer in ["Combat.", "Magic.", "Cooking.", "Grave-digging."] {
            second.option_playerl(answer)?.goto(&skilled)?;
        }
        let hired = skilled
            .builder()?
            .nl("Mmmm, I see.")?
            .branch(|host, player| {
                let ok = answer(host, player, FIRST_QUESTION)? == 3
                    && answer(host, player, SECOND_QUESTION)? == 3;
                Ok(i32::from(ok))
            })?;
        hired
            .on_value(0)?
            .nl("Looks like you're not the @g[man,woman] for the job.")?
            .end()?;
        hired
            .on_value(1)?
            .nl("Looks like you're just the @g[man,woman] for the job! Welcome aboard!")?
            .pl("Is there anything you'd like me to do for you, sir?")?
            .nl("Yes, there is. You're highly skilled at grave-digging, yes?")?
            .pl("Err...yes, that's what I said.")?
            .nl("Excellent. Now listen carefully. I need you to find some...stuff...for me.")?
            .pl("Stuff?")?
            .nl("That's what I said...stuff.")?
            .pl("What kind of stuff?")?
            .nl("Well...dead stuff.")?
            .pl("Go on...")?
            .nl("I need you to get me enough dead body parts for me to stitch together a complete body, which I plan to bring to life.")?
            .pl("Right...okay...if you insist.")?
            .end_with(|host, _, player| advance(host, player, 1, 2))?;

        let menu = on_stages(b, &[2]).options()?;
        let parts = b.placeholder()?;
        menu.option_if("I have some body parts for you.", any_part)?
            .pl("I have some body parts for you.")?
            .goto(&parts)?;
        menu.option_if("Do you know where I could find body parts?", |host, player| {
            Ok(!any_part(host, player)?)
        })?
        .pl("Do you know where I could find body parts?")?
        .nl("The soil of Morytania is unique in its ability to preserve the bodies of the dead, which is one reason why I have chosen to carry out my experiments here.")?
        .nl("I recommend digging up some graves in the local area. To the south-east you will find the Haunted Woods; I believe there are many graves there.")?
        .nl("There is also a mausoleum on an island west of this castle. I expect the bodies that are buried there to be extremely well preserved, as they were wealthy in life.")?
        .end()?;
        menu.option_playerl("Remind me what you want me to do.")?
            .nl("I need you to get me enough dead body parts for me to stitch together a complete body, which I plan to bring to life.")?
            .pl("Right...okay...if you insist.")?
            .end()?;
        menu.option_playerl("Why are you trying to make this creature?")?
            .nl("I came to the land of Morytania many years ago, to find a safe sanctuary for my experiments. This abandoned castle suited my purposes exactly.")?
            .pl("What were you experimenting in?")?
            .nl("Oh, perfectly innocent experiments - for the good of mankind.")?
            .pl("Then why did you need to come to Morytania?")?
            .nl("Enough questions, now. Get back to your work.")?
            .end()?;
        menu.option_playerl("Will this creature put me out of a job?")?
            .nl("No, my friend. I have a very special purpose in mind for this creature.")?
            .end()?;
        menu.option_playerl("I must get back to work, sir.")?
            .end()?;
        let after = parts.builder()?;
        let after = has_part(
            after,
            arms,
            ATTRIBUTE_ARMS,
            "Great, you've brought me some arms.",
        )?;
        let after = has_part(
            after,
            legs,
            ATTRIBUTE_LEGS,
            "Excellent, you've brought me some legs.",
        )?;
        let after = has_part(
            after,
            torso,
            ATTRIBUTE_TORSO,
            "Splendid, you've brought me a torso.",
        )?;
        let after = has_part(
            after,
            head,
            ATTRIBUTE_HEAD,
            "Fantastic, you've brought me a head.",
        )?;
        let done = after.branch(|host, player| Ok(i32::from(all_parts(host, player)?)))?;
        done.on_value(0)?.end()?;
        done.on_value(1)?
            .nl("Superb! Those are all the parts I need. Now to sew them together...")?
            .nl("Oh bother! I haven't got a needle or thread!")?
            .nl("Go and get me a needle, and I'll need 5 lots of thread.")?
            .end_with(|host, _, player| advance(host, player, 2, 3))?;

        let asked = on_stages(b, &[3]).nl("Where are my needle and thread, @name?")?;
        let asked = has_part(asked, needle, ATTRIBUTE_NEEDLE, "Ah, a needle. Wonderful.")?;
        let asked = has_part(asked, thread, ATTRIBUTE_THREAD, "Some thread. Excellent.")?;
        let sewn = asked.branch(|host, player| {
            let ok = attr(host, player, ATTRIBUTE_NEEDLE)? && attr(host, player, ATTRIBUTE_THREAD)?;
            Ok(i32::from(ok))
        })?;
        sewn.on_value(0)?.end()?;
        sewn.on_value(1)?
            .between_stage(|host, _, player, _, _| {
                content::Services::set_varp(host, player, FENKENSTRAIN_VARP, 3, true)
            })?
            .l(&[
                "Fenkenstrain uses the needle and thread to sew the body parts",
                "together. Soon, a hideous creature lies inanimate on the ritual table.",
            ])?
            .nl("Perfect. But I need one more thing from you - flesh and bones by themselves do not make life.")?
            .pl("Really?")?
            .nl("I have honed to perfection an ancient ritual that will give life to this creature, but for this I must harness the very power of Nature.")?
            .pl("And what power is this?")?
            .nl("The power of lightning.")?
            .pl("Sorry, can't make lightning, you've got the wrong @g[man,woman]-")?
            .nl("Silence your insolent tongue! The storm that brews overhead will create the lightning. What I need you to do is to repair the lightning conductor on the balcony above.")?
            .pl("Repair the lightning conductor, right. Can I have a break, soon? By law I'm entitled to 15 minutes every-")?
            .nl("Repair the conductor and BEGONE!!")?
            .end_with(|host, _, player| advance(host, player, 3, 4))?;

        on_stages(b, &[4])
            .plx(F::Thinking, "How do I repair the lighting conductor?")?
            .nl("Oh, it would be easier to do it myself! If you find a conductor mould you should be able to cast a new one.")?
            .nl("Remember this, @name, my experiment will only work with a conductor made from silver.")?
            .end()?;

        on_stages(b, &[5])
            .pl("So did it work, then?")?
            .nl("Yes, I'm afraid it did, @name - all too well.")?
            .plx(F::Suspicious, "I can't see it anywhere.")?
            .nl("I tricked it into going up to the Tower, and there it remains, imprisoned.")?
            .plx(F::Suspicious, "So the creature wasn't all you'd hoped then?")?
            .nl("...oh, what have I done...")?
            .plx(F::Suspicious, "Oh, I see, we're developing a sense of right and wrong now are we?")?
            .plx(F::Suspicious, "Bit late for that, I'd say.")?
            .nl("I have no control over it! It's coming to get me!")?
            .plx(F::Suspicious, "What do you want me to do about it?")?
            .nl("Destroy it!!! Take the key to the Tower and take back the life I never should have granted!!!")?
            .end_with(|host, _, player| {
                advance(host, player, 5, 6)?;
                content::Services::api_add_item_or_drop(host, player, TOWER_KEY, 1)
            })?;

        on_stages(b, &[6])
            .nl("So have you destroyed it?!!?")?
            .pl("Not yet.")?
            .nl("Please, hurry - save me!!!!")?
            .end()?;

        on_stages(b, &[7])
            .nl("So have you destroyed it?!!?")?
            .pl("Never, now that he has told me the truth!")?
            .nl("Oh my, oh my, this is exactly what I feared!")?
            .nl("Why did you have to pick Rologarth's brain of all brains?!?")?
            .pl("I'm through working for you.")?
            .nl("No! I refuse to release you! You must help me build another creature to destroy this dreadful mistake!!")?
            .end()?;

        on_stages(b, &[8, 100])
            .nl("theyrecomingtogetme theyrecomingtogetme...")?
            .pl("It is all you deserve. Lord Rologarth is master of this castle once more. Let him protect you - if he wants to.")?
            .nl("theyrecomingtogetme theyrecomingtogetme...")?
            .end()
    })
}
