//! `RasoloDialogue` and the file it opens, `RasoloDialogueFile`
//! (content/region/desert/quest/deserttreasure/RasoloDialogue.kt). Rasolo
//! (1972), the travelling merchant south of Baxtorian Falls: his shop
//! before the shadow sub-stage starts; from stage 9 the bargain for the
//! ring of visibility (sub-stage 1), the reminders, the gilded cross traded
//! for the ring (2 to 3), the ring given again when lost, and his thanks.
//!
//! Checked against fixtures/rasolo-dialogue (oracle/rasolo-dialogue), which
//! compiles the file with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit overlay; docs/desert-treasure.md has
//! the scope. RasoloTradeListeners (the "trade" option) is
//! super::rasolo_trade_listeners.
use super::{
    desert_treasure::ATTR_SHADOW_STAGE as SHADOW,
    dt::{self, Chain},
};
use crate::world::{
    content::{self, ApiContainer, ItemArg, burthorpe::files as f},
    dialogue::{self as d, FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.RASOLO_1972`.
pub const RASOLO: i32 = 1972;
/// `Items.GILDED_CROSS_4674`, `Items.RING_OF_VISIBILITY_4657`.
pub const GILDED_CROSS: i32 = 4674;
pub const RING_OF_VISIBILITY: i32 = 4657;

/// `endWith { openNpcShop(player, npc!!.id) }`.
fn shop<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.end_with(|host, df, player| {
        let npc = df.npc().ok_or(d::Error::Null)?;
        let id = d::Host::npc_id(host, &npc)?;
        host.api_open_npc_shop(player, id)?;
        Ok(())
    })
}

fn no_thanks<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("No, not really.")?
        .nl("As you wish. I will travel wherever the business takes me.")?
        .end()
}

/// The way to Laheeb, up to the bandits' village.
fn directions<H: content::Host>(b: Builder<H>, annoyed: bool) -> Result<Builder<H>> {
    let b = b
        .nl("Well, as a travelling merchant I have roamed these lands for many years...")?
        .nl("To the far east of here there is an area that is dry and barren like the desert... it is called...")?
        .pl("Al Kharid?")?
        .nl("...Yes, Al Kharid. Now to the south of Al Kharid there is a passageway, it is called the...")?
        .pl("Shantay Pass.")?
        .nl("...Yes. I didn't realise you had travelled there yourself.")?
        .nl("Anyway, when you have gone through the Shantay Pass, you will find yourself in a hostile desert... You will need to bring water with you to keep your life. Now, to the south-west of this pass, you will find a small")?
        .nl("village...")?
        .pl("The Bedabin camp.")?;
    let b = if annoyed {
        b.nlx(
            F::Annoyed,
            "If you know where Laheeb lives, why did you ask me?",
        )?
    } else {
        b.nl("If you know where Laheeb lives, why did you ask me?")?
    };
    b.pl("I don't. Sorry, please continue.")?
        .nl("Well, okay then. Anyway, south of this encampment there is an area where few have ever been... It is a village of murderous bandits, and treacherous")?
        .nl("thieves... This is where Laheeb makes his home.")
}

/// "I lost that ring you gave me...": another ring (`addItem`).
fn lost_ring<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("I lost that ring you gave me...")?
        .nl("Then by all means, take another. Only a foolish merchant would give away his only stock!")?
        .end_with(|host, _, player| {
            host.api_add_item(player, RING_OF_VISIBILITY, 1, ApiContainer::Inventory)?;
            Ok(())
        })
}

const WARES: [&str; 3] = [
    "Greetings friend.",
    "I am Rasolo, the famous merchant.",
    "Would you care to see my wares?",
];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.RasoloDialogue",
    topic: "rasolo-dialogue",
    live: true,
};

/// `RasoloDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RasoloDialogue)
}

/// `RasoloDialogue`.
pub struct RasoloDialogue;
impl<H: content::Host> PluginBody<H> for RasoloDialogue {
    fn class_name(&self) -> &str {
        "RasoloDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![RASOLO])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RasoloDialogue).map(Some)
    }
    /// `openDialogue(player!!, RasoloDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `RasoloDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("RasoloDialogueFile", |b: &mut Builder<H>| {
        let menu = dt::on_stages(b, &[0, 1, 2, 3, 4, 5, 6, 7, 8])
            .n(&WARES)?
            .options()?;
        shop(menu.option("Yes")?)?;
        no_thanks(menu.option("No")?)?;

