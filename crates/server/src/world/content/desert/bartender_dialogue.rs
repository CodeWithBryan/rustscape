//! `BartenderDialogue` and the file it opens, `BartenderDialogueFile`
//! (content/region/desert/quest/deserttreasure/BartenderDialogue.kt). The
//! bartender (1921) of the Bandit Camp: from Desert Treasure stage 5 a beer
//! (650 coins for the bandits' brew) gets him talking, and asking about the
//! four diamonds takes the quest to stage 6.
//!
//! Checked against fixtures/bartender-dialogue (oracle/bartender-dialogue),
//! which compiles the class with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit's overlay; docs/desert-treasure.md has
//! the scope.
use super::{
    desert_treasure::ATTR_BOUGHT_BEER,
    dt::{self, Chain},
};
use crate::world::{
    content::{self, burthorpe::files as f, everyday::Attr},
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder, OptionsBuilder},
};

/// `NPCs.BARTENDER_1921`.
pub const BARTENDER: i32 = 1921;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// `Items.BANDITS_BREW_4627`.
pub const BANDITS_BREW: i32 = 4627;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.BartenderDialogue",
    topic: "bartender-dialogue",
    live: true,
};

/// `BartenderDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BartenderDialogue)
}

/// `BartenderDialogue`.
pub struct BartenderDialogue;
impl<H: content::Host> PluginBody<H> for BartenderDialogue {
    fn class_name(&self) -> &str {
        "BartenderDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BARTENDER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BartenderDialogue).map(Some)
    }
    /// `openDialogue(player!!, BartenderDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn bought<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<i32> {
    Ok(i32::from(dt::attr_bool(
        host,
        player,
        ATTR_BOUGHT_BEER,
        false,
    )?))
}

/// The talk once the beer is bought, up to its menu (both stage bands).
fn had_drink<H: content::Host>(b: Builder<H>) -> Result<OptionsBuilder<H>> {
    b.nl("You've had your drink, now get out of here. I have nothing to say to the-")?
        .pl("No, Wait! Look, I'm here on an archaeological expedition for the Museum of Varrock.")?
        .pl("I am only here looking for artefacts...")?
        .nl("Oh really? Our inheritance is only sand and death. What do you expect to find out here in this desert forsaken by the gods?")?
        .options()
}

fn treasure<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("As I understand it there's some kind of hidden treasure in these parts...")?
        .nl("Look around @g[pal,lady]. Does it looks like there's any treasure near here?")?
        .nl("If I were you I'd get lost before someone takes a dislike to your face and removes it for you.")?
        .end()
}

fn diamonds<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.pl("I heard a rumour about four diamonds or crystals...")?
        .nl("The four diamonds of Azzanadra??? How came you to know of this?")?
        .pl("You've heard of them then?")?
        .nl("It's just a fairy tale for children. Maybe one of the village elders might know more, but it's not really something I care about.")?
        .nl("Now get out of here, your sort isn't welcome in my bar.")
}

fn fortress<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("Certain things have led me to believe there may be some kind of ruined fortress around here...")?
        .nl("Doubt it. What in the world would someone need to guard against in the middle of this desert?")?
        .nl("A bad attack of sand? I think you're on the wrong track, mister so-called archaeologist.")?
        .end()
}

/// `BartenderDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("BartenderDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[0, 1, 2, 3, 4])
            .nlx(
                F::Annoyed,
                "Get out of here. I have nothing to say to the likes of you.",
            )?
            .end()?;

        let branch = dt::on_stages(b, &[5]).branch(bought)?;
        let menu = had_drink(branch.on_value(1)?)?;
        treasure(menu.option("I heard about treasure...")?)?;
        diamonds(menu.option("I heard about four diamonds...")?)?
            .end_with(|host, _, player| dt::advance(host, player, 5, 6))?;
        fortress(menu.option("I heard about a fortress...")?)?;
        let menu = branch
            .on_value(0)?
            .nl("If you're not buying anything, I have nothing to say to you.")?
            .options()?;
        treasure(menu.option("Ask about Desert Treasure")?)?;
        let coins = menu
            .option("Buy a drink")?
            .branch(|host, player| Ok(i32::from(f::held(host, player, COINS, 650)?)))?;
        let buy = coins
            .on_value(1)?
            .nl("What's that? You wanna buy a beer? It'll cost ya 650 coins.")?
            .options()?;
        buy.option("Buy a beer")?
            .between_stage(|host, _, player, _, _| {
                if f::take(host, player, COINS, Some(650))? {
                    f::give(host, player, BANDITS_BREW, 1)?;
                    host.api_set_attribute(player, ATTR_BOUGHT_BEER, Attr::Bool(true))?;
                }
                Ok(())
            })?
            .nl("There you go. Now get out, we don't like your sort around here.")?
            .end()?;
        buy.option("Don't buy anything")?
            .nl("Get out of my bar then! We don't like your sort round here!")?
            .end()?;
        coins
            .on_value(0)?
            .nl("You ain't got the 650 coins it costs to buy it, and I'm glad 'cos I didn't want to serve you anyway.")?
            .end()?;

        let branch = dt::on_stages(b, &[6, 7, 8, 9, 10, 11]).branch(bought)?;
        let menu = had_drink(branch.on_value(1)?)?;
        treasure(menu.option("I heard about treasure...")?)?;
        diamonds(menu.option("I heard about four diamonds...")?)?.end()?;
        fortress(menu.option("I heard about a fortress...")?)?;
        menu.option("I heard of the Diamonds of Azzanadra.")?
            .pl("Tell me all you know about the Diamonds of Azzanadra.")?
            .nl("Not that I think it's any of your business, but when I was a child I remember hearing the legend.")?
            .nl("I don't recall it particularly well, other than they are said to contain an incredible power.")?
            .nl("If you really want to hear more about it you'd be best off finding someone who cares about the past, and the history of this area, and stop bothering me.")?
            .end()?;

        dt::on_stages(b, &[100])
            .nl("So you're the @g[fella,lass] that freed Azzanadra, huh? Fair play to ya. What will you have?")?
            .end()?;
        Ok(())
    })
}
