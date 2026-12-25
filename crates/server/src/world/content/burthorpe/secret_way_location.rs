//! SecretWayLocation
//! (content/region/asgarnia/burthorpe/quest/deathplateau/SecretWayLocation.kt),
//! a MapArea of one tile (2866, 3609) on the path Tenzing's map shows: a
//! player entering it at Death Plateau stage 25 says the path is clear
//! (`sendPlayerDialogue`) and the quest moves to stage 26. Checked against
//! fixtures/death-plateau-interaction-listener (the listener kit's `mapArea`
//! action; docs/death-plateau.md).
use super::files::{send_player_dialogue, set_stage_of, stage_of};
use crate::world::{
    content::listener::{self as l, ListenerHost},
    dialogue::{NodeHandle, Result},
};

/// The scanned class name.
pub const CLASS: &str = "content.region.asgarnia.burthorpe.quest.deathplateau.SecretWayLocation";

/// `ZoneBorders(2866, 3609, 2866, 3609)`.
pub const BORDERS: [i32; 4] = [2866, 3609, 2866, 3609];

const LINE: &str = "I think this is far enough, I can see Death Plateau and it looks like the trolls haven't found the path. I'd better go and tell Denulth.";

pub fn map_area<H: ListenerHost>() -> l::MapArea<H> {
    l::MapArea {
        class: CLASS,
        borders: || vec![BORDERS],
        enter: area_enter::<H>,
        leave: l::no_leave::<H>,
    }
}

/// `areaEnter(entity)`: a player at stage 25.
pub fn area_enter<H: ListenerHost>(host: &mut H, player: Option<&NodeHandle>) -> Result<()> {
    let Some(p) = player else {
        return Ok(());
    };
    if stage_of(host, p)? == 25 {
        send_player_dialogue(host, p, LINE)?;
        set_stage_of(host, p, 26)?;
    }
    Ok(())
}
