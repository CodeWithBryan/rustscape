//! `JunaDialogue` and `JunaDialogueFile` (content/region/misthalin/lumbridge/quest/tearsofguthix/JunaDialogue.kt):
//! Juna the serpent, two sceneries (31302 and 31303, the quest's varbit 451 form) whose talk-to opens the file with a
//! new `NPC(NPCs.JUNA_2023)`. Stage 0 checks `TearsOfGuthix.hasRequirements` (43 quest points, Firemaking 49,
//! Crafting and Mining 20) and tells of the Tears until the story is told (stage 1); at 1 the bowl of magic stone
//! finishes the quest; at 100 the story is judged by the companion's `daysLeft`, `xpLeft` and `questPointsLeft`,
//! and with both hands free the minigame starts (`TearsOfGuthixMinigame.startGame`, this module's [`Host`]).
//!
//! Checked against fixtures/tears-of-guthix-files (oracle/tears-of-guthix-files), which compiles the listener and the
//! file unchanged with the quest class registered (the chasm's listener is oracle/tears-of-guthix-listeners's corpus,
//! the same build); docs/tears-of-guthix.md has the scope. The services outside the
//! dialogue library are this module's [`Host`] (shared with world::content::lumbridge::tears_of_guthix_listeners).
use super::rune_mysteries::{QuestCall, quest_value};
use super::tears_of_guthix::{
    ATTRIBUTE_PREVIOUS_DATE, ATTRIBUTE_PREVIOUS_QUEST_POINTS, ATTRIBUTE_PREVIOUS_XP_AMOUNT,
    CRAFTING, FIREMAKING, MINING, STONE_BOWL, TEARS_OF_GUTHIX,
};
use crate::world::{
    content::{
        self, ApiContainer, Attr, ItemArg,
        burthorpe::files as f,
        desert::dt::Chain,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Result},
    dialogue_dsl::{
        self as dsl, Dialogue,
        builder::{self, Builder},
    },
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.tearsofguthix.JunaDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "tears-of-guthix-files",
    live: true,
};

/// `Scenery.JUNA_31302` and `Scenery.JUNA_31303`.
pub const JUNA: i32 = 31302;
pub const JUNA_ALT: i32 = 31303;
/// `NPCs.JUNA_2023`, the NPC the file is opened with (not spawned).
pub const JUNA_NPC: i32 = 2023;
/// `EquipmentSlot.WEAPON.ordinal` and `EquipmentSlot.SHIELD.ordinal`.
pub const WEAPON_SLOT: i32 = 3;
pub const SHIELD_SLOT: i32 = 5;
const DAY_MILLIS: i64 = 86_400_000;

/// The services Tears of Guthix's listeners and Juna's file call beyond the dialogue library, the quest calls and
/// the shared ContentAPI services.
pub trait Host: content::Services {
    /// `System.currentTimeMillis()` (the companion's `daysLeft`).
    fn tog_current_time_millis(&mut self) -> Result<i64>;
    /// `player.skills.totalXp` (the companion's `xpLeft`).
    fn tog_total_xp(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `TearsOfGuthixMinigame.startGame(player)`.
    fn tog_start_game(&mut self, player: &NodeHandle) -> Result<()>;
    /// `ForceMovement.run(player, start, destination, Animation(1148), Animation(1148), Direction.WEST, 13)
    /// .endAnimation = Animation.RESET` (the rocks' climb).
    fn tog_climb(
        &mut self,
        player: &NodeHandle,
        start: [i32; 3],
        destination: [i32; 3],
    ) -> Result<()>;
    /// `LightCreatureBehavior.moveLightCreature(npc, location)`.
    fn tog_move_light_creature(&mut self, npc: &Self::Npc, location: [i32; 3]) -> Result<()>;
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive, null, anim)` (no callback).
    fn tog_force_move(
        &mut self,
        player: &NodeHandle,
        start: [i32; 3],
        destination: [i32; 3],
        start_arrive: i32,
        destination_arrive: i32,
        anim: i32,
    ) -> Result<()>;
    /// `player.teleport(location)`.
    fn tog_teleport(&mut self, player: &NodeHandle, location: [i32; 3]) -> Result<()>;
}

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`: both sceneries' talk-to (two lambdas, one each).
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        JUNA,
        l::SCENERY,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    l::on(
        host,
        CLASS,
        JUNA_ALT,
        l::SCENERY,
        &["talk-to"],
        On::new("defineListeners$2", talk::<H>),
    )
}

