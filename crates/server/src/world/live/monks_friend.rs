//! Monk's Friend's live answers (docs/monks-friend.md): BrotherOmadDialogue's
//! `commenceMonkParty`, `RegionManager.getNpc` over the live regions and the
//! party's `Pulser.submit(Pulse(1))`, run with the world pulses each tick.
//!
//! The party's pulse never returns true in the original (it counts on with
//! nothing left to do after 25); here it ends after its last step. A missing
//! Omad or monk is the original's `!!` on null: the pulse fails (logged) at
//! that NPC's first step. A departed player ends it (`player!!.sendChat` on a
//! player no longer in the world).
use super::{P, host::Live};
use crate::world::doors::Location;
use crate::world::{
    content::{
        Actor, Anim, Services,
        ardougne::{brother_omad_dialogue, monks_friend::MONKS_FRIEND},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{Error, NodeHandle, Result},
    entity_regions::Select,
};

/// One party in progress.
pub struct Party {
    player: P,
    omad: Option<P>,
    monk: Option<P>,
    complete: bool,
    count: i32,
    at: i32,
}

/// The parties in progress.
#[derive(Default)]
pub struct MonksFriendWorld {
    parties: Vec<Party>,
}

/// Who does what at one count of the party.
enum Step {
    Chat(Who, &'static str, Option<i32>),
    Finish,
    Nothing,
}
#[derive(Clone, Copy)]
enum Who {
    Omad,
    Player,
    Monk,
}

/// The pulse's `when (count)`.
fn step(count: i32) -> Step {
    use Who::*;
    match count {
        1 => Step::Chat(Omad, "Party!", Some(866)),
        3 => Step::Chat(Player, "Woop!", Some(866)),
        5 => Step::Chat(Monk, "Yeah!", Some(2106)),
        7 => Step::Chat(Omad, "Let's boogie!", None),
        9 => Step::Chat(Player, "Oh, baby!", None),
        11 => Step::Chat(Monk, "GO!", None),
        13 => Step::Chat(Omad, "Get down!", Some(2108)),
        15 => Step::Chat(Player, "Feel the rhythm!", None),
        17 => Step::Chat(Monk, "Dance!", None),
        19 => Step::Chat(Omad, "Oh my!", None),
        21 => Step::Chat(Player, "Watch me go!", Some(861)),
        23 => Step::Chat(Monk, "You go!", Some(2109)),
        25 => Step::Finish,
        _ => Step::Nothing,
    }
}

/// The last count with a step.
const LAST: i32 = 25;

impl brother_omad_dialogue::Host for Live {
    /// `RegionManager.getNpc(location, id, distance)`: the first local NPC
    /// with the id.
    fn monks_friend_region_npc(
        &mut self,
        at: [i32; 3],
        id: i32,
        distance: i32,
    ) -> Result<Option<P>> {
        let local = self
            .local(Location::new(at[0], at[1], at[2]), distance, Select::Npcs)
            .map_err(|e| Error::Binding(format!("{e:?}")))?;
        Ok(local
            .into_iter()
            .find(|n| {
                self.inner
                    .npcs
                    .rows
                    .get(&n.node)
                    .is_some_and(|r| r.id == id)
            })
            .map(P))
    }
    /// `Pulser.submit(object : Pulse(1))`: its first run is the next tick.
    fn monks_friend_party(
        &mut self,
        player: &NodeHandle,
        omad: Option<P>,
        monk: Option<P>,
        complete: bool,
    ) -> Result<()> {
        let at = self.inner.ticks + 1;
        self.content.monks_friend.parties.push(Party {
            player: P(player.clone()),
            omad,
            monk,
            complete,
            count: 0,
            at,
        });
        Ok(())
    }
}

impl Live {
    /// Runs the parties due this tick (each again on the next tick).
    pub fn monks_friend_pulses(&mut self) {
        let now = self.inner.ticks;
        let parties = std::mem::take(&mut self.content.monks_friend.parties);
        for mut party in parties {
            if party.at > now {
                self.content.monks_friend.parties.push(party);
                continue;
            }
            if !self.inner.players.contains_key(&party.player.node()) {
                continue;
            }
            let result = self.monks_friend_step(&party);
            self.inner.drain(&party.player);
            match result {
                Ok(()) if party.count < LAST => {
                    party.count += 1;
                    party.at = now + 1;
                    self.content.monks_friend.parties.push(party);
                }
                Ok(()) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("BrotherOmadDialogue's party failed: {e:?}")),
            }
        }
    }

    fn monks_friend_step(&mut self, party: &Party) -> Result<()> {
        match step(party.count) {
            Step::Nothing => Ok(()),
            Step::Finish => {
                if party.complete {
                    quest_value(self, &party.player.0, MONKS_FRIEND, QuestCall::Finish)?;
                }
                Ok(())
            }
            Step::Chat(who, text, anim) => {
                let npc = match who {
                    Who::Player => None,
                    Who::Omad => Some(party.omad.as_ref().ok_or(Error::Null)?),
                    Who::Monk => Some(party.monk.as_ref().ok_or(Error::Null)?),
                };
                let actor = match npc {
                    None => Actor::Player(&party.player.0),
                    Some(n) => Actor::Npc(n),
                };
                self.api_send_chat(actor, text, -1)?;
                if let Some(anim) = anim {
                    self.api_animate(actor, Anim::new(anim), false)?;
                }
                Ok(())
            }
        }
    }
}
