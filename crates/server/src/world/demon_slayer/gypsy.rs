//! `GypsyArisDialogue` (882): the fortune that starts Demon Slayer, the
//! Wally cutscene's lines (stages 200 to 205, opened by
//! [`super::wally_open`] with the cutscene) and the incantation's reminders.
//! Its `handle` switches on the quest's stage first, then on its own.
use super::{
    Arg, Ctx, Dialogue, Error, Host, Pulse, PulseKind, Result, Speaker, WALLY, WALLY_NAME,
    cutscene_arg, generate_incantation, get_incantation, npc_arg, poisoned,
};
use crate::world::dragon_slayer::cutscene::{Camera, View, transform};

/// `COINS`, `ANIMATION`.
pub const COINS: i32 = 995;
pub const CRYSTAL_BALL: i32 = 4615;
/// The overlay of Wally's fight.
pub const OVERLAY: i32 = 115;

const FIGHT: &str = "How am I meant to fight a demon who can destroy cities?";
const WHERE: &str = "Okay, where is he? I'll kill him for you!";
const WALLY_NAME_LINE: &str = "Wally doesn't sound like a very heroic name.";
const HOW: &str = "So how did Wally kill Delrith?";
const INCANT: &str = "What is the magical incantation?";
const SILVERLIGHT_Q: &str = "Where can I find Silverlight?";

/// `open(args)`.
pub fn open<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Gypsy)?;
    npc_arg(h, d, args)?;
    let player = ctx.player(h)?;
    let quest = h.has_quest(&player)?;
    ctx.fields.lock().map_err(poisoned)?.quest = quest;
    if !quest {
        return Err(Error::Null);
    }
    match h.quest_stage(&player)? {
        100 => {
            ctx.npc_says(h, &["Greetings young one."])?;
            ctx.to(h, 0)?;
        }
        10 | 20 | 30 => {
            if args.len() > 1 {
                ctx.npc_says(h, &["Delrith will come forth from the stone circle again."])?;
                ctx.to(h, 200)?;
                return Ok(true);
            }
            ctx.npc_says(h, &["Greetings. How goes the quest?"])?;
            // The stage is read again.
            let again = h.quest_stage(&player)?;
            ctx.to(h, if again != 30 { 1 } else { 0 })?;
        }
        0 => {
            if args.len() > 1 {
                let c = cutscene_arg::<H>(args, 1)?;
                ctx.set_cutscene(c)?;
                ctx.npc_says(
                    h,
                    &[
                        "Wally managed to arrive at the stone circle just as",
                        "Delrith was summoned by a cult of chaos druids...",
                    ],
                )?;
                ctx.to(h, 200)?;
                return Ok(true);
            }
            ctx.npc_says(h, &["Hello young one."])?;
            ctx.to(h, 1)?;
        }
        _ => {}
    }
    Ok(true)
}

/// One `player(line)` then `stage = next`.
fn reply<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, lines: &[&str], next: i32) -> Result<()> {
    ctx.say(h, lines)?;
    ctx.to(h, next)
}
/// One `npc(line)` then `stage = next`.
fn line<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, lines: &[&str], next: i32) -> Result<()> {
    ctx.npc_says(h, lines)?;
    ctx.to(h, next)
}
/// One `options(...)` then `stage = next`.
fn choose<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, options: &[&str], next: i32) -> Result<()> {
    ctx.options(h, options)?;
    ctx.to(h, next)
}
/// An options stage: the button's `player(line)` and stage, none for a
/// button with no case.
fn pick<H: Host + ?Sized>(
    h: &mut H,
    ctx: &Ctx<H>,
    button: i32,
    cases: &[(&[&str], i32)],
) -> Result<()> {
    match usize::try_from(button - 1).ok().and_then(|i| cases.get(i)) {
        Some((lines, next)) => reply(h, ctx, lines, *next),
        None => Ok(()),
    }
}

