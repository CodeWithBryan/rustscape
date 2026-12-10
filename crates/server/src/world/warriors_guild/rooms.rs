//! The rooms: DummyRoom, ShotPutRoom, AnimationRoom with AnimatedArmour,
//! CyclopesRoom with KamfreenaDial, BarrelRoom and CatapultRoom, with the
//! classes' statics kept in [`Guild`].
use super::{
    ATTACK, Arg, Attr, DEFENCE, Entity, Error, Expr, Host, Key, Loc, Logout, Pulse, Registration,
    Result, SHIELD, SHIELD_TABS, SLOT_HANDS, SLOT_HAT, SLOT_SHIELD, SLOT_WEAPON, STRENGTH, Scenery,
    TARGET, TOKEN, bool_attr, int_attr,
};

/// `DummyRoom.Dummy`: the object, its attack style and bonus type.
pub const DUMMIES: [(Scenery, i32, i32); 7] = [
    (Scenery::new(15629, [2857, 3549, 0], 10, 2), -1, 0),
    (Scenery::new(15625, [2858, 3554, 0], 10, 0), -1, 1),
    (Scenery::new(15628, [2859, 3549, 0], 10, 2), -1, 2),
    (Scenery::new(15627, [2855, 3552, 0], 10, 3), 2, -1),
    (Scenery::new(15630, [2855, 3550, 0], 10, 3), 3, -1),
    (Scenery::new(15626, [2860, 3553, 0], 10, 1), 1, -1),
    (Scenery::new(15624, [2856, 3554, 0], 10, 0), 0, -1),
];
/// `Dummy.CONTROLLED`'s ordinal.
const CONTROLLED: usize = 3;
/// The dummy information board.
pub const DUMMY_BOARD: i32 = 15656;

/// `AnimationRoom.ArmourSet`: NPC, tokens and the three pieces.
pub const ARMOUR_SETS: [(i32, i32, [i32; 3]); 7] = [
    (4278, 5, [1155, 1117, 1075]),
    (4279, 10, [1153, 1115, 1067]),
    (4280, 15, [1157, 1119, 1069]),
    (4281, 20, [1165, 1125, 1077]),
    (4282, 25, [1159, 1121, 1071]),
    (4283, 30, [1161, 1123, 1073]),
    (4284, 40, [1163, 1127, 1079]),
];
/// The armour animator.
pub const ANIMATOR: i32 = 15621;
/// Every piece, set by set (the use-with handler's ids).
pub const ARMOUR_PIECES: [i32; 21] = [
    1155, 1117, 1075, 1153, 1115, 1067, 1157, 1119, 1069, 1165, 1125, 1077, 1159, 1121, 1071, 1161,
    1123, 1073, 1163, 1127, 1079,
];

/// `CyclopesRoom.DEFENDERS`.
pub const DEFENDERS: [i32; 7] = [8844, 8845, 8846, 8847, 8848, 8849, 8850];
/// The cyclopes the room's `death` rolls a defender for.
pub const CYCLOPES: [i32; 2] = [4291, 4292];
/// The cyclopes room's doors.
pub const CYCLOPES_DOORS: [i32; 2] = [15641, 15644];
/// Kamfreena.
pub const KAMFREENA: i32 = 4289;

/// The shot put's piles and shots.
pub const SHOT_PILES: [i32; 2] = [15664, 15665];
pub const SHOTS: [i32; 2] = [8858, 8859];
/// The kegs, the first to the fifth.
pub const KEGS: [i32; 5] = [8860, 8861, 8862, 8863, 8864];
pub const KEG_PILE: i32 = 15668;

/// `CatapultRoom.CatapultAttack`: name, graphic, object, success and fail
/// animations.
pub const CATAPULT_ATTACKS: [(&str, i32, i32, i32, i32); 4] = [
    ("spiky ball", 679, 15617, 4169, 4173),
    ("flung anvil", 680, 15619, 4168, 4172),
    ("slashing blades", 681, 15620, 4170, 4174),
    ("magic missile", 682, 15618, 4171, 4175),
];
const MAGIC_MISSILE: usize = 3;
pub const CATAPULT_BOARD: i32 = 15657;

/// The zones' borders (`ZoneBorders`), name first.
pub const ANIMATION_ZONE: (&str, [i32; 4], Option<i32>) =
    ("wg animation", [2849, 3534, 2861, 3545], None);
pub const CYCLOPES_ZONE: (&str, [i32; 4], Option<i32>) =
    ("wg cyclopes", [2838, 3534, 2876, 3556], Some(2));
pub const BARREL_ZONE: (&str, [i32; 4], Option<i32>) =
    ("wg barrel", [2861, 3536, 2876, 3543], None);
pub const CATAPULT_ZONE: (&str, [i32; 4], Option<i32>) =
    ("wg catapult", [2837, 3542, 2847, 3556], None);

/// An AnimatedArmour's own fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Armour<P, N> {
    pub npc: N,
    pub player: P,
    pub set: usize,
    pub running: bool,
}

/// The classes' statics, and the AnimatedArmour instances.
#[derive(Clone, Debug)]
pub struct Guild<P, N> {
    /// `DummyRoom.dummy`, `timeStamp` and its pulse's fields.
    pub dummy: Option<usize>,
    pub time_stamp: i32,
    pub dummy_pulse: super::Base<P>,
    pub active_dummy: bool,
    pub controlled: Option<Scenery>,
    /// `CyclopesRoom.PLAYERS` and `PULSE`.
    pub cyclopes: Vec<P>,
    pub cyclopes_pulse: super::Base<P>,
    /// `BarrelRoom.players` and `pulse`.
    pub barrel: Vec<P>,
    pub barrel_pulse: super::Base<P>,
    /// `CatapultRoom.players`, `attack` and `pulse`.
    pub catapult: Vec<P>,
    pub attack: Option<usize>,
    pub catapult_pulse: super::Base<P>,
    pub armours: Vec<Armour<P, N>>,
}

