//! The members the generic AbstractNPC classes override, dispatched by the
//! NPC's class: `init` (ShopNPC, BankerNPC, DarkWizardNPC, InfernalMageNPC), `tick` (CowNPC,
//! DuckNPC), `handleTickActions` (IdleAbstractNPC), `finalizeDeath`
//! (RatNPC, HighwayManNPC, IceGiantNPC), `onAttack` (HighwayManNPC),
//! `onImpact` (DarkWizardNPC, VampireSlayerNPC), `checkImpact` and
//! `isAttackable` (VampireSlayerNPC), `getSwingHandler` (MonkNPC and its
//! `CombatAction`) and `getWalkRadius` (ShopNPC). An NPC without one of
//! these classes runs the NPC member.
use super::{Class, CombatStyle, Diary, Error, Host, Kind, Result, Spell, Value, banker, idle};

/// `Item(300)`: the rat tail.
pub const RAT_TAIL: i32 = 300;
/// `Quests.WITCHS_POTION`.
pub const WITCHS_POTION: &str = "WITCHS_POTION";
/// `Quests.PRIEST_IN_PERIL`.
pub const PRIEST_IN_PERIL: &str = "PRIEST_IN_PERIL";
/// MonkOfZamorakNPC's `GOLDEN_KEY` (`new Item(2944, 1)`).
pub const GOLDEN_KEY: i32 = 2944;
/// `Quests.VAMPIRE_SLAYER`.
pub const VAMPIRE_SLAYER: &str = "VAMPIRE_SLAYER";
/// `Quests.THE_RESTLESS_GHOST`.
pub const THE_RESTLESS_GHOST: &str = "THE_RESTLESS_GHOST";
/// VampireSlayerNPC's `STAKE`, `HAMMER` and `GARLIC`.
pub const STAKE: i32 = 1549;
pub const HAMMER: i32 = 2347;
pub const GARLIC: i32 = 1550;
/// VampireSlayerNPC's `CANDLE_LOCATION`.
pub const CANDLES: [[i32; 3]; 4] = [
    [3076, 9772, 0],
    [3079, 9772, 0],
    [3075, 9778, 0],
    [3080, 9778, 0],
];
/// VampireSlayerNPC's `FORCE_CHAT`.
pub const FORCE_CHAT: [&str; 4] = ["Eeek!", "Oooch!", "Gah!", "Ow!"];
/// `Skills.HITPOINTS`.
const HITPOINTS: i32 = 3;
/// `DarkWizardNPC.SPELLS`, by the position of the NPC's id in `ID`.
pub const DARK_WIZARD_SPELLS: [[i32; 2]; 2] = [[6, 7], [4, 2]];

/// InfernalMageNPC's autocast spell: `SpellBook.MODERN.getSpell(8)`.
pub const INFERNAL_MAGE_SPELL: i32 = 8;

/// `init()`.
pub fn init<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    match h.class(npc) {
        Some(Class::Shop) => {
            h.base_init(npc)?;
            h.set_walks(npc, true)
        }
        Some(Class::Banker) => banker::init(h, npc),
        Some(Class::DarkWizard) => {
            h.base_init(npc)?;
            h.set_combat_style(npc, CombatStyle::Magic)?;
            dark_wizard_default(h, npc)
        }
        Some(Class::InfernalMage) => {
            h.base_init(npc)?;
            // getProperties().setAutocastSpell((CombatSpell) SpellBook.MODERN.getSpell(8)).
            let spell = combat_spell(h.modern_spell(INFERNAL_MAGE_SPELL)?)?;
            h.set_autocast_spell(npc, spell)
        }
        Some(Class::VampireSlayer) => {
            h.base_init(npc)?;
            h.set_lifepoints(npc, 40)?;
            h.set_static_level(npc, HITPOINTS, 40)?;
            h.set_level(npc, HITPOINTS, 40)
        }
        Some(Class::RestlessGhost) => {
            h.base_init(npc)?;
            h.set_combat_style(npc, CombatStyle::Melee)
        }
        _ => h.base_init(npc),
    }
}