/// `handle(interfaceId, buttonId)`.
pub fn handle<H: Host + ?Sized>(h: &mut H, d: &H::Dialogue, button: i32) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Gypsy)?;
    if !ctx.fields.lock().map_err(poisoned)?.quest {
        return Err(Error::Null);
    }
    let player = ctx.player(h)?;
    let quest = h.quest_stage(&player)?;
    let stage = ctx.stage(h)?;
    match quest {
        100 => match stage {
            0 => line(
                h,
                &ctx,
                &["You're a hero now. That was a good bit of", "demonslaying."],
                1,
            )?,
            1 => reply(h, &ctx, &["Thanks."], 2)?,
            2 => ctx.end(h)?,
            _ => {}
        },
        30 => match stage {
            0 => reply(
                h,
                &ctx,
                &[
                    "I have the sword now. I just need to kill the demon, I",
                    "think.",
                ],
                1,
            )?,
            1 => line(h, &ctx, &["Yep, that's right."], 2)?,
            2 => choose(
                h,
                &ctx,
                &[
                    INCANT,
                    "Well I'd better press on with it",
                    "Where can I find the demon?",
                ],
                3,
            )?,
            3 => pick(
                h,
                &ctx,
                button,
                &[
                    (&[INCANT], 10),
                    (&["Well I'd better press on with it."], 20),
                    (&["Where can I find the demon?"], 30),
                ],
            )?,
            10 => incantation(h, &ctx, &[], 11)?,
            11 => reply(h, &ctx, &["Well I'd better press on with it."], 20)?,
            20 => line(h, &ctx, &["See you anon."], 21)?,
            21 | 31 => ctx.end(h)?,
            30 => line(
                h,
                &ctx,
                &[
                    "Just head south and you should find the stone circle",
                    "just outside the city gate.",
                ],
                31,
            )?,
            _ => {}
        },
        20 => match stage {
            0 => reply(
                h,
                &ctx,
                &[
                    "I found Sir Prysin. Unfortunately I haven't got the",
                    "sword yet. He's made it complicated for me.",
                ],
                1,
            )?,
            1 => line(h, &ctx, &["Ok, hurry, we haven't much time."], 2)?,
            2 => choose(h, &ctx, &[INCANT, "Well I'd better press on with it."], 3)?,
            3 => pick(
                h,
                &ctx,
                button,
                &[
                    (&[INCANT], 10),
                    (&["Well I'd better press on with it."], 20),
                ],
            )?,
            10 => incantation(h, &ctx, &[], 11)?,
            11 => reply(h, &ctx, &["Well I'd better press on with it."], 20)?,
            20 => reply(h, &ctx, &["See you anon."], 21)?,
            21 => ctx.end(h)?,
            _ => {}
        },
        10 => started(h, &ctx, stage, button)?,
        0 => unstarted(h, &ctx, stage, button)?,
        _ => {}
    }
    Ok(true)
}

/// `npc(DemonSlayer.getIncantation(player) + ".", more...)`.
fn incantation<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, more: &[&str], next: i32) -> Result<()> {
    let player = ctx.player(h)?;
    let words = format!("{}.", get_incantation(h, &player)?);
    let mut lines = vec![words.as_str()];
    lines.extend_from_slice(more);
    line(h, ctx, &lines, next)
}

const HOW_FIGHT: [&str; 2] = [
    "How am I meant to fight a demon who can destroy ",
    "cities?!",
];
const FIGHT_ANSWER: [&str; 3] = [
    "If you face Delrith while he is still weak from being",
    "summoned, and use the correct weapon, you will not",
    "find the task to arduous.",
];
const FIGHT_ANSWER_2: [&str; 2] = [
    "Do not fear. If you follow the path of the great hero",
    "Wally, then you are sure to defeat the demon.",
];
const WEAPON: [&str; 2] = [
    "Delrith can't be harmed by ordinary weapons. You",
    "must face him using the same weapon that Wally used.",
];
const SILVERLIGHT_ANSWER: [&str; 3] = [
    "Silverlight has been passed down through Wally's",
    "descendants. I believe it is currently in the care of one",
    "of the King's knights called Sir Prysin.",
];

