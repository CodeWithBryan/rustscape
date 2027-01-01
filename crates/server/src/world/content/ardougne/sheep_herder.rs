//! `SheepHerder` (content/region/kandarin/ardougne/quest/sheepherder/SheepHerder.java): Councillor Halgrive's four
//! plague-bearing sheep. Stage 10 is the herding (one attribute per sheep killed and its bones incinerated, then
//! `all_dead`), 100 complete. `newInstance` spawns the sixteen herder sheep and Farmer Brumty.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/sheep-herder.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.sheepherder.SheepHerder";
/// The herder sheep's class.
pub const HERDER_SHEEP_CLASS: &str =
    "content.region.kandarin.ardougne.quest.sheepherder.HerderSheepNPC";
/// A plain NPC's class (Farmer Brumty).
pub const NPC_CLASS: &str = "core.game.node.entity.npc.NPC";
/// `Quests.SHEEP_HERDER`.
pub const SHEEP_HERDER: &str = "SHEEP_HERDER";
/// The class's items and NPCs.
pub const CATTLE_PROD: i32 = 278;
pub const POISON: i32 = 279;
pub const PLAGUE_TOP: i32 = 284;
pub const PLAGUE_BOTTOM: i32 = 285;
pub const RED_SHEEP_BONES: i32 = 280;
pub const GREEN_SHEEP_BONES: i32 = 281;
pub const BLUE_SHEEP_BONES: i32 = 282;
pub const YELLOW_SHEEP_BONES: i32 = 283;
pub const RED_SHEEP: i32 = 2345;
pub const GREEN_SHEEP: i32 = 2346;
pub const BLUE_SHEEP: i32 = 2347;
pub const YELLOW_SHEEP: i32 = 2348;
pub const FARMER_BRUMTY: i32 = 291;
/// `boneMap`: each sheep's bones.
pub const BONES: [(i32, i32); 4] = [
    (RED_SHEEP, RED_SHEEP_BONES),
    (GREEN_SHEEP, GREEN_SHEEP_BONES),
    (YELLOW_SHEEP, YELLOW_SHEEP_BONES),
    (BLUE_SHEEP, BLUE_SHEEP_BONES),
];
/// The attributes.
pub const RED_DEAD: &str = "sheep_herder:red_dead";
pub const GREEN_DEAD: &str = "sheep_herder:green_dead";
pub const BLUE_DEAD: &str = "sheep_herder:blue_dead";
pub const YELLOW_DEAD: &str = "sheep_herder:yellow_dead";
pub const ALL_DEAD: &str = "sheep_herder:all_dead";
/// `newInstance`'s herder sheep, in order.
pub const SHEEP: [(i32, [i32; 3]); 16] = [
    (RED_SHEEP, [2609, 3343, 0]),
    (RED_SHEEP, [2610, 3344, 0]),
    (RED_SHEEP, [2609, 3345, 0]),
    (RED_SHEEP, [2615, 3343, 0]),
    (GREEN_SHEEP, [2622, 3366, 0]),
    (GREEN_SHEEP, [2622, 3366, 0]),
    (GREEN_SHEEP, [2619, 3371, 0]),
    (GREEN_SHEEP, [2617, 3365, 0]),
    (YELLOW_SHEEP, [2610, 3390, 0]),
    (YELLOW_SHEEP, [2613, 3389, 0]),
    (YELLOW_SHEEP, [2606, 3391, 0]),
    (YELLOW_SHEEP, [2608, 3387, 0]),
    (BLUE_SHEEP, [2559, 3388, 0]),
    (BLUE_SHEEP, [2562, 3388, 0]),
    (BLUE_SHEEP, [2563, 3383, 0]),
    (BLUE_SHEEP, [2570, 3381, 0]),
];
/// Farmer Brumty's spawn.
pub const BRUMTY_AT: [i32; 3] = [2594, 3357, 0];

/// The quest object: `Quest(Quests.SHEEP_HERDER, 113, 112, 4, 60, 0, 1, 3)`; `newInstance` answers itself.
pub struct SheepHerder {
    definition: Definition,
}

impl Default for SheepHerder {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(SHEEP_HERDER).expect("a Quests constant"),
                index: 113,
                button: 112,
                points: 4,
                configs: vec![60, 0, 1, 3],
            },
        }
    }
}

/// `line(player, text, line++)` (`crossed` `None`) or `line(player, text, line++, crossed)`.
fn put(
    h: &mut dyn QuestHost,
    player: Player,
    n: &mut i32,
    text: &str,
    crossed: Option<bool>,
) -> Result<()> {
    let at = *n;
    *n = n.wrapping_add(1);
    match crossed {
        None => quest::line(h, player, text, at),
        Some(crossed) => quest::line_crossed(h, player, text, at, crossed),
    }
}

impl Quest for SheepHerder {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: the sixteen `HerderSheepNPC`s, each constructed and `init`, then Farmer Brumty (`setWalks`,
    /// `setRespawn`, `init`, `setDirection(NORTH)`).
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for (id, at) in SHEEP {
            let npc = h.npc_new(HERDER_SHEEP_CLASS, id, at)?;
            h.npc_init(npc)?;
        }
        let brumty = h.npc_new(NPC_CLASS, FARMER_BRUMTY, BRUMTY_AT)?;
        h.npc_set_walks(brumty, false)?;
        h.npc_set_respawn(brumty, true)?;
        h.npc_init(brumty)?;
        h.npc_set_direction(brumty, "NORTH")
    }