/// `tick()`.
pub fn tick<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    match h.class(npc) {
        Some(Class::Cow) => {
            // calves (1766) don't moo
            if h.random(45)? == 5 && h.id(npc)? != 1766 {
                h.send_chat(npc, "Moo")?;
            }
            h.base_tick(npc)
        }
        Some(Class::Duck) => {
            if h.random(45)? == 5 {
                h.send_chat(npc, "Quack!")?;
            }
            h.base_tick(npc)
        }
        Some(Class::VampireSlayer) => vampire_tick(h, npc),
        Some(Class::Gardener) => gardener_tick(h, npc),
        Some(Class::RestlessGhost) => restless_ghost_tick(h, npc),
        _ => h.base_tick(npc),
    }
}

/// GardenerNPC's `tick()`: `super.tick()`, then, with a "target" (read
/// twice: the null check, then the cast to Player), the attack again while
/// the combat pulse runs and the leash (the target inactive or more than 16
/// tiles away, the plane ignored: a pulse of 2 that clears the gardener,
/// submitted on every such tick).
fn gardener_tick<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.base_tick(npc)?;
    match h.player_attribute(npc, "target") {
        Ok(None) => return Ok(()),
        Ok(Some(_)) => {}
        Err(Error::Cast) => {
            // The null check passes; the cast of the second read fails.
            h.player_attribute(npc, "target")?;
            return Err(Error::Cast);
        }
        Err(e) => return Err(e),
    }
    let target = h.player_attribute(npc, "target")?.ok_or(Error::Null)?;
    if h.combat_running(npc)? {
        h.combat_attack(npc, Some(&target))?;
    }
    let far = if h.is_active(&target)? {
        let at = h.location(&target)?.ok_or(Error::Null)?;
        let here = h.location(npc)?.ok_or(Error::Null)?;
        distance(at, here) > 16.0
    } else {
        true
    };
    if far {
        h.submit_clear(npc, 2)?;
    }
    Ok(())
}

/// RestlessGhostNPC's `tick()`: `super.tick()`, then with a "player" its
/// leash: the NPC's `dead` attribute (a Boolean, false when absent) or the
/// player not `withinDistance(16)` (its plane, then the Euclidean distance)
/// clears it.
fn restless_ghost_tick<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.base_tick(npc)?;
    let Some(p) = h.player_attribute(npc, "player")? else {
        return Ok(());
    };
    let dead = match h.get_attribute(npc, "dead")? {
        None => false,
        Some(Value::Bool(v)) => v,
        Some(_) => return Err(Error::Cast),
    };
    let leashed = dead || {
        let at = h.location(&p)?.ok_or(Error::Null)?;
        let here = h.location(npc)?.ok_or(Error::Null)?;
        at[2] != here[2] || distance(here, at) > 16.0
    };
    if leashed {
        h.clear(npc)?;
    }
    Ok(())
}

/// VampireSlayerNPC's `tick()`.
fn vampire_tick<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    if let Some(p) = h.player_attribute(npc, "player")? {
        let at = h.location(&p)?.ok_or(Error::Null)?;
        let here = h.location(npc)?.ok_or(Error::Null)?;
        if distance(at, here) >= 16.0 {
            h.clear(npc)?;
            return Ok(());
        }
        if !h.is_attacking(npc)? {
            h.combat_attack(npc, Some(&p))?;
        }
        if h.is_attacking(&p)?
            && h.combat_victim(&p)?
                .is_some_and(|victim| h.same(&victim, npc))
        {
            if CANDLES.contains(&at) {
                let pick = h.random(FORCE_CHAT.len() as i32)?;
                let text = usize::try_from(pick)
                    .ok()
                    .and_then(|i| FORCE_CHAT.get(i))
                    .ok_or(Error::Index)?;
                h.send_chat(&p, text)?;
                h.packet_message(&p, "The candles burn your feet!")?;
            }
            if !holds_stake_and_hammer(h, &p)? {
                h.heal(npc, 10)?;
            }
            if h.random(7)? == 2 {
                let bound = if h.inventory_contains(&p, GARLIC, 1)? {
                    2
                } else {
                    12
                };
                let amount = h.random_between(1, bound)?;
                h.heal(npc, amount)?;
            }
        }
    }
    h.base_tick(npc)
}