/// The quest's stage 10 (started; the Wally cutscene's fade reopens here).
fn started<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, stage: i32, button: i32) -> Result<()> {
    match stage {
        1 => reply(h, ctx, &["I'm still working on it."], 2),
        2 => line(
            h,
            ctx,
            &["Well if you need any advice I'm always here, young", "one."],
            3,
        ),
        3 => choose(
            h,
            ctx,
            &[
                INCANT,
                SILVERLIGHT_Q,
                "Stop calling me that!",
                "Well I'd better press on with it.",
            ],
            4,
        ),
        4 => pick(
            h,
            ctx,
            button,
            &[
                (&[INCANT], 10),
                (&[SILVERLIGHT_Q], 20),
                (&["Stop calling me that!"], 30),
                (&["Well I'd better press on with it."], 40),
            ],
        ),
        10 => line(h, ctx, &["Oh yes, let me think a second..."], 11),
        11 => line(
            h,
            ctx,
            &["Alright, I think I've got it now, it goes..."],
            12,
        ),
        12 => incantation(h, ctx, &["Have you got that?"], 13),
        13 => reply(h, ctx, &["I think so, yes."], 14),
        14 | 22 | 31 | 41 => ctx.end(h),
        20 => line(h, ctx, &SILVERLIGHT_ANSWER, 21),
        21 => line(
            h,
            ctx,
            &[
                "He shouldn't be too hard to find. He lives in the royal",
                "palace in this city. Tell him Gypsy Aris sent you.",
            ],
            22,
        ),
        30 => line(h, ctx, &["In the scheme of things you are very young."], 31),
        40 => line(h, ctx, &["See you anon."], 41),
        200 => line(
            h,
            ctx,
            &[
                "I would imagine an evil sorcerer is already starting on",
                "the rituals to summon Delrith as we speak.",
            ],
            201,
        ),
        201 => choose(h, ctx, &[FIGHT, WHERE, INCANT, SILVERLIGHT_Q], 202),
        202 => pick(
            h,
            ctx,
            button,
            &[
                (&HOW_FIGHT, 110),
                (&[WHERE], 120),
                (&[INCANT], 10),
                (&[SILVERLIGHT_Q], 20),
            ],
        ),
        120 => line(h, ctx, &["Ah, the overconfidence of the young!"], 121),
        121 => line(h, ctx, &WEAPON, 201),
        110 => line(h, ctx, &FIGHT_ANSWER, 111),
        111 => line(h, ctx, &FIGHT_ANSWER_2, 201),
        _ => Ok(()),
    }
}