/// `openDialogue(player, JunaDialogueFile(), NPC(NPCs.JUNA_2023))`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, _: &Node<H>) -> Result<bool> {
    let file = file::<H>()?;
    let npc = dsl::Host::new_npc(host, JUNA_NPC)?;
    dsl::api::open_dialogue(host, player, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(true)
}

/// `getQuestPoints(player)`.
fn quest_points<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, TEARS_OF_GUTHIX, QuestCall::RepositoryPoints)
}

/// ContentAPI `getAttribute(player, key, 0)` read as an Int.
fn attr_int<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<i32> {
    match content::Services::api_get_attribute(host, p, key, Some(Attr::Int(0)))? {
        Some(Attr::Int(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}

/// The companion's `daysLeft(player)`: `6 - ((now - getAttribute<Long>(previous date, 0)) / 86400000L).toInt()`.
pub fn days_left<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    let now = Host::tog_current_time_millis(host)?;
    let previous = match content::Services::api_get_attribute(
        host,
        p,
        ATTRIBUTE_PREVIOUS_DATE,
        Some(Attr::Long(0)),
    )? {
        Some(Attr::Long(v)) => v,
        _ => return Err(d::Error::Cast),
    };
    Ok(6i32.wrapping_sub((now.wrapping_sub(previous) / DAY_MILLIS) as i32))
}

/// The companion's `xpLeft(player)`: `100000 - (totalXp - previous XP)`.
pub fn xp_left<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    let current = Host::tog_total_xp(host, p)?;
    let previous = attr_int(host, p, ATTRIBUTE_PREVIOUS_XP_AMOUNT)?;
    Ok(100_000i32.wrapping_sub(current.wrapping_sub(previous)))
}

/// The companion's `questPointsLeft(player)`: `1 - (points - previous points)`.
pub fn quest_points_left<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    let current = quest_points(host, p)?;
    let previous = attr_int(host, p, ATTRIBUTE_PREVIOUS_QUEST_POINTS)?;
    Ok(1i32.wrapping_sub(current.wrapping_sub(previous)))
}

/// The companion's `hasRequirements(player)`: every element of the array evaluated, then `all`.
pub fn has_requirements<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let points = quest_points(host, p)? >= 43;
    let firemaking = host.static_level(p, FIREMAKING)? >= 49;
    let crafting = host.static_level(p, CRAFTING)? >= 20;
    let mining = host.static_level(p, MINING)? >= 20;
    Ok(points && firemaking && crafting && mining)
}

/// The companion's `isHandsFree(player)`: no weapon, then (only then) no shield.
pub fn is_hands_free<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let weapon =
        content::Services::container_get(host, p, content::Container::Equipment, WEAPON_SLOT)?;
    if weapon.is_some() {
        return Ok(false);
    }
    let shield =
        content::Services::container_get(host, p, content::Container::Equipment, SHIELD_SLOT)?;
    Ok(shield.is_none())
}

/// `b.onQuestStages(Quests.TEARS_OF_GUTHIX, *stages)`: the repository's stage.
fn on_stages<H: content::Host>(b: &mut Builder<H>, stages: &'static [i32]) -> Builder<H> {
    b.on_predicate(move |host, player| {
        let stage = quest_value(host, player, TEARS_OF_GUTHIX, QuestCall::RepositoryStage)?;
        Ok(stages.contains(&stage))
    })
}

const O: F = F::OldNormal;

/// The Tears' story, told at stages 0 and 1 (the menus' "What are the Tears of Guthix?").
fn tears_story<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.nlx(O, "The Third Age of the world was a time of great conflict, of destruction never seen before or since, when all the gods save Guthix warred for control.")?
        .nlx(O, "The colossal Wyrms, of whom today's dragons are a pale reflection, turned all the sky to fire, while on the ground armies of foot soldiers, goblins and trolls and humans, filled the valleys and plains with blood.")?
        .nlx(O, "In time the noise of the conflict woke Guthix from His deep slumber, and He rose and stood in the centre of the battlefield so that the splendour of His wrath filled the world, and He called for the conflict to cease!")?
        .nlx(O, "Silence fell, for the gods knew that none could challenge the power of the mighty Guthix -- for His power is that of nature itself, to which all other things are subject, in the end.")?
        .nlx(O, "Guthix reclaimed that which had been stolen from Him, and went back underground to return to His sleep and continue to draw the world's power into Himself.")?
        .nlx(O, "But on His way into the depths of the earth He sat and rested in this cave; and, thinking of the battle-scarred desert that now stretched from one side of His world to the other, He wept.")?
        .nlx(O, "And so great was His sorrow, and so great was His life- giving power, that the rocks themselves began to weep with Him.")?
        .nlx(O, "Later, Guthix noticed that the rocks continued to weep, and that their tears were infused with a small part of His power.")?
        .nlx(O, "So He set me, His servant, to guard the cave, and He entrusted to me the task of judging who was and was not worthy to access the tears.")
}