/// `p.getInventory().containsItem(HAMMER) && p.getInventory().containsItem(STAKE)`.
fn holds_stake_and_hammer<H: Host + ?Sized>(h: &mut H, p: &H::Npc) -> Result<bool> {
    Ok(h.inventory_contains(p, HAMMER, 1)? && h.inventory_contains(p, STAKE, 1)?)
}

/// `Location.getDistance(a, b)`: Euclidean over the x and y differences
/// (Int arithmetic), the plane ignored.
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// `handleTickActions()`.
pub fn tick_actions<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    if h.kind(npc) == Kind::Idle {
        idle::handle_tick_actions(h, npc)
    } else {
        h.base_tick_actions(npc)
    }
}

/// `finalizeDeath(killer)`.
pub fn finalize_death<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Npc,
    killer: Option<&H::Npc>,
) -> Result<()> {
    let player = |h: &H| killer.filter(|k| h.kind(k) == Kind::Player);
    match h.class(npc) {
        Some(Class::Rat) => {
            h.base_finalize_death(npc, killer)?;
            if let Some(p) = player(h) {
                if !h.get_quest(p, WITCHS_POTION)? {
                    return Err(Error::Null);
                }
                if h.quest_started(p, WITCHS_POTION)? {
                    let location = h.location(npc)?;
                    h.ground_item(RAT_TAIL, 1, location, p)?;
                }
            }
            Ok(())
        }
        Some(Class::TempleGuardian) => {
            h.base_finalize_death(npc, killer)?;
            // `(Player) killer`, then getQuest(...).getStage(p) with no null
            // checks.
            let p = cast_player(h, killer)?;
            if !h.get_quest(p, PRIEST_IN_PERIL)? {
                return Err(Error::Null);
            }
            if h.quest_stage(p, PRIEST_IN_PERIL)? == 11 {
                h.quest_set_stage(p, PRIEST_IN_PERIL, 12)?;
            }
            Ok(())
        }
        Some(Class::MonkOfZamorak) => {
            h.base_finalize_death(npc, killer)?;
            let p = cast_player(h, killer)?;
            if !h.get_quest(p, PRIEST_IN_PERIL)? {
                return Err(Error::Null);
            }
            if h.quest_started(p, PRIEST_IN_PERIL)? {
                let location = h.location(npc)?;
                h.ground_item(GOLDEN_KEY, 1, location, p)?;
            }
            Ok(())
        }
        Some(Class::VampireSlayer) => {
            h.set_respawn(npc, false)?;
            h.base_finalize_death(npc, killer)?;
            let Some(p) = player(h) else {
                return Ok(());
            };
            let quest = h.get_quest(p, VAMPIRE_SLAYER)?;
            if h.inventory_contains(p, HAMMER, 1)? && h.inventory_remove(p, STAKE, 1)? {
                if !quest {
                    return Err(Error::Null);
                }
                if h.quest_stage(p, VAMPIRE_SLAYER)? == 30 {
                    h.quest_finish(p, VAMPIRE_SLAYER)?;
                    h.packet_message(p, "You hammer the stake into the vampire's chest!")?;
                }
            } else {
                h.packet_message(
                    p,
                    "The vampire returns to his coffin. Next time use a stake and hammer.",
                )?;
            }
            h.set_respawn(npc, false)
        }
        Some(Class::Gardener) => {
            // `target != null && target == killer`: the saved flag, then super.
            let target = h.player_attribute(npc, "target")?;
            if let (Some(t), Some(k)) = (target.as_ref(), killer)
                && h.same(t, k)
            {
                h.set_gardener_attack(t, true)?;
            }
            h.base_finalize_death(npc, killer)
        }
        Some(Class::RestlessGhost) => {
            h.base_finalize_death(npc, killer)?;
            h.remove_attribute(npc, "player")
        }
        Some(Class::HighwayMan) => {
            h.base_finalize_death(npc, killer)?;
            if h.id(npc)? == 180
                && let Some(p) = player(h)
            {
                falador_task(h, p, 0, 10, |_, _| Ok(true))?;
            }
            Ok(())
        }
        Some(Class::IceGiant) => {
            h.base_finalize_death(npc, killer)?;
            if let Some(p) = player(h) {
                let location = h.location(npc)?.ok_or(Error::Null)?;
                let near = within_distance(location, [3052, 9573, 0], 100);
                falador_task(h, p, 1, 4, move |_, _| Ok(near))?;
            }
            Ok(())
        }
        _ => h.base_finalize_death(npc, killer),
    }
}