    /// `drawJournal(player, stage)`: the protective gear (inventory, else equipment, `containsItem`), then the
    /// `all_dead` attribute, are read before the base body; the lines start at 12.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        let has_gear = (h.inventory_contains(player, PLAGUE_BOTTOM, 1)?
            && h.inventory_contains(player, PLAGUE_TOP, 1)?
            || (h.equipment_contains(player, PLAGUE_BOTTOM, 1)?
                && h.equipment_contains(player, PLAGUE_TOP, 1)?))
            || stage >= 20;
        let mut n: i32 = 12;
        let n = &mut n;
        let sheep_dead = h.attribute_bool(player, ALL_DEAD, false)?;
        quest::draw_journal(h, &self.definition, player, stage)?;
        if stage == 0 {
            put(
                h,
                player,
                n,
                "I can start this quest by speaking to !!Councillor Halgrive??",
                None,
            )?;
            put(
                h,
                player,
                n,
                "near to the !!Zoo?? in !!East Ardougne??.",
                None,
            )?;
            return Ok(());
        }
        put(
            h,
            player,
            n,
            "Councillor Halgrive asked me to dispose of four plague",
            Some(true),
        )?;
        put(
            h,
            player,
            n,
            "bearing sheep just north of Ardougne and I accepted.",
            Some(true),
        )?;
        put(
            h,
            player,
            n,
            "He gave me some poisoned sheep feed to do this.",
            Some(true),
        )?;
        if has_gear {
            put(
                h,
                player,
                n,
                "I bought some protective clothing from Dr. Orbon in the",
                Some(true),
            )?;
            put(
                h,
                player,
                n,
                "chapel north of Ardougne Zoo. I could now kill the sheep.",
                Some(true),
            )?;
        } else {
            put(
                h,
                player,
                n,
                "!!Councillor Halgrive?? said I should speak to !!Doctor Orbon??",
                None,
            )?;
            put(h, player, n, "about getting some protective gear.", None)?;
        }
        if stage == 10 {
            *n = n.wrapping_add(1);
            if sheep_dead {
                put(
                    h,
                    player,
                    n,
                    "I equipped a prod and then I used it to to herd the diseased",
                    Some(true),
                )?;
                put(
                    h,
                    player,
                    n,
                    "sheep to a pen where I could safely kill them and",
                    Some(true),
                )?;
                put(h, player, n, "incinerate their bones.", Some(true))?;
                put(
                    h,
                    player,
                    n,
                    "I should return to !!Councillor Halgrive?? to collect the reward",
                    None,
                )?;
                put(h, player, n, "he has promised me for my hard work.", None)?;
            } else {
                if h.attribute_bool(player, RED_DEAD, false)? {
                    put(
                        h,
                        player,
                        n,
                        "I have killed the first sheep and incinerated its bones.",
                        Some(true),
                    )?;
                } else {
                    put(
                        h,
                        player,
                        n,
                        "I must find the first sheep and herd it to the special pen.",
                        None,
                    )?;
                }
                if h.attribute_bool(player, GREEN_DEAD, false)? {
                    put(
                        h,
                        player,
                        n,
                        "I have killed the second sheep and incinerated its bones.",
                        Some(true),
                    )?;
                } else {
                    put(
                        h,
                        player,
                        n,
                        "I must find the second sheep and herd it to the special",
                        None,
                    )?;
                    put(h, player, n, "pen.", None)?;
                }
                if h.attribute_bool(player, BLUE_DEAD, false)? {
                    put(
                        h,
                        player,
                        n,
                        "I have killed the third sheep and incinerated its bones.",
                        Some(true),
                    )?;
                } else {
                    put(
                        h,
                        player,
                        n,
                        "I must find the third sheep and herd it to the special pen.",
                        None,
                    )?;
                }
                if h.attribute_bool(player, YELLOW_DEAD, false)? {
                    put(
                        h,
                        player,
                        n,
                        "I have killed the fourth sheep and incinerated its bones.",
                        Some(true),
                    )?;
                } else {
                    put(
                        h,
                        player,
                        n,
                        "I must find the fourth sheep and herd it to the special pen.",
                        None,
                    )?;
                }
            }
        }
        if stage >= 100 {
            put(
                h,
                player,
                n,
                "I equipped a prod to herd the diseased sheep and then I",
                Some(true),
            )?;
            put(
                h,
                player,
                n,
                "used it to incinerate all four plagued sheep.",
                Some(true),
            )?;
            put(
                h,
                player,
                n,
                "I returned to let Councillor Halgrive know that the plagued",
                Some(true),
            )?;
            put(
                h,
                player,
                n,
                "sheep were no more and claimed my reward.",
                Some(true),
            )?;
            *n = n.wrapping_add(1);
            put(h, player, n, "%%QUEST COMPLETE!&&", Some(false))?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the coins' model, two reward lines, the five attributes removed, then 3,100
    /// coins added (`add(item)`: nothing is dropped).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let ln = 10;
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, 995, 230, 277, 5)?;
        quest::draw_reward(h, player, "4 Quest Points", ln)?;
        quest::draw_reward(h, player, "3100 coins", ln + 1)?;
        for key in [RED_DEAD, BLUE_DEAD, GREEN_DEAD, YELLOW_DEAD, ALL_DEAD] {
            h.remove_attribute(player, key)?;
        }
        h.inventory_add_item(player, 995, 3100)?;
        Ok(())
    }
}