        let menu = b
            .on_predicate(|host, player| {
                Ok(dt::sub_stage(host, player, SHADOW)? == 0 && dt::stage(host, player)? >= 9)
            })
            .n(&WARES)?
            .options()?;
        shop(menu.option("Yes")?)?;
        no_thanks(menu.option("No")?)?;
        let b2 = menu
            .option("Ask about the Diamonds of Azzanadra")?
            .pl("No, actually I was looking for something specific...")?
            .nl("Hmmmm? And what would that be?")?
            .pl("I am looking for one of the Diamonds of Azzanadra. I have reason to believe it may be somewhere around here...")?
            .nl("Ahhh... The Shadow Diamond...")?
            .nl("I know the object of which you speak. It is guarded by a fearsome warrior known as Damis, they say, who lives in the shadows, invisible to prying eyes...")?
            .pl("How can I find this 'Damis' then?")?
            .nl("Well now... perhaps we can help each other out here.")?
            .nl("I have in my possession a small trinket, a ring, that allows its wearer to see the unseen...")?
            .pl("How much do you want for it?")?
            .nl("Ah, but it is not for sale... As such...")?
            .nl("I am offering to trade it for an item that was rightfully mine, but that was stolen by a bandit named Laheeb.")?
            .nl("The item is question is a gilded cross, that has some sentimental value to myself. I wish for you to recover this item for me, and I will happily let you have my ring of visibility.")?
            .pl("Where can I find this Laheeb?")?;
        let deal = directions(b2, true)?
            .nl("He will have hidden his stolen treasure somewhere in that village, I am sure of it. When you find his loot, you will find my gilded cross. Return it to me, and I will reward you with my ring")?
            .nl("of visibility, so that you may find Damis. Does this seem fair to you?")?
            .options()?;
        deal.option("Yes")?
            .pl("Not a problem. I'll be back with your cross before you know it.")?
            .end_with(|host, _, player| {
                if dt::sub_stage(host, player, SHADOW)? == 0 {
                    dt::set_sub_stage(host, player, SHADOW, 1)?;
                }
                Ok(())
            })?;
        deal.option("No")?
            .pl("Sounds like too much effort to me. I'll find this Damis by myself.")?
            .nl("As you wish.")?
            .end()?;

        let branch = b
            .on_predicate(|host, player| {
                Ok((1..=2).contains(&dt::sub_stage(host, player, SHADOW)?)
                    && dt::stage(host, player)? >= 9)
            })
            .nl("Have you retrieved my gilded cross for me yet?")?
            .branch(|host, player| {
                let held = dt::sub_stage(host, player, SHADOW)? == 2
                    && f::held(host, player, GILDED_CROSS, 1)?;
                Ok(i32::from(held))
            })?;
        let menu = branch
            .on_value(0)?
            .pl("No, not yet...")?
            .nl("Well what seems to be the problem?")?
            .options()?;
        let b2 = menu
            .option("Where can I find Laheeb?")?
            .pl("Where can I find this Laheeb?")?;
        directions(b2, false)?.end()?;
        menu.option("Can't I just buy your ring?")?
            .pl("Can't I just buy your ring?")?
            .nl("No, it is not for sale. Some things are more important than money, and the return of my gilded cross is one of them.")?
            .end()?;
        menu.option("Is Damis near here, then?")?
            .pl("Is Damis near here, then?")?
            .nl("You would be surprised to know just how close he is...")?
            .end()?;
        branch
            .on_value(1)?
            .pl("Yes I have!")?
            .nl("Excellent, excellent. Here, take this ring. While you wear it, you will be able to see the things that live in shadows...")?
            .nl("And you will be able to find the entrance to Damis' lair.")?
            .end_with(|host, _, player| {
                let item = ItemArg::Id(GILDED_CROSS);
                if host.api_remove_item(player, item, ApiContainer::Inventory)?
                    && dt::sub_stage(host, player, SHADOW)? == 2
                {
                    f::give(host, player, RING_OF_VISIBILITY, 1)?;
                    dt::set_sub_stage(host, player, SHADOW, 3)?;
                }
                Ok(())
            })?;

        let branch = b
            .on_predicate(|host, player| {
                Ok(dt::sub_stage(host, player, SHADOW)? == 3 && dt::stage(host, player)? >= 9)
            })
            .nl("So how goes your quest? Did you managed to find the Diamond you were looking for yet?")?
            .branch(|host, player| Ok(i32::from(f::held(host, player, RING_OF_VISIBILITY, 1)?)))?;
        branch
            .on_value(1)?
            .pl("Not yet...")?
            .nl("Well, his lair is very close to here. I suggest you look around for it.")?
            .end()?;
        lost_ring(branch.on_value(0)?)?;

        let menu = b
            .on_predicate(|host, player| {
                Ok(dt::sub_stage(host, player, SHADOW)? > 3 && dt::stage(host, player)? >= 9
                    || dt::stage(host, player)? >= 10)
            })
            .nl("Many thanks for returning my heirloom to me, adventurer. Would you like to buy something?")?
            .options()?;
        shop(menu.option("Yes")?)?;
        no_thanks(menu.option("No")?)?;
        lost_ring(
            menu.option_if("I lost that ring you gave me...", |host, player| {
                Ok(!f::held(host, player, RING_OF_VISIBILITY, 1)?)
            })?,
        )?;
        Ok(())
    })
}