/// `(Player) killer` dereferenced: a null killer throws on the first member
/// call, any other entity on the cast.
fn cast_player<'a, H: Host + ?Sized>(h: &H, killer: Option<&'a H::Npc>) -> Result<&'a H::Npc> {
    let killer = killer.ok_or(Error::Null)?;
    if h.kind(killer) != Kind::Player {
        return Err(Error::Cast);
    }
    Ok(killer)
}

/// `if (<first> && !getDiary(FALADOR).isComplete(level, task))
/// getDiary(FALADOR).updateTask(player, level, task, true)`.
fn falador_task<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Npc,
    level: i32,
    task: i32,
    first: impl FnOnce(&mut H, &H::Npc) -> Result<bool>,
) -> Result<()> {
    if !first(h, p)? {
        return Ok(());
    }
    if !h.get_diary(p, Diary::Falador)? {
        return Err(Error::Null);
    }
    if !h.diary_complete(Diary::Falador, level, task)? {
        if !h.get_diary(p, Diary::Falador)? {
            return Err(Error::Null);
        }
        h.diary_update(Diary::Falador, p, level, task, true)?;
    }
    Ok(())
}

/// `Location.withinDistance(other, dist)`: the same plane and
/// `getDistance` (Euclidean, from Int differences) at most `dist`.
pub fn within_distance(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    let sum = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
    f64::from(sum).sqrt() <= f64::from(dist)
}

/// `onAttack(target)`.
pub fn on_attack<H: Host + ?Sized>(h: &mut H, npc: &H::Npc, target: Option<&H::Npc>) -> Result<()> {
    match h.class(npc) {
        Some(Class::HighwayMan) => h.send_chat(npc, "Stand and deliver!").map(|_| ()),
        _ => h.base_on_attack(npc, target),
    }
}

/// `onImpact(entity, state)`.
pub fn on_impact<H: Host + ?Sized>(h: &mut H, npc: &H::Npc, entity: Option<&H::Npc>) -> Result<()> {
    match h.class(npc) {
        Some(Class::DarkWizard) => {
            h.base_on_impact(npc, entity)?;
            let switched = h.get_attribute(npc, "switched")?;
            if Value::bool(switched, false)? {
                h.remove_attribute(npc, "switched")?;
                dark_wizard_default(h, npc)?;
                return Ok(());
            }
            if h.random(6)? > 4 {
                // setSpells(getSpells())
                let id = h.id(npc)?;
                let index = super::ids::DARK_WIZARD
                    .iter()
                    .position(|i| *i == id)
                    .unwrap_or(0);
                let spells = DARK_WIZARD_SPELLS[index];
                let pick = h.random(spells.len() as i32)?;
                let button = *usize::try_from(pick)
                    .ok()
                    .and_then(|i| spells.get(i))
                    .ok_or(Error::Index)?;
                let spell = combat_spell(h.modern_spell(button)?)?;
                h.set_autocast_spell(npc, spell)?;
                h.set_attribute(npc, "switched", Value::Bool(true))?;
            }
            Ok(())
        }
        Some(Class::VampireSlayer) => {
            if let Some(p) = entity.filter(|e| h.kind(e) == Kind::Player)
                && !holds_stake_and_hammer(h, p)?
            {
                h.heal(npc, 10)?;
            }
            h.base_on_impact(npc, entity)
        }
        _ => h.base_on_impact(npc, entity),
    }
}

/// `checkImpact(state)` where the class overrides it: the state's
/// `[estimatedHit, secondaryHit]` after it, or `None` for a class that keeps
/// the NPC member. VampireSlayerNPC zeroes the hits a player lands without
/// both the stake and the hammer.
pub fn check_impact<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Npc,
    attacker: Option<&H::Npc>,
    hits: [i32; 2],
) -> Result<Option<[i32; 2]>> {
    match h.class(npc) {
        Some(Class::VampireSlayer) => {
            let mut hits = hits;
            if let Some(p) = attacker.filter(|a| h.kind(a) == Kind::Player)
                && !holds_stake_and_hammer(h, p)?
            {
                for hit in &mut hits {
                    if *hit > -1 {
                        *hit = 0;
                    }
                }
            }
            Ok(Some(hits))
        }
        _ => Ok(None),
    }
}