/// The quest's stage 0: the fortune, then the Wally cutscene.
fn unstarted<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, stage: i32, button: i32) -> Result<()> {
    match stage {
        1 => line(
            h,
            ctx,
            &[
                "Cross my palm with silver and the future will be",
                "revealed to you.",
            ],
            2,
        ),
        2 => choose(
            h,
            ctx,
            &[
                "Ok, here you go.",
                "Who are you calling young one?!",
                "No, I don't believe in that stuff.",
                "With silver?",
            ],
            3,
        ),
        3 => pick(
            h,
            ctx,
            button,
            &[
                (&["Ok, here you go."], 10),
                (&["Who are you calling young one?!"], 20),
                (&["No, I don't believe in that stuff."], 30),
                (&["With silver?"], 40),
            ],
        ),
        10 => fortune(h, ctx),
        11 | 21 | 31 => ctx.end(h),
        12 => line(h, ctx, &["I can see images forming. I can see you."], 13),
        13 => line(
            h,
            ctx,
            &[
                "You are holding a very impressive looking sword. I'm",
                "sure I recognize that sword...",
            ],
            14,
        ),
        14 => line(h, ctx, &["There is a big dark shadow appearing now."], 15),
        15 => line(h, ctx, &["Aargh!"], 16),
        16 => reply(h, ctx, &["Are you all right?"], 17),
        17 => line(h, ctx, &["It's Delrith! Delrith is coming!"], 18),
        18 => reply(h, ctx, &["Who's Delrith?"], 50),
        50 => line(h, ctx, &["Delrith..."], 51),
        51 => line(h, ctx, &["Delrith is a powerful demon."], 52),
        52 => line(
            h,
            ctx,
            &[
                "Oh! I really hope he didn't see me looking at him",
                "through my crystal ball!",
            ],
            53,
        ),
        53 => line(
            h,
            ctx,
            &[
                "He tried to destroy this city 150 years ago. He was",
                "stopped just in time by the great hero Wally.",
            ],
            54,
        ),
        54 => line(
            h,
            ctx,
            &[
                "Using his magic sword Silverlight, Wally managed to",
                "trap the demon in the stone circle just south",
                "of this city.",
            ],
            55,
        ),
        55 => line(
            h,
            ctx,
            &[
                "Ye gods! Silverlight was the sword you were holding in",
                "my vision! You are the one destined to stop the demon",
                "this time.",
            ],
            56,
        ),
        56 => choose(h, ctx, &[FIGHT, WHERE, WALLY_NAME_LINE], 57),
        57 => pick(
            h,
            ctx,
            button,
            &[
                (&HOW_FIGHT, 110),
                (&[WHERE], 120),
                (&[WALLY_NAME_LINE], 130),
            ],
        ),
        110 => line(h, ctx, &FIGHT_ANSWER, 111),
        111 => line(h, ctx, &FIGHT_ANSWER_2, 112),
        112 => choose(h, ctx, &[WHERE, WALLY_NAME_LINE, HOW], 113),
        113 => pick(
            h,
            ctx,
            button,
            &[(&[WHERE], 120), (&[WALLY_NAME_LINE], 130), (&[HOW], 180)],
        ),
        120 => line(h, ctx, &["Ah, the overconfidence of the young!"], 121),
        121 => line(h, ctx, &WEAPON, 122),
        122 => choose(
            h,
            ctx,
            &[FIGHT, WALLY_NAME_LINE, "So how did wally kill Delrith?"],
            123,
        ),
        123 => pick(
            h,
            ctx,
            button,
            &[(&HOW_FIGHT, 110), (&[WALLY_NAME_LINE], 130), (&[HOW], 180)],
        ),
        130 => line(
            h,
            ctx,
            &[
                "Yes I know. Maybe this is why history doesn't",
                "remember him. However he was a very great hero.",
            ],
            131,
        ),
        131 => line(
            h,
            ctx,
            &[
                "Who knows how much pain and suffering Delrith would",
                "have brought forth without Wally to stop him!",
            ],
            132,
        ),
        132 => line(
            h,
            ctx,
            &[
                "It looks like you are going to need to perform similar",
                "heroics.",
            ],
            133,
        ),
        133 => choose(h, ctx, &[FIGHT, WHERE, HOW], 134),
        134 => pick(
            h,
            ctx,
            button,
            &[(&HOW_FIGHT, 110), (&[WHERE], 120), (&[HOW], 180)],
        ),
        180 => {
            let player = ctx.player(h)?;
            h.activity_start(&player, WALLY_NAME, false)?;
            ctx.end(h)
        }
        20 => line(
            h,
            ctx,
            &[
                "You have been on this world a relatively short time. At",
                "least compared to me.",
            ],
            21,
        ),
        30 => line(h, ctx, &["Ok suit yourself."], 31),
        40 => line(
            h,
            ctx,
            &[
                "Oh, sorry, I forgot. With gold, I mean. They haven't",
                "used silver coins since before you were born! So, do",
                "you want your fortune told?",
            ],
            41,
        ),
        41 => choose(
            h,
            ctx,
            &["Ok, here you go.", "No, I don't believe in that stuff."],
            42,
        ),
        42 => pick(
            h,
            ctx,
            button,
            &[
                (&["Ok, here you go."], 10),
                (&["No, I don't believe in that stuff."], 30),
            ],
        ),
        200 => wally_appears(h, ctx),
        201 => wally_says(h, ctx, "Now, what was that incantation again?", 202),
        202 => {
            let player = ctx.player(h)?;
            let words = format!("{}!", generate_incantation(h, &player)?);
            wally_says(h, ctx, &words, 203)
        }
        203 => {
            h.close(&ctx.d)?;
            let player = ctx.player(h)?;
            h.open_overlay(&player, OVERLAY)?;
            h.submit(Pulse {
                kind: PulseKind::WallyFight,
                counter: 0,
                dialogue: ctx.d.clone(),
            })
        }
        204 => line(
            h,
            ctx,
            &[
                "By reciting the correct magical incantation, and",
                "thrusting Silverlight into Delrith while he was newly",
                "summoned, Wally was able to imprison Delrith in the",
                "stone block in the centre of the circle.",
            ],
            205,
        ),
        205 => {
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            h.cutscene_stop(&c, true)?;
            h.close(&ctx.d)
        }
        _ => Ok(()),
    }
}