/// "Okay...": the stories told (the same four lines at stages 0 and 100).
fn tell<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.linel("You tell Juna some stories of your adventures.")?
        .pl("Blah blah blah something about recent quest I did that I'm forced to talk about, but looks like you want me to shut up.")?
        .nlx(O, "Blah blah blah that's so cool, I'm totally interested in what you are saying and am totally not falling asleep at this point.")
}

/// `npcl(OLD_NORMAL, "... Come back in <daysLeft> days.")` of a manual stage.
fn come_back<H: content::Host>(host: &mut H, df: &d::File<H>, p: &NodeHandle) -> Result<()> {
    let days = days_left(host, p)?;
    let m = format!(
        "Your stories have entertained me. But I will not permit any adventurer to access the tears more than once a week. Come back in {days} days."
    );
    f::npcl(host, df, O, &m)
}

/// `sendDialogue(player, "You cannot enter the cave again until ... <xpLeft> total XP</col>.")` of a manual stage.
fn more_adventures<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    let xp = xp_left(host, p)?;
    let m = format!(
        "You cannot enter the cave again until you have gained either <col=8A0808>one quest point</col> or <col=8A0808>{xp} total XP</col>."
    );
    f::send_dialogue(host, p, &m)
}

/// `JunaDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<d::File<H>> {
    builder::file("JunaDialogueFile", |b: &mut Builder<H>| {
        // Stage 0.
        let branch = on_stages(b, &[0])
            .branch(|host, player| Ok(i32::from(has_requirements(host, player)?)))?;
        branch
            .on_value(0)?
            .nlx(O, "You are not strong enough of an adventurer to partake this quest. Come back when you are stronger.")?
            .linel("You do not meet the quest requirements for Tears of Guthix.")?
            .end()?;
        let path = branch
            .on_value(1)?
            .nlx(O, "Tell me... a story...")?
            .plx(F::Thinking, "A story?")?
            .nlx(O, "I have been waiting here three thousand years, guarding the Tears of Guthix. I serve my master faithfully, but I am bored.")?
            .nlx(O, "An adventurer such as yourself must have many tales to tell. If you can entertain me, I will let you into the cave for a time.")?
            .nlx(O, "The more I enjoy your story, the more time I will give you in the cave.")?
            .nlx(O, "Then you can drink of the power of balance, which will make you stronger in whatever area you are weakest.")?;
        let join = b.placeholder()?;
        let menu = join.builder()?.options()?;
        tell(menu.option_playerl("Okay...")?)?
            .nlx(O, "Your stories have entertained me. I will let you into the cave for a short time.")?
            .nlx(O, "But first you will need to make a bowl in which to collect the tears.")?
            .nlx(O, "There is a cave on the south side of the chasm that is similarly infused with the power of Guthix. The stone in that cave is the only substance that can catch the Tears of Guthix.")?
            .nlx(O, "Mine some stone from that cave, make it into a bowl, and bring it to me, and then I will let you catch the Tears.")?
            .end_with(|host, _, player| {
                if quest_value(host, player, TEARS_OF_GUTHIX, QuestCall::ApiStage)? == 0 {
                    quest_value(host, player, TEARS_OF_GUTHIX, QuestCall::ApiSetStage(1))?;
                }
                Ok(())
            })?;
        menu.option_playerl("Not now.")?.end()?;
        tears_story(menu.option_playerl("What are the Tears of Guthix?")?)?
            .nlx(O, "Tell me... a story...")?
            .goto(&join)?;
        path.goto(&join)?;

        // Stage 1.
        let branch = on_stages(b, &[1])
            .nx(
                O,
                &[
                    "Before you can collect the Tears of Guthix you must",
                    "make a bowl out of the stone in the cave on the south",
                    "of the chasm.",
                ],
            )?
            .branch(|host, player| Ok(i32::from(f::held(host, player, STONE_BOWL, 1)?)))?;
        let menu = branch.on_value(0)?.options()?;
        menu.option_playerl("But I don't know how to reach the cave!")?
            .nlx(O, "I will tell you the story of the light-creatures.")?
            .nlx(O, "Myriad and beautiful were the creatures and civilizations of the early ages of the world. Gielinor was a work of art, shaped lovingly over the millennia by the creative mind of Guthix.")?
            .nlx(O, "Only the sturdiest races survived the Godwars, and even then only by abandoning their high culture and gearing their societies towards war. Of the more delicate races there is now no trace, and almost no memory.")?
            .nlx(O, "One such race had bodies as fragile as snowflakes, yet they built crystal cities that stood for a thousand years.")?
            .nlx(O, "The wind would whisper through the spires and fill them with sweet harmonies, and the rising sun would shine through the precious gems that studded the towers and create inter plays of light as if rainbows were dancing.")?
            .nlx(O, "Indeed, so marvellous was this light-show at its height that the patterns of light themselves became alive, and great flocks of luminous creatures rode along the gem- cast beams, each drawn to its own colour.")?
            .nlx(O, "The creatures you see floating in this chasm are the last sorry remnants of that age. I do not know how they made their way here and survived to this time, but I am grateful for their company.")?
            .end()?;
        tears_story(menu.option_playerl("What are the Tears of Guthix?")?)?.end()?;
        menu.option_playerl("Not now.")?.end()?;
        branch
            .on_value(1)?
            .pl("I have a bowl.")?
            .nlx(O, "I will keep your bowl for you, so that you may collect the tears many times in the future.")?
            .nlx(O, "Now... tell me another story, and I will let you collect the tears for the first time.")?
            .end_with(|host, _, player| {
                let removed = content::Services::api_remove_item(
                    host,
                    player,
                    ItemArg::Id(STONE_BOWL),
                    ApiContainer::Inventory,
                )?;
                if removed {
                    quest_value(host, player, TEARS_OF_GUTHIX, QuestCall::ApiFinish)?;
                }
                Ok(())
            })?;

        // Stage 100.
        let path = on_stages(b, &[100]).nlx(O, "Tell me... a story...")?;
        let join = b.placeholder()?;
        let menu = join.builder()?.options()?;
        let judged = tell(menu.option_playerl("Okay...")?)?.branch(|host, player| {
            if days_left(host, player)? > 0
                && xp_left(host, player)? > 0
                && quest_points_left(host, player)? > 0
            {
                Ok(3)
            } else if xp_left(host, player)? > 0 && quest_points_left(host, player)? > 0 {
                Ok(2)
            } else if days_left(host, player)? > 0 {
                Ok(1)
            } else {
                Ok(0)
            }
        })?;
        judged
            .on_value(3)?
            .manual_stage(|host, df, player, _, _| come_back(host, df, player))?
            .nlx(O, "You should use that time to have more adventures! You may not re-enter the cave until you have more stories to tell.")?
            .manual_stage(|host, _, player, _, _| more_adventures(host, player))?
            .end()?;
        judged
            .on_value(2)?
            .nx(
                O,
                &[
                    "Your story has entertained me. But it is a poor sort",
                    "of adventurer who only tells stories of the past and",
                    "does not find new stories to tell. I will not let you",
                    "into the cave again until you have had more adventures.",
                ],
            )?
            .manual_stage(|host, _, player, _, _| more_adventures(host, player))?
            .end()?;
        judged
            .on_value(1)?
            .manual_stage(|host, df, player, _, _| come_back(host, df, player))?
            .end()?;
        let hands = judged
            .on_value(0)?
            .nlx(
                O,
                "Your stories have entertained me. I will let you into the cave for a short time.",
            )?
            .branch(|host, player| Ok(i32::from(is_hands_free(host, player)?)))?;
        hands
            .on_value(0)?
            .nx(
                O,
                &[
                    "But you must have both hands free to carry the bowl.",
                    "Speak to me again when your hands are free.",
                ],
            )?
            .end()?;
        hands
            .on_value(1)?
            .nx(
                O,
                &[
                    "Collect as much as you can from the blue streams. If",
                    "you let in water from the green streams, it will take",
                    "away from the blue. For Guthix is god of balance, and",
                    "balance lies in the juxtaposition of opposites.",
                ],
            )?
            .end_with(|host, _, player| Host::tog_start_game(host, player))?;
        menu.option_playerl("Not now.")?.end()?;
        path.goto(&join)?;
        Ok(())
    })
}