/// `isAttackable(entity, style, message)` where the class overrides it, or
/// `None` for a class that keeps the NPC member. VampireSlayerNPC: only by
/// the player stored as its `player` attribute.
pub fn is_attackable<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Npc,
    entity: Option<&H::Npc>,
) -> Result<Option<bool>> {
    match h.class(npc) {
        Some(Class::Gardener) => {
            // `target != entity`: false; otherwise the NPC member (`None`).
            let target = h.player_attribute(npc, "target")?;
            let same = match (target.as_ref(), entity) {
                (None, None) => true,
                (Some(t), Some(e)) => h.same(t, e),
                _ => false,
            };
            Ok(if same { None } else { Some(false) })
        }
        Some(Class::VampireSlayer | Class::RestlessGhost) => {
            // `(Player) entity` first.
            if entity.is_some_and(|e| h.kind(e) != Kind::Player) {
                return Err(Error::Cast);
            }
            let owner = h.player_attribute(npc, "player")?;
            Ok(Some(match (owner, entity) {
                (None, _) => false,
                (Some(owner), Some(e)) => h.same(&owner, e),
                (Some(_), None) => false,
            }))
        }
        _ => Ok(None),
    }
}

/// `DarkWizardNPC.setDefault()`.
fn dark_wizard_default<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    let button = if h.id(npc)? == 172 { 6 } else { 4 };
    let spell = combat_spell(h.modern_spell(button)?)?;
    h.set_autocast_spell(npc, spell)
}

/// `(CombatSpell) spell`.
fn combat_spell(spell: Option<Spell>) -> Result<Option<i32>> {
    match spell {
        None => Ok(None),
        Some(Spell::Combat(id)) => Ok(Some(id)),
        Some(Spell::Other) => Err(Error::Cast),
    }
}

/// `getWalkRadius()`.
pub fn walk_radius<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<i32> {
    match h.class(npc).and_then(Class::walk_radius) {
        Some(radius) => Ok(radius),
        None => h.base_walk_radius(npc),
    }
}

/// A swing handler: MonkNPC's static `CombatAction`, or the host's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Swing<T> {
    /// `MonkNPC.COMBAT` (one object for every monk).
    Monk,
    Other(T),
}

/// `getSwingHandler(swing)`.
pub fn swing_handler<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Npc,
    swing: bool,
) -> Result<Swing<H::Handler>> {
    match h.class(npc) {
        Some(Class::Monk) => Ok(Swing::Monk),
        _ => h.base_swing_handler(npc, swing).map(Swing::Other),
    }
}

/// `handler.swing(entity, victim, state)` for MonkNPC's `CombatAction`:
/// heal when hurt and `randomize(10) < 2`, otherwise the melee swing.
pub fn monk_swing<H: Host + ?Sized>(
    h: &mut H,
    entity: &H::Npc,
    victim: Option<&H::Npc>,
) -> Result<i32> {
    if h.lifepoints(entity)? != h.maximum_lifepoints(entity)? && h.randomize(10)? < 2 {
        h.animate(entity, 709)?;
        h.heal(entity, 2)?;
        h.set_next_attack(entity, 4)?;
        return Ok(-1);
    }
    h.melee_swing(entity, victim)
}

/// `isHidden(player)` where the class overrides it, or `None` for a class
/// that keeps the NPC member. RestlessGhostNPC: its "player" read first
/// (the cast), hidden while respawning, then when the viewer has completed
/// The Restless Ghost or the NPC is another player's.
pub fn is_hidden<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Npc,
    viewer: Option<&H::Npc>,
) -> Result<Option<bool>> {
    match h.class(npc) {
        Some(Class::RestlessGhost) => {
            let owner = h.player_attribute(npc, "player")?;
            if h.respawn_tick(npc)? > h.game_ticks()? {
                return Ok(Some(true));
            }
            let viewer = viewer.ok_or(Error::Null)?;
            if h.quest_complete(viewer, THE_RESTLESS_GHOST)? {
                return Ok(Some(true));
            }
            Ok(Some(owner.is_some_and(|o| !h.same(&o, viewer))))
        }
        _ => Ok(None),
    }
}