impl<P: Clone + PartialEq, N: Clone + PartialEq> Default for Guild<P, N> {
    fn default() -> Self {
        Self {
            dummy: None,
            time_stamp: 0,
            dummy_pulse: super::Base::new(10, None),
            active_dummy: false,
            controlled: None,
            cyclopes: Vec::new(),
            cyclopes_pulse: super::Base::new(5, None),
            barrel: Vec::new(),
            barrel_pulse: super::Base::new(5, None),
            catapult: Vec::new(),
            attack: None,
            catapult_pulse: super::Base::new(10, None),
            armours: Vec::new(),
        }
    }
}

fn remove_first<P: PartialEq>(list: &mut Vec<P>, p: &P) {
    if let Some(i) = list.iter().position(|x| x == p) {
        list.remove(i);
    }
}

fn zone<H: Host + ?Sized>(h: &mut H, z: (&'static str, [i32; 4], Option<i32>)) -> Result<()> {
    h.register(Registration::Zone(z.0, z.1, z.2))
}

/// `getEquipment().getNew(slot).getId()`.
fn worn<H: Host + ?Sized>(h: &mut H, p: &H::Player, slot: i32) -> Result<i32> {
    Ok(h.equipped(p, slot)?.unwrap_or(0))
}

fn hands_busy<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<bool> {
    Ok(h.equipped(p, SLOT_WEAPON)?.is_some()
        || h.equipped(p, SLOT_SHIELD)?.is_some()
        || h.equipped(p, SLOT_HANDS)?.is_some())
}

/// `RandomFunction.randomize(value)`: no draw below one.
fn randomize<H: Host + ?Sized>(h: &mut H, value: i32) -> Result<i32> {
    if value < 1 {
        return Ok(0);
    }
    h.randomize(value)
}

/// `RandomFunction.random(maxValue)`: no draw at or below zero.
fn random<H: Host + ?Sized>(h: &mut H, value: i32) -> Result<i32> {
    if value <= 0 {
        return Ok(0);
    }
    h.random(value)
}

impl<P: Clone + PartialEq + std::fmt::Debug, N: Clone + PartialEq + std::fmt::Debug> Guild<P, N> {
    // ---- The pulser.

    /// `Pulse.update()` of a submitted pulse: whether it is done. A Java
    /// exception inside `pulse()` stops it (the original catches it).
    pub fn update<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        pulse: &mut Pulse<P, N>,
        h: &mut H,
    ) -> Result<bool> {
        let base = match self.base(pulse) {
            Some(b) => b.clone(),
            None => return Ok(true),
        };
        if let Some(p) = &base.check
            && !h.player_active(p)?
        {
            self.base_mut(pulse).unwrap().running = false;
            return Ok(true);
        }
        if !base.running {
            return Ok(true);
        }
        let b = self.base_mut(pulse).unwrap();
        b.ticks_passed += 1;
        if b.ticks_passed >= b.delay {
            b.ticks_passed = 0;
            let done = match self.pulse(pulse, h) {
                Ok(done) => done,
                Err(Error::Binding(e)) => return Err(Error::Binding(e)),
                Err(_) => true,
            };
            let b = self.base_mut(pulse).unwrap();
            if done {
                b.running = false;
                return Ok(true);
            }
            return Ok(!b.running);
        }
        Ok(false)
    }

    pub fn base<'a>(&'a self, pulse: &'a Pulse<P, N>) -> Option<&'a super::Base<P>> {
        match pulse {
            Pulse::Dummy => Some(&self.dummy_pulse),
            Pulse::Cyclopes => Some(&self.cyclopes_pulse),
            Pulse::Barrel => Some(&self.barrel_pulse),
            Pulse::Catapult => Some(&self.catapult_pulse),
            Pulse::CatapultHit(b)
            | Pulse::Animate { base: b, .. }
            | Pulse::ShotPutFace { base: b, .. }
            | Pulse::ShotPutThrow { base: b, .. }
            | Pulse::BarrelPickUp { base: b, .. } => Some(b),
            Pulse::_Npc(_) => None,
        }
    }
    pub fn base_mut<'a>(
        &'a mut self,
        pulse: &'a mut Pulse<P, N>,
    ) -> Option<&'a mut super::Base<P>> {
        match pulse {
            Pulse::Dummy => Some(&mut self.dummy_pulse),
            Pulse::Cyclopes => Some(&mut self.cyclopes_pulse),
            Pulse::Barrel => Some(&mut self.barrel_pulse),
            Pulse::Catapult => Some(&mut self.catapult_pulse),
            Pulse::CatapultHit(b)
            | Pulse::Animate { base: b, .. }
            | Pulse::ShotPutFace { base: b, .. }
            | Pulse::ShotPutThrow { base: b, .. }
            | Pulse::BarrelPickUp { base: b, .. } => Some(b),
            Pulse::_Npc(_) => None,
        }
    }

    /// The pulse's `pulse()`.
    fn pulse<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        pulse: &mut Pulse<P, N>,
        h: &mut H,
    ) -> Result<bool> {
        match pulse {
            Pulse::Dummy => self.dummy_tick(h),
            Pulse::Cyclopes => self.cyclopes_tick(h),
            Pulse::Barrel => self.barrel_tick(h),
            Pulse::Catapult => self.catapult_tick(h),
            Pulse::CatapultHit(_) => self.catapult_hit(h),
            Pulse::Animate {
                base,
                player,
                object,
                set,
                spawn,
            } => self.animate_tick(h, base, player, object, *set, spawn),
            Pulse::ShotPutFace { player, low, .. } => {
                let at = h.location(player)?;
                h.face_location(player, [at[0] + 3, at[1], at[2]])?;
                h.open_dialogue(player, Key::Name("shot_put"), &[Arg::Bool(*low)])?;
                Ok(true)
            }
            Pulse::ShotPutThrow {
                base,
                player,
                low,
                tiles,
                failed,
                message,
                loc,
                thrown,
            } => {
                let player = player.clone();
                if !*thrown {
                    h.update_run_energy(&player, 10.0)?;
                    h.message(&player, message)?;
                    if *failed {
                        h.message(&player, "You fumble and drop the shot on your toe. Ow!")?;
                        h.manual_hit(&player, 1, Some(2))?;
                    }
                    let speed = 30 + *tiles * 10;
                    let from = *loc;
                    *loc = [loc[0] + *tiles, loc[1], loc[2]];
                    let delay = if base.delay == 5 { 5 } else { 12 };
                    h.projectile(from, *loc, 690, [40, 0, delay, speed, 20, 11])?;
                    base.delay = 1 + (f64::from(*tiles) * 0.3).ceil() as i32;
                    *thrown = true;
                    return Ok(false);
                }
                h.unlock(&player)?;
                if !*failed {
                    h.update_tokens(&player, *tiles + if !*low { 2 } else { 0 })?;
                    h.add_experience(&player, STRENGTH, f64::from(*tiles), None)?;
                    let line = format!(
                        "Well done. You threw the shot {} yard{}",
                        *tiles - 1,
                        if *tiles > 2 { "s!" } else { "!" }
                    );
                    h.send_dialogues(
                        &player,
                        if *low { 4299 } else { 4300 },
                        Some(Expr::HalfGuilty),
                        &[&line],
                    )?;
                }
                h.ground_item(
                    if *low { SHOTS[0] } else { SHOTS[1] },
                    1,
                    *loc,
                    &player,
                    Some(20),
                )?;
                Ok(true)
            }
            Pulse::BarrelPickUp {
                player,
                node,
                barrel,
                ..
            } => {
                let p = player.clone();
                h.equipment_replace(&p, SLOT_HAT, Some(*barrel))?;
                h.set_animations(&p, Some(4178))?;
                h.set_stand_animation(&p, 4179)?;
                h.appearance_sync(&p)?;
                h.set_attribute(&p, "barrel_count", Attr::Int(*barrel))?;
                h.set_child_index(&p, node, 1)?;
                if !self.barrel.contains(&p) {
                    h.set_run_disabled(&p, true)?;
                    self.barrel.push(p);
                    if !self.barrel_pulse.running {
                        self.barrel_pulse.restart();
                        h.submit(Pulse::Barrel)?;
                    }
                }
                Ok(true)
            }
            Pulse::_Npc(_) => Ok(true),
        }
    }

    // ---- DummyRoom.

    /// `DummyRoom.newInstance`: the handlers, then the world pulse.
    pub fn init_dummy<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        h.register(Registration::Scenery(DUMMY_BOARD, "option:view"))?;
        for (object, _, _) in DUMMIES {
            h.register(Registration::Scenery(object.id, "option:hit"))?;
        }
        self.dummy_pulse = super::Base::new(10, None);
        h.submit(Pulse::Dummy)
    }

    fn dummy_tick<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if !self.active_dummy {
            self.dummy_pulse.delay = 10;
            self.time_stamp = h.world_ticks()?;
            let index = randomize(h, DUMMIES.len() as i32)? as usize;
            self.dummy = Some(index);
            let dummy = DUMMIES[index].0;
            if let Some(object) = h.object_at(dummy.loc)? {
                h.replace(&object, &dummy, 11)?;
            }
            self.active_dummy = true;
            if index == CONTROLLED && self.controlled.is_none() {
                let l = [2860, 3551, 0];
                let controlled = Scenery::new(dummy.id, l, 10, 1);
                self.controlled = Some(controlled);
                if let Some(object) = h.object_at(l)? {
                    h.replace(&object, &controlled, 11)?;
                }
            }
            return Ok(false);
        }
        self.dummy_pulse.delay = 4;
        let dummy = DUMMIES[self.dummy.ok_or(Error::Null)?].0;
        h.animate_object(&dummy, 4164)?;
        self.active_dummy = false;
        if let Some(controlled) = self.controlled.take() {
            h.animate_object(&controlled, 4164)?;
        }
        Ok(false)
    }

    /// `DummyRoom.handle` ("view" of the board, "hit" of a dummy).
    pub fn dummy_handle<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
        object: &Scenery,
    ) -> Result<bool> {
        if object.id == DUMMY_BOARD {
            h.open_interface(p, 412)?;
            return Ok(true);
        }
        let (dummy, style, bonus) = DUMMIES[self.dummy.ok_or(Error::Null)?];
        if object.id == dummy.id {
            if self.time_stamp == int_attr(h, p, "dummy_ts", -1)? {
                h.message(p, "You have already hit a dummy this turn.")?;
                return Ok(true);
            }
            let (player_style, player_bonus) = h.attack_style(p)?;
            if player_style != style && player_bonus != bonus {
                h.lock(p, 5)?;
                let anim = h.attack_animation(p)?;
                h.visualize(p, anim, 80, 96)?;
                h.message(p, "You whack the dummy with the wrong attack style.")?;
            } else {
                h.add_experience(p, ATTACK, 15.0, Some(true))?;
                let anim = h.attack_animation(p)?;
                h.animate(p, anim)?;
                h.message(p, "You whack the dummy successfully!")?;
                h.set_attribute(p, "dummy_ts", Attr::Int(self.time_stamp))?;
                h.update_tokens(p, 2)?;
            }
            return Ok(true);
        }
        Ok(false)
    }

    // ---- ShotPutRoom.

    /// ShotPutRoom's static OptionHandler's `newInstance`.
    pub fn init_shot_put<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H) -> Result<()> {
        h.register(Registration::Plugin(""))?;
        h.register(Registration::Scenery(SHOT_PILES[0], "option:throw"))?;
        h.register(Registration::Scenery(SHOT_PILES[1], "option:throw"))?;
        h.register(Registration::Item(SHOTS[0], "option:take"))?;
        h.register(Registration::Item(SHOTS[1], "option:take"))
    }

    /// The OptionHandler's `getDestination` for a scenery node.
    pub fn shot_put_destination(object: &Scenery) -> Loc {
        [object.loc[0], object.loc[1] - 1, object.loc[2]]
    }

    /// The shot's "take" (a GroundItem node).
    pub fn shot_take<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<bool> {
        h.send_dialogues(
            p,
            4300,
            Some(Expr::Furious),
            &[
                "Hey! You can't take that, it's guild property. Take one",
                "from the pile.",
            ],
        )?;
        Ok(true)
    }

    /// The pile's "throw".
    pub fn shot_throw<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        pile: i32,
    ) -> Result<bool> {
        let low = pile == SHOT_PILES[0];
        if hands_busy(h, p)? {
            h.send_dialogue(p, &["To throw the shot you need your hands free!"])?;
            return Ok(true);
        }
        if h.run_energy(p)? < 10.0 {
            h.send_dialogue(
                p,
                &["You're too exhausted to throw the shot at this time. Take a break."],
            )?;
            return Ok(true);
        }
        h.lock(p, 4)?;
        h.animate(p, 827)?;
        h.submit(Pulse::ShotPutFace {
            base: super::Base::new(2, None),
            player: p.clone(),
            low,
        })?;
        Ok(true)
    }

    /// The `shot_put` dialogue's `open(lowWeight)`.
    pub fn shot_open<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<bool> {
        h.send_options(
            p,
            "Choose your style",
            &["Standing throw", "Step and throw", "Spin and throw"],
        )?;
        Ok(true)
    }

    /// The `shot_put` dialogue's `handle(interfaceId, buttonId)`.
    pub fn shot_handle<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        low: bool,
        button: i32,
    ) -> Result<bool> {
        let (anim, delay, message) = match button {
            1 => (4181, 5, "You throw the shot as hard as you can."),
            2 => (
                4182,
                2,
                "You take a step and throw the shot as hard as you can.",
            ),
            3 => (4183, 5, "You spin around and release the shot."),
            _ => return Ok(false),
        };
        h.animate(p, anim)?;
        Self::throw_shot_put(h, p, delay, low, message)?;
        h.end_dialogue(p)?;
        Ok(true)
    }

    /// `ShotPutRoom.throwShotPut`.
    fn throw_shot_put<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        delay: i32,
        low: bool,
        message: &'static str,
    ) -> Result<()> {
        h.lock_all(p)?;
        let mut cost = if low { 6 } else { 12 };
        if bool_attr(h, p, "hand_dust", false)? {
            h.remove_attribute(p, "hand_dust")?;
            cost = 0;
        }
        let mut distance = 1;
        if randomize(h, 25 - cost)? != 0 {
            let r = randomize(h, cost)?;
            let energy = h.run_energy(p)?;
            let m = (f64::from(r) * (1.0 - (energy / f64::from(100 + cost)))) as i32;
            distance += randomize(h, 12 - m)?;
        }
        let failed = distance < 2;
        h.message(p, "You take a deep breath and prepare yourself.")?;
        let loc = h.location(p)?;
        h.submit(Pulse::ShotPutThrow {
            base: super::Base::new(delay, Some(p.clone())),
            player: p.clone(),
            low,
            tiles: distance,
            failed,
            message,
            loc,
            thrown: false,
        })
    }

    // ---- AnimationRoom and AnimatedArmour.

    /// `AnimationRoom.newInstance`.
    pub fn init_animation<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H) -> Result<()> {
        h.register(Registration::UseWith(ANIMATOR, &ARMOUR_PIECES))?;
        zone(h, ANIMATION_ZONE)
    }

    /// The animator's use-with handler.
    pub fn animator_use<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
        item: i32,
        object: &Scenery,
    ) -> Result<bool> {
        if let Some(set) = ARMOUR_SETS.iter().position(|s| s.2.contains(&item)) {
            self.animate_armour(h, p, object, set)?;
        }
        Ok(true)
    }

    fn animate_armour<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
        object: &Scenery,
        set: usize,
    ) -> Result<()> {
        let mut all = true;
        for id in ARMOUR_SETS[set].2 {
            if !h.inventory_contains(p, id, 1)? {
                all = false;
                break;
            }
        }
        if !all {
            h.send_dialogue(
                p,
                &[
                    "You need a plate body, plate legs and full helm of the same type to",
                    "activate the armour animator.",
                ],
            )?;
            return Ok(());
        }
        if h.attribute(p, "animated_set")?.is_some() {
            h.message(p, "You already have a set animated.")?;
            return Ok(());
        }
        h.lock(p, 10)?;
        h.animate(p, 827)?;
        h.send_plain_message(
            p,
            true,
            &[
                "You place your armour on the platform where it",
                "disappears...",
            ],
        )?;
        h.submit(Pulse::Animate {
            base: super::Base::new(5, Some(p.clone())),
            player: p.clone(),
            object: *object,
            set,
            spawn: false,
        })
    }

    fn animate_tick<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        base: &mut super::Base<P>,
        player: &P,
        object: &Scenery,
        set: usize,
        spawn: &mut bool,
    ) -> Result<bool> {
        if !*spawn {
            for id in ARMOUR_SETS[set].2 {
                if !h.inventory_remove(player, id, 1)? {
                    return Ok(true);
                }
            }
            h.play_audio(player, 1909)?;
            h.put_logout(player, Logout::Animation(set))?;
            h.send_plain_message(
                player,
                true,
                &[
                    "The animator hums, something appears to be working.",
                    "You stand back...",
                ],
            )?;
            *spawn = true;
            base.delay = 4;
            return Ok(false);
        }
        if base.delay == 4 {
            base.delay = 1;
            h.play_audio(player, 1910)?;
            let at = h.location(player)?;
            h.force_movement(player, [at[0], at[1] + 1, at[2]], "SOUTH")?;
            return Ok(false);
        }
        h.close_chatbox(player)?;
        let npc = h.npc_new(ARMOUR_SETS[set].0, object.loc)?;
        self.armours.push(Armour {
            npc: npc.clone(),
            player: player.clone(),
            set,
            running: false,
        });
        h.set_attribute(player, "animated_set", Attr::Npc(npc.clone()))?;
        self.armour_init(h, &npc)?;
        Ok(true)
    }

    /// The AnimatedArmour of an NPC.
    pub fn armour(&self, npc: &N) -> Option<&Armour<P, N>> {
        self.armours.iter().find(|a| &a.npc == npc)
    }
    fn armour_mut(&mut self, npc: &N) -> Result<&mut Armour<P, N>> {
        self.armours
            .iter_mut()
            .find(|a| &a.npc == npc)
            .ok_or_else(|| Error::Binding("not an AnimatedArmour".into()))
    }

    /// `AnimatedArmour.init()`.
    pub fn armour_init<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
    ) -> Result<()> {
        let player = self.armour_mut(npc)?.player.clone();
        h.npc_init(npc)?;
        h.npc_animate(npc, 4166)?;
        h.npc_chat(npc, "I'M ALIVE!")?;
        h.npc_attack(npc, &player)?;
        h.hint_icon(&player, npc)
    }

    /// `AnimatedArmour.clear()`.
    pub fn armour_clear<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
    ) -> Result<()> {
        let player = self.armour_mut(npc)?.player.clone();
        h.npc_clear(npc)?;
        h.clear_hint_icons(&player)
    }

    /// `AnimatedArmour.handleTickActions()`.
    pub fn armour_tick<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
    ) -> Result<()> {
        let a = self.armour_mut(npc)?.clone();
        if !a.running && !h.npc_attacking(npc)? {
            h.npc_attack(npc, &a.player)?;
        }
        Ok(())
    }

    /// `AnimatedArmour.onImpact(entity, state)`.
    pub fn armour_impact<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
        entity: &Entity<P, N>,
    ) -> Result<()> {
        if !self.armour_mut(npc)?.running {
            let (life, max) = h.npc_lifepoints(npc)?;
            if life < max / 10 && randomize(h, 10)? < 2 {
                self.armour_mut(npc)?.running = true;
                h.npc_stop_combat(npc)?;
                let at = h.npc_location(npc)?;
                h.walk_to(&Entity::Npc(npc.clone()), at, [2849, 3534, 0])?;
                return Ok(());
            }
            h.npc_on_impact_base(npc, entity)?;
        }
        Ok(())
    }

    /// `AnimatedArmour.isAttackable(entity, style, message)`.
    pub fn armour_attackable<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
        entity: &Entity<P, N>,
    ) -> Result<bool> {
        let owner = self.armour_mut(npc)?.player.clone();
        if entity != &Entity::Player(owner) {
            if let Entity::Player(other) = entity {
                h.message(other, "This isn't your armour to attack.")?;
            }
            return Ok(false);
        }
        h.npc_attackable_base(npc, entity)
    }

    /// `AnimatedArmour.finalizeDeath(killer)`.
    pub fn armour_death<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
        killer: Option<&Entity<P, N>>,
    ) -> Result<()> {
        self.armour_clear(h, npc)?;
        if killer.is_some() {
            let a = self.armour_mut(npc)?.clone();
            let (_, tokens, pieces) = ARMOUR_SETS[a.set];
            let mut taken = false;
            let can_take = random(h, 180)? == 1;
            let mut index = 0;
            let mut take_index = 0;
            if can_take {
                take_index = random(h, pieces.len() as i32)?;
            }
            for piece in pieces {
                if can_take && !taken && index == take_index {
                    taken = true;
                    h.message(&a.player, "Your armour was destroyed in the fight.")?;
                    continue;
                }
                let at = h.npc_location(npc)?;
                h.ground_item(piece, 1, at, &a.player, None)?;
                index += 1;
            }
            let at = h.npc_location(npc)?;
            h.ground_item(TOKEN, tokens, at, &a.player, None)?;
            h.remove_logout(&a.player, "animation-room")?;
            h.remove_attribute(&a.player, "animated_set")?;
        }
        Ok(())
    }

    /// The logout listener `animation-room`: the pieces back.
    pub fn armour_logout<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        set: usize,
    ) -> Result<()> {
        for id in ARMOUR_SETS[set].2 {
            h.inventory_add(p, id, 1)?;
        }
        Ok(())
    }

    /// `AnimationRoom.leave(entity, logout)` for a player.
    pub fn animation_leave<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
    ) -> Result<bool> {
        if let Some(Attr::Npc(npc)) = h.attribute(p, "animated_set")?
            && h.npc_active(&npc)?
        {
            self.armour_death(h, &npc, None)?;
        }
        Ok(true)
    }

    // ---- CyclopesRoom.

    /// `CyclopesRoom.newInstance`.
    pub fn init_cyclopes<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
    ) -> Result<()> {
        zone(h, CYCLOPES_ZONE)?;
        self.cyclopes_pulse.running = false;
        h.register(Registration::Plugin("KamfreenaDial"))?;
        h.register(Registration::Plugin(""))?;
        h.register(Registration::Scenery(CYCLOPES_DOORS[0], "option:open"))?;
        h.register(Registration::Scenery(CYCLOPES_DOORS[1], "option:open"))
    }

    fn cyclopes_tick<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if self.cyclopes.is_empty() {
            return Ok(true);
        }
        let mut i = 0;
        while i < self.cyclopes.len() {
            let p = self.cyclopes[i].clone();
            let current = int_attr(h, &p, "cyclops_ticks", 0)?.wrapping_add(5);
            if current % 100 == 0 {
                if !h.inventory_contains(&p, TOKEN, 10)? {
                    if !h.movement_locked(&p)? {
                        h.clear_pulses(&p)?;
                        let at = h.location(&p)?;
                        h.walk_to(&Entity::Player(p.clone()), at, [2847, 3541, 2])?;
                        h.lock(&p, 50)?;
                    } else if let Some(object) = h.object_at([2847, 3541, 2])? {
                        let at = h.location(&p)?;
                        if at[0] == 2847 && at[1] == 3541 {
                            h.autowalk_door(&p, &object)?;
                            h.remove_attribute(&p, "cyclops_ticks")?;
                            h.unlock(&p)?;
                            h.lock(&p, 3)?;
                            self.cyclopes.remove(i);
                            continue;
                        }
                    }
                    i += 1;
                    continue;
                }
                h.inventory_remove(&p, TOKEN, 10)?;
                h.message(&p, "10 of your tokens crumble away.")?;
            }
            h.set_attribute(&p, "cyclops_ticks", Attr::Int(current))?;
            i += 1;
        }
        Ok(false)
    }

    /// `CyclopesRoom.leave(entity, logout)` for a player.
    pub fn cyclopes_leave<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
        logout: bool,
    ) -> Result<bool> {
        h.remove_attribute(p, "cyclops_ticks")?;
        remove_first(&mut self.cyclopes, p);
        if logout {
            h.set_location(p, [2846, 3540, 2])?;
        }
        h.remove_logout(p, "cyclopes")?;
        Ok(true)
    }

    /// `CyclopesRoom.death(entity, killer)`: an NPC's death with a player
    /// killer.
    pub fn cyclopes_death<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        npc: &N,
        killer: &P,
    ) -> Result<bool> {
        let id = h.npc_id(npc)?;
        if id == 4292 || id == 4291 {
            let mut defender = Self::defender_index(h, killer)?;
            if randomize(h, 50)? == 10 {
                defender += 1;
                if defender == DEFENDERS.len() as i32 {
                    defender -= 1;
                }
                let at = h.npc_location(npc)?;
                let item = *DEFENDERS.get(defender as usize).ok_or(Error::Null)?;
                h.ground_item(item, 1, at, killer, None)?;
            }
        }
        Ok(false)
    }

    /// `CyclopesRoom.getDefenderIndex(player)`.
    pub fn defender_index<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<i32> {
        for i in (0..DEFENDERS.len()).rev() {
            let id = DEFENDERS[i];
            if worn(h, p, SLOT_SHIELD)? == id || h.inventory_contains(p, id, 1)? {
                return Ok(i as i32);
            }
        }
        Ok(-1)
    }

    /// The cyclopes doors' "open".
    pub fn cyclopes_door<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
        door: &Scenery,
    ) -> Result<bool> {
        if h.location(p)?[0] <= 2846 {
            if !h.inventory_contains(p, TOKEN, 100)? {
                h.send_item_message(
                    p,
                    TOKEN,
                    100,
                    &[
                        "You don't have enough Warrior Guild Tokens to enter",
                        "the cyclopes enclosure yet, collect at least 100 then",
                        "come back.",
                    ],
                )?;
                return Ok(true);
            }
            if !bool_attr(h, p, "sent_dialogue", false)? {
                let index = Self::defender_index(h, p)?;
                h.open_dialogue(p, Key::Name("defender entry"), &[Arg::Int(index)])?;
                return Ok(true);
            }
            h.remove_attribute(p, "sent_dialogue")?;
            h.inventory_remove(p, TOKEN, 10)?;
            h.send_messages(p, &["10 tokens are taken as you enter the room."])?;
            if !self.cyclopes.contains(p) {
                self.cyclopes.push(p.clone());
            }
            if !self.cyclopes_pulse.running {
                self.cyclopes_pulse.restart();
                h.submit(Pulse::Cyclopes)?;
            }
            h.put_logout(p, Logout::Cyclopes)?;
        } else {
            h.remove_attribute(p, "cyclops_ticks")?;
            remove_first(&mut self.cyclopes, p);
        }
        h.autowalk_door(p, door)?;
        Ok(true)
    }

    /// The `cyclopes` logout listener.
    pub fn cyclopes_logout<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<()> {
        h.set_location(p, [2844, 3540, 2])
    }

    /// KamfreenaDial's `open(defenderId)`.
    pub fn kamfreena_open<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        defender: i32,
    ) -> Result<bool> {
        if defender == -1 {
            h.npc_line(
                p,
                KAMFREENA,
                &[
                    "Well, since you haven't shown me a defender to prove",
                    "your prowess as a warrior,",
                ],
            )?;
        } else {
            h.npc_line(
                p,
                KAMFREENA,
                &[
                    "Ahh I see that you have one of the defenders already!",
                    "Well done.",
                ],
            )?;
        }
        Ok(true)
    }

    /// KamfreenaDial's `handle`: the stage it leaves.
    pub fn kamfreena_handle<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        defender: i32,
        stage: i32,
    ) -> Result<i32> {
        match stage {
            0 => {
                h.set_attribute(p, "sent_dialogue", Attr::Bool(true))?;
                if defender == DEFENDERS.len() as i32 - 1 {
                    h.npc_line(
                        p,
                        KAMFREENA,
                        &[
                            "I'll release some cyclopes which might drop the same",
                            "rune defender for you as there isn't any higher! Have",
                            "fun in there.",
                        ],
                    )?;
                } else if defender == -1 {
                    h.npc_line(
                        p,
                        KAMFREENA,
                        &[
                            "I'll release some cyclopes which might drop bronze",
                            "defenders for you to start off with, unless you show me",
                            "another. Have fun in there.",
                        ],
                    )?;
                } else {
                    h.npc_line(
                        p,
                        KAMFREENA,
                        &[
                            "I'll release some cyclopes which might drop the next",
                            "defender for you. Have fun in there.",
                        ],
                    )?;
                }
                Ok(1)
            }
            1 => {
                h.end_dialogue(p)?;
                Ok(stage)
            }
            _ => Ok(stage),
        }
    }

    // ---- BarrelRoom.

    /// `BarrelRoom.newInstance`.
    pub fn init_barrel<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        zone(h, BARREL_ZONE)?;
        self.barrel_pulse.running = false;
        h.register(Registration::Plugin(""))?;
        h.register(Registration::Scenery(KEG_PILE, "option:pick-up"))
    }

    fn barrel_tick<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if self.barrel.is_empty() {
            return Ok(true);
        }
        let mut i = 0;
        while i < self.barrel.len() {
            let p = self.barrel[i].clone();
            h.update_run_energy(&p, 5.0)?;
            if h.movement_locked(&p)? {
                i += 1;
                continue;
            }
            let barrels = int_attr(h, &p, "barrel_count", 8860)?.wrapping_sub(8859);
            let chance = (h.run_energy(&p)? - f64::from(5i32.wrapping_mul(barrels))) as i32;
            if randomize(h, 100)? > chance {
                Self::remove_barrels(h, &p)?;
                h.send_chat(&p, "Ouch!")?;
                h.message(&p, "Some of the barrels hit you on their way to the floor.")?;
                h.manual_hit(&p, 1, None)?;
                h.visualize(&p, 4177, 689 - barrels, 0)?;
                self.barrel.remove(i);
                continue;
            }
            h.update_tokens(&p, barrels)?;
            i += 1;
        }
        Ok(false)
    }

    /// The keg pile's "pick-up".
    pub fn barrel_pick_up<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        node: &Scenery,
    ) -> Result<bool> {
        if h.run_energy(p)? < 5.0 {
            h.send_dialogue(p, &["You're too exhausted to continue. Take a break."])?;
            return Ok(true);
        }
        let helm = worn(h, p, SLOT_HAT)?;
        let current = int_attr(h, p, "barrel_count", 0)?;
        if hands_busy(h, p)? || helm != current {
            h.send_dialogue(
                p,
                &["To balance kegs you will need your head and hands free!"],
            )?;
            return Ok(true);
        }
        let barrel = current.wrapping_add(1).clamp(KEGS[0], KEGS[4]);
        h.lock(p, 5)?;
        h.animate(p, 4180)?;
        h.equipment_lock(p, "You're too busy balancing barrels to do that!")?;
        h.message(
            p,
            "You pick up the keg and balance it on your head carefully.",
        )?;
        h.submit(Pulse::BarrelPickUp {
            base: super::Base::new(3, Some(p.clone())),
            player: p.clone(),
            node: *node,
            barrel,
        })?;
        Ok(true)
    }

    /// `BarrelRoom.leave(entity, logout)` for a player.
    pub fn barrel_leave<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
    ) -> Result<bool> {
        if int_attr(h, p, "barrel_count", 0)? > 0 {
            remove_first(&mut self.barrel, p);
            Self::remove_barrels(h, p)?;
        }
        Ok(true)
    }

    /// `BarrelRoom.removeBarrels`.
    fn remove_barrels<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<()> {
        h.unlock_equipment_lock(p)?;
        h.remove_attribute(p, "barrel_count")?;
        h.set_run_disabled(p, false)?;
        h.equipment_replace(p, SLOT_HAT, None)?;
        h.set_animations(p, None)?;
        h.appearance_sync(p)?;
        h.set_varp(p, 793, 0)
    }

    // ---- CatapultRoom.

    /// `CatapultRoom.newInstance` (`configure` first, through ZoneBuilder).
    pub fn init_catapult<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
    ) -> Result<()> {
        zone(h, CATAPULT_ZONE)?;
        self.catapult_pulse.running = false;
        h.register(Registration::Plugin(""))?;
        h.register(Registration::Item(SHIELD, "option:wield"))?;
        h.register(Registration::Scenery(CATAPULT_BOARD, "option:view"))?;
        h.register(Registration::Plugin(""))?;
        h.register(Registration::Component(411))
    }

    fn catapult_tick<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        let attack = randomize(h, CATAPULT_ATTACKS.len() as i32)? as usize;
        self.attack = Some(attack);
        h.submit(Pulse::CatapultHit(super::Base::new(7, None)))?;
        let (_, gfx, object_id, _, _) = CATAPULT_ATTACKS[attack];
        h.projectile(
            [2842, 3554, 1],
            [2842, 3545, 1],
            gfx,
            [70, 32, 80, 220, 20, 11],
        )?;
        if let Some(object) = h.object_at([2840, 3552, 1])? {
            h.replace(&object, &object.transform(object_id), 4)?;
        }
        for p in self.catapult.clone() {
            h.play_audio(&p, 1911)?;
        }
        Ok(self.catapult.is_empty())
    }

    fn catapult_hit<H: Host<Player = P, Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        for p in self.catapult.clone() {
            if h.player_active(&p)? && h.location(&p)? == TARGET {
                if worn(h, &p, SLOT_SHIELD)? != SHIELD {
                    h.send_dialogues(
                        &p,
                        4287,
                        Some(Expr::Furious),
                        &[
                            "Watch out! You'll need to equip the shield as soon as",
                            "you're on the target spot else you could get hit! Speak",
                            "to me to get one, and make sure both your hands are",
                            "free to equip it.",
                        ],
                    )?;
                    h.walking_reset(&p)?;
                    let at = h.location(&p)?;
                    h.add_path(&p, at[0] + 1, at[1])?;
                    continue;
                }
                h.face_location(&p, [2842, 3554, 1])?;
                let attack = self.attack.ok_or(Error::Null)?;
                let (name, _, _, success, fail) = CATAPULT_ATTACKS[attack];
                let defence = match h.attribute(&p, "catapult_def")? {
                    Some(Attr::Catapult(i)) => i,
                    None => MAGIC_MISSILE,
                    Some(other) => {
                        return Err(Error::Binding(format!("catapult_def: {other:?}")));
                    }
                };
                if defence != attack {
                    h.message(&p, &format!("You fail defending against the {name}."))?;
                    h.manual_hit(&p, 3, None)?;
                    h.animate(&p, fail)?;
                } else {
                    h.add_experience(&p, DEFENCE, 10.0, Some(true))?;
                    h.message(&p, &format!("You successfully defend against the {name}."))?;
                    h.update_tokens(&p, 1)?;
                    h.animate(&p, success)?;
                }
            }
        }
        Ok(true)
    }

    /// The defensive shield's "wield" handler.
    pub fn catapult_wield<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        option: &str,
    ) -> Result<bool> {
        if h.location(p)? != TARGET {
            h.message(
                p,
                "You may not equip this shield outside the target area in the Warrior's Guild.",
            )?;
            return Ok(true);
        }
        if h.equipped(p, SLOT_WEAPON)?.is_some() {
            h.send_dialogue(
                p,
                &[
                    "You will need to make sure your sword hand is free to equip this",
                    "shield.",
                ],
            )?;
            return Ok(true);
        }
        h.wield(p, SHIELD, option)?;
        if worn(h, p, SLOT_SHIELD)? == SHIELD {
            h.remove_tabs(p, &SHIELD_TABS)?;
            h.open_tab(p, 4, 411)?;
            h.set_viewed_tab(p, 4)?;
        }
        Ok(true)
    }

    /// The catapult board's "view".
    pub fn catapult_view<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<bool> {
        h.open_interface(p, 410)?;
        Ok(true)
    }

    /// Interface 411's `handle`.
    pub fn catapult_button<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        button: i32,
    ) -> Result<bool> {
        let index = if button < 4 { button } else { button - 9 };
        if (0..CATAPULT_ATTACKS.len() as i32).contains(&index) {
            h.set_attribute(p, "catapult_def", Attr::Catapult(index as usize))?;
            h.set_varp(p, 788, (index + 1) % 4)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// `CatapultRoom.enter(entity)` for a player.
    pub fn catapult_enter<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
    ) -> Result<bool> {
        if h.location(p)?[2] == 1 {
            self.catapult.push(p.clone());
            if !self.catapult_pulse.running {
                self.catapult_pulse.restart();
                h.submit(Pulse::Catapult)?;
            }
        }
        Ok(true)
    }

    /// `CatapultRoom.leave(entity, logout)` for a player.
    pub fn catapult_leave<H: Host<Player = P, Npc = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &P,
    ) -> Result<bool> {
        remove_first(&mut self.catapult, p);
        Self::unequip_shield(h, p)?;
        Ok(true)
    }

    /// `CatapultRoom.locationUpdate(entity, last)` for a player.
    pub fn catapult_moved<H: Host<Player = P, Npc = N> + ?Sized>(
        h: &mut H,
        p: &P,
        last: Loc,
    ) -> Result<()> {
        if last == TARGET {
            Self::unequip_shield(h, p)?;
        }
        Ok(())
    }

    fn unequip_shield<H: Host<Player = P, Npc = N> + ?Sized>(h: &mut H, p: &P) -> Result<()> {
        if worn(h, p, SLOT_SHIELD)? == SHIELD {
            h.inventory_add_or_drop(p, SHIELD, 1)?;
            h.equipment_replace(p, SLOT_SHIELD, None)?;
            h.restore_tabs(p)?;
            h.open_tab(p, 4, 387)?;
        }
        Ok(())
    }
}