/// Stage 10 of the unstarted quest: one coin for the fortune.
fn fortune<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<()> {
    let player = ctx.player(h)?;
    if !h.inventory_contains(&player, COINS, 1)? {
        return ctx.end(h);
    }
    if h.inventory_remove(&player, COINS, 1)? {
        ctx.npc_says(
            h,
            &[
                "Come closer, and listen carefully to what the future",
                "holds for you, as I peer int the swirling mists of the",
                "crystal ball.",
            ],
        )?;
        let npc = ctx.npc(h)?.ok_or(Error::Null)?;
        h.animate(&npc, CRYSTAL_BALL)?;
        ctx.to(h, 12)
    } else {
        reply(h, ctx, &["Sorry, I don't seem to have enough coins."], 11)
    }
}

fn wally<H: Host + ?Sized>(ctx: &Ctx<H>) -> Result<Option<H::Node>> {
    Ok(ctx.fields.lock().map_err(poisoned)?.wally.clone())
}

/// `interpreter.sendDialogues(wally, null, line)` then `stage = next`.
fn wally_says<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, text: &str, next: i32) -> Result<()> {
    let w = wally(ctx)?;
    h.send_dialogues(&ctx.d, Speaker::Entity(w.as_ref()), None, &[text])?;
    ctx.to(h, next)
}

/// Stage 200: Wally made in the cutscene's region, the camera, his cry and
/// his swing in five ticks.
fn wally_appears<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<()> {
    let c = ctx.cutscene()?.ok_or(Error::Null)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    let w = h.npc_create(WALLY, transform(base, 31, 40, 0))?;
    ctx.fields.lock().map_err(poisoned)?.wally = Some(w.clone());
    h.set_direction(&w, "WEST")?;
    h.npcs_add(&c, &w)?;
    h.npc_init(&w)?;
    let player = ctx.player(h)?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Position, x + 2, y + 2, 260, 1, 10),
    )?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Rotation, x + 190, y + 14, 260, 1, 10),
    )?;
    h.send_dialogues(
        &ctx.d,
        Speaker::Entity(Some(&w)),
        Some("FURIOUS"),
        &["Die, foul demon!"],
    )?;
    h.submit(Pulse {
        kind: PulseKind::WallySwing,
        counter: 0,
        dialogue: ctx.d.clone(),
    })?;
    ctx.to(h, 201)
}

/// GypsyArisDialogue's `Pulse(1)`: the player moved, Wally's thrust (its
/// case 3 falls through into case 4, which runs again the next tick), the
/// boast, the second thrust.
pub fn wally_fight<H: Host + ?Sized>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let counter = p.counter;
    p.counter += 1;
    let d = p.dialogue.clone();
    let ctx = Ctx::new(h, &d, Dialogue::Gypsy)?;
    match counter {
        1 => {
            let player = ctx.player(h)?;
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            let base = h.base(&c)?.ok_or(Error::Null)?;
            h.teleport(&player, Some(transform(base, 25, 36, 0)))?;
        }
        3 | 4 => {
            let player = ctx.player(h)?;
            if counter == 3 {
                let w = wally(&ctx)?.ok_or(Error::Null)?;
                h.set_direction(&w, "SOUTH_WEST")?;
                let c = ctx.cutscene()?.ok_or(Error::Null)?;
                let base = h.base(&c)?.ok_or(Error::Null)?;
                h.teleport(&w, Some(transform(base, 28, 40, 0)))?;
                let [x, y, _] = h.location(&player)?;
                h.camera(&player, View::new(Camera::Position, x, y, 440, 1, 100))?;
                let [x, y, _] = h.location(&player)?;
                h.camera(
                    &player,
                    View::new(Camera::Rotation, x + 1, y + 1, 440, 1, 100),
                )?;
            }
            h.close_overlay(&player)?;
            h.interface_close(&player)?;
            let w = wally(&ctx)?.ok_or(Error::Null)?;
            h.animate(&w, 4604)?;
            wally_says(h, &ctx, "I am the greatest demon slayer EVER!", 204)?;
        }
        5 => {
            let w = wally(&ctx)?.ok_or(Error::Null)?;
            h.animate(&w, 4604)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
